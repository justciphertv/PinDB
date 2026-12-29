// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The clean-close record: an advisory file, `<tree path>.clean`, that a clean shutdown writes
//! so the next open can skip the whole-file slot scan and tree validation
//! (docs/research/CLEAN_CLOSE_RECORD.md, ADR 0019).
//!
//! The record is bound to the exact journal record, WAL generation, tree length and root page
//! that were durable at shutdown. Any later commit, rotation or replay changes one of them, so a
//! stale record never matches and the open falls back to the full checks. A missing, torn or
//! unknown record does the same; nothing here can fail an open.
//!
//! Format, revision 1, little-endian:
//!
//! | field | bytes |
//! | --- | ---: |
//! | magic `PNCC` | 4 |
//! | revision | 4 |
//! | database id | 16 |
//! | journal record generation | 8 |
//! | CRC32C of the journal record's slot image | 4 |
//! | active WAL epoch, first LSN, commit sequence | 24 |
//! | active WAL salt, zero when none | 16 |
//! | end of the active WAL's valid records | 8 |
//! | checkpointed commit sequence | 8 |
//! | tree page count | 8 |
//! | live pages | 8 |
//! | CRC32C of the root page's slot image | 4 |
//! | free entry count | 8 |
//! | free entries: page id, generation | 16 each |
//! | CRC32C of everything before it | 4 |

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use pindb_types::{PageGeneration, PageId};

use crate::{
    format::crc32c, pager::PageRef, recovery_boundary::ActiveGeneration, wal_file::WalFile,
};

const MAGIC: &[u8; 4] = b"PNCC";
const REVISION: u32 = 1;
/// Bytes before the free entries.
const HEADER: usize = 4 + 4 + 16 + 8 + 4 + 24 + 16 + 8 + 8 + 8 + 8 + 4 + 8;
/// A larger free list is not recorded; the next open runs the full checks.
pub(crate) const MAX_FREE_ENTRIES: usize = 1 << 20;
const MAX_BYTES: usize = HEADER + MAX_FREE_ENTRIES * 16 + 4;

/// Everything the open compares against the files, and the allocator state to restore.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CleanClose {
    pub(crate) database_id: [u8; 16],
    pub(crate) journal_generation: u64,
    pub(crate) journal_slot_crc: u32,
    pub(crate) wal_epoch: u64,
    pub(crate) wal_first_lsn: u64,
    pub(crate) wal_commit_sequence: u64,
    pub(crate) wal_salt: [u8; 16],
    pub(crate) wal_end: u64,
    pub(crate) checkpoint_sequence: u64,
    pub(crate) tree_page_count: u64,
    pub(crate) live_pages: u64,
    pub(crate) root_crc: u32,
    /// Free slots in ascending page id order, the order a slot scan produces.
    pub(crate) free: Vec<PageRef>,
}

/// `<tree path>.clean`.
pub(crate) fn path_for(tree: &Path) -> PathBuf {
    let mut name = tree.as_os_str().to_owned();
    name.push(".clean");
    PathBuf::from(name)
}

/// The temporary file a write of the record next to `tree` goes through.
pub(crate) fn temporary_path_for(tree: &Path) -> PathBuf {
    temporary_path(&path_for(tree))
}

fn temporary_path(record: &Path) -> PathBuf {
    let mut name = record.as_os_str().to_owned();
    name.push(".tmp");
    PathBuf::from(name)
}

impl CleanClose {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER + self.free.len() * 16 + 4);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&REVISION.to_le_bytes());
        out.extend_from_slice(&self.database_id);
        out.extend_from_slice(&self.journal_generation.to_le_bytes());
        out.extend_from_slice(&self.journal_slot_crc.to_le_bytes());
        for value in [self.wal_epoch, self.wal_first_lsn, self.wal_commit_sequence] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&self.wal_salt);
        for value in [
            self.wal_end,
            self.checkpoint_sequence,
            self.tree_page_count,
            self.live_pages,
        ] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&self.root_crc.to_le_bytes());
        out.extend_from_slice(&(self.free.len() as u64).to_le_bytes());
        for page in &self.free {
            out.extend_from_slice(&page.id().get().to_le_bytes());
            out.extend_from_slice(&page.generation().get().to_le_bytes());
        }
        let crc = crc32c(&out);
        out.extend_from_slice(&crc.to_le_bytes());
        out
    }

    /// `None` for anything that is not a complete revision-1 record with a valid checksum.
    pub(crate) fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEADER + 4 || bytes.len() > MAX_BYTES {
            return None;
        }
        let (body, crc) = bytes.split_at(bytes.len() - 4);
        if crc32c(body).to_le_bytes() != crc {
            return None;
        }
        let mut reader = Fields(body);
        if reader.take::<4>()? != *MAGIC || u32::from_le_bytes(reader.take()?) != REVISION {
            return None;
        }
        let database_id = reader.take::<16>()?;
        let journal_generation = reader.u64()?;
        let journal_slot_crc = u32::from_le_bytes(reader.take()?);
        let (wal_epoch, wal_first_lsn, wal_commit_sequence) =
            (reader.u64()?, reader.u64()?, reader.u64()?);
        let wal_salt = reader.take::<16>()?;
        let wal_end = reader.u64()?;
        let (checkpoint_sequence, tree_page_count, live_pages) =
            (reader.u64()?, reader.u64()?, reader.u64()?);
        let root_crc = u32::from_le_bytes(reader.take()?);
        let count = usize::try_from(reader.u64()?).ok()?;
        if count > MAX_FREE_ENTRIES || reader.0.len() != count.checked_mul(16)? {
            return None;
        }
        let mut free = Vec::with_capacity(count);
        for _ in 0..count {
            let id = PageId::new(reader.u64()?)?;
            let generation = PageGeneration::new(reader.u64()?)?;
            free.push(PageRef::from_parts(id, generation));
        }
        Some(Self {
            database_id,
            journal_generation,
            journal_slot_crc,
            wal_epoch,
            wal_first_lsn,
            wal_commit_sequence,
            wal_salt,
            wal_end,
            checkpoint_sequence,
            tree_page_count,
            live_pages,
            root_crc,
            free,
        })
    }
}

impl CleanClose {
    pub(crate) fn live_pages(&self) -> usize {
        // Bounded by tree_page_count in `matches_files`.
        self.live_pages as usize
    }

    /// Whether the record describes exactly the files an open just read. `journal` is the
    /// selected record's generation and slot CRC, `slots` the tree file's slot count.
    pub(crate) fn matches_files(
        &self,
        database_id: [u8; 16],
        journal: (u64, u32),
        active: ActiveGeneration,
        wal: &WalFile,
        slots: u64,
    ) -> bool {
        let wal_matches = self.wal_epoch == active.start.identity.epoch
            && self.wal_first_lsn == active.start.position.first_lsn
            && self.wal_commit_sequence == active.start.position.commit_sequence
            && self.wal_salt == active.salt.map_or([0; 16], |salt| *salt.bytes())
            && self.wal_end == wal.end()
            && self.checkpoint_sequence
                == wal
                    .last_checkpoint()
                    .map_or(0, |checkpoint| checkpoint.commit_sequence);
        self.database_id == database_id
            && (self.journal_generation, self.journal_slot_crc) == journal
            && wal_matches
            && self.tree_page_count == slots
            && self.allocator_fits(slots)
    }

    /// The free list names distinct reusable slots inside the file, in ascending order, and
    /// together with the live count accounts for every slot the file has. The binding and root
    /// pages are always live. A live count that is too low, which would fail the root's height
    /// check or let scans report damage, so takes the full open instead (finding 44 of the
    /// second review). So does a file with a slot whose generations are used up, which is
    /// neither live nor reusable.
    ///
    /// A free entry that names a live slot is not caught here: allocation rereads each reused
    /// slot and refuses one that is not free.
    pub(crate) fn allocator_fits(&self, slots: u64) -> bool {
        let reserved = 2;
        let mut previous = reserved;
        for page in &self.free {
            let id = page.id().get();
            if id <= previous || id > slots || page.generation().checked_next().is_none() {
                return false;
            }
            previous = id;
        }
        self.live_pages >= reserved
            && self
                .live_pages
                .checked_add(self.free.len() as u64)
                .is_some_and(|total| total == slots)
    }
}

struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn u64(&mut self) -> Option<u64> {
        self.take().map(u64::from_le_bytes)
    }
}

/// Whether the file at `path` may be deleted or written over as a clean-close file: it is
/// missing, or no longer than a record and either begins with the record's magic (or a start
/// of it) or holds only zeros, as an interrupted write of a record can leave it. Any other file
/// at that name belongs to something else, such as a database whose own name ends in `.clean`,
/// and is left alone.
fn ours(path: &Path) -> io::Result<bool> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    if file.metadata()?.len() > MAX_BYTES as u64 {
        return Ok(false);
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64).read_to_end(&mut bytes)?;
    let head = &bytes[..bytes.len().min(MAGIC.len())];
    Ok(head == &MAGIC[..head.len()] || bytes.iter().all(|&byte| byte == 0))
}

fn not_ours(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "{} is not a clean-close record and is left in place",
            path.display()
        ),
    )
}

/// Writes the record durably: a temporary file, synced, renamed over the record, and the
/// directory synced where the platform allows it. On error the temporary file is removed.
/// A file at either name that is not a clean-close record is never deleted or replaced: the
/// write fails instead, which costs only the next open's fast path.
pub(crate) fn write(tree: &Path, record: &CleanClose) -> io::Result<()> {
    let target = path_for(tree);
    let temporary = temporary_path(&target);
    for path in [&temporary, &target] {
        if !ours(path)? {
            return Err(not_ours(path));
        }
    }
    let result = (|| {
        // A new file, never one already at that name: a leftover is removed first, and a
        // name that reappears fails the write.
        match fs::remove_file(&temporary) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(&record.encode())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &target)?;
        sync_directory(&target);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Best effort: a lost rename only costs the next open its fast path.
fn sync_directory(file: &Path) {
    #[cfg(unix)]
    if let Some(parent) = file.parent() {
        let parent = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = file;
}

/// The record next to `tree`, or `None` when it is absent, unreadable or invalid.
pub(crate) fn read(tree: &Path) -> Option<CleanClose> {
    let mut file = File::open(path_for(tree)).ok()?;
    let length = usize::try_from(file.metadata().ok()?.len()).ok()?;
    if length > MAX_BYTES {
        return None;
    }
    let mut bytes = Vec::with_capacity(length);
    file.read_to_end(&mut bytes).ok()?;
    CleanClose::decode(&bytes)
}

/// Removes the record and any temporary file left by an interrupted write. Missing files are
/// fine, and so is a file at either name that is not a clean-close record: it is left in
/// place, since it is no record that could describe this database. Other errors are returned.
pub(crate) fn remove(tree: &Path) -> io::Result<()> {
    let target = path_for(tree);
    for path in [temporary_path(&target), target] {
        if !ours(&path)? {
            continue;
        }
        match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CleanClose {
        CleanClose {
            database_id: [7; 16],
            journal_generation: 9,
            journal_slot_crc: 0xDEAD_BEEF,
            wal_epoch: 3,
            wal_first_lsn: 101,
            wal_commit_sequence: 55,
            wal_salt: [1; 16],
            wal_end: 4096,
            checkpoint_sequence: 54,
            tree_page_count: 40,
            live_pages: 30,
            root_crc: 0x1234_5678,
            free: vec![
                PageRef::from_parts(PageId::new(5).unwrap(), PageGeneration::new(2).unwrap()),
                PageRef::from_parts(PageId::new(9).unwrap(), PageGeneration::INITIAL),
            ],
        }
    }

    #[test]
    fn round_trips() {
        let record = sample();
        assert_eq!(CleanClose::decode(&record.encode()), Some(record));
    }

    #[test]
    fn any_flipped_byte_or_truncation_is_rejected() {
        let bytes = sample().encode();
        for index in 0..bytes.len() {
            let mut damaged = bytes.clone();
            damaged[index] ^= 0x40;
            assert_eq!(CleanClose::decode(&damaged), None, "byte {index}");
        }
        for length in 0..bytes.len() {
            assert_eq!(
                CleanClose::decode(&bytes[..length]),
                None,
                "length {length}"
            );
        }
    }

    #[test]
    fn unknown_revision_and_zero_identifiers_are_rejected() {
        let mut bytes = sample().encode();
        bytes[4] = 2;
        let crc = crc32c(&bytes[..bytes.len() - 4]);
        let end = bytes.len();
        bytes[end - 4..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(CleanClose::decode(&bytes), None);

        let mut record = sample().encode();
        // The first free entry's page id is the 8 bytes right after the header.
        record[HEADER..HEADER + 8].fill(0);
        let crc = crc32c(&record[..record.len() - 4]);
        let end = record.len();
        record[end - 4..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(CleanClose::decode(&record), None);
    }

    #[test]
    fn write_read_and_remove() {
        let dir = std::env::temp_dir().join(format!("pindb-clean-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let tree = dir.join("tree");
        assert_eq!(read(&tree), None);
        write(&tree, &sample()).unwrap();
        assert_eq!(read(&tree), Some(sample()));
        assert!(!temporary_path(&path_for(&tree)).exists());
        remove(&tree).unwrap();
        assert_eq!(read(&tree), None);
        remove(&tree).unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A file at the temporary name that is not a record is neither written through nor
    /// deleted: a copy, a hard link or a symbolic link to another file all leave that file
    /// unchanged, and the write fails instead. A leftover of an interrupted write, a start of
    /// a record or zeros, is replaced by a new file.
    #[test]
    fn a_file_at_the_temporary_name_is_not_written_through() {
        const OTHER: &[u8] = b"a file that is not part of the database";
        let mut cases = vec!["copy"];
        if cfg!(unix) {
            cases.extend(["hard link", "symbolic link"]);
        }
        for case in cases {
            let dir = std::env::temp_dir().join(format!(
                "pindb-clean-tmp-{}-{}",
                std::process::id(),
                case.replace(' ', "-")
            ));
            fs::create_dir_all(&dir).unwrap();
            let tree = dir.join("tree");
            let other = dir.join("other");
            let temporary = temporary_path(&path_for(&tree));
            fs::write(&other, OTHER).unwrap();
            match case {
                "copy" => drop(fs::copy(&other, &temporary).unwrap()),
                "hard link" => fs::hard_link(&other, &temporary).unwrap(),
                _ => {
                    #[cfg(unix)]
                    std::os::unix::fs::symlink(&other, &temporary).unwrap();
                }
            }
            assert!(write(&tree, &sample()).is_err(), "{case}");
            assert_eq!(fs::read(&other).unwrap(), OTHER, "{case}");
            assert_eq!(read(&tree), None, "{case}");
            assert!(fs::symlink_metadata(&temporary).is_ok(), "{case}");
            remove(&tree).unwrap();
            assert!(fs::symlink_metadata(&temporary).is_ok(), "{case}");
            fs::remove_dir_all(&dir).unwrap();
        }
        let dir = std::env::temp_dir().join(format!("pindb-clean-tmp-{}-left", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let tree = dir.join("tree");
        let temporary = temporary_path(&path_for(&tree));
        for leftover in [&sample().encode()[..7], &[0; 40][..], &b"PN"[..]] {
            fs::write(&temporary, leftover).unwrap();
            write(&tree, &sample()).unwrap();
            assert_eq!(read(&tree), Some(sample()));
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
