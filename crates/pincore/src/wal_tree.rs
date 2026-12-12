// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Commit coordination and redo recovery for a prototype tree and WAL pair.
//!
//! A mutation first builds a private set of complete page images. The WAL
//! must contain a synced copy before any of those images reach the tree file.
//! Recovery can then finish an interrupted publication using the logged bytes.

use std::{fmt, io, ops::Bound, path::Path};

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    btree::{BTree, Range, TreeStats},
    file_pager::{FilePager, PreparedStage, StagedPager},
    file_pages::{FilePageError, FilePageStore, MAX_FILE_PAGES},
    pager::PageRef,
    wal::{BatchMetadata, MAX_BATCH_PAGES, PageFrame},
    wal_file::{
        WalCheckpoint, WalFile, WalFileError, WalRecord, WalStart, encode_generation_header,
    },
};

const BINDING_ID: u64 = 1;
const ROOT_ID: u64 = 2;
const BINDING_MAGIC: &[u8; 4] = b"PNWT";

#[derive(Debug)]
#[non_exhaustive]
pub enum WalTreeError {
    Page(FilePageError),
    Wal(WalFileError),
    /// The WAL is synced, but publishing the recorded pages failed.
    RecoveryRequired {
        commit: BatchMetadata,
        source: FilePageError,
    },
}

impl fmt::Display for WalTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Page(error) => error.fmt(formatter),
            Self::Wal(error) => error.fmt(formatter),
            Self::RecoveryRequired { commit, source } => write!(
                formatter,
                "WAL commit {} requires recovery after a page publication failure ({source})",
                commit.commit_sequence,
            ),
        }
    }
}

impl std::error::Error for WalTreeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Page(error) | Self::RecoveryRequired { source: error, .. } => Some(error),
            Self::Wal(error) => Some(error),
        }
    }
}

impl From<FilePageError> for WalTreeError {
    fn from(error: FilePageError) -> Self {
        Self::Page(error)
    }
}

impl From<WalFileError> for WalTreeError {
    fn from(error: WalFileError) -> Self {
        Self::Wal(error)
    }
}

/// Owns one tree and its write-ahead log. Creation initializes two new files.
/// Reopening validates the pair and replays the retained WAL before reading the tree.
pub struct WalTree {
    tree: BTree,
    pager: FilePager,
    wal: WalFile,
}

impl WalTree {
    /// Creates two new files and syncs the empty tree and WAL header.
    /// If the second creation fails, the initialized tree file may remain.
    pub fn create(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
    ) -> Result<Self, WalTreeError> {
        let binding = encode_generation_header(start, BINDING_MAGIC).map_err(WalFileError::from)?;
        let capacity = file_capacity(max_pages)?;
        if main_path.as_ref() == wal_path.as_ref() {
            return Err(FilePageError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "tree and WAL paths must differ",
            ))
            .into());
        }
        let mut pager = FilePager::create(main_path, capacity)?;
        pager.allocate(&binding)?;
        let tree = BTree::create(&mut pager)?;
        pager.sync()?;
        let wal = WalFile::create(wal_path, start)?;
        Ok(Self { tree, pager, wal })
    }

    /// Checks both files against the expected identity and initial position,
    /// validates the entire WAL, then applies batches after the last checkpoint.
    pub fn open(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
    ) -> Result<Self, WalTreeError> {
        let binding =
            encode_generation_header(expected, BINDING_MAGIC).map_err(WalFileError::from)?;
        let capacity = file_capacity(max_pages)?;
        let (mut store, partial_tail) = FilePageStore::open_for_replay(main_path)?;
        if store.read(PageId::new(BINDING_ID).unwrap(), PageGeneration::INITIAL)? != binding {
            return Err(
                FilePageError::Storage(Error::Corruption("tree and WAL binding mismatch")).into(),
            );
        }

        let original_slots = store.page_count();
        if original_slots > capacity as u64 {
            return Err(FilePageError::Storage(Error::LimitExceeded).into());
        }
        // Check the entire history before replay can overwrite any page.
        let mut extent = ReplayExtent {
            logical_slots: ROOT_ID,
            physical_slots: original_slots,
            capacity: capacity as u64,
        };
        let mut wal = WalFile::open_with(wal_path, expected, |record| {
            match record {
                WalRecord::Batch { batch, .. } => {
                    for frame in batch.frames() {
                        extent.include(frame.id)?;
                    }
                }
                WalRecord::Checkpoint(checkpoint) => {
                    if checkpoint.page_count != extent.logical_slots {
                        return Err(FilePageError::Storage(Error::Corruption(
                            "WAL checkpoint disagrees with tree extent",
                        ))
                        .into());
                    }
                }
            }
            Ok::<(), WalTreeError>(())
        })?;
        // Replay starts after the checkpoint, so it cannot supply a missing
        // slot that was already covered by that checkpoint.
        if wal
            .last_checkpoint()
            .is_some_and(|checkpoint| original_slots < checkpoint.page_count)
        {
            return Err(FilePageError::Storage(Error::Corruption(
                "tree file is shorter than its checkpoint",
            ))
            .into());
        }
        if extent.physical_slots != extent.logical_slots
            || (partial_tail && extent.physical_slots == original_slots)
        {
            return Err(FilePageError::Storage(Error::Corruption(
                "WAL does not cover tree file extent",
            ))
            .into());
        }

        // Redo writes full images at fixed offsets. It can replace a torn
        // previous image without decoding it first.
        wal.visit_batches(expected, |batch| {
            for frame in batch.frames() {
                store.write_image(frame.id, frame.image)?;
            }
            Ok::<(), WalTreeError>(())
        })?;
        store.sync()?;

        let pager = FilePager::from_store(store, capacity)?;
        let tree = BTree::open(PageRef::from_parts(
            PageId::new(ROOT_ID).unwrap(),
            PageGeneration::INITIAL,
        ));
        let stats = tree.validate(&pager)?;
        if stats.leaf_pages + stats.interior_pages + 1 != pager.allocated_pages() {
            return Err(FilePageError::Storage(Error::Corruption(
                "tree file has unreachable live pages",
            ))
            .into());
        }
        Ok(Self { tree, pager, wal })
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        Ok(self.tree.get(&self.pager, key)?)
    }

    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Range<'_, FilePager>, WalTreeError> {
        Ok(self.tree.range(&self.pager, lower, upper)?)
    }

    pub fn validate(&self) -> Result<TreeStats, WalTreeError> {
        Ok(self.tree.validate(&self.pager)?)
    }

    /// Syncs the tree and records the latest published commit as a recovery point.
    pub fn checkpoint(&mut self) -> Result<Option<WalCheckpoint>, WalTreeError> {
        // Main-file sync comes first. A complete checkpoint found after an
        // uncertain WAL sync can still describe pages already on disk.
        self.pager.sync()?;
        match self.wal.checkpoint(self.pager.physical_slots()) {
            Ok(checkpoint) => Ok(checkpoint),
            Err(error) => {
                if matches!(
                    error,
                    WalFileError::CheckpointUnknown(_) | WalFileError::NeedsReopen
                ) {
                    self.pager.require_reopen();
                }
                Err(error.into())
            }
        }
    }

    pub fn insert(
        &mut self,
        transaction_id: u64,
        key: &[u8],
        value: &[u8],
    ) -> Result<Option<Vec<u8>>, WalTreeError> {
        self.commit_with(
            transaction_id,
            |tree, stage| tree.insert(stage, key, value),
            WalFile::append,
            FilePager::publish,
        )
    }

    pub fn delete(
        &mut self,
        transaction_id: u64,
        key: &[u8],
    ) -> Result<Option<Vec<u8>>, WalTreeError> {
        self.commit_with(
            transaction_id,
            |tree, stage| tree.delete(stage, key),
            WalFile::append,
            FilePager::publish,
        )
    }

    fn commit_with<T>(
        &mut self,
        transaction_id: u64,
        mutate: impl FnOnce(BTree, &mut StagedPager<'_>) -> Result<T, FilePageError>,
        append: impl FnOnce(&mut WalFile, u64, &[PageFrame<'_>]) -> Result<BatchMetadata, WalFileError>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<T, WalTreeError> {
        let mut stage = self.pager.stage(MAX_BATCH_PAGES)?;
        if transaction_id == 0 {
            return Err(WalFileError::Format(Error::Corruption("zero WAL transaction ID")).into());
        }
        let result = mutate(self.tree, &mut stage)?;
        let prepared = stage.prepare()?;
        let frames = prepared.frames();
        if frames.len() == 0 {
            return Ok(result);
        }
        let mut images = Vec::new();
        images
            .try_reserve_exact(frames.len())
            .map_err(|_| FilePageError::Storage(Error::LimitExceeded))?;
        images.extend(frames);

        // After this append succeeds, the log is the source of truth. A
        // publication failure requires recovery before the tree can serve reads.
        let commit = match append(&mut self.wal, transaction_id, &images) {
            Ok(commit) => commit,
            Err(error) => {
                if matches!(
                    error,
                    WalFileError::CommitUnknown(_) | WalFileError::NeedsReopen
                ) {
                    self.pager.require_reopen();
                }
                return Err(error.into());
            }
        };
        drop(images);
        if let Err(source) = publish(&mut self.pager, prepared) {
            self.pager.require_reopen();
            return Err(WalTreeError::RecoveryRequired { commit, source });
        }
        Ok(result)
    }
}

fn file_capacity(tree_pages: usize) -> Result<usize, FilePageError> {
    tree_pages
        .checked_add(1)
        .filter(|&pages| tree_pages > 0 && pages as u64 <= MAX_FILE_PAGES)
        .ok_or_else(|| Error::LimitExceeded.into())
}

/// Tracks the extent implied by WAL history and the extent redo can build
/// from the file left by the crash. Each grows only by consecutive slots.
struct ReplayExtent {
    logical_slots: u64,
    physical_slots: u64,
    capacity: u64,
}

impl ReplayExtent {
    fn include(&mut self, id: PageId) -> Result<(), FilePageError> {
        let id = id.get();
        if id == BINDING_ID {
            return Err(Error::Corruption("WAL targets tree binding page").into());
        }
        if id > self.capacity {
            return Err(Error::LimitExceeded.into());
        }
        if id > self.logical_slots + 1 || id > self.physical_slots + 1 {
            return Err(Error::Corruption("WAL page images would leave a gap").into());
        }
        self.logical_slots = self.logical_slots.max(id);
        self.physical_slots = self.physical_slots.max(id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        btree::MAX_VALUE_SIZE, file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition,
    };
    use std::{fs, io};

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [5; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };

    #[test]
    fn committed_splits_and_reclaims_reopen_after_clean_close() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [9; MAX_VALUE_SIZE];
        for key in 0..4 {
            assert_eq!(
                tree.insert(u64::from(key) + 1, &[key], &value).unwrap(),
                None
            );
        }
        assert_eq!(tree.validate().unwrap().height, 2);
        for key in 0..4 {
            assert_eq!(
                tree.delete(u64::from(key) + 5, &[key]).unwrap().as_deref(),
                Some(&value[..])
            );
        }
        let before = tree.wal.next_position();
        assert_eq!(tree.delete(20, b"missing").unwrap(), None);
        assert_eq!(tree.wal.next_position(), before);
        for key in 0..4 {
            tree.insert(u64::from(key) + 21, &[key], &value).unwrap();
        }
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.get(&[1]).unwrap().as_deref(), Some(&value[..]));
        assert_eq!(tree.pager.allocated_pages(), 4);
        assert_eq!(
            fs::metadata(&main.path).unwrap().len(),
            4 * crate::format::PAGE_SIZE as u64
        );
        assert_eq!(tree.wal.next_position().unwrap().commit_sequence, 13);
    }

    #[test]
    fn checkpoint_skips_covered_batches_and_replays_later_commits() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.checkpoint().unwrap(), None);
        tree.insert(1, b"a", b"one").unwrap();
        let first = tree.checkpoint().unwrap().unwrap();
        tree.insert(2, b"b", b"two").unwrap();
        let second = tree.checkpoint().unwrap().unwrap();
        assert_eq!(first.commit_sequence, 1);
        assert_eq!(second.commit_sequence, 2);
        assert_eq!(second.page_count, 2);
        assert_eq!(tree.checkpoint().unwrap(), Some(second));

        let error = tree.commit_with(
            3,
            |tree, stage| tree.insert(stage, b"c", b"three"),
            WalFile::append,
            |_, _| {
                Err(FilePageError::Io(io::Error::other(
                    "interrupted publication",
                )))
            },
        );
        assert!(matches!(error, Err(WalTreeError::RecoveryRequired { .. })));
        drop(tree);

        let mut recovered = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(
            recovered.get(b"a").unwrap().as_deref(),
            Some(b"one".as_slice())
        );
        assert_eq!(
            recovered.get(b"b").unwrap().as_deref(),
            Some(b"two".as_slice())
        );
        assert_eq!(
            recovered.get(b"c").unwrap().as_deref(),
            Some(b"three".as_slice())
        );
        let mut replayed = Vec::new();
        recovered
            .wal
            .visit_batches(START, |batch| {
                replayed.push(batch.metadata().transaction_id);
                Ok::<(), WalTreeError>(())
            })
            .unwrap();
        assert_eq!(replayed, [3]);
        assert_eq!(recovered.insert(4, b"d", b"four").unwrap(), None);
    }

    #[test]
    fn recovery_rejects_a_checkpoint_with_an_incorrect_extent() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        tree.insert(1, b"a", b"one").unwrap();
        tree.wal.checkpoint(3).unwrap();
        drop(tree);

        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 8, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("WAL checkpoint disagrees with tree extent")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn recovery_rejects_a_tree_missing_checkpointed_slots() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        tree.insert(1, b"a", b"one").unwrap();
        tree.checkpoint().unwrap();
        drop(tree);

        let file = fs::OpenOptions::new().write(true).open(&main.path).unwrap();
        file.set_len(crate::format::PAGE_SIZE as u64).unwrap();
        drop(file);
        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 8, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("tree file is shorter than its checkpoint")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn replay_repairs_a_torn_append_and_is_repeatable() {
        use std::io::Write;

        let main = TempFile::new();
        let log = TempFile::new();
        let value = [7; MAX_VALUE_SIZE];
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let error = tree.commit_with(
            4,
            |tree, stage| tree.insert(stage, &[3], &value),
            WalFile::append,
            |_, _| {
                Err(FilePageError::Io(io::Error::other(
                    "interrupted publication",
                )))
            },
        );
        assert!(matches!(error, Err(WalTreeError::RecoveryRequired { .. })));
        drop(tree);

        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&main.path)
            .unwrap();
        file.write_all(b"torn prefix").unwrap();
        file.sync_all().unwrap();
        drop(file);

        for _ in 0..2 {
            let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
            assert_eq!(tree.validate().unwrap().entries, 4);
            assert_eq!(tree.get(&[3]).unwrap().as_deref(), Some(&value[..]));
        }
        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        tree.delete(5, &[3]).unwrap();
        drop(tree);
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.get(&[3]).unwrap(), None);
        assert_eq!(tree.validate().unwrap().entries, 3);
    }

    #[test]
    fn entire_wal_is_preflighted_before_repairing_a_torn_root() {
        use std::io::{Seek, SeekFrom, Write};

        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"logged value").unwrap();
        drop(tree);

        let log_before = fs::read(&log.path).unwrap();
        let mut file = fs::OpenOptions::new().write(true).open(&main.path).unwrap();
        file.seek(SeekFrom::Start(crate::format::PAGE_SIZE as u64))
            .unwrap();
        file.write_all(b"torn").unwrap();
        drop(file);
        let main_before = fs::read(&main.path).unwrap();

        let binding = PageId::new(BINDING_ID).unwrap();
        let image =
            crate::format::encode_page(binding, PageGeneration::INITIAL, b"wrong binding").unwrap();
        let mut wal = WalFile::open(&log.path, START).unwrap();
        wal.append(
            2,
            &[PageFrame {
                id: binding,
                image: &image,
            }],
        )
        .unwrap();
        drop(wal);
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("WAL targets tree binding page")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), main_before);

        let mut incomplete = log_before.clone();
        incomplete.extend_from_slice(b"PNW");
        fs::write(&log.path, &incomplete).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), main_before);
        assert_eq!(fs::read(&log.path).unwrap(), incomplete);

        fs::write(&log.path, &log_before).unwrap();
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"logged value".as_slice())
        );
    }

    #[test]
    fn recovery_rejects_unbound_files_and_unlogged_partial_tails() {
        use std::io::Write;

        let main = TempFile::new();
        let log = TempFile::new();
        drop(BTree::create_file(&main.path, 4).unwrap());
        drop(WalFile::create(&log.path, START).unwrap());
        let before = fs::read(&main.path).unwrap();
        assert!(WalTree::open(&main.path, &log.path, 4, START).is_err());
        assert_eq!(fs::read(&main.path).unwrap(), before);

        let main = TempFile::new();
        let log = TempFile::new();
        drop(WalTree::create(&main.path, &log.path, 4, START).unwrap());
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&main.path)
            .unwrap();
        file.write_all(b"unlogged tail").unwrap();
        drop(file);
        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("WAL does not cover tree file extent")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn mismatched_file_pairs_are_rejected_without_touching_main() {
        let main = TempFile::new();
        let log = TempFile::new();
        let other_main = TempFile::new();
        let other_log = TempFile::new();
        let other = WalStart {
            identity: WalIdentity {
                database_id: [6; 16],
                ..START.identity
            },
            ..START
        };
        drop(WalTree::create(&main.path, &log.path, 4, START).unwrap());
        drop(WalTree::create(&other_main.path, &other_log.path, 4, other).unwrap());

        let before = fs::read(&main.path).unwrap();
        assert!(WalTree::open(&main.path, &other_log.path, 4, START).is_err());
        assert!(WalTree::open(&main.path, &other_log.path, 4, other).is_err());
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn ambiguous_wal_error_never_publishes_main_pages() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let error = tree.commit_with(
            1,
            |tree, staged| tree.insert(staged, b"key", b"value"),
            |_, _, _| {
                Err(WalFileError::CommitUnknown(io::Error::other(
                    "injected WAL sync failure",
                )))
            },
            |_, _| panic!("publication ran before confirmed WAL sync"),
        );
        assert!(matches!(
            error,
            Err(WalTreeError::Wal(WalFileError::CommitUnknown(_)))
        ));
        assert!(matches!(
            tree.get(b"key"),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.get(b"key").unwrap(), None);
    }

    #[test]
    fn failed_staging_leaves_the_log_and_tree_usable() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 1, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let position = tree.wal.next_position();
        assert!(matches!(
            tree.insert(4, &[3], &value),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::LimitExceeded
            )))
        ));
        assert_eq!(tree.wal.next_position(), position);
        assert_eq!(tree.get(&[3]).unwrap(), None);
        assert_eq!(tree.validate().unwrap().entries, 3);
        assert_eq!(
            tree.insert(4, &[1], b"smaller").unwrap().as_deref(),
            Some(&value[..])
        );
    }

    #[test]
    fn publication_error_reports_the_logged_commit_and_stops_reads() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let root = tree.tree.root();
        let error = tree.commit_with(
            4,
            |tree, staged| tree.insert(staged, &[3], &value),
            WalFile::append,
            |pager, prepared| {
                let mut frames = prepared.frames();
                assert_eq!(frames.len(), 3);
                let frame = frames.next().unwrap();
                assert_eq!(frame.id, root.id());
                let root_image =
                    crate::format::decode_page(frame.image, frame.id, root.generation())?;
                pager.write(root, root_image.payload)?;
                pager.sync()?;
                Err(FilePageError::Io(io::Error::other(
                    "injected main write failure",
                )))
            },
        );
        assert!(
            matches!(error, Err(WalTreeError::RecoveryRequired { commit, .. }) if commit.transaction_id == 4 && commit.commit_sequence == 4)
        );
        assert!(matches!(
            tree.get(&[0]),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        drop(tree);

        let wal = WalFile::open(&log.path, START).unwrap();
        assert_eq!(wal.next_position().unwrap().commit_sequence, 5);
        drop(wal);
        let pager = FilePager::open(&main.path, 5).unwrap();
        let raw_tree = BTree::open(PageRef::from_parts(
            PageId::new(ROOT_ID).unwrap(),
            PageGeneration::INITIAL,
        ));
        assert!(raw_tree.validate(&pager).is_err());
        drop(pager);
        let recovered = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(recovered.validate().unwrap().entries, 4);
    }
}
