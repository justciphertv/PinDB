// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! An exclusive, append-only file for one prototype WAL generation.

use std::{
    fmt,
    fs::{self, File, TryLockError},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

use pindb_types::Error;

use crate::{
    format::crc32c,
    recovery_boundary::RecoveryBoundary,
    wal::{
        BatchMetadata, BatchRead, DecodedBatch, HEADER_SIZE as BATCH_HEADER_SIZE, MAX_BATCH_PAGES,
        PageFrame, WalIdentity, decode_batch, decode_batch_header, encode_batch,
        encode_staged_batch_into, validate_batch_header_prefix,
    },
    wal_delta::{self, Anchors},
    wal_salt::{SALT_SIZE, Salt},
    wal_v2::{self, WalFormat},
};

const FILE_MAGIC: &[u8; 4] = b"PNWL";
const FILE_VERSION: u16 = 1;
pub(crate) const FILE_HEADER_SIZE: usize = 52;
const SALTED_FILE_VERSION: u16 = 2;
const SALTED_HEADER_SIZE: usize = 68;
pub(crate) const CHECKPOINT_MAGIC: &[u8; 4] = b"PNWK";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalPosition {
    pub first_lsn: u64,
    pub commit_sequence: u64,
}

/// A synced tree extent at a committed position in the WAL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalCheckpoint {
    pub commit_lsn: u64,
    pub commit_sequence: u64,
    pub page_count: u64,
}

pub(crate) enum WalRecord<'bytes> {
    Batch {
        batch: DecodedBatch<'bytes>,
        end: u64,
    },
    Checkpoint(WalCheckpoint),
}

impl WalRecord<'_> {
    pub(crate) fn commit_boundary(&self) -> Option<RecoveryBoundary> {
        match self {
            Self::Batch { batch, end } => Some(RecoveryBoundary {
                wal_end: *end,
                commit_lsn: batch.commit_lsn(),
                commit_sequence: batch.metadata().commit_sequence,
            }),
            Self::Checkpoint(_) => None,
        }
    }
}

/// Identity and initial position supplied from outside the WAL file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalStart {
    pub identity: WalIdentity,
    pub position: WalPosition,
}

impl WalStart {
    pub(crate) fn validate(self) -> Result<(), Error> {
        if self.identity.database_id == [0; 16]
            || self.identity.epoch == 0
            || self.position.first_lsn == 0
            || self.position.commit_sequence == 0
        {
            return Err(Error::Corruption(
                "zero WAL generation identity or position",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum WalFileError {
    Io(io::Error),
    Format(Error),
    Busy,
    IncompleteTail {
        offset: u64,
    },
    /// An append transfer or sync failed, so the batch may be present.
    CommitUnknown(io::Error),
    CheckpointUnknown(io::Error),
    NeedsReopen,
}

impl fmt::Display for WalFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "WAL file I/O failed: {error}"),
            Self::Format(error) => error.fmt(formatter),
            Self::Busy => formatter.write_str("WAL file is locked by another handle"),
            Self::IncompleteTail { offset } => {
                write!(formatter, "incomplete WAL record at byte {offset}")
            }
            Self::CommitUnknown(error) => {
                write!(formatter, "WAL commit outcome is unknown: {error}")
            }
            Self::CheckpointUnknown(error) => {
                write!(formatter, "WAL checkpoint outcome is unknown: {error}")
            }
            Self::NeedsReopen => {
                formatter.write_str("WAL file must be reopened after an ambiguous write")
            }
        }
    }
}

impl std::error::Error for WalFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) | Self::CommitUnknown(error) | Self::CheckpointUnknown(error) => {
                Some(error)
            }
            Self::Format(error) => Some(error),
            Self::Busy | Self::IncompleteTail { .. } | Self::NeedsReopen => None,
        }
    }
}

impl From<io::Error> for WalFileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<Error> for WalFileError {
    fn from(error: Error) -> Self {
        Self::Format(error)
    }
}

/// Bytes that opening cut off behind the last complete WAL record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CutTail {
    /// Where the log now ends.
    pub offset: u64,
    /// How many bytes were removed.
    pub bytes: u64,
    /// The bytes began a record of this log that was never completed: a commit was
    /// interrupted, and nothing the recovery journal names was removed. If the storage
    /// device lost flushed writes, that commit may still have been acknowledged.
    ///
    /// False only when WAL space reuse is on and the bytes carry no valid record header. They
    /// are then normally what an older log left there, which any unclean shutdown leaves
    /// behind. An append cut inside its header looks the same.
    ///
    /// Zeros a writer wrote ahead of the log (ADR 0032) are not cut and not reported; an
    /// append torn inside them is reported like one torn at the end of the file, and so is a
    /// final record damaged in any way after the commit the recovery journal recorded.
    pub torn_record: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum TailPolicy {
    Reject,
    Inspect,
}

pub struct WalFile {
    file: File,
    state: WalState,
}

/// Prepared bytes for individually framed commits sharing a single WAL sync.
pub(crate) struct PreparedWalGroup {
    identity: WalIdentity,
    start_offset: u64,
    next: Option<WalPosition>,
    last: Option<(BatchMetadata, u64)>,
    frames: usize,
    bytes: Vec<u8>,
    compact: bool,
    anchors: Anchors,
    v2: Option<wal_v2::WriterAnchors>,
    salt: Option<Salt>,
}

impl PreparedWalGroup {
    pub(crate) fn last_sequence(&self) -> Option<u64> {
        self.last.map(|(metadata, _)| metadata.commit_sequence)
    }

    pub(crate) fn next_sequence(&self) -> Option<u64> {
        self.next.map(|position| position.commit_sequence)
    }

    pub(crate) fn push(
        &mut self,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
    ) -> Result<(), WalFileError> {
        if pages.is_empty() {
            return Ok(());
        }
        let frames = self.frames + pages.len();
        if frames > MAX_BATCH_PAGES {
            return Err(Error::LimitExceeded.into());
        }
        let position = self.next.ok_or(Error::LimitExceeded)?;
        let commit_lsn = position
            .first_lsn
            .checked_add(pages.len() as u64)
            .ok_or(Error::LimitExceeded)?;
        let metadata = BatchMetadata {
            identity: self.identity,
            transaction_id,
            commit_sequence: position.commit_sequence,
            first_lsn: position.first_lsn,
        };
        // Group frames are always staged images, encoded straight into the group's buffer.
        let start = self.bytes.len();
        if let Some(anchors) = self.v2.as_mut() {
            wal_v2::encode_staged_into(&mut self.bytes, metadata, pages, anchors)?;
        } else {
            encode_staged_batch_into(&mut self.bytes, metadata, pages)?;
        }
        if self.compact && self.v2.is_none() {
            match self.anchors.encode(&self.bytes[start..], pages) {
                // The compact record is shorter than the full one it replaces, so the
                // reserved capacity already holds it.
                Some(compact) => {
                    self.bytes.truncate(start);
                    self.bytes.extend_from_slice(&compact);
                }
                None => self.anchors.remember(pages.iter().copied()),
            }
        }
        if let Some(salt) = &self.salt {
            salt.seal(&mut self.bytes[start..]);
        }
        self.frames = frames;
        self.last = Some((metadata, commit_lsn));
        self.next = following_position(commit_lsn, metadata.commit_sequence);
        Ok(())
    }
}

impl WalFile {
    /// Creates a new locked WAL file and syncs the generation header.
    pub fn create(path: impl AsRef<Path>, start: WalStart) -> Result<Self, WalFileError> {
        let header = encode_file_header(start)?;
        let mut file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        lock(&file)?;
        file.write_all(&header)?;
        file.sync_all()?;
        Ok(Self {
            file,
            state: WalState::new(start, None),
        })
    }

    /// Validates the expected generation and every batch before permitting
    /// appends. An incomplete tail is reported without modifying the file.
    pub fn open(path: impl AsRef<Path>, expected: WalStart) -> Result<Self, WalFileError> {
        Self::open_with(path, expected, None, TailPolicy::Reject, |_| Ok(()))
    }

    /// Opens the WAL only if it includes the exact independently recorded
    /// commit boundary. The caller supplies the boundary for this generation.
    pub fn open_with_boundary(
        path: impl AsRef<Path>,
        expected: WalStart,
        boundary: RecoveryBoundary,
    ) -> Result<Self, WalFileError> {
        Self::open_with(path, expected, Some(boundary), TailPolicy::Reject, |_| {
            Ok(())
        })
    }

    fn open_with<E: From<WalFileError>>(
        path: impl AsRef<Path>,
        expected: WalStart,
        boundary: Option<RecoveryBoundary>,
        tail: TailPolicy,
        visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let file = Self::lock_existing(path)?;
        Self::inspect_locked(file, expected, None, boundary, tail, visit)
    }

    pub(crate) fn lock_existing(path: impl AsRef<Path>) -> Result<File, WalFileError> {
        let file = File::options().read(true).write(true).open(path)?;
        lock(&file)?;
        Ok(file)
    }

    pub(crate) fn inspect_locked<E: From<WalFileError>>(
        mut file: File,
        expected: WalStart,
        salt: Option<Salt>,
        boundary: Option<RecoveryBoundary>,
        tail: TailPolicy,
        mut visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let mut found = boundary.is_none();
        let trusted = boundary.filter(|_| salt.is_none());
        let state = WalState::scan_trusting(&mut file, expected, salt, trusted, tail, |record| {
            found |= record.commit_boundary() == boundary;
            visit(record)
        })?;
        if !found {
            return Err(WalFileError::Format(Error::Corruption(
                "WAL does not contain the recorded recovery boundary",
            ))
            .into());
        }
        Ok(Self { file, state })
    }

    /// [`Self::lock_existing`] for a log a later rotation may write over. The name must not
    /// be a symbolic link and, where the platform reports it, the file must have no other
    /// name, so a rotation writes only to this database's own file.
    pub(crate) fn lock_existing_owned(path: impl AsRef<Path>) -> Result<File, WalFileError> {
        let path = path.as_ref();
        if fs::symlink_metadata(path)?.file_type().is_symlink() {
            return Err(not_owned());
        }
        let file = Self::lock_existing(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if file.metadata()?.nlink() != 1 {
                return Err(not_owned());
            }
        }
        Ok(file)
    }

    /// Checks the standby log before a rotation can write over it: it is empty or starts as a
    /// log header of `database_id` does. A shorter file must be a prefix of one, as a cut or an
    /// interrupted rewrite leaves it. Zeros in place of the rest of the checked bytes are such a
    /// prefix too: a power cut during a rotation can leave the file's new header unwritten in
    /// space the file system already gave it, and the next rotation writes it again anyway.
    pub(crate) fn check_standby(file: &File, database_id: &[u8; 16]) -> Result<(), WalFileError> {
        const CHECKED: usize = 24;
        let mut start = Vec::with_capacity(CHECKED);
        let mut reader = file;
        reader.seek(SeekFrom::Start(0))?;
        reader.take(CHECKED as u64).read_to_end(&mut start)?;
        let mut expected = [0; CHECKED];
        expected[..4].copy_from_slice(FILE_MAGIC);
        expected[8..24].copy_from_slice(database_id);
        let version_ok = |version: [u8; 2]| {
            [FILE_VERSION, SALTED_FILE_VERSION]
                .iter()
                .any(|known| known.to_le_bytes() == version)
        };
        let written = start
            .iter()
            .rposition(|&byte| byte != 0)
            .map_or(0, |last| last + 1);
        let start = &start[..written];
        let matches = start.iter().enumerate().all(|(at, &byte)| match at {
            4 | 5 => true,
            _ => byte == expected[at],
        }) && (start.len() < 6 || version_ok([start[4], start[5]]));
        if !matches {
            return Err(WalFileError::Format(Error::Corruption(
                "standby WAL is not a log of this database",
            )));
        }
        Ok(())
    }

    /// Replaces an empty standby log with a new file of the same name. A file that already holds
    /// a log header is the database's own, but an empty one says nothing, and on a platform
    /// that does not report a file's other names it could be a hard link to another empty
    /// file, which the next rotation would fill with log data. The name is removed and created
    /// again, so the database writes only to a file it made.
    pub(crate) fn renew_if_empty(file: File, path: &Path) -> Result<File, WalFileError> {
        if file.metadata()?.len() != 0 {
            return Ok(file);
        }
        drop(file);
        fs::remove_file(path)?;
        Self::create_standby(path)
    }

    /// Reserves the alternate WAL name and lock for the lifetime of the tree.
    pub(crate) fn create_standby(path: impl AsRef<Path>) -> Result<File, WalFileError> {
        let file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        lock(&file)?;
        file.sync_all()?;
        Ok(file)
    }

    /// Writes the header of an unselected generation. A salted one overwrites the retired
    /// log in place; a plain one has to start from an empty file.
    pub(crate) fn prepare_successor(
        file: &mut File,
        start: WalStart,
        salt: Option<Salt>,
    ) -> Result<(), WalFileError> {
        let header = encode_log_header(start, salt)?;
        if salt.is_none() {
            file.set_len(0)?;
        }
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&header)?;
        file.sync_all()?;
        Ok(())
    }

    /// The journal has durably selected the successor. Both locks stay held.
    pub(crate) fn switch_to(&mut self, standby: &mut File, start: WalStart, salt: Option<Salt>) {
        std::mem::swap(&mut self.file, standby);
        let (compact, format, ahead) = (self.state.compact, self.state.format, self.state.ahead);
        self.state = WalState::new(start, salt);
        self.state.compact = compact;
        self.state.format = format;
        self.state.ahead = ahead;
    }

    /// Makes each append that would grow the file first extend it with zeros to `step` bytes
    /// past the end of the record, so the following appends write over space the file already
    /// holds. On Linux a flush of a file that grew costs about three times one written in place
    /// (`benchmarks/raw/wal-write-ahead`). Zeros from a record boundary to the end of the file
    /// hold no record: every scan treats them as the end of the log, and nothing is cut.
    pub(crate) fn write_ahead(&mut self, step: u64) {
        self.state.ahead = (step > 0).then_some(step);
    }

    /// Clears the retired log, or keeps up to `reuse` bytes for a salted generation to
    /// overwrite.
    pub(crate) fn retire(file: &File, reuse: Option<u64>) -> Result<(), WalFileError> {
        let keep = reuse.unwrap_or(0);
        if reuse.is_some() && file.metadata()?.len() <= keep {
            return Ok(());
        }
        file.set_len(keep)?;
        file.sync_all()?;
        Ok(())
    }

    /// Called only after recovery checks the complete prefix and the tree extent.
    /// Returns what it cut, or None if the file already ended at the last record.
    pub(crate) fn trim_inspected_tail(&mut self) -> Result<Option<CutTail>, WalFileError> {
        if !self.state.incomplete_tail {
            return Ok(None);
        }
        let offset = self.state.end;
        let cut = CutTail {
            offset,
            bytes: self.file.metadata()?.len().saturating_sub(offset),
            torn_record: self.state.torn_record,
        };
        let result = self
            .file
            .set_len(offset)
            .and_then(|()| self.file.sync_all());
        if let Err(error) = result {
            self.state.needs_reopen = true;
            return Err(error.into());
        }
        self.state.incomplete_tail = false;
        Ok(Some(cut))
    }

    /// A process can see bytes from a failed sync. Make the validated log
    /// durable before recovery adopts its newest batch in the journal.
    pub(crate) fn sync_for_recovery(&self) -> Result<(), WalFileError> {
        self.file.sync_all()?;
        Ok(())
    }

    /// Visits the replay suffix after the full log was checked under this lock.
    pub(crate) fn visit_batches<E: From<WalFileError>>(
        &mut self,
        expected: WalStart,
        mut visit: impl FnMut(DecodedBatch<'_>) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut state = WalState::new(expected, self.state.salt);
        if let Some((checkpoint, end)) = self.state.checkpoint {
            state.end = end;
            // The checkpoint itself consumes neither an LSN nor a commit sequence.
            state.record_commit(checkpoint.commit_lsn, checkpoint.commit_sequence);
        }
        self.file
            .seek(SeekFrom::Start(state.end))
            .map_err(WalFileError::from)?;
        state.scan_records(&mut self.file, TailPolicy::Reject, |record| match record {
            WalRecord::Batch { batch, .. } => visit(batch),
            WalRecord::Checkpoint(_) => Ok(()),
        })?;
        Ok(())
    }

    /// Bytes used by the active WAL generation, including its header.
    pub(crate) fn end(&self) -> u64 {
        self.state.end
    }

    /// Cuts bytes an older log left behind a salted generation, and zeros written ahead of
    /// any generation, and syncs, so the next open finds the file ending exactly at the last
    /// record and reads nothing past it. Only for a clean shutdown: every record of this
    /// generation was appended under this lock and lies before `end`.
    pub(crate) fn trim_old_bytes(&mut self) -> Result<(), WalFileError> {
        if self.file.metadata()?.len() <= self.state.end {
            return Ok(());
        }
        self.state.allocated = self.state.end;
        let result = self
            .file
            .set_len(self.state.end)
            .and_then(|()| self.file.sync_all());
        if let Err(error) = result {
            self.state.needs_reopen = true;
            return Err(error.into());
        }
        Ok(())
    }

    pub(crate) fn last_checkpoint(&self) -> Option<WalCheckpoint> {
        self.state.checkpoint.map(|(checkpoint, _)| checkpoint)
    }

    /// Called only after the tree file has synced the covered commits.
    pub(crate) fn checkpoint(
        &mut self,
        page_count: u64,
    ) -> Result<Option<WalCheckpoint>, WalFileError> {
        self.state
            .checkpoint(&mut self.file, page_count, |file| file.sync_all())
    }

    /// The next position when the writer is usable and the sequence can advance.
    pub fn next_position(&self) -> Option<WalPosition> {
        if self.state.needs_reopen || self.state.incomplete_tail {
            None
        } else {
            self.state.next
        }
    }

    pub(crate) fn enable_deltas(&mut self) {
        self.state.compact = true;
    }

    /// Selects the record format for later appends. Readers accept every format, so the
    /// active generation may hold revision-1 batches followed by revision-2 batches.
    pub(crate) fn set_format(&mut self, format: WalFormat) -> Result<(), WalFileError> {
        format.validate()?;
        self.state.format = format;
        Ok(())
    }

    pub(crate) fn format(&self) -> WalFormat {
        self.state.format
    }

    pub(crate) fn prepare_group(&self) -> Result<PreparedWalGroup, WalFileError> {
        if self.state.needs_reopen || self.state.incomplete_tail {
            return Err(WalFileError::NeedsReopen);
        }
        Ok(PreparedWalGroup {
            identity: self.state.identity,
            start_offset: self.state.end,
            next: self.state.next,
            last: None,
            frames: 0,
            bytes: Vec::new(),
            compact: self.state.compact,
            anchors: if self.state.compact {
                self.state.anchors.clone()
            } else {
                Anchors::default()
            },
            v2: self
                .state
                .format
                .anchor_pages()
                .map(|limit| self.state.v2_anchors.writer(limit)),
            salt: self.state.salt,
        })
    }

    pub(crate) fn append_group_with_sync(
        &mut self,
        group: PreparedWalGroup,
        sync: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<Option<(BatchMetadata, RecoveryBoundary)>, WalFileError> {
        if self.state.needs_reopen || self.state.incomplete_tail {
            return Err(WalFileError::NeedsReopen);
        }
        if self.state.identity != group.identity || self.state.end != group.start_offset {
            return Err(Error::Corruption("stale prepared WAL group").into());
        }
        let Some((last, commit_lsn)) = group.last else {
            return Ok(None);
        };
        self.state.write_record(
            &mut self.file,
            &group.bytes,
            |file| sync(file),
            WalFileError::CommitUnknown,
        )?;
        self.state.anchors = group.anchors;
        if let Some(anchors) = group.v2 {
            self.state.v2_anchors.commit(anchors);
        }
        self.state.record_commit(commit_lsn, last.commit_sequence);
        Ok(Some((
            last,
            RecoveryBoundary {
                wal_end: self.state.end,
                commit_lsn,
                commit_sequence: last.commit_sequence,
            },
        )))
    }

    /// Appends and syncs one batch before returning its assigned metadata.
    pub fn append(
        &mut self,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
    ) -> Result<BatchMetadata, WalFileError> {
        self.state
            .append(&mut self.file, transaction_id, pages, |file| {
                file.sync_all()
            })
    }

    /// Appends and syncs one batch, returning the boundary for the recovery journal.
    pub fn append_with_boundary(
        &mut self,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
    ) -> Result<(BatchMetadata, RecoveryBoundary), WalFileError> {
        self.append_boundary_with_sync(transaction_id, pages, File::sync_all)
    }

    pub(crate) fn append_boundary_with_sync(
        &mut self,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
        sync: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<(BatchMetadata, RecoveryBoundary), WalFileError> {
        let metadata = self
            .state
            .append(&mut self.file, transaction_id, pages, |file| sync(file))?;
        let boundary = RecoveryBoundary {
            wal_end: self.state.end,
            commit_lsn: metadata.first_lsn + pages.len() as u64,
            commit_sequence: metadata.commit_sequence,
        };
        Ok((metadata, boundary))
    }
}

fn not_owned() -> WalFileError {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "WAL file must be a regular file with a single name",
    )
    .into()
}

fn lock(file: &File) -> Result<(), WalFileError> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Err(WalFileError::Busy),
        Err(TryLockError::Error(error)) => return Err(error.into()),
    }
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "WAL needs a regular file").into());
    }
    Ok(())
}

pub(crate) struct WalState {
    identity: WalIdentity,
    next: Option<WalPosition>,
    last_commit: Option<(u64, u64)>,
    checkpoint: Option<(WalCheckpoint, u64)>,
    end: u64,
    needs_reopen: bool,
    /// Bytes follow the end of the log: a torn record or, in a salted generation, what an
    /// older log left there. They must be cut off before the first append.
    incomplete_tail: bool,
    /// Those bytes begin a record of this log.
    torn_record: bool,
    /// The last commit the recovery journal recorded, in an unsalted generation: a record after
    /// it that does not decode is the final, unacknowledged append, torn in any way, and ends
    /// the log as a torn tail (ADR 0032).
    trusted: Option<RecoveryBoundary>,
    /// Present when the generation may overwrite an older log.
    salt: Option<Salt>,
    /// How far ahead of the log appends write zeros, if they do (see [`WalFile::write_ahead`]).
    ahead: Option<u64>,
    /// How long the file is known to be, so an append that stays inside it writes no zeros.
    allocated: u64,
    compact: bool,
    anchors: Anchors,
    format: WalFormat,
    v2_anchors: wal_v2::Anchors,
}

impl WalState {
    fn new(start: WalStart, salt: Option<Salt>) -> Self {
        Self {
            identity: start.identity,
            next: Some(start.position),
            last_commit: None,
            checkpoint: None,
            end: log_header_size(salt.is_some()) as u64,
            needs_reopen: false,
            incomplete_tail: false,
            torn_record: false,
            trusted: None,
            ahead: None,
            allocated: 0,
            salt,
            compact: false,
            anchors: Anchors::default(),
            format: WalFormat::V1,
            v2_anchors: wal_v2::Anchors::default(),
        }
    }

    #[cfg(test)]
    fn scan<E: From<WalFileError>>(
        source: &mut impl Read,
        expected: WalStart,
        salt: Option<Salt>,
        tail: TailPolicy,
        visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        Self::scan_trusting(source, expected, salt, None, tail, visit)
    }

    /// [`Self::scan`], knowing the last commit the recovery journal recorded (see `trusted`).
    fn scan_trusting<E: From<WalFileError>>(
        source: &mut impl Read,
        expected: WalStart,
        salt: Option<Salt>,
        trusted: Option<RecoveryBoundary>,
        tail: TailPolicy,
        visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let expected_header = encode_log_header(expected, salt).map_err(WalFileError::from)?;
        let mut header = vec![0; expected_header.len()];
        if read_up_to(source, &mut header).map_err(WalFileError::from)? != header.len() {
            return Err(WalFileError::IncompleteTail { offset: 0 }.into());
        }
        if header != expected_header {
            return Err(
                WalFileError::Format(Error::Corruption("WAL generation header mismatch")).into(),
            );
        }

        let mut state = Self::new(expected, salt);
        state.trusted = trusted;
        state.scan_records(source, tail, visit)
    }

    fn scan_records<E: From<WalFileError>>(
        self,
        source: &mut impl Read,
        tail: TailPolicy,
        visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        match self.salt {
            Some(salt) => self.scan_salted(source, salt, tail, visit),
            None => self.scan_plain(source, tail, visit),
        }
    }

    /// Finds the end of a log that may be followed by bytes of older generations. The log
    /// ends at the first header without this generation's checksum. A valid header at the
    /// next position whose record is short or fails its trailer is a torn append. Anything
    /// else with valid checksums is judged by the plain scanner.
    fn scan_salted<E: From<WalFileError>>(
        mut self,
        source: &mut impl Read,
        salt: Salt,
        tail: TailPolicy,
        mut visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let mut record = Vec::new();
        loop {
            record.clear();
            record.resize(BATCH_HEADER_SIZE, 0);
            let mut read = read_up_to(source, &mut record).map_err(WalFileError::from)?;
            if read == 0 {
                return Ok(self);
            }
            if read == record.len() && wal_v2::is_v2(&record) {
                record.resize(wal_v2::HEADER_SIZE, 0);
                read += read_up_to(source, &mut record[read..]).map_err(WalFileError::from)?;
            }
            if read < record.len() || !salt.unseal_header(&mut record) {
                self.incomplete_tail = true;
                return Ok(self);
            }
            if let Some(length) = self
                .batch_length(&record)
                .map_err(|error| E::from(error.into()))?
            {
                record
                    .try_reserve_exact(length - read)
                    .map_err(|_| WalFileError::Format(Error::LimitExceeded))?;
                record.resize(length, 0);
                read += read_up_to(source, &mut record[read..]).map_err(WalFileError::from)?;
                if read < length || !salt.unseal_body(&mut record) {
                    return self.stop_at_tail(tail).map_err(E::from);
                }
            }
            self = self.scan_plain(&mut record.as_slice(), TailPolicy::Reject, &mut visit)?;
        }
    }

    /// The length of the batch a complete plain header begins, or None for a checkpoint.
    fn batch_length(&self, header: &[u8]) -> Result<Option<usize>, Error> {
        let short = header
            .first_chunk::<BATCH_HEADER_SIZE>()
            .ok_or(Error::Corruption("truncated WAL record header"))?;
        if &short[..4] == CHECKPOINT_MAGIC {
            return Ok(None);
        }
        let (metadata, length) = if let Some(full) = header.first_chunk() {
            let (metadata, _, length) = wal_v2::decode_header(full, self.identity)?;
            (metadata, length)
        } else if &short[..4] == wal_delta::MAGIC {
            wal_delta::header(short, self.identity)?
        } else {
            decode_batch_header(short, self.identity)?
        };
        if self.next
            != Some(WalPosition {
                first_lsn: metadata.first_lsn,
                commit_sequence: metadata.commit_sequence,
            })
        {
            return Err(Error::Corruption("WAL batch position is out of order"));
        }
        Ok(Some(length))
    }

    /// Scans the records of a salted generation held in memory. Returns the end of the log,
    /// whether other bytes follow it, and the number of records.
    #[cfg(feature = "fuzzing")]
    pub(crate) fn scan_salted_records(
        start: WalStart,
        salt: Salt,
        mut records: &[u8],
    ) -> Result<(usize, bool, usize), WalFileError> {
        let mut count = 0;
        let state =
            Self::new(start, Some(salt)).scan_records(&mut records, TailPolicy::Inspect, |_| {
                count += 1;
                Ok::<(), WalFileError>(())
            })?;
        let end = usize::try_from(state.end).expect("bounded input") - SALTED_HEADER_SIZE;
        Ok((end, state.incomplete_tail, count))
    }

    fn scan_plain<E: From<WalFileError>>(
        mut self,
        source: &mut impl Read,
        tail: TailPolicy,
        mut visit: impl FnMut(WalRecord<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let mut bytes = Vec::new();
        loop {
            let mut header = [0; BATCH_HEADER_SIZE];
            let read = read_up_to(source, &mut header).map_err(WalFileError::from)?;
            if read == 0 {
                return Ok(self);
            }
            // A short record can be the result of an interrupted append.
            // Leave the bytes intact for a recovery policy with a trusted boundary.
            if read < header.len() {
                // Fewer zeros than a header: the same, nearer the end of the file.
                if unwritten(&header[..read], source).map_err(WalFileError::from)? {
                    return Ok(self);
                }
                let checked = if matches!(tail, TailPolicy::Inspect)
                    || header[..read].starts_with(wal_delta::MAGIC)
                    || (read >= 5 && header[..4] == *wal_v2::MAGIC && header[4] == 2)
                {
                    self.validate_short_header(&header[..read])
                } else if !CHECKPOINT_MAGIC.starts_with(&header[..read.min(CHECKPOINT_MAGIC.len())])
                {
                    decode_batch(&header[..read], self.identity).map(drop)
                } else {
                    Ok(())
                };
                if let Err(error) = checked {
                    return self.damaged(error, tail, true).map_err(E::from);
                }
                return self.stop_at_tail(tail).map_err(E::from);
            }
            // Zeros from here to the end of the file: space written ahead of the log, or allocated
            // by an append none of whose bytes reached the file. Either way they hold no record,
            // and an append that never wrote a byte was never acknowledged, so the log ends
            // here and the zeros need no cutting.
            if header.iter().all(|&byte| byte == 0)
                && unwritten(&header, source).map_err(WalFileError::from)?
            {
                return Ok(self);
            }
            if &header[..4] == CHECKPOINT_MAGIC {
                let checkpoint = match decode_checkpoint(&header, self.identity, self.last_commit) {
                    Ok(checkpoint) => checkpoint,
                    Err(error) => return self.torn_header(&header, source, tail, error),
                };
                self.end = file_end(self.end, header.len()).map_err(WalFileError::from)?;
                self.checkpoint = Some((checkpoint, self.end));
                self.anchors.reset();
                self.v2_anchors.reset();
                visit(WalRecord::Checkpoint(checkpoint))?;
                continue;
            }
            if wal_v2::is_v2(&header) {
                let position = self.next.ok_or(WalFileError::Format(Error::Corruption(
                    "WAL batch position is exhausted",
                )))?;
                let mut full = [0; wal_v2::HEADER_SIZE];
                full[..header.len()].copy_from_slice(&header);
                let read = header.len()
                    + read_up_to(source, &mut full[header.len()..]).map_err(WalFileError::from)?;
                if read < full.len() {
                    wal_v2::validate_prefix(
                        &full[..read],
                        self.identity,
                        position.first_lsn,
                        position.commit_sequence,
                    )
                    .map_err(WalFileError::from)?;
                    return self.stop_at_tail(tail).map_err(E::from);
                }
                let (metadata, count, length) = match wal_v2::decode_header(&full, self.identity) {
                    Ok(decoded) => decoded,
                    Err(error) => return self.torn_header(&full, source, tail, error),
                };
                if metadata.first_lsn != position.first_lsn
                    || metadata.commit_sequence != position.commit_sequence
                {
                    let error = Error::Corruption("WAL batch position is out of order");
                    return self.torn_header(&full, source, tail, error);
                }
                let end = file_end(self.end, length).map_err(WalFileError::from)?;
                bytes
                    .try_reserve_exact(length.saturating_sub(bytes.len()))
                    .map_err(|_| WalFileError::Format(Error::LimitExceeded))?;
                bytes.resize(length, 0);
                bytes[..full.len()].copy_from_slice(&full);
                let read = full.len()
                    + read_up_to(source, &mut bytes[full.len()..]).map_err(WalFileError::from)?;
                if read != length {
                    return self.stop_at_tail(tail).map_err(E::from);
                }
                // A record whose last bytes, and everything after it, were never written.
                let body_unwritten = bytes.len() > full.len() && bytes.last() == Some(&0);
                match wal_v2::expand(&bytes, metadata, count, &mut self.v2_anchors) {
                    Ok(expanded) => bytes = expanded,
                    Err(error) => {
                        let last = unwritten(&[], source).map_err(WalFileError::from)?;
                        if body_unwritten && last {
                            return self.stop_at_tail(tail).map_err(E::from);
                        }
                        return self.damaged(error, tail, last).map_err(E::from);
                    }
                }
                let batch = match decode_batch(&bytes, self.identity) {
                    Ok(BatchRead::Complete(batch)) => batch,
                    Ok(BatchRead::Incomplete) => {
                        let error = Error::Corruption("WAL v2 expansion is incomplete");
                        let last = unwritten(&[], source).map_err(WalFileError::from)?;
                        return self.damaged(error, tail, last).map_err(E::from);
                    }
                    Err(error) => {
                        let last = unwritten(&[], source).map_err(WalFileError::from)?;
                        if body_unwritten && last {
                            return self.stop_at_tail(tail).map_err(E::from);
                        }
                        return self.damaged(error, tail, last).map_err(E::from);
                    }
                };
                self.record_commit(batch.commit_lsn(), position.commit_sequence);
                visit(WalRecord::Batch { batch, end })?;
                self.end = end;
                continue;
            }
            let compact = &header[..4] == wal_delta::MAGIC;
            let decoded = if compact {
                wal_delta::header(&header, self.identity)
            } else {
                decode_batch_header(&header, self.identity)
            };
            let (metadata, length) = match decoded {
                Ok(decoded) => decoded,
                Err(error) => return self.torn_header(&header, source, tail, error),
            };
            let position = WalPosition {
                first_lsn: metadata.first_lsn,
                commit_sequence: metadata.commit_sequence,
            };
            if self.next != Some(position) {
                let error = Error::Corruption("WAL batch position is out of order");
                return self.torn_header(&header, source, tail, error);
            }

            let end = file_end(self.end, length).map_err(WalFileError::from)?;
            bytes
                .try_reserve_exact(length.saturating_sub(bytes.len()))
                .map_err(|_| WalFileError::Format(Error::LimitExceeded))?;
            bytes.resize(length, 0);
            bytes[..header.len()].copy_from_slice(&header);
            let read = header.len()
                + read_up_to(source, &mut bytes[header.len()..]).map_err(WalFileError::from)?;
            // A record whose last bytes, and everything after it, were never written.
            let body_unwritten = read > header.len() && bytes[read - 1] == 0;
            let decoded_bytes = if compact {
                if read != length {
                    return self.stop_at_tail(tail).map_err(E::from);
                }
                match self.anchors.expand(&bytes, metadata) {
                    Ok(expanded) => bytes = expanded,
                    Err(error) => {
                        let last = unwritten(&[], source).map_err(WalFileError::from)?;
                        if body_unwritten && last {
                            return self.stop_at_tail(tail).map_err(E::from);
                        }
                        return self.damaged(error, tail, last).map_err(E::from);
                    }
                }
                bytes.as_slice()
            } else {
                &bytes[..read]
            };
            let batch = match decode_batch(decoded_bytes, self.identity) {
                Ok(BatchRead::Complete(batch)) => batch,
                Ok(BatchRead::Incomplete) => return self.stop_at_tail(tail).map_err(E::from),
                Err(error) => {
                    let last = unwritten(&[], source).map_err(WalFileError::from)?;
                    if body_unwritten && last {
                        return self.stop_at_tail(tail).map_err(E::from);
                    }
                    return self.damaged(error, tail, last).map_err(E::from);
                }
            };
            if !compact {
                self.anchors.remember(batch.frames());
            }
            self.record_commit(batch.commit_lsn(), position.commit_sequence);
            visit(WalRecord::Batch { batch, end })?;
            self.end = end;
        }
    }

    /// A record header that does not decode, at the end of the log: if its last bytes and
    /// everything after it are zeros, an append was torn after writing only the rest, inside
    /// space written ahead or allocated for it. The written part is judged as the short header
    /// it would have been in a file that ended there. Anything else is `error`.
    fn torn_header<E: From<WalFileError>>(
        self,
        header: &[u8],
        source: &mut impl Read,
        tail: TailPolicy,
        error: Error,
    ) -> Result<Self, E> {
        let written = header
            .iter()
            .rposition(|&byte| byte != 0)
            .map_or(0, |last| last + 1);
        if written == header.len() || !unwritten(&[], source).map_err(WalFileError::from)? {
            return self.damaged(error, tail, true).map_err(E::from);
        }
        if let Err(error) = self.validate_short_header(&header[..written]) {
            return self.damaged(error, tail, true).map_err(E::from);
        }
        self.stop_at_tail(tail).map_err(E::from)
    }

    /// A record that is damaged rather than cut short. After the last commit the recovery
    /// journal recorded, and with only zeros after it (`last`), it is the final append, never
    /// acknowledged on a device that keeps what it flushed, and may have reached the device in
    /// any order, so it ends the log as a torn tail. A damaged header gives no length, so its
    /// record is taken as the last one. Before that commit, or followed by more bytes, it is
    /// `error`: then the log lost a commit it had made durable.
    fn damaged(self, error: Error, tail: TailPolicy, last: bool) -> Result<Self, WalFileError> {
        let past = match (self.trusted, self.last_commit) {
            (Some(trusted), Some((_, sequence))) => sequence >= trusted.commit_sequence,
            _ => false,
        };
        if past && last {
            self.stop_at_tail(tail)
        } else {
            Err(WalFileError::Format(error))
        }
    }

    fn stop_at_tail(mut self, policy: TailPolicy) -> Result<Self, WalFileError> {
        match policy {
            TailPolicy::Reject => Err(WalFileError::IncompleteTail { offset: self.end }),
            TailPolicy::Inspect => {
                self.incomplete_tail = true;
                self.torn_record = true;
                Ok(self)
            }
        }
    }

    fn validate_short_header(&self, bytes: &[u8]) -> Result<(), Error> {
        if bytes.len() < 4 {
            decode_batch(bytes, self.identity)?;
        } else if bytes.len() >= 5 && bytes[..4] == *wal_v2::MAGIC && bytes[4] == 2 {
            let next = self
                .next
                .ok_or(Error::Corruption("WAL batch position is exhausted"))?;
            wal_v2::validate_prefix(bytes, self.identity, next.first_lsn, next.commit_sequence)?;
        } else if &bytes[..4] == wal_delta::MAGIC {
            let next = self
                .next
                .ok_or(Error::Corruption("WAL batch position is exhausted"))?;
            wal_delta::validate_prefix(bytes, self.identity, next.first_lsn, next.commit_sequence)?;
        } else if &bytes[..4] == CHECKPOINT_MAGIC {
            let (commit_lsn, commit_sequence) = self
                .last_commit
                .ok_or(Error::Corruption("WAL checkpoint precedes its commit"))?;
            let known_count = &bytes[48.min(bytes.len())..56.min(bytes.len())];
            let mut page_count = [0; 8];
            page_count[..known_count.len()].copy_from_slice(known_count);
            if page_count == [0; 8] && known_count.len() < page_count.len() {
                page_count[known_count.len()] = 1;
            }
            let page_count = u64::from_le_bytes(page_count);
            let checkpoint = WalCheckpoint {
                commit_lsn,
                commit_sequence,
                page_count,
            };
            if page_count == 0 || !encode_checkpoint(self.identity, checkpoint).starts_with(bytes) {
                return Err(Error::Corruption("invalid WAL checkpoint prefix"));
            }
        } else {
            let next = self
                .next
                .ok_or(Error::Corruption("WAL batch position is exhausted"))?;
            validate_batch_header_prefix(
                bytes,
                self.identity,
                next.first_lsn,
                next.commit_sequence,
            )?;
        }
        Ok(())
    }

    fn append<T: Write + Seek>(
        &mut self,
        file: &mut T,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
        sync: impl FnOnce(&mut T) -> io::Result<()>,
    ) -> Result<BatchMetadata, WalFileError> {
        if self.needs_reopen || self.incomplete_tail {
            return Err(WalFileError::NeedsReopen);
        }
        let position = self.next.ok_or(Error::LimitExceeded)?;
        let commit_lsn = position
            .first_lsn
            .checked_add(pages.len() as u64)
            .ok_or(Error::LimitExceeded)?;
        let metadata = BatchMetadata {
            identity: self.identity,
            transaction_id,
            commit_sequence: position.commit_sequence,
            first_lsn: position.first_lsn,
        };
        if let Some(limit) = self.format.anchor_pages() {
            crate::wal::validate_frames(metadata, pages)?; // As strict as revision 1.
            let mut anchors = self.v2_anchors.writer(limit);
            let mut record = Vec::new();
            wal_v2::encode_staged_into(&mut record, metadata, pages, &mut anchors)?;
            self.seal(&mut record);
            self.write_record(file, &record, sync, WalFileError::CommitUnknown)?;
            self.v2_anchors.commit(anchors);
            self.record_commit(commit_lsn, position.commit_sequence);
            return Ok(metadata);
        }
        let full = encode_batch(metadata, pages)?;
        let compact = self
            .compact
            .then(|| self.anchors.encode(&full, pages))
            .flatten();
        let is_full = compact.is_none();
        let mut record = compact.unwrap_or(full);
        self.seal(&mut record);
        self.write_record(file, &record, sync, WalFileError::CommitUnknown)?;
        if !self.compact {
            self.anchors.reset();
        } else if is_full {
            self.anchors.remember(pages.iter().copied());
        }
        self.record_commit(commit_lsn, position.commit_sequence);
        Ok(metadata)
    }

    fn checkpoint<T: Write + Seek>(
        &mut self,
        file: &mut T,
        page_count: u64,
        sync: impl FnOnce(&mut T) -> io::Result<()>,
    ) -> Result<Option<WalCheckpoint>, WalFileError> {
        if self.needs_reopen || self.incomplete_tail {
            return Err(WalFileError::NeedsReopen);
        }
        let Some((commit_lsn, commit_sequence)) = self.last_commit else {
            return Ok(None);
        };
        if page_count == 0 {
            return Err(Error::Corruption("zero WAL checkpoint extent").into());
        }
        let checkpoint = WalCheckpoint {
            commit_lsn,
            commit_sequence,
            page_count,
        };
        if self
            .checkpoint
            .is_some_and(|(previous, _)| previous == checkpoint)
        {
            return Ok(Some(checkpoint));
        }
        let mut header = encode_checkpoint(self.identity, checkpoint);
        self.seal(&mut header);
        self.write_record(file, &header, sync, WalFileError::CheckpointUnknown)?;
        self.checkpoint = Some((checkpoint, self.end));
        self.anchors.reset();
        self.v2_anchors.reset();
        Ok(Some(checkpoint))
    }

    /// Writes zeros from the end of the file to `step` bytes past `end`. The zeros are flushed
    /// with the record that follows. If they cannot be written the log stops writing ahead and
    /// the append goes on as it would without it.
    fn extend_ahead<T: Write + Seek>(&mut self, file: &mut T, end: u64, step: u64) {
        let extended = (|| {
            let length = file.seek(SeekFrom::End(0))?;
            if end <= length {
                return Ok(length);
            }
            // Written from a static buffer: a heap buffer this large would be served by its
            // own mapping, and freeing it would make glibc keep later large allocations in the
            // heap, which then stays resident (`shutdown_memory` test).
            static ZEROS: [u8; 128 * 1024] = [0; 128 * 1024];
            let target = end.checked_add(step).ok_or(io::ErrorKind::InvalidInput)?;
            file.seek(SeekFrom::Start(length))?;
            let mut left = target - length;
            while left > 0 {
                let count = usize::try_from(left).map_or(ZEROS.len(), |left| left.min(ZEROS.len()));
                file.write_all(&ZEROS[..count])?;
                left -= count as u64;
            }
            Ok::<u64, io::Error>(target)
        })();
        match extended {
            Ok(length) => self.allocated = length,
            Err(_) => self.ahead = None,
        }
    }

    fn seal(&self, record: &mut [u8]) {
        if let Some(salt) = &self.salt {
            salt.seal(record);
        }
    }

    fn record_commit(&mut self, commit_lsn: u64, commit_sequence: u64) {
        self.last_commit = Some((commit_lsn, commit_sequence));
        self.next = following_position(commit_lsn, commit_sequence);
    }

    fn write_record<T: Write + Seek>(
        &mut self,
        file: &mut T,
        bytes: &[u8],
        sync: impl FnOnce(&mut T) -> io::Result<()>,
        ambiguous: impl FnOnce(io::Error) -> WalFileError,
    ) -> Result<(), WalFileError> {
        let end = file_end(self.end, bytes.len())?;
        if let Some(step) = self.ahead
            && end > self.allocated
        {
            self.extend_ahead(file, end, step);
        }
        file.seek(SeekFrom::Start(self.end))?;
        if let Err(error) = file.write_all(bytes).and_then(|()| sync(file)) {
            self.needs_reopen = true;
            return Err(ambiguous(error));
        }
        // The next append can use this offset only after sync succeeds.
        self.end = end;
        Ok(())
    }
}

fn encode_checkpoint(identity: WalIdentity, checkpoint: WalCheckpoint) -> [u8; BATCH_HEADER_SIZE] {
    let mut header = [0; BATCH_HEADER_SIZE];
    header[..4].copy_from_slice(CHECKPOINT_MAGIC);
    header[4..6].copy_from_slice(&FILE_VERSION.to_le_bytes());
    header[8..24].copy_from_slice(&identity.database_id);
    header[24..32].copy_from_slice(&identity.epoch.to_le_bytes());
    header[32..40].copy_from_slice(&checkpoint.commit_lsn.to_le_bytes());
    header[40..48].copy_from_slice(&checkpoint.commit_sequence.to_le_bytes());
    header[48..56].copy_from_slice(&checkpoint.page_count.to_le_bytes());
    let checksum = crc32c(&header[..60]);
    header[60..].copy_from_slice(&checksum.to_le_bytes());
    header
}

fn decode_checkpoint(
    header: &[u8; BATCH_HEADER_SIZE],
    identity: WalIdentity,
    last_commit: Option<(u64, u64)>,
) -> Result<WalCheckpoint, Error> {
    let (commit_lsn, commit_sequence) =
        last_commit.ok_or(Error::Corruption("WAL checkpoint precedes its commit"))?;
    let page_count = u64::from_le_bytes(header[48..56].try_into().expect("fixed checkpoint field"));
    let checkpoint = WalCheckpoint {
        commit_lsn,
        commit_sequence,
        page_count,
    };
    if page_count == 0 || *header != encode_checkpoint(identity, checkpoint) {
        return Err(Error::Corruption("invalid WAL checkpoint record"));
    }
    Ok(checkpoint)
}

fn encode_file_header(start: WalStart) -> Result<[u8; FILE_HEADER_SIZE], Error> {
    encode_generation_header(start, FILE_MAGIC)
}

pub(crate) const fn log_header_size(salted: bool) -> usize {
    if salted {
        SALTED_HEADER_SIZE
    } else {
        FILE_HEADER_SIZE
    }
}

/// The header of a log file: version 1, or version 2 when the generation has a salt.
fn encode_log_header(start: WalStart, salt: Option<Salt>) -> Result<Vec<u8>, Error> {
    let mut header = encode_file_header(start)?.to_vec();
    if let Some(salt) = salt {
        header[4..6].copy_from_slice(&SALTED_FILE_VERSION.to_le_bytes());
        header.truncate(SALTED_HEADER_SIZE - SALT_SIZE - 4);
        header.extend_from_slice(salt.bytes());
        header.extend_from_slice(&crc32c(&header).to_le_bytes());
    }
    Ok(header)
}

pub(crate) fn encode_generation_header(
    start: WalStart,
    magic: &[u8; 4],
) -> Result<[u8; FILE_HEADER_SIZE], Error> {
    start.validate()?;
    let mut header = [0; FILE_HEADER_SIZE];
    header[..4].copy_from_slice(magic);
    header[4..6].copy_from_slice(&FILE_VERSION.to_le_bytes());
    header[8..24].copy_from_slice(&start.identity.database_id);
    header[24..32].copy_from_slice(&start.identity.epoch.to_le_bytes());
    header[32..40].copy_from_slice(&start.position.first_lsn.to_le_bytes());
    header[40..48].copy_from_slice(&start.position.commit_sequence.to_le_bytes());
    let checksum = crc32c(&header[..48]);
    header[48..].copy_from_slice(&checksum.to_le_bytes());
    Ok(header)
}

fn following_position(commit_lsn: u64, commit_sequence: u64) -> Option<WalPosition> {
    Some(WalPosition {
        first_lsn: commit_lsn.checked_add(1)?,
        commit_sequence: commit_sequence.checked_add(1)?,
    })
}

fn file_end(start: u64, length: usize) -> Result<u64, Error> {
    start
        .checked_add(length as u64)
        .filter(|&end| end <= i64::MAX as u64)
        .ok_or(Error::LimitExceeded)
}

/// Fills a bounded buffer or returns the number of bytes before EOF.
/// Whether `seen` and every byte left in `source` are zero: space a file system allocated for
/// an append that never reached the file, as a power cut can leave it. Reads `source` to its
/// end.
fn unwritten(seen: &[u8], source: &mut impl Read) -> io::Result<bool> {
    if seen.iter().any(|&byte| byte != 0) {
        return Ok(false);
    }
    let mut chunk = [0; 8192];
    loop {
        let read = read_up_to(source, &mut chunk)?;
        if read == 0 {
            return Ok(true);
        }
        if chunk[..read].iter().any(|&byte| byte != 0) {
            return Ok(false);
        }
    }
}

fn read_up_to(source: &mut impl Read, bytes: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < bytes.len() {
        match source.read(&mut bytes[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pindb_types::{PageGeneration, PageId};
    use std::{fs, io::Cursor};

    use crate::{file_pages::tests::TempFile, format::encode_page};

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [3; 16],
            epoch: 7,
        },
        position: WalPosition {
            first_lsn: 21,
            commit_sequence: 8,
        },
    };

    fn image() -> (PageId, crate::format::PageImage) {
        let id = PageId::new(1).unwrap();
        (
            id,
            encode_page(id, PageGeneration::INITIAL, b"page").unwrap(),
        )
    }

    #[test]
    fn append_and_reopen_preserve_the_next_commit_position() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        assert!(matches!(
            WalFile::open(&temp.path, START),
            Err(WalFileError::Busy)
        ));
        let first = wal.append(14, &pages).unwrap();
        assert_eq!(first.first_lsn, 21);
        assert_eq!(first.commit_sequence, 8);
        assert_eq!(
            wal.next_position(),
            Some(WalPosition {
                first_lsn: 23,
                commit_sequence: 9
            })
        );
        drop(wal);

        let mut wal = WalFile::open(&temp.path, START).unwrap();
        let second = wal.append(9, &pages).unwrap();
        assert_eq!(second.first_lsn, 23);
        assert_eq!(second.commit_sequence, 9);
        drop(wal);
        let wal = WalFile::open(&temp.path, START).unwrap();
        assert_eq!(
            wal.next_position(),
            Some(WalPosition {
                first_lsn: 25,
                commit_sequence: 10
            })
        );
    }

    #[test]
    fn reopen_rejects_wrong_start_incomplete_tail_and_valid_out_of_order_batch() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        let first = wal.append(2, &pages).unwrap();
        drop(wal);
        let wrong = WalStart {
            position: WalPosition {
                first_lsn: 22,
                ..START.position
            },
            ..START
        };
        assert!(matches!(
            WalFile::open(&temp.path, wrong),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));

        let good = fs::read(&temp.path).unwrap();
        let mut partial = good.clone();
        partial.extend_from_slice(b"PNW");
        fs::write(&temp.path, &partial).unwrap();
        assert!(
            matches!(WalFile::open(&temp.path, START), Err(WalFileError::IncompleteTail { offset }) if offset == good.len() as u64)
        );
        assert_eq!(fs::read(&temp.path).unwrap(), partial);

        let mut duplicate = good;
        duplicate.extend_from_slice(&encode_batch(first, &pages).unwrap());
        fs::write(&temp.path, &duplicate).unwrap();
        assert!(matches!(
            WalFile::open(&temp.path, START),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));
    }

    #[test]
    fn partial_append_poisoning_keeps_the_untrusted_tail() {
        struct CutWrite {
            bytes: Cursor<Vec<u8>>,
            budget: usize,
        }

        impl Seek for CutWrite {
            fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
                self.bytes.seek(position)
            }
        }

        impl Write for CutWrite {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.budget == 0 {
                    return Err(io::Error::other("injected partial write"));
                }
                let length = bytes.len().min(self.budget);
                let written = self.bytes.write(&bytes[..length])?;
                self.budget -= written;
                Ok(written)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = CutWrite {
            bytes: Cursor::new(encode_file_header(START).unwrap().to_vec()),
            budget: BATCH_HEADER_SIZE + 17,
        };
        let mut state = WalState::new(START, None);
        assert!(matches!(
            state.append(&mut file, 0, &pages, |_| panic!(
                "invalid batch tried to sync"
            )),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));
        assert_eq!(file.bytes.get_ref().len(), FILE_HEADER_SIZE);
        assert!(matches!(
            state.append(&mut file, 3, &pages, |_| panic!(
                "partial batch tried to sync"
            )),
            Err(WalFileError::CommitUnknown(_))
        ));
        assert_eq!(state.next, Some(START.position));
        assert!(matches!(
            state.append(&mut file, 4, &pages, |_| panic!(
                "poisoned writer tried to sync"
            )),
            Err(WalFileError::NeedsReopen)
        ));
        assert_eq!(
            file.bytes.get_ref().len(),
            FILE_HEADER_SIZE + BATCH_HEADER_SIZE + 17
        );
        file.bytes.set_position(0);
        assert!(matches!(
            WalState::scan(&mut file.bytes, START, None, TailPolicy::Reject, |_| Ok::<_, WalFileError>(())),
            Err(WalFileError::IncompleteTail { offset }) if offset == FILE_HEADER_SIZE as u64
        ));
    }

    /// Builds a log the way a writer that writes ahead leaves it: `appends` batches and a
    /// checkpoint, then the next record, all over a file already extended with zeros.
    fn written_ahead(format: WalFormat, compact: bool) -> (Vec<u8>, usize, Vec<u8>) {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        wal.set_format(format).unwrap();
        if compact {
            wal.enable_deltas();
        }
        wal.write_ahead(64 * 1024);
        wal.append(1, &pages).unwrap();
        wal.checkpoint(1).unwrap();
        wal.append(2, &pages).unwrap();
        let end = wal.end() as usize;
        let before = fs::read(&temp.path).unwrap();
        wal.append(3, &pages).unwrap();
        let after = fs::read(&temp.path).unwrap();
        assert!(
            after.len() > wal.end() as usize,
            "the file runs past the log"
        );
        assert_eq!(before.len(), after.len(), "the record went into zeros");
        (before, end, after)
    }

    fn scan_bytes(bytes: &[u8], tail: TailPolicy) -> Result<WalState, WalFileError> {
        WalState::scan(&mut Cursor::new(bytes), START, None, tail, |_| {
            Ok::<_, WalFileError>(())
        })
    }

    /// Zeros from a record boundary to the end of the file hold no record: both scans end the
    /// log there and nothing counts as torn. An append that wrote any prefix of its record
    /// over them, header or body, is a torn append the strict scan refuses and the inspecting
    /// scan reports, at the record's start.
    #[test]
    #[cfg_attr(
        windows,
        ignore = "reads the log while its handle holds it; Windows file locks are mandatory"
    )]
    fn an_append_torn_inside_zeros_written_ahead_is_an_incomplete_tail() {
        let formats = [
            (WalFormat::V1, false),
            (WalFormat::V1, true),
            (WalFormat::V2_DEFAULT, false),
        ];
        for (format, compact) in formats {
            let (before, end, after) = written_ahead(format, compact);
            let record = after[end..]
                .iter()
                .rposition(|&byte| byte != 0)
                .map(|last| last + 1)
                .unwrap();
            for written in 0..=record {
                let case = format!("{format:?} compact {compact} written {written}");
                let mut bytes = before.clone();
                bytes[end..end + written].copy_from_slice(&after[end..end + written]);
                let torn = written > 0 && written < record;
                match scan_bytes(&bytes, TailPolicy::Reject) {
                    Ok(state) => {
                        assert!(!torn, "{case}");
                        let expected = if written == 0 { end } else { end + record };
                        assert_eq!(state.end as usize, expected, "{case}");
                    }
                    Err(WalFileError::IncompleteTail { offset }) => {
                        assert!(torn, "{case}");
                        assert_eq!(offset as usize, end, "{case}");
                    }
                    Err(error) => panic!("{case}: {error}"),
                }
                let state = scan_bytes(&bytes, TailPolicy::Inspect).unwrap();
                assert_eq!(state.torn_record, torn, "{case}");
                assert_eq!(state.incomplete_tail, torn, "{case}");
                if torn {
                    assert_eq!(state.end as usize, end, "{case}");
                }
            }
        }
    }

    /// A checkpoint record torn inside zeros is judged the same way.
    #[test]
    #[cfg_attr(
        windows,
        ignore = "reads the log while its handle holds it; Windows file locks are mandatory"
    )]
    fn a_checkpoint_torn_inside_zeros_written_ahead_is_an_incomplete_tail() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        wal.write_ahead(64 * 1024);
        wal.append(1, &pages).unwrap();
        let end = wal.end() as usize;
        let before = fs::read(&temp.path).unwrap();
        wal.checkpoint(1).unwrap();
        let after = fs::read(&temp.path).unwrap();
        for written in 1..BATCH_HEADER_SIZE {
            let mut bytes = before.clone();
            bytes[end..end + written].copy_from_slice(&after[end..end + written]);
            let torn = bytes[end..end + BATCH_HEADER_SIZE] != after[end..end + BATCH_HEADER_SIZE];
            match scan_bytes(&bytes, TailPolicy::Reject) {
                Err(WalFileError::IncompleteTail { offset }) => {
                    assert!(torn, "written {written}");
                    assert_eq!(offset as usize, end);
                }
                Ok(state) => {
                    // The checkpoint's last bytes were zeros: it was all written.
                    assert!(!torn, "written {written}");
                    assert!(state.checkpoint.is_some());
                }
                Err(error) => panic!("written {written}: {error}"),
            }
        }
    }

    /// Zeros after a record do not excuse damage inside it: a record whose own last byte was
    /// written but which fails its checksum is still corruption, as it is at the end of a file.
    #[test]
    #[cfg_attr(
        windows,
        ignore = "reads the log while its handle holds it; Windows file locks are mandatory"
    )]
    fn a_damaged_record_before_zeros_written_ahead_is_still_refused() {
        let (_, end, after) = written_ahead(WalFormat::V1, false);
        let record = after[end..]
            .iter()
            .rposition(|&byte| byte != 0)
            .map(|last| last + 1)
            .unwrap();
        let mut bytes = after.clone();
        bytes[end + record / 2] ^= 0x40;
        for tail in [TailPolicy::Reject, TailPolicy::Inspect] {
            assert!(matches!(
                scan_bytes(&bytes, tail),
                Err(WalFileError::Format(Error::Corruption(_)))
            ));
        }
        // Damage in an earlier record is refused however the file ends.
        let mut bytes = after;
        bytes[FILE_HEADER_SIZE + 5] ^= 0x40;
        assert!(scan_bytes(&bytes, TailPolicy::Inspect).is_err());
    }

    /// A log written ahead reopens without cutting its zeros, and the next appends write over
    /// them. A clean shutdown cuts them, so the next open reads nothing past the log.
    #[test]
    fn appends_write_over_zeros_written_ahead_and_a_clean_trim_cuts_them() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        wal.write_ahead(64 * 1024);
        let mut lengths = Vec::new();
        for transaction in 1..=40 {
            wal.append(transaction, &pages).unwrap();
            lengths.push(fs::metadata(&temp.path).unwrap().len());
            assert!(*lengths.last().unwrap() >= wal.end());
        }
        lengths.dedup();
        assert!(lengths.len() < 10, "the file grew {} times", lengths.len());
        let next = wal.next_position();
        drop(wal);
        let length = fs::metadata(&temp.path).unwrap().len();
        let mut wal = WalFile::open(&temp.path, START).unwrap();
        assert_eq!(wal.next_position(), next);
        assert_eq!(fs::metadata(&temp.path).unwrap().len(), length);
        wal.write_ahead(64 * 1024);
        wal.append(41, &pages).unwrap();
        wal.trim_old_bytes().unwrap();
        assert_eq!(fs::metadata(&temp.path).unwrap().len(), wal.end());
        let next = wal.next_position();
        drop(wal);
        assert_eq!(
            WalFile::open(&temp.path, START).unwrap().next_position(),
            next
        );
    }

    /// If the zeros cannot be written, the log stops writing ahead and the append goes on
    /// exactly as it would without it.
    #[test]
    fn a_failed_zero_fill_turns_writing_ahead_off() {
        struct NoLargeWrites(Cursor<Vec<u8>>);

        impl Seek for NoLargeWrites {
            fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
                self.0.seek(position)
            }
        }

        impl Write for NoLargeWrites {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if bytes.len() > 64 * 1024 {
                    return Err(io::Error::other("injected: no space for zeros"));
                }
                self.0.write(bytes)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = NoLargeWrites(Cursor::new(encode_file_header(START).unwrap().to_vec()));
        let mut state = WalState::new(START, None);
        state.ahead = Some(1 << 20);
        state.append(&mut file, 1, &pages, |_| Ok(())).unwrap();
        assert_eq!(state.ahead, None);
        state.append(&mut file, 2, &pages, |_| Ok(())).unwrap();
        assert_eq!(file.0.get_ref().len() as u64, state.end);
        file.0.set_position(0);
        let scanned = WalState::scan(&mut file.0, START, None, TailPolicy::Reject, |_| {
            Ok::<_, WalFileError>(())
        })
        .unwrap();
        assert_eq!(scanned.end, state.end);
    }

    #[test]
    fn final_representable_commit_reopens_with_exhausted_position() {
        let temp = TempFile::new();
        let start = WalStart {
            position: WalPosition {
                first_lsn: u64::MAX - 1,
                commit_sequence: u64::MAX,
            },
            ..START
        };
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, start).unwrap();
        wal.append(1, &pages).unwrap();
        assert_eq!(wal.next_position(), None);
        assert!(matches!(
            wal.append(2, &pages),
            Err(WalFileError::Format(Error::LimitExceeded))
        ));
        drop(wal);
        assert_eq!(
            WalFile::open(&temp.path, start).unwrap().next_position(),
            None
        );
    }

    #[test]
    fn ambiguous_checkpoint_sync_and_all_partial_records_fail_closed() {
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = Cursor::new(encode_file_header(START).unwrap().to_vec());
        let mut state = WalState::new(START, None);
        state.append(&mut file, 1, &pages, |_| Ok(())).unwrap();
        let marker_start = file.get_ref().len();
        assert!(matches!(
            state.checkpoint(&mut file, 0, |_| panic!("invalid checkpoint tried to sync")),
            Err(WalFileError::Format(Error::Corruption(
                "zero WAL checkpoint extent"
            )))
        ));
        assert_eq!(file.get_ref().len(), marker_start);
        let next = state.next;
        assert!(matches!(
            state.checkpoint(&mut file, 2, |_| Err(io::Error::other(
                "injected checkpoint sync failure"
            ))),
            Err(WalFileError::CheckpointUnknown(_))
        ));
        assert!(state.checkpoint.is_none());
        assert!(matches!(
            state.append(&mut file, 2, &pages, |_| panic!(
                "poisoned writer tried to sync"
            )),
            Err(WalFileError::NeedsReopen)
        ));

        let bytes = file.into_inner();
        for length in 1..BATCH_HEADER_SIZE {
            let mut truncated = Cursor::new(&bytes[..marker_start + length]);
            assert!(matches!(
                WalState::scan(&mut truncated, START, None, TailPolicy::Reject, |_| Ok::<_, WalFileError>(())),
                Err(WalFileError::IncompleteTail { offset }) if offset == marker_start as u64
            ));
        }
        let mut corrupt = bytes.clone();
        *corrupt.last_mut().unwrap() ^= 1;
        assert!(matches!(
            WalState::scan(
                &mut Cursor::new(corrupt),
                START,
                None,
                TailPolicy::Reject,
                |_| Ok::<_, WalFileError>(())
            ),
            Err(WalFileError::Format(Error::Corruption(
                "invalid WAL checkpoint record"
            )))
        ));

        let reopened = WalState::scan(
            &mut Cursor::new(bytes),
            START,
            None,
            TailPolicy::Reject,
            |_| Ok::<_, WalFileError>(()),
        )
        .unwrap();
        assert!(reopened.checkpoint.is_some());
        assert_eq!(reopened.next, next);
    }

    #[test]
    fn inspect_accepts_valid_prefixes_and_rejects_known_header_corruption() {
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = Cursor::new(encode_file_header(START).unwrap().to_vec());
        let mut state = WalState::new(START, None);
        state.append(&mut file, 1, &pages, |_| Ok(())).unwrap();
        let batch_end = file.get_ref().len();
        state.checkpoint(&mut file, 2, |_| Ok(())).unwrap();
        let bytes = file.into_inner();

        for (start, end) in [(FILE_HEADER_SIZE, batch_end), (batch_end, bytes.len())] {
            for cut in start + 1..end {
                let mut input = Cursor::new(&bytes[..cut]);
                let scanned = WalState::scan(&mut input, START, None, TailPolicy::Inspect, |_| {
                    Ok::<_, WalFileError>(())
                })
                .unwrap_or_else(|error| panic!("valid cut at byte {cut}: {error}"));
                assert!(scanned.incomplete_tail);
                assert_eq!(scanned.end, start as u64);
            }
            for field in [4, 6, 8, 24, 40, 60] {
                let offset = start + field;
                let mut bad = bytes[..=offset].to_vec();
                bad[offset] ^= 1;
                assert!(
                    matches!(
                        WalState::scan(
                            &mut Cursor::new(bad),
                            START,
                            None,
                            TailPolicy::Inspect,
                            |_| Ok::<_, WalFileError>(())
                        ),
                        Err(WalFileError::Format(Error::Corruption(_)))
                    ),
                    "known field at byte {offset}"
                );
            }
        }
    }

    #[test]
    fn failed_sync_leaves_an_unknown_commit_and_blocks_the_writer() {
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = Cursor::new(encode_file_header(START).unwrap().to_vec());
        let mut state = WalState::new(START, None);
        assert!(matches!(
            state.append(&mut file, 3, &pages, |_| Err(io::Error::other(
                "injected sync error"
            ))),
            Err(WalFileError::CommitUnknown(_))
        ));
        assert!(matches!(
            state.append(&mut file, 4, &pages, |_| panic!(
                "poisoned writer tried to sync"
            )),
            Err(WalFileError::NeedsReopen)
        ));
        file.set_position(0);
        let reopened = WalState::scan(&mut file, START, None, TailPolicy::Reject, |_| {
            Ok::<_, WalFileError>(())
        })
        .unwrap();
        assert_eq!(
            reopened.next,
            Some(WalPosition {
                first_lsn: 23,
                commit_sequence: 9
            })
        );
    }
}
