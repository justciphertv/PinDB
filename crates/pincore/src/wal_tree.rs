// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Commit coordination and redo recovery for a WAL-backed prototype tree.
//!
//! A mutation first builds a private set of complete page images. The WAL
//! and recovery journal must be synced before those images reach the tree.
//! Recovery checks the recorded boundary before applying the logged bytes.

use std::{
    fmt,
    fs::File,
    io,
    ops::Bound,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, Instant},
};

use pindb_types::{Error, PageGeneration, PageId};

pub use crate::recovery_boundary::AnchorLag;

use crate::{
    btree::{
        BTree, BufferPoolConfig, BufferPoolStats, Cursor, Entry, Node, NodeCache, Range,
        ReadCacheStats, TreeStats,
    },
    clean_close::{self, CleanClose},
    file_pager::{FilePager, PreparedStage, StagedPager, live_node},
    file_pages::{FilePageError, FilePageStore, MAX_FILE_PAGES},
    pager::{PageRef, TreePager},
    profile::{self, Phase},
    recovery_boundary::{ActiveGeneration, RecoveryBoundary, RecoveryJournal},
    wal::{BatchMetadata, MAX_BATCH_PAGES, PageFrame},
    wal_file::{
        CutTail, PreparedWalGroup, TailPolicy, WalCheckpoint, WalFile, WalFileError, WalRecord,
        WalStart, encode_generation_header,
    },
    wal_salt::Salt,
    wal_v2::WalFormat,
    write_back::{NodeBuffer, STAGE_COUNTERS, timed},
};

const BINDING_ID: u64 = 1;
const ROOT_ID: u64 = 2;
const BINDING_MAGIC: &[u8; 4] = b"PNWG";
const LEGACY_BINDING_MAGIC: &[u8; 4] = b"PNWJ";

/// Maximum number of transaction batches accepted in one commit group.
pub const MAX_GROUP_COMMITS: usize = 16;
/// How far ahead of the log the active WAL file is extended with zeros
/// ([`WalFile::write_ahead`], ADR 0032). Only on Linux, where a flush of a growing file costs
/// about three times one written in place. An earlier probe gained nothing on Windows, and
/// macOS is unmeasured. This crate's own unit tests turn it on where they test it
/// (`WalTree::set_write_ahead`), because the older ones cut and compare log files by their
/// length.
const WAL_WRITE_AHEAD: u64 = if cfg!(test) || !cfg!(target_os = "linux") {
    0
} else {
    4 << 20
};

#[derive(Debug)]
#[non_exhaustive]
pub enum WalTreeError {
    Page(FilePageError),
    Wal(WalFileError),
    Journal(FilePageError),
    RotationUnavailable,
    /// The supplied snapshot revision does not match the committed tree.
    SnapshotConflict,
    /// Savepoint scopes may be used sequentially, with one active at a time.
    NestedSavepoint,
    /// The batch is synced but the recovery boundary update failed.
    BoundaryUpdateFailed {
        commit: BatchMetadata,
        source: FilePageError,
    },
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
            Self::Journal(error) => write!(formatter, "recovery journal: {error}"),
            Self::RotationUnavailable => {
                formatter.write_str("this tree format does not reserve an alternate WAL")
            }
            Self::SnapshotConflict => {
                formatter.write_str("snapshot revision does not match the committed tree")
            }
            Self::NestedSavepoint => {
                formatter.write_str("a transaction savepoint is already active")
            }
            Self::BoundaryUpdateFailed { commit, source } => write!(
                formatter,
                "WAL commit {} requires recovery after a journal update failure ({source})",
                commit.commit_sequence,
            ),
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
            Self::Page(error)
            | Self::Journal(error)
            | Self::BoundaryUpdateFailed { source: error, .. }
            | Self::RecoveryRequired { source: error, .. } => Some(error),
            Self::Wal(error) => Some(error),
            Self::RotationUnavailable | Self::SnapshotConflict | Self::NestedSavepoint => None,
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

/// Durations of the persistence operations attempted by a profiled commit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WalCommitSyncTimings {
    pub wal: Option<Duration>,
    /// Journal flush, or the slot write itself on a direct write-through handle.
    pub journal: Option<Duration>,
    /// Ordinary commits defer the tree sync to checkpoint, so this is None.
    pub tree: Option<Duration>,
}

/// Timings for one queue commit attempt. A skipped phase is absent.
#[derive(Clone, Copy, Debug, Default)]
pub struct WalCommitPhaseTimings {
    /// Builds the staged pages and, for a group, assembles the WAL records.
    pub staging: Duration,
    /// Append through sync. For a single batch this also includes WAL encoding.
    pub wal_append: Option<Duration>,
    pub wal_sync: Option<Duration>,
    /// Journal flush or direct write-through.
    pub journal: Option<Duration>,
    /// Writes the prepared tree images. The shared coordinator also includes
    /// invalidating its committed read cache.
    pub publication: Option<Duration>,
}

/// One key mutation in an ordered WAL-backed write batch.
pub enum WalMutation<'a> {
    /// Inserts or replaces the value for this key.
    Insert { key: &'a [u8], value: &'a [u8] },
    /// Removes the key if it exists.
    Delete { key: &'a [u8] },
}

/// One transaction within a group of WAL commits.
#[derive(Clone, Copy)]
pub struct WalWriteBatch<'a> {
    pub transaction_id: u64,
    pub mutations: &'a [WalMutation<'a>],
}

/// The previous value, if any, returned for each mutation in one batch.
pub type WalBatchResults = Vec<Option<Vec<u8>>>;

pub(crate) enum GroupWriteError {
    Prepare(WalTreeError),
    Commit(WalTreeError),
}

/// What a shared database takes from a tree to serve snapshot reads.
pub(crate) struct SharedReadParts {
    pub(crate) tree: BTree,
    pub(crate) file: crate::file_pages::SnapshotFile,
    pub(crate) sequence: u64,
    pub(crate) pages: usize,
    /// The committed root node, if the open already decoded it and nothing has changed since.
    pub(crate) root: Option<Node>,
}

/// Owns one tree, its WAL files and an independent recovery journal.
/// Reopen validates the bound files before applying any logged changes.
pub struct WalTree {
    tree: BTree,
    /// Built on the first read through this tree, so a tree handed to a shared database, which
    /// reads through its own pool, never allocates one.
    read_cache: OnceLock<NodeCache>,
    /// The root node a clean open decoded, with the page-write count at that moment; handed to
    /// a shared database's pool if no page has been written since.
    opened_root: Option<(u64, Node)>,
    pager: FilePager,
    wal: WalFile,
    journal: RecoveryJournal,
    standby: Option<File>,
    /// Bytes a retired log may keep for the next generation to overwrite. None truncates it.
    reuse: Option<u64>,
    open_timings: Option<WalTreeOpenTimings>,
    /// The tree file's path, which names its clean-close record.
    main_path: PathBuf,
    /// Test-only: the next checkpoint or rotation fails with "storage full" at this step.
    #[cfg(test)]
    pub(crate) fault: Option<CheckpointFault>,
}

/// A step of [`WalTree::checkpoint`] or [`WalTree::rotate_wal`] at which a test injects an
/// out-of-space error. Each injection fires once, after every earlier step has completed and
/// with the same cleanup the real failure at that step performs.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CheckpointFault {
    /// The tree file sync, before anything is recorded in the WAL.
    TreeSync,
    /// The WAL checkpoint record, after the tree sync.
    CheckpointRecord,
    /// Preparing the successor WAL generation, after the checkpoint.
    SuccessorPrepare,
    /// Selecting the successor in the recovery journal.
    JournalActivate,
    /// Clearing the retired generation, after the switch.
    Retire,
    /// Drawing the successor's salt, before the successor is written. Not in [`Self::ALL`]:
    /// only rotations that reuse WAL space draw one.
    Salt,
}

#[cfg(test)]
impl CheckpointFault {
    pub(crate) const ALL: [Self; 5] = [
        Self::TreeSync,
        Self::CheckpointRecord,
        Self::SuccessorPrepare,
        Self::JournalActivate,
        Self::Retire,
    ];
}

#[cfg(test)]
fn storage_full() -> io::Error {
    io::Error::new(io::ErrorKind::StorageFull, "injected: storage full")
}

/// Where the time of [`WalTree::open`] went, for startup profiling. Every phase runs on every
/// open; the two whole-file passes (`page_scan` and `tree_validate`) grow with the tree file.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WalTreeOpenTimings {
    /// Opening the tree file, checking its binding page, and reading the recovery journal.
    pub files: Duration,
    /// Locking the WAL files and validating every record of the active generation.
    pub wal_inspect: Duration,
    /// Syncing a recovered WAL tail and advancing the journal (or re-syncing its selection).
    pub recovery_sync: Duration,
    /// Rewriting the page images of batches after the last checkpoint, then syncing the tree.
    pub replay: Duration,
    /// Reading and checking every page slot to rebuild the free list.
    pub page_scan: Duration,
    /// Walking and validating the whole B+ tree, and checking no live page is unreachable.
    pub tree_validate: Duration,
    /// Page slots in the tree file after replay.
    pub page_slots: u64,
    /// WAL batches replayed.
    pub replayed_batches: u64,
    /// A clean-close record matched, so `page_scan` and `tree_validate` covered only the
    /// root page and the free list it recorded.
    pub fast_path: bool,
    /// What was cut off behind the last complete WAL record, if anything.
    pub cut_tail: Option<CutTail>,
}

/// When [`WalTree`] opens run the whole-file checks: the slot scan that rebuilds the free list
/// and the walk that validates every tree page.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VerifyOnOpen {
    /// Skip them when a clean-close record written by the last shutdown still matches the
    /// journal, WAL and tree files exactly; run them after any other close.
    #[default]
    AfterUncleanShutdown,
    /// Run them on every open, as before clean-close records existed.
    Always,
}

/// Identifies the committed revision captured by a read snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WalReadRevision {
    origin: WalStart,
    commit_sequence: u64,
}

/// An owned, read-only copy of the committed entries in key order.
///
/// Once captured it has no dependency on the database handle, its files,
/// or the lifetimes of the tree pages that held the original entries.
pub struct WalReadSnapshot {
    revision: WalReadRevision,
    entries: Vec<Entry>,
}

impl WalReadSnapshot {
    /// Returns the guard for a write based on this captured view.
    pub fn revision(&self) -> WalReadRevision {
        self.revision
    }

    /// Looks up a key in the captured view.
    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        let index = self
            .entries
            .binary_search_by(|(stored, _)| stored.as_slice().cmp(key))
            .ok()?;
        Some(self.entries[index].1.as_slice())
    }

    /// Iterates over borrowed entries in key order. Empty or inverted bounds
    /// yield an empty iterator.
    pub fn range<'snapshot>(
        &'snapshot self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> impl ExactSizeIterator<Item = (&'snapshot [u8], &'snapshot [u8])> + use<'snapshot> {
        let start = match lower {
            Bound::Unbounded => 0,
            Bound::Included(bound) => self
                .entries
                .partition_point(|(key, _)| key.as_slice() < bound),
            Bound::Excluded(bound) => self
                .entries
                .partition_point(|(key, _)| key.as_slice() <= bound),
        };
        let end = match upper {
            Bound::Unbounded => self.entries.len(),
            Bound::Included(bound) => self
                .entries
                .partition_point(|(key, _)| key.as_slice() <= bound),
            Bound::Excluded(bound) => self
                .entries
                .partition_point(|(key, _)| key.as_slice() < bound),
        };
        self.entries[start..end.max(start)]
            .iter()
            .map(|(key, value)| (key.as_slice(), value.as_slice()))
    }
}

/// The private view used by a scoped WAL-backed write transaction.
///
/// Point reads and range scans include changes made earlier in the same
/// transaction. A range borrows the view until the iterator is dropped.
pub struct WalWriteTransaction<'stage, 'file> {
    tree: BTree,
    stage: &'stage mut StagedPager<'file>,
    inside_savepoint: bool,
}

impl<'file> WalWriteTransaction<'_, 'file> {
    /// Runs a savepoint scope against a private copy of the staged changes.
    ///
    /// Return Ok(Some(value)) to keep its changes in the outer transaction.
    /// Return Ok(None) or Err(error) to discard the savepoint's changes.
    /// One savepoint can be active at a time. Only the outer transaction
    /// can publish changes to the WAL.
    pub fn with_savepoint<T>(
        &mut self,
        action: impl FnOnce(&mut WalWriteTransaction<'_, 'file>) -> Result<Option<T>, WalTreeError>,
    ) -> Result<Option<T>, WalTreeError> {
        if self.inside_savepoint {
            return Err(WalTreeError::NestedSavepoint);
        }
        let mut candidate = self.stage.fork()?;
        let result = action(&mut WalWriteTransaction {
            tree: self.tree,
            stage: &mut candidate,
            inside_savepoint: true,
        })?;
        // Adopt the new state only after the callback returns and the stage
        // validates. Errors and unwinding leave the outer stage untouched.
        if result.is_some() {
            candidate.ensure_open()?;
            *self.stage = candidate;
        }
        Ok(result)
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        Ok(self.tree.get(self.stage, key)?)
    }

    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Range<'_, StagedPager<'file>>, WalTreeError> {
        Ok(self.tree.range(self.stage, lower, upper)?)
    }

    pub fn insert(&mut self, key: &[u8], value: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        Ok(self.tree.insert(self.stage, key, value)?)
    }

    pub fn delete(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        Ok(self.tree.delete(self.stage, key)?)
    }
}

impl WalTree {
    /// Creates and syncs the tree, both WAL files and the recovery journal.
    /// If creation fails, any files already initialized may remain.
    pub fn create(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
    ) -> Result<Self, WalTreeError> {
        #[cfg(test)]
        let compact = std::env::var_os("PINDB_TEST_COMPACT_LEAVES").is_some();
        #[cfg(not(test))]
        let compact = false;
        Self::create_with_leaves(main_path, wal_path, max_pages, start, compact)
    }

    /// As [`Self::create`], with a compact root leaf (layout 1) when `compact_leaves`.
    pub fn create_with_leaves(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        compact_leaves: bool,
    ) -> Result<Self, WalTreeError> {
        let binding = encode_generation_header(start, BINDING_MAGIC).map_err(WalFileError::from)?;
        let capacity = file_capacity(max_pages)?;
        let wal_path = wal_path.as_ref();
        let boundary_path = journal_path(wal_path);
        let alternate_path = alternate_wal_path(wal_path);
        check_distinct_paths(main_path.as_ref(), wal_path)?;
        let mut pager = FilePager::create(&main_path, capacity)?;
        pager.allocate(&binding)?;
        let tree = BTree::create_with_leaves(&mut pager, compact_leaves)?;
        pager.sync()?;
        let journal =
            RecoveryJournal::create(boundary_path, start).map_err(WalTreeError::Journal)?;
        let mut wal = WalFile::create(wal_path, start)?;
        wal.write_ahead(WAL_WRITE_AHEAD);
        let standby = Some(WalFile::create_standby(alternate_path)?);
        // A record left by an earlier database at this path must not describe the new one. It
        // is removed only once the new files exist, so a create that fails removes nothing.
        clean_close::remove(main_path.as_ref()).map_err(FilePageError::Io)?;
        Ok(Self {
            tree,
            read_cache: OnceLock::new(),
            opened_root: None,
            pager,
            wal,
            journal,
            standby,
            reuse: None,
            open_timings: None,
            main_path: main_path.as_ref().to_path_buf(),
            #[cfg(test)]
            fault: None,
        })
    }

    /// Checks the bound files against the expected identity and initial position,
    /// validates the entire WAL, then applies batches after the last checkpoint.
    ///
    /// An incomplete final WAL record is cut off first, but only one that recovery can prove
    /// was never acknowledged: every complete record and the journaled commit must validate,
    /// and the torn bytes must lie after them. A process killed mid-commit on Linux can leave
    /// such a record, because the kernel may stop one `write` call part way. Anything else
    /// that fails validation is still refused. [`Self::open_strict`] refuses the torn record
    /// too and leaves every file unchanged. [`WalTreeOpenTimings::cut_tail`] tells whether
    /// anything was cut.
    pub fn open(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
    ) -> Result<Self, WalTreeError> {
        Self::open_with(
            main_path,
            wal_path,
            max_pages,
            expected,
            VerifyOnOpen::default(),
        )
    }

    /// [`Self::open`] with an explicit choice of when to run the whole-file checks.
    pub fn open_with(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
        verify: VerifyOnOpen,
    ) -> Result<Self, WalTreeError> {
        Self::open_inner(
            main_path,
            wal_path,
            max_pages,
            expected,
            TailPolicy::Inspect,
            verify,
        )
    }

    /// Like [`Self::open`], but an incomplete final WAL record is returned as
    /// [`WalFileError::IncompleteTail`] and no file is changed.
    ///
    /// This is not a read-only open. Once the checks pass it recovers like [`Self::open`]: it
    /// may advance the journal, replay the log into the tree and, with WAL space reuse, cut
    /// off bytes behind the log that carry no valid record header. To examine files without
    /// changing them, open a copy.
    pub fn open_strict(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
    ) -> Result<Self, WalTreeError> {
        Self::open_strict_with(
            main_path,
            wal_path,
            max_pages,
            expected,
            VerifyOnOpen::default(),
        )
    }

    /// [`Self::open_strict`] with an explicit choice of when to run the whole-file checks.
    pub fn open_strict_with(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
        verify: VerifyOnOpen,
    ) -> Result<Self, WalTreeError> {
        Self::open_inner(
            main_path,
            wal_path,
            max_pages,
            expected,
            TailPolicy::Reject,
            verify,
        )
    }

    /// The same as [`Self::open`], which now repairs a provably unacknowledged torn tail
    /// itself. Kept so existing callers keep compiling.
    pub fn open_repairing_tail(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
    ) -> Result<Self, WalTreeError> {
        Self::open(main_path, wal_path, max_pages, expected)
    }

    /// The same as [`Self::open_with`].
    pub fn open_repairing_tail_with(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
        verify: VerifyOnOpen,
    ) -> Result<Self, WalTreeError> {
        Self::open_with(main_path, wal_path, max_pages, expected, verify)
    }

    fn open_inner(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        expected: WalStart,
        tail: TailPolicy,
        verify: VerifyOnOpen,
    ) -> Result<Self, WalTreeError> {
        let mut timings = WalTreeOpenTimings::default();
        let main_path = main_path.as_ref().to_path_buf();
        check_distinct_paths(&main_path, wal_path.as_ref())?;
        // Read before anything can change the files; a missing or invalid record is no record.
        let candidate = match verify {
            VerifyOnOpen::AfterUncleanShutdown => clean_close::read(&main_path),
            VerifyOnOpen::Always => None,
        };
        let mut mark = Instant::now();
        let mut lap = |slot: &mut Duration| {
            let now = Instant::now();
            *slot = now - mark;
            mark = now;
        };
        let binding =
            encode_generation_header(expected, BINDING_MAGIC).map_err(WalFileError::from)?;
        let capacity = file_capacity(max_pages)?;
        let (mut store, partial_tail) = FilePageStore::open_for_replay(&main_path)?;
        let stored_binding =
            store.read(PageId::new(BINDING_ID).unwrap(), PageGeneration::INITIAL)?;
        let rotation_enabled = stored_binding == binding;
        if !rotation_enabled
            && stored_binding
                != encode_generation_header(expected, LEGACY_BINDING_MAGIC)
                    .map_err(WalFileError::from)?
        {
            return Err(
                FilePageError::Storage(Error::Corruption("tree and WAL binding mismatch")).into(),
            );
        }

        let original_slots = store.page_count();
        if original_slots > capacity as u64 {
            return Err(FilePageError::Storage(Error::LimitExceeded).into());
        }
        let wal_path = wal_path.as_ref();
        let mut journal = RecoveryJournal::open(journal_path(wal_path), expected)
            .map_err(WalTreeError::Journal)?;
        let recorded = journal.current().map_err(WalTreeError::Journal)?;
        let active = journal.active_generation().map_err(WalTreeError::Journal)?;
        if (!rotation_enabled && active.start != expected) || original_slots < active.base_slots {
            return Err(FilePageError::Storage(Error::Corruption(
                "tree file is incompatible with the active WAL generation",
            ))
            .into());
        }

        let (active_file, standby) = if rotation_enabled {
            // A rotation writes over the standby, so neither log may be another file.
            let primary = WalFile::lock_existing_owned(wal_path)?;
            let alternate = WalFile::lock_existing_owned(alternate_wal_path(wal_path))?;
            let (active_file, standby, standby_path) =
                if (active.start.identity.epoch - expected.identity.epoch).is_multiple_of(2) {
                    (primary, alternate, alternate_wal_path(wal_path))
                } else {
                    (alternate, primary, wal_path.to_path_buf())
                };
            WalFile::check_standby(&standby, &expected.identity.database_id)?;
            let standby = WalFile::renew_if_empty(standby, &standby_path)?;
            (active_file, Some(standby))
        } else {
            (WalFile::lock_existing(wal_path)?, None)
        };

        lap(&mut timings.files);
        // Check the entire active generation before replay can overwrite any page.
        let mut extent = ReplayExtent {
            logical_slots: ROOT_ID.max(active.base_slots),
            physical_slots: original_slots,
            capacity: capacity as u64,
        };
        let mut latest = None;
        let mut batches_after_checkpoint = 0_u64;
        let mut wal = WalFile::inspect_locked(
            active_file,
            active.start,
            active.salt,
            recorded,
            tail,
            |record| {
                if let Some(boundary) = record.commit_boundary() {
                    latest = Some(boundary);
                }
                match record {
                    WalRecord::Batch { batch, .. } => {
                        batches_after_checkpoint += 1;
                        for frame in batch.frames() {
                            extent.include(frame.id)?;
                        }
                    }
                    WalRecord::Checkpoint(checkpoint) => {
                        batches_after_checkpoint = 0;
                        if checkpoint.page_count != extent.logical_slots {
                            return Err(FilePageError::Storage(Error::Corruption(
                                "WAL checkpoint disagrees with tree extent",
                            ))
                            .into());
                        }
                    }
                }
                Ok::<(), WalTreeError>(())
            },
        )?;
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

        // A torn record gets here unless the caller asked for a strict open. Bytes left by an older log
        // behind a salted generation always do: a record written among them would let a later
        // recovery read on into a group that was never acknowledged. The checked prefix,
        // journal, and tree extent above establish the cut point.
        timings.cut_tail = wal.trim_inspected_tail()?;
        lap(&mut timings.wal_inspect);

        // Every check here compares the record with what was just read; any difference means
        // the files changed after the clean shutdown, so the full checks run.
        let mut root_image = None;
        let clean = match candidate {
            Some(record)
                if batches_after_checkpoint == 0
                    && timings.cut_tail.is_none()
                    && !partial_tail
                    && record.matches_files(
                        expected.identity.database_id,
                        journal
                            .selected_fingerprint()
                            .map_err(WalTreeError::Journal)?,
                        active,
                        &wal,
                        original_slots,
                    )
                    && record.root_crc
                        == crate::format::crc32c(
                            root_image.insert(store.read_image(PageId::new(ROOT_ID).unwrap())?),
                        ) =>
            {
                Some(record)
            }
            _ => None,
        };

        if clean.is_some() {
            // The record was written after the shutdown checkpoint had synced the tree, WAL and
            // journal, and it matches all three, so there is nothing to secure or replay.
            lap(&mut timings.recovery_sync);
            lap(&mut timings.replay);
        } else if let Some(boundary) = latest {
            // A newer complete batch may have survived an ambiguous commit.
            // Secure its WAL bytes and journal position before replay can expose it.
            wal.sync_for_recovery()?;
            journal.advance(boundary).map_err(WalTreeError::Journal)?;
        } else {
            // A complete activation seen after an uncertain sync must be
            // made durable even when its successor WAL is still empty.
            journal.sync_selected().map_err(WalTreeError::Journal)?;
        }

        if let Some(record) = clean {
            timings.page_slots = store.page_count();
            timings.fast_path = true;
            let pager =
                FilePager::from_clean_close(store, capacity, &record.free, record.live_pages())?;
            lap(&mut timings.page_scan);
            let tree = BTree::open(PageRef::from_parts(
                PageId::new(ROOT_ID).unwrap(),
                PageGeneration::INITIAL,
            ));
            // The root image was just read for its checksum; decode that copy rather than
            // reading the page again, and keep the node for the first reads.
            let root = match &root_image {
                Some(image) => {
                    let root = live_node(image, tree.root())?;
                    BTree::check_loaded_root(&pager, &root)?;
                    Some(root)
                }
                None => {
                    tree.check_root(&pager)?;
                    None
                }
            };
            lap(&mut timings.tree_validate);
            let mut opened = Self::opened(tree, pager, wal, journal, standby, timings, main_path);
            opened.opened_root = root.map(|root| (opened.pager.write_checkpoint(), root));
            return Ok(opened);
        }

        lap(&mut timings.recovery_sync);
        // Redo writes full images at fixed offsets. It can replace a torn
        // previous image without decoding it first.
        wal.visit_batches(active.start, |batch| {
            timings.replayed_batches += 1;
            for frame in batch.frames() {
                store.write_image(frame.id, frame.image)?;
            }
            Ok::<(), WalTreeError>(())
        })?;
        store.sync()?;
        lap(&mut timings.replay);
        timings.page_slots = store.page_count();

        let pager = FilePager::from_store(store, capacity)?;
        lap(&mut timings.page_scan);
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
        lap(&mut timings.tree_validate);
        Ok(Self::opened(
            tree, pager, wal, journal, standby, timings, main_path,
        ))
    }

    fn opened(
        tree: BTree,
        pager: FilePager,
        wal: WalFile,
        journal: RecoveryJournal,
        standby: Option<File>,
        timings: WalTreeOpenTimings,
        main_path: PathBuf,
    ) -> Self {
        let mut wal = wal;
        wal.write_ahead(WAL_WRITE_AHEAD);
        Self {
            tree,
            read_cache: OnceLock::new(),
            opened_root: None,
            pager,
            wal,
            journal,
            standby,
            reuse: None,
            open_timings: Some(timings),
            main_path,
            #[cfg(test)]
            fault: None,
        }
    }

    /// Writes the clean-close record for the files as they stand. Call only right after a
    /// checkpoint or rotation that left no batch after the last checkpoint, when the tree, WAL
    /// and journal are all synced. A free list too long to record skips the write and removes
    /// any older record; either way the next open stays correct. With WAL space reuse, the
    /// bytes an older log left behind the active one are cut first, as the next open would.
    pub(crate) fn write_clean_close(&mut self) -> io::Result<()> {
        let to_io = |error: FilePageError| match error {
            FilePageError::Io(error) => error,
            other => io::Error::other(other.to_string()),
        };
        if let Err(error) = self.wal.trim_old_bytes() {
            clean_close::remove(&self.main_path)?;
            return Err(match error {
                WalFileError::Io(error) => error,
                other => io::Error::other(other.to_string()),
            });
        }
        let (free, live_pages) = self.pager.allocator_state();
        if free.len() > clean_close::MAX_FREE_ENTRIES {
            return clean_close::remove(&self.main_path);
        }
        let active = self.journal.active_generation().map_err(to_io)?;
        let (journal_generation, journal_slot_crc) =
            self.journal.selected_fingerprint().map_err(to_io)?;
        let record = CleanClose {
            database_id: active.start.identity.database_id,
            journal_generation,
            journal_slot_crc,
            wal_epoch: active.start.identity.epoch,
            wal_first_lsn: active.start.position.first_lsn,
            wal_commit_sequence: active.start.position.commit_sequence,
            wal_salt: active.salt.map_or([0; 16], |salt| *salt.bytes()),
            wal_end: self.wal.end(),
            checkpoint_sequence: self
                .wal
                .last_checkpoint()
                .map_or(0, |checkpoint| checkpoint.commit_sequence),
            tree_page_count: self.pager.physical_slots(),
            live_pages: live_pages as u64,
            root_crc: self
                .pager
                .slot_crc(PageId::new(ROOT_ID).unwrap())
                .map_err(to_io)?,
            free,
        };
        clean_close::write(&self.main_path, &record)
    }

    /// Runs the checks a clean-close open skips: reads every slot and compares the free list
    /// and live count with the allocator, then walks and validates the whole tree.
    pub fn verify(&self) -> Result<TreeStats, WalTreeError> {
        self.pager.verify_allocator()?;
        let stats = self.tree.validate(&self.pager)?;
        if stats.leaf_pages + stats.interior_pages + 1 != self.pager.allocated_pages() {
            return Err(FilePageError::Storage(Error::Corruption(
                "tree file has unreachable live pages",
            ))
            .into());
        }
        Ok(stats)
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        self.with_value(key, <[u8]>::to_vec)
    }

    /// Phase timings of the open that produced this tree; `None` for a newly created tree.
    pub fn open_timings(&self) -> Option<WalTreeOpenTimings> {
        self.open_timings
    }

    /// Calls `read` with a value pinned for the duration of the call.
    ///
    /// ```compile_fail
    /// fn escape(tree: &pincore::wal_tree::WalTree) -> &[u8] {
    ///     tree.with_value(b"key", |value| value).unwrap().unwrap()
    /// }
    /// ```
    pub fn with_value<T>(
        &self,
        key: &[u8],
        read: impl FnOnce(&[u8]) -> T,
    ) -> Result<Option<T>, WalTreeError> {
        self.pager.ensure_open()?;
        Ok(self
            .tree
            .with_value_from(&self.pager, Some(self.read_cache()), key, read)?)
    }

    /// Opens a lending cursor over the current committed revision.
    ///
    /// ```compile_fail
    /// fn escape(tree: &pincore::wal_tree::WalTree) -> &[u8] {
    ///     let mut cursor = tree.scan(std::ops::Bound::Unbounded, std::ops::Bound::Unbounded).unwrap();
    ///     cursor.next_entry().unwrap().unwrap().1
    /// }
    /// ```
    pub fn scan(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Cursor<'_, FilePager>, WalTreeError> {
        self.pager.ensure_open()?;
        Ok(self
            .tree
            .scan_from(&self.pager, Some(self.read_cache()), lower, upper)?)
    }

    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Range<'_, FilePager>, WalTreeError> {
        self.scan(lower, upper).map(Range)
    }

    pub fn read_cache_stats(&self) -> ReadCacheStats {
        self.buffer_pool_stats().reads
    }

    /// Replaces the read pool under exclusive access. The tree and WAL are untouched.
    pub fn configure_buffer_pool(&mut self, config: BufferPoolConfig) -> Result<(), WalTreeError> {
        self.pager.ensure_open()?;
        self.read_cache = OnceLock::from(
            NodeCache::with_config(self.tree.root(), config).map_err(FilePageError::from)?,
        );
        Ok(())
    }

    /// Staging-cache hits and misses: committed nodes reused by commit staging.
    pub fn staging_cache_stats(&self) -> (u64, u64) {
        self.pager.staging_cache_stats()
    }

    /// Staging hits taken from the shared source, counted among the staging hits.
    pub fn staging_shared_hits(&self) -> u64 {
        self.pager.staging_shared_hits()
    }

    /// Lets staging take committed nodes that `source` holds instead of reading storage.
    pub(crate) fn share_committed_nodes(
        &self,
        source: std::sync::Weak<dyn crate::write_back::CommittedNodes>,
    ) {
        self.pager.share_committed_nodes(source);
    }

    pub fn buffer_pool_stats(&self) -> BufferPoolStats {
        self.read_cache().details()
    }

    fn read_cache(&self) -> &NodeCache {
        self.read_cache
            .get_or_init(|| NodeCache::new(self.tree.root()))
    }

    /// Selects the WAL record format for later commits; see [`WalFormat`]. Recovery reads
    /// every format, so switching never affects what is already logged.
    pub fn set_wal_format(&mut self, format: WalFormat) -> Result<(), WalTreeError> {
        self.pager.ensure_open()?;
        self.wal.set_format(format)?;
        Ok(())
    }

    /// Sets how far ahead of the log appends extend the WAL file with zeros; 0 turns it off.
    #[cfg(test)]
    pub(crate) fn set_write_ahead(&mut self, step: u64) {
        self.wal.write_ahead(step);
    }

    /// Lets later rotations write the new log over the retired one instead of truncating it,
    /// keeping at most `limit` bytes of the retired log. Experimental: builds that predate it
    /// refuse to open the files after such a rotation. `None`, the default, truncates.
    pub fn set_wal_space_reuse(&mut self, limit: Option<u64>) -> Result<(), WalTreeError> {
        self.pager.ensure_open()?;
        self.reuse = limit;
        Ok(())
    }

    pub fn wal_format(&self) -> WalFormat {
        self.wal.format()
    }

    /// Selects the opt-in one-flush commit (ADR 0028). With `Some(lag)` a commit is
    /// acknowledged once its WAL bytes are synced, and the recovery journal records the newest
    /// boundary only every `lag.commits` commit groups, when [`Self::anchor`] runs, and at every
    /// checkpoint and rotation. `None`, the default, keeps the two-flush commit. No file format
    /// changes: recovery already accepts complete WAL batches after the recorded boundary, so
    /// every build that reads these files recovers them the same way. What the lag gives up is
    /// detection: if the device drops flushed WAL bytes of the last unrecorded groups, recovery
    /// opens at the recorded boundary or a later complete batch without reporting the loss.
    /// An unrecorded group's pages are held in memory, where reads see them, and written to the
    /// tree file only once the journal names the group, so that open lands on a state that
    /// existed. A lag of zero commit groups is refused with `LimitExceeded`.
    pub fn set_anchor_lag(&mut self, lag: Option<AnchorLag>) -> Result<(), WalTreeError> {
        self.pager.ensure_open()?;
        if lag.is_some_and(|lag| lag.commits == 0) {
            return Err(FilePageError::Storage(Error::LimitExceeded).into());
        }
        let result = self.journal.set_lag(lag);
        self.journal_result(result)?;
        // Changing or ending the lag records the waiting boundary, which covers any held page.
        self.write_held()
    }

    pub fn anchor_lag(&self) -> Option<AnchorLag> {
        self.journal.lag()
    }

    /// When a boundary accepted under [`Self::set_anchor_lag`] should be recorded, if one waits.
    pub fn anchor_due(&self) -> Option<Instant> {
        self.journal.anchor_due()
    }

    /// Commit groups acknowledged since the journal last recorded a boundary.
    pub fn unanchored_commits(&self) -> u32 {
        self.journal.unanchored()
    }

    /// Records and syncs the newest acknowledged boundary if the journal trails it. A failure
    /// requires reopening; the acknowledged commits stay in the synced WAL.
    pub fn anchor(&mut self) -> Result<(), WalTreeError> {
        if self.journal.has_pending() {
            self.pager.ensure_open()?;
            let result = self.journal.anchor();
            self.journal_result(result)?;
        }
        self.write_held()
    }

    /// Writes the pages held since the journal last recorded a boundary (ADR 0028). Only once
    /// the journal names their groups: a device that drops a group's flushed WAL bytes must not
    /// find its pages in the tree.
    fn write_held(&mut self) -> Result<(), WalTreeError> {
        debug_assert!(!self.journal.has_pending() || self.pager.held_pages() == 0);
        if let Err(error) = self.pager.write_held() {
            self.pager.require_reopen();
            return Err(error.into());
        }
        Ok(())
    }

    fn journal_result(&mut self, result: Result<(), FilePageError>) -> Result<(), WalTreeError> {
        result.map_err(|error| {
            self.pager.require_reopen();
            WalTreeError::Journal(error)
        })
    }

    /// Enables experimental, anchored delta records for eligible future commits.
    /// The setting lasts for this handle. Older engines reject compact records.
    pub fn enable_wal_deltas(&mut self) -> Result<(), WalTreeError> {
        self.pager.ensure_open()?;
        self.wal.enable_deltas();
        Ok(())
    }

    /// Captures all committed entries up to the caller's entry limit.
    /// Exceeding the limit fails without returning a partial snapshot. Keys
    /// and values retain the tree's size limits.
    pub fn read_snapshot(&self, max_entries: usize) -> Result<WalReadSnapshot, WalTreeError> {
        let revision = self.committed_revision()?;
        let mut entries = Vec::new();
        // Holding a shared borrow for the full scan prevents commits and WAL
        // rotation until the owned copy has been captured.
        for entry in self.range(Bound::Unbounded, Bound::Unbounded)? {
            let entry = entry?;
            if entries.len() == max_entries {
                return Err(FilePageError::Storage(Error::LimitExceeded).into());
            }
            entries
                .try_reserve(1)
                .map_err(|_| FilePageError::Storage(Error::LimitExceeded))?;
            entries.push(entry);
        }
        Ok(WalReadSnapshot { revision, entries })
    }

    pub fn validate(&self) -> Result<TreeStats, WalTreeError> {
        Ok(self.tree.validate(&self.pager)?)
    }

    #[cfg(test)]
    pub(crate) fn allocator_state(&self) -> (Vec<PageRef>, usize) {
        self.pager.allocator_state()
    }

    #[cfg(test)]
    fn take_fault(&mut self, step: CheckpointFault) -> bool {
        if self.fault == Some(step) {
            self.fault = None;
            true
        } else {
            false
        }
    }

    /// Bytes used by the active WAL generation. Rotation resets it to the header size.
    pub fn wal_bytes(&self) -> u64 {
        self.wal.end()
    }

    /// Whether [`WalTree::rotate_wal`] can retire the active generation. Trees bound with the
    /// legacy single-WAL binding can only checkpoint.
    pub fn rotation_available(&self) -> bool {
        self.standby.is_some()
    }

    /// Syncs the tree and records the latest published commit as a recovery point.
    pub fn checkpoint(&mut self) -> Result<Option<WalCheckpoint>, WalTreeError> {
        #[cfg(test)]
        if self.take_fault(CheckpointFault::TreeSync) {
            return Err(FilePageError::Io(storage_full()).into());
        }
        // A checkpoint, and the rotation after it, start from a recorded boundary.
        self.anchor()?;
        // Main-file sync comes first. A complete checkpoint found after an
        // uncertain WAL sync can still describe pages already on disk.
        self.pager.sync()?;
        #[cfg(test)]
        let injected = self
            .take_fault(CheckpointFault::CheckpointRecord)
            .then(|| WalFileError::CheckpointUnknown(storage_full()));
        #[cfg(not(test))]
        let injected: Option<WalFileError> = None;
        let outcome = match injected {
            Some(error) => Err(error),
            None => self.wal.checkpoint(self.pager.physical_slots()),
        };
        match outcome {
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

    /// Checkpoints the current tree and switches to a fresh WAL generation.
    /// Returns None when the active generation has no committed batch.
    /// An empty successor still allows retrying retirement of the old file.
    pub fn rotate_wal(&mut self) -> Result<Option<WalStart>, WalTreeError> {
        if self.standby.is_none() {
            return Err(WalTreeError::RotationUnavailable);
        }
        let Some(checkpoint) = self.checkpoint()? else {
            let selected = self
                .journal
                .active_generation()
                .map_err(WalTreeError::Journal)?;
            if selected.base_slots != 0 {
                // Recovery has already synced this selection. A prior rotation
                // may have stopped before clearing the now-inactive file.
                self.retire_standby()?;
            }
            return Ok(None);
        };
        let current = self
            .journal
            .active_generation()
            .map_err(WalTreeError::Journal)?;
        let epoch = current
            .start
            .identity
            .epoch
            .checked_add(1)
            .ok_or(WalFileError::Format(Error::LimitExceeded))?;
        let position = self
            .wal
            .next_position()
            .ok_or(WalFileError::Format(Error::LimitExceeded))?;
        let start = WalStart {
            identity: crate::wal::WalIdentity {
                epoch,
                ..current.start.identity
            },
            position,
        };

        #[cfg(test)]
        if self.take_fault(CheckpointFault::SuccessorPrepare) {
            return Err(WalFileError::Io(storage_full()).into());
        }
        #[cfg(test)]
        let injected = self
            .take_fault(CheckpointFault::JournalActivate)
            .then(|| FilePageError::Io(storage_full()));
        #[cfg(not(test))]
        let injected: Option<FilePageError> = None;
        #[cfg(test)]
        if self.reuse.is_some() && self.take_fault(CheckpointFault::Salt) {
            return Err(WalFileError::Io(io::Error::other("injected: no random bytes")).into());
        }
        // Without random bytes the rotation stops here, before the successor is written.
        let salt = match self.reuse {
            Some(_) => Some(Salt::fresh().map_err(WalFileError::Io)?),
            None => None,
        };
        let standby = self
            .standby
            .as_mut()
            .expect("rotation requires the alternate WAL lock");
        WalFile::prepare_successor(standby, start, salt)?;
        let activated = match injected {
            Some(error) => Err(error),
            None => self.journal.activate(ActiveGeneration {
                start,
                base_slots: checkpoint.page_count,
                salt,
            }),
        };
        if let Err(error) = activated {
            // The new selection could be present after an uncertain sync.
            // Retain both generations until reopen validates the journal.
            self.pager.require_reopen();
            return Err(WalTreeError::Journal(error));
        }
        self.wal.switch_to(standby, start, salt);
        self.retire_standby()?;
        Ok(Some(start))
    }

    fn retire_standby(&mut self) -> Result<(), WalTreeError> {
        #[cfg(test)]
        let injected = self
            .take_fault(CheckpointFault::Retire)
            .then(|| WalFileError::Io(storage_full()));
        #[cfg(not(test))]
        let injected: Option<WalFileError> = None;
        let standby = self
            .standby
            .as_ref()
            .expect("rotation holds both WAL locks");
        let retired = match injected {
            Some(error) => Err(error),
            None => WalFile::retire(standby, self.reuse),
        };
        if let Err(error) = retired {
            self.pager.require_reopen();
            return Err(error.into());
        }
        Ok(())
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
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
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
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
            FilePager::publish,
        )
    }

    /// Applies mutations in order as a single commit and returns the previous
    /// value for each operation, including changes made earlier in the batch.
    ///
    /// A staging error discards the entire batch. A batch that stages no page
    /// changes emits no WAL record. If a durable write fails, the same recovery
    /// rules apply as for an individual insert or delete.
    pub fn write_batch(
        &mut self,
        transaction_id: u64,
        mutations: &[WalMutation<'_>],
    ) -> Result<Vec<Option<Vec<u8>>>, WalTreeError> {
        self.commit_with(
            transaction_id,
            |tree, stage| stage_batch(tree, stage, mutations),
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
            FilePager::publish,
        )
    }

    /// Writes ordered transactions with one WAL sync and one journal sync.
    ///
    /// Each transaction sees earlier staged transactions in the group. Only
    /// transactions with changed images emit WAL records. Any staging error
    /// discards the entire group before I/O, and success acknowledges every
    /// member together. After an I/O failure, recovery may find a complete
    /// prefix of an unacknowledged group.
    ///
    /// A group accepts at most MAX_GROUP_COMMITS batches and MAX_BATCH_PAGES
    /// total logged frames, counting a repeated page once per WAL record.
    pub fn write_group(
        &mut self,
        batches: &[WalWriteBatch<'_>],
    ) -> Result<Vec<WalBatchResults>, WalTreeError> {
        self.write_group_classified(batches, None)
            .map_err(|error| match error {
                GroupWriteError::Prepare(error) | GroupWriteError::Commit(error) => error,
            })
    }

    pub(crate) fn write_group_classified(
        &mut self,
        batches: &[WalWriteBatch<'_>],
        timings: Option<&mut WalCommitPhaseTimings>,
    ) -> Result<Vec<WalBatchResults>, GroupWriteError> {
        let stage_start = timings.as_ref().map(|_| Instant::now());
        let (group, prepared, results) = self
            .prepare_group(batches)
            .map_err(GroupWriteError::Prepare)?;
        let mut timings = timings;
        let appended = if let (Some(timings), Some(stage_start)) = (&mut timings, stage_start) {
            timings.staging = stage_start.elapsed();
            let append_start = Instant::now();
            let result = self
                .wal
                .append_group_with_sync(group, |file| timed_sync(file, &mut timings.wal_sync));
            if !matches!(result, Ok(None)) {
                timings.wal_append = Some(append_start.elapsed());
            }
            result
        } else {
            self.wal.append_group_with_sync(group, File::sync_all)
        };
        if let Some(commit) = self
            .require_append(appended)
            .map_err(GroupWriteError::Commit)?
        {
            let publication = match timings {
                Some(timings) => self.publish_committed(
                    commit,
                    prepared,
                    |journal, boundary| journal.advance_profiled(boundary, &mut timings.journal),
                    |pager, stage| record_phase(&mut timings.publication, || pager.publish(stage)),
                ),
                None => self.publish_committed(
                    commit,
                    prepared,
                    RecoveryJournal::advance,
                    FilePager::publish,
                ),
            };
            publication.map_err(GroupWriteError::Commit)?;
        }
        Ok(results)
    }

    pub(crate) fn write_queued_batch_profiled(
        &mut self,
        transaction_id: u64,
        mutations: &[WalMutation<'_>],
        timings: &mut WalCommitPhaseTimings,
    ) -> Result<WalBatchResults, WalTreeError> {
        let started = Instant::now();
        let mut staging = None;
        let result = self.commit_with(
            transaction_id,
            |tree, stage| stage_batch(tree, stage, mutations),
            |wal, id, frames| {
                staging = Some(started.elapsed());
                record_phase(&mut timings.wal_append, || {
                    wal.append_boundary_with_sync(id, frames, |file| {
                        timed_sync(file, &mut timings.wal_sync)
                    })
                })
            },
            |journal, boundary| journal.advance_profiled(boundary, &mut timings.journal),
            |pager, stage| record_phase(&mut timings.publication, || pager.publish(stage)),
        );
        timings.staging = staging.unwrap_or_else(|| started.elapsed());
        result
    }

    fn prepare_group(
        &mut self,
        batches: &[WalWriteBatch<'_>],
    ) -> Result<(PreparedWalGroup, PreparedStage, Vec<WalBatchResults>), WalTreeError> {
        let mut results = Vec::with_capacity(batches.len().min(MAX_GROUP_COMMITS));
        let (group, stage) = self.prepare_group_with(batches, Some(&mut results), |_| {})?;
        Ok((group, stage, results))
    }

    pub(crate) fn prepare_shared_group(
        &mut self,
        batches: &[WalWriteBatch<'_>],
        report: impl FnMut(Option<u64>),
    ) -> Result<(PreparedWalGroup, PreparedStage), WalTreeError> {
        self.prepare_group_with(batches, None, report)
    }

    fn prepare_group_with(
        &mut self,
        batches: &[WalWriteBatch<'_>],
        mut results: Option<&mut Vec<WalBatchResults>>,
        mut report: impl FnMut(Option<u64>),
    ) -> Result<(PreparedWalGroup, PreparedStage), WalTreeError> {
        if batches.len() > MAX_GROUP_COMMITS {
            return Err(FilePageError::Storage(Error::LimitExceeded).into());
        }
        let mut stage = self.pager.stage(MAX_BATCH_PAGES)?;
        let mut group = self.wal.prepare_group()?;
        for (index, batch) in batches.iter().enumerate() {
            check_transaction_id(batch.transaction_id)?;
            // The initial stage contains no images. Only later transactions
            // need a previous view to identify their own changed frames.
            let prior = if index == 0 {
                None
            } else {
                let next = timed(&STAGE_COUNTERS.fork_ns, Phase::StageFork, || stage.fork())?;
                Some(std::mem::replace(&mut stage, next))
            };
            timed(&STAGE_COUNTERS.stage_ns, Phase::TreeMutate, || {
                if let Some(output) = results.as_mut() {
                    output.push(stage_batch(self.tree, &mut stage, batch.mutations)?);
                    Ok(())
                } else {
                    // The shared coordinator returns receipts, never old rows.
                    stage_batch_into(self.tree, &mut stage, batch.mutations, drop)
                }
            })?;
            let frames: Vec<_> = timed(&STAGE_COUNTERS.frames_ns, Phase::FrameCollect, || {
                if let Some(previous) = &prior {
                    Ok::<_, FilePageError>(stage.changed_frames_from(previous).collect())
                } else {
                    Ok(stage.frames()?.collect())
                }
            })?;
            let sequence = if frames.is_empty() {
                None
            } else {
                group.next_sequence()
            };
            let id = if results.is_none() {
                sequence.unwrap_or(batch.transaction_id)
            } else {
                batch.transaction_id
            };
            timed(&STAGE_COUNTERS.frames_ns, Phase::WalFrame, || {
                group.push(id, &frames)
            })?;
            report(sequence);
        }
        let prepared = timed(&STAGE_COUNTERS.prepare_ns, Phase::StagePrepare, || {
            stage.prepare()
        })?;
        Ok((group, prepared))
    }

    pub(crate) fn shared_read_parts(&mut self) -> Result<SharedReadParts, WalTreeError> {
        // The coordinator uses the staged pager for writes. Release any
        // nodes populated before ownership transferred to the shared manager.
        self.read_cache = OnceLock::new();
        // A failed write may have changed a page without being counted; it also leaves the
        // pager needing a reopen, so the root is kept only while the pager is still sound.
        let writes = self.pager.write_checkpoint();
        let sound = self.pager.ensure_open().is_ok();
        let root = self
            .opened_root
            .take()
            .filter(|(at, _)| sound && *at == writes)
            .map(|(_, root)| root);
        Ok(SharedReadParts {
            tree: self.tree,
            file: self.pager.snapshot_file()?,
            sequence: self.committed_revision()?.commit_sequence,
            pages: self.pager.allocated_pages(),
            root,
        })
    }

    pub(crate) fn shared_page_slots(&self) -> u64 {
        self.pager.physical_slots()
    }

    /// The committed pages a prepared group is about to replace.
    pub(crate) fn shared_pager(&self) -> &FilePager {
        &self.pager
    }

    pub(crate) fn publish_shared_group(
        &mut self,
        group: PreparedWalGroup,
        stage: PreparedStage,
        timings: Option<&mut WalCommitPhaseTimings>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<(), WalTreeError> {
        if let Some(timings) = timings {
            let start = Instant::now();
            let appended = {
                let _scope = profile::scope(Phase::WalWrite);
                self.wal.append_group_with_sync(group, |file| {
                    let _sync = profile::scope(Phase::WalSync);
                    timed_sync(file, &mut timings.wal_sync)
                })
            };
            timings.wal_append = Some(start.elapsed());
            if let Some(commit) = self.require_append(appended)? {
                self.publish_committed(
                    commit,
                    stage,
                    |journal, boundary| {
                        let _scope = profile::scope(Phase::Journal);
                        journal.advance_profiled(boundary, &mut timings.journal)
                    },
                    publish,
                )?;
            }
        } else {
            let appended = self.wal.append_group_with_sync(group, File::sync_all);
            if let Some(commit) = self.require_append(appended)? {
                self.publish_committed(commit, stage, RecoveryJournal::advance, publish)?;
            }
        }
        Ok(())
    }

    /// Writes a batch and measures the operations that make it durable.
    ///
    /// The timings are cleared at entry. Each attempted persistence operation records its
    /// duration, including on failure. A no-op performs no syncs.
    pub fn write_batch_profiled(
        &mut self,
        transaction_id: u64,
        mutations: &[WalMutation<'_>],
        timings: &mut WalCommitSyncTimings,
    ) -> Result<Vec<Option<Vec<u8>>>, WalTreeError> {
        *timings = WalCommitSyncTimings::default();
        self.commit_with(
            transaction_id,
            |tree, stage| stage_batch(tree, stage, mutations),
            |wal, transaction_id, frames| {
                wal.append_boundary_with_sync(transaction_id, frames, |file| {
                    timed_sync(file, &mut timings.wal)
                })
            },
            |journal, boundary| journal.advance_profiled(boundary, &mut timings.journal),
            FilePager::publish,
        )
    }

    /// Runs against a private staged view with exclusive access to this tree.
    ///
    /// Return Ok(Some(value)) to commit and return the value after publication.
    /// Return Ok(None) to roll back, or Err(error) to roll back with an error.
    /// A failed mutation prevents a commit even if the callback catches it.
    /// Commit I/O failures follow the same recovery rules as write_batch.
    pub fn write_transaction<T>(
        &mut self,
        transaction_id: u64,
        action: impl FnOnce(&mut WalWriteTransaction<'_, '_>) -> Result<Option<T>, WalTreeError>,
    ) -> Result<Option<T>, WalTreeError> {
        let tree = self.tree;
        let mut stage = self.write_stage(transaction_id)?;
        let mut transaction = WalWriteTransaction {
            tree,
            stage: &mut stage,
            inside_savepoint: false,
        };
        let Some(result) = action(&mut transaction)? else {
            // No files have been written. Dropping the stage rolls back both
            // its page images and its provisional allocation changes.
            return Ok(None);
        };
        let prepared = stage.prepare()?;
        self.publish_stage(
            transaction_id,
            prepared,
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
            FilePager::publish,
        )?;
        Ok(Some(result))
    }

    /// Runs a write transaction only if the supplied snapshot revision is
    /// still current. Any intervening WAL commit invalidates it, including
    /// commits to keys the snapshot user did not read.
    pub fn write_transaction_at<T>(
        &mut self,
        transaction_id: u64,
        revision: WalReadRevision,
        action: impl FnOnce(&mut WalWriteTransaction<'_, '_>) -> Result<Option<T>, WalTreeError>,
    ) -> Result<Option<T>, WalTreeError> {
        // Keep the exclusive borrow through validation and publication so no
        // writer can change the revision between the check and the callback.
        if self.committed_revision()? != revision {
            return Err(WalTreeError::SnapshotConflict);
        }
        self.write_transaction(transaction_id, action)
    }

    fn committed_revision(&self) -> Result<WalReadRevision, WalTreeError> {
        // A synced boundary may be ahead of the tree after a failed publish.
        self.pager.ensure_open()?;
        let (origin, commit_sequence) = self
            .journal
            .committed_revision()
            .map_err(WalTreeError::Journal)?;
        Ok(WalReadRevision {
            origin,
            commit_sequence,
        })
    }

    fn write_stage(&mut self, transaction_id: u64) -> Result<StagedPager<'_>, WalTreeError> {
        let stage = self.pager.stage(MAX_BATCH_PAGES)?;
        check_transaction_id(transaction_id)?;
        Ok(stage)
    }

    fn commit_with<T>(
        &mut self,
        transaction_id: u64,
        mutate: impl FnOnce(BTree, &mut StagedPager<'_>) -> Result<T, FilePageError>,
        append: impl FnOnce(
            &mut WalFile,
            u64,
            &[PageFrame<'_>],
        ) -> Result<(BatchMetadata, RecoveryBoundary), WalFileError>,
        advance: impl FnOnce(&mut RecoveryJournal, RecoveryBoundary) -> Result<(), FilePageError>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<T, WalTreeError> {
        let tree = self.tree;
        let mut stage = self.write_stage(transaction_id)?;
        let result = mutate(tree, &mut stage)?;
        let prepared = stage.prepare()?;
        self.publish_stage(transaction_id, prepared, append, advance, publish)?;
        Ok(result)
    }

    fn publish_stage(
        &mut self,
        transaction_id: u64,
        prepared: PreparedStage,
        append: impl FnOnce(
            &mut WalFile,
            u64,
            &[PageFrame<'_>],
        ) -> Result<(BatchMetadata, RecoveryBoundary), WalFileError>,
        advance: impl FnOnce(&mut RecoveryJournal, RecoveryBoundary) -> Result<(), FilePageError>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<(), WalTreeError> {
        let frames = prepared.frames();
        if frames.len() == 0 {
            return Ok(());
        }
        let mut images = Vec::new();
        images
            .try_reserve_exact(frames.len())
            .map_err(|_| FilePageError::Storage(Error::LimitExceeded))?;
        images.extend(frames);

        // After this append succeeds, the log is the source of truth. A
        // publication failure requires recovery before the tree can serve reads.
        let appended = append(&mut self.wal, transaction_id, &images);
        let commit = self.require_append(appended)?;
        drop(images);
        self.publish_committed(commit, prepared, advance, publish)
    }

    fn require_append<T>(&mut self, result: Result<T, WalFileError>) -> Result<T, WalTreeError> {
        match result {
            Ok(commit) => Ok(commit),
            Err(error) => {
                if matches!(
                    error,
                    WalFileError::CommitUnknown(_) | WalFileError::NeedsReopen
                ) {
                    self.pager.require_reopen();
                }
                Err(error.into())
            }
        }
    }

    fn publish_committed(
        &mut self,
        (commit, boundary): (BatchMetadata, RecoveryBoundary),
        prepared: PreparedStage,
        advance: impl FnOnce(&mut RecoveryJournal, RecoveryBoundary) -> Result<(), FilePageError>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<(), WalTreeError> {
        // A group's final boundary covers all earlier records in that group.
        // Record it before any of those pages can reach the tree.
        if let Err(source) = advance(&mut self.journal, boundary) {
            self.pager.require_reopen();
            return Err(WalTreeError::BoundaryUpdateFailed { commit, source });
        }
        // Under the one-flush commit the journal can trail this group. Its pages then stay in
        // memory until the journal names it, unless too many are held already.
        let mut hold = self.journal.has_pending();
        if hold && self.pager.held_pages() + prepared.frames().len() > MAX_HELD_PAGES {
            if let Err(source) = self.journal.anchor() {
                self.pager.require_reopen();
                return Err(WalTreeError::BoundaryUpdateFailed { commit, source });
            }
            hold = false;
        }
        if !hold && let Err(source) = self.pager.write_held() {
            self.pager.require_reopen();
            return Err(WalTreeError::RecoveryRequired { commit, source });
        }
        self.pager.set_hold(hold);
        if let Some(cache) = self.read_cache.get_mut() {
            cache.invalidate(prepared.frames().map(|frame| frame.id));
        }
        if let Err(source) = publish(&mut self.pager, prepared) {
            self.pager.require_reopen();
            return Err(WalTreeError::RecoveryRequired { commit, source });
        }
        Ok(())
    }
}

/// Most pages the one-flush commit keeps in memory before it records the journal boundary
/// early and writes them (8 MiB of images).
const MAX_HELD_PAGES: usize = 1024;

fn check_transaction_id(transaction_id: u64) -> Result<(), WalTreeError> {
    if transaction_id == 0 {
        return Err(WalFileError::Format(Error::Corruption("zero WAL transaction ID")).into());
    }
    Ok(())
}

fn stage_batch(
    tree: BTree,
    stage: &mut StagedPager<'_>,
    mutations: &[WalMutation<'_>],
) -> Result<Vec<Option<Vec<u8>>>, FilePageError> {
    let mut previous_values = Vec::new();
    previous_values
        .try_reserve_exact(mutations.len())
        .map_err(|_| FilePageError::Storage(Error::LimitExceeded))?;
    stage_batch_into(tree, stage, mutations, |old| previous_values.push(old))?;
    Ok(previous_values)
}

fn stage_batch_into(
    tree: BTree,
    stage: &mut StagedPager<'_>,
    mutations: &[WalMutation<'_>],
    mut previous: impl FnMut(Option<Vec<u8>>),
) -> Result<(), FilePageError> {
    // All operations share one staged view. Publication starts only after
    // every operation has succeeded. Decoded nodes are buffered for the whole
    // batch and each changed page is encoded once; running the batch as one
    // stage mutation makes any error, including a deferred write's, fail the
    // stage.
    stage.apply_mutation(|stage| {
        let mut nodes = NodeBuffer::new(stage);
        for mutation in mutations {
            previous(match mutation {
                WalMutation::Insert { key, value } => tree.insert_entry(&mut nodes, key, value)?,
                WalMutation::Delete { key } => tree.delete_entry(&mut nodes, key)?,
            });
        }
        nodes.finish()?;
        Ok(())
    })
}

fn timed_sync(file: &File, elapsed: &mut Option<Duration>) -> io::Result<()> {
    record_phase(elapsed, || file.sync_all())
}

fn record_phase<T>(elapsed: &mut Option<Duration>, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = run();
    *elapsed = Some(start.elapsed());
    result
}

/// Refuses a tree path and a WAL path whose files would overlap: the tree file, its
/// clean-close record and that record's temporary file on one side, and the WAL, the
/// journal and the alternate WAL on the other.
fn check_distinct_paths(main_path: &Path, wal_path: &Path) -> Result<(), WalTreeError> {
    let tree_side = [
        main_path.to_path_buf(),
        clean_close::path_for(main_path),
        clean_close::temporary_path_for(main_path),
    ];
    let wal_side = [
        wal_path.to_path_buf(),
        journal_path(wal_path),
        alternate_wal_path(wal_path),
    ];
    // Compared as the file system resolves them: `sub/../db.clean` names `db.clean`, and on
    // Windows and macOS, whose usual file systems ignore case, so does `DB.CLEAN`.
    let tree_side = tree_side.map(|path| resolved(&path));
    let wal_side = wal_side.map(|path| resolved(&path));
    if tree_side.iter().any(|path| wal_side.contains(path)) {
        return Err(FilePageError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "tree, WAL and journal paths must differ",
        ))
        .into());
    }
    Ok(())
}

/// `path` with its directory resolved (symbolic links and `..` followed) and, where the usual
/// file system ignores case, folded to lower case. A directory that cannot be resolved is kept
/// as written; opening the file then fails anyway.
fn resolved(path: &Path) -> PathBuf {
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let directory = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
        match path.file_name() {
            Some(name) => directory.join(name),
            None => path.to_path_buf(),
        }
    });
    if cfg!(any(windows, target_os = "macos")) {
        PathBuf::from(full.to_string_lossy().to_lowercase())
    } else {
        full
    }
}

/// The WAL generation start that `main_path`'s tree was created with, read from its binding
/// page: the value [`WalTree::open`] and the database opens expect. The file is opened for
/// reading under a shared lock and left unchanged; an open database holding it fails the read
/// with [`FilePageError::Busy`]. The open that follows still checks the tree, the WAL and the
/// recovery journal against each other, so this only spares the caller storing the start.
pub fn recorded_start(main_path: impl AsRef<Path>) -> Result<WalStart, WalTreeError> {
    let mut store = FilePageStore::open_shared_for_read(main_path.as_ref())?;
    let binding = store.read(PageId::new(BINDING_ID).unwrap(), PageGeneration::INITIAL)?;
    let corrupt = || {
        WalTreeError::Page(FilePageError::Storage(Error::Corruption(
            "tree file has no valid WAL binding",
        )))
    };
    let header: &[u8] = binding
        .get(..crate::wal_file::FILE_HEADER_SIZE)
        .ok_or_else(corrupt)?;
    let field = |range: std::ops::Range<usize>| -> [u8; 8] { header[range].try_into().unwrap() };
    let start = WalStart {
        identity: crate::wal::WalIdentity {
            database_id: header[8..24].try_into().unwrap(),
            epoch: u64::from_le_bytes(field(24..32)),
        },
        position: crate::wal_file::WalPosition {
            first_lsn: u64::from_le_bytes(field(32..40)),
            commit_sequence: u64::from_le_bytes(field(40..48)),
        },
    };
    // Accept the value only if encoding it gives back the stored page exactly, so magic,
    // version, zero fields and checksum are all checked by the one encoder.
    for magic in [BINDING_MAGIC, LEGACY_BINDING_MAGIC] {
        if encode_generation_header(start, magic).is_ok_and(|encoded| encoded[..] == *header) {
            return Ok(start);
        }
    }
    Err(corrupt())
}

/// The files a database keeps beside its tree file and its WAL: the tree's clean-close record,
/// the recovery journal and the alternate WAL, in that order. Any of them may be absent.
pub fn companion_paths(main_path: &Path, wal_path: &Path) -> [PathBuf; 3] {
    [
        clean_close::path_for(main_path),
        journal_path(wal_path),
        alternate_wal_path(wal_path),
    ]
}

fn alternate_wal_path(wal_path: &Path) -> PathBuf {
    let mut name = wal_path.as_os_str().to_os_string();
    name.push(".alternate");
    PathBuf::from(name)
}

fn journal_path(wal_path: &Path) -> PathBuf {
    let mut name = wal_path.as_os_str().to_os_string();
    name.push(".boundary");
    PathBuf::from(name)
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
mod crash_matrix;

#[cfg(test)]
mod one_flush;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        btree::MAX_VALUE_SIZE, file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition,
    };
    use std::{fs, io};

    fn temp_log() -> TempFile {
        let mut file = TempFile::new();
        let journal = journal_path(&file.path);
        file.track_extra(journal);
        file.track_extra(alternate_wal_path(&file.path));
        file
    }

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
    fn recorded_start_reads_the_binding_back_across_rotation() {
        let main = TempFile::new();
        let log = temp_log();
        let start = WalStart {
            identity: WalIdentity {
                database_id: *b"recorded-start-1",
                epoch: 3,
            },
            position: WalPosition {
                first_lsn: 7,
                commit_sequence: 9,
            },
        };
        let mut tree = WalTree::create(&main.path, &log.path, 32, start).unwrap();
        // The open tree holds its file exclusively.
        assert!(matches!(
            recorded_start(&main.path),
            Err(WalTreeError::Page(FilePageError::Busy))
        ));
        tree.insert(7, b"key", b"value").unwrap();
        tree.checkpoint().unwrap();
        tree.rotate_wal().unwrap().unwrap();
        drop(tree);
        let before = fs::read(&main.path).unwrap();
        assert_eq!(recorded_start(&main.path).unwrap(), start);
        assert_eq!(
            fs::read(&main.path).unwrap(),
            before,
            "the read changes nothing"
        );
        // The start read back opens the tree after the rotation.
        let tree = WalTree::open(
            &main.path,
            &log.path,
            32,
            recorded_start(&main.path).unwrap(),
        )
        .unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"value".as_slice())
        );
        drop(tree);

        // One flipped byte in the binding page is refused, not misread.
        let mut damaged = before.clone();
        damaged[100] ^= 1;
        fs::write(&main.path, &damaged).unwrap();
        assert!(recorded_start(&main.path).is_err());
        // So is a file too short to hold one.
        fs::write(&main.path, &before[..100]).unwrap();
        assert!(recorded_start(&main.path).is_err());
        assert!(recorded_start(main.path.with_extension("missing")).is_err());
    }

    #[test]
    fn ordered_inserts_pack_leaves_and_keep_recovery_compatible() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 64, START).unwrap();
        let value = [1; 64];
        for first in (0..1800u32).step_by(100) {
            let keys: Vec<_> = (first..first + 100).map(u32::to_be_bytes).collect();
            let mutations: Vec<_> = keys
                .iter()
                .map(|key| WalMutation::Insert { key, value: &value })
                .collect();
            tree.write_batch(u64::from(first / 100 + 1), &mutations)
                .unwrap();
        }
        let shape = tree.validate().unwrap();
        assert_eq!(shape.entries, 1800);
        assert!(shape.leaf_pages <= 20, "{shape:?}");
        tree.checkpoint().unwrap();
        drop(tree);
        let tree = WalTree::open(&main.path, &log.path, 64, START).unwrap();
        assert_eq!(tree.validate().unwrap(), shape);
        for (key, entry) in
            (0..1800u32).zip(tree.range(Bound::Unbounded, Bound::Unbounded).unwrap())
        {
            assert_eq!(entry.unwrap(), (key.to_be_bytes().to_vec(), value.to_vec()));
        }
    }

    #[test]
    fn identical_upsert_does_not_advance_commit_sequence() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        let position = tree.wal.next_position();
        assert_eq!(
            tree.insert(2, b"key", b"value").unwrap(),
            Some(b"value".to_vec())
        );
        assert_eq!(tree.wal.next_position(), position);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"value".as_slice())
        );
    }

    #[test]
    fn borrowed_reads_follow_publication_and_snapshot_visibility() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 32, START).unwrap();
        for key in 0..12u8 {
            tree.insert(u64::from(key) + 1, &[key], &[key; MAX_VALUE_SIZE])
                .unwrap();
        }
        let snapshot = tree.read_snapshot(12).unwrap();
        assert_eq!(tree.with_value(&[4], |value| value[0]).unwrap(), Some(4));
        assert_eq!(tree.with_value(&[99], |_| ()).unwrap(), None);
        assert!(tree.read_cache_stats().hits > 0);
        let removed = tree.delete(13, &[4]).unwrap().unwrap();
        assert_eq!(snapshot.get(&[4]), Some(removed.as_slice()));
        assert!(tree.get(&[4]).unwrap().is_none());
        tree.insert(14, &[4], b"replacement").unwrap();
        assert_eq!(tree.with_value(&[4], <[u8]>::len).unwrap(), Some(11));
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let mut cursor = tree
                        .scan(Bound::Excluded(&[2]), Bound::Included(&[7]))
                        .unwrap();
                    for expected in 3..=7 {
                        let (key, value) = cursor.next_entry().unwrap().unwrap();
                        assert_eq!(key, &[expected]);
                        if expected == 4 {
                            assert_eq!(value, b"replacement");
                        }
                    }
                    assert!(cursor.next_entry().unwrap().is_none());
                });
            }
        });
        tree.rotate_wal().unwrap();
        drop(tree);
        let tree = WalTree::open(&main.path, &log.path, 32, START).unwrap();
        assert_eq!(tree.with_value(&[4], <[u8]>::len).unwrap(), Some(11));
    }

    #[test]
    fn snapshot_revision_survives_no_op_checkpoint_rotation_and_reopen() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        tree.insert(1, b"key", b"original").unwrap();
        let revision = tree.read_snapshot(1).unwrap().revision();
        assert_eq!(tree.delete(2, b"absent").unwrap(), None);
        tree.checkpoint().unwrap().unwrap();
        tree.rotate_wal().unwrap().unwrap();
        drop(tree);

        let mut tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(
            tree.write_transaction_at(2, revision, |tx| {
                tx.insert(b"key", b"replacement")?;
                Ok(Some(()))
            })
            .unwrap(),
            Some(())
        );
        let current = tree.read_snapshot(1).unwrap().revision();
        assert_ne!(current, revision);
        assert!(matches!(
            tree.write_transaction_at::<()>(3, revision, |_| panic!("stale snapshot ran callback")),
            Err(WalTreeError::SnapshotConflict)
        ));
        assert_eq!(tree.read_snapshot(1).unwrap().revision(), current);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"replacement".as_slice())
        );
    }

    #[test]
    fn snapshot_revision_rejects_another_database_and_respects_recovery_required() {
        let main = TempFile::new();
        let log = temp_log();
        let tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let revision = tree.read_snapshot(0).unwrap().revision();

        let other_main = TempFile::new();
        let other_log = temp_log();
        let other_start = WalStart {
            identity: WalIdentity {
                database_id: [9; 16],
                ..START.identity
            },
            ..START
        };
        let mut other = WalTree::create(&other_main.path, &other_log.path, 8, other_start).unwrap();
        assert!(matches!(
            other.write_transaction_at::<()>(1, revision, |_| panic!(
                "foreign snapshot ran callback"
            )),
            Err(WalTreeError::SnapshotConflict)
        ));

        other.pager.require_reopen();
        assert!(matches!(
            other.write_transaction_at::<()>(1, revision, |_| panic!("poisoned tree ran callback")),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
    }

    #[test]
    fn snapshot_revision_keeps_final_commit_readable_when_sequence_is_exhausted() {
        let main = TempFile::new();
        let log = temp_log();
        let start = WalStart {
            position: WalPosition {
                commit_sequence: u64::MAX,
                ..START.position
            },
            ..START
        };
        let mut tree = WalTree::create(&main.path, &log.path, 8, start).unwrap();
        let empty = tree.read_snapshot(0).unwrap().revision();
        tree.insert(1, b"key", b"last").unwrap();
        assert!(tree.wal.next_position().is_none());
        let last = tree.read_snapshot(1).unwrap();
        assert_ne!(last.revision(), empty);
        assert_eq!(last.get(b"key"), Some(b"last".as_slice()));
        drop(tree);

        let mut tree = WalTree::open(&main.path, &log.path, 8, start).unwrap();
        assert_eq!(tree.read_snapshot(1).unwrap().revision(), last.revision());
        assert!(matches!(
            tree.write_transaction_at::<()>(2, empty, |_| panic!(
                "pre-commit snapshot ran callback"
            )),
            Err(WalTreeError::SnapshotConflict)
        ));
    }

    #[test]
    fn read_snapshot_survives_later_commits_page_reuse_and_rotation() {
        use Bound::{Excluded, Included, Unbounded};

        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for (id, key) in [(1, b"a"), (2, b"b"), (3, b"c"), (4, b"d")] {
            tree.insert(id, key, &value).unwrap();
        }
        assert_eq!(tree.validate().unwrap().height, 2);
        let snapshot = tree.read_snapshot(4).unwrap();
        let slots = tree.pager.physical_slots();

        tree.delete(5, b"d").unwrap();
        assert_eq!(tree.validate().unwrap().height, 1);
        tree.insert(6, b"e", &value).unwrap();
        assert_eq!(tree.validate().unwrap().height, 2);
        assert_eq!(tree.pager.physical_slots(), slots);
        tree.insert(7, b"a", b"updated").unwrap();
        tree.rotate_wal().unwrap().unwrap();
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        let current = tree.read_snapshot(4).unwrap();
        assert_eq!(current.get(b"a"), Some(b"updated".as_slice()));
        assert_eq!(current.get(b"d"), None);
        assert_eq!(current.get(b"e"), Some(value.as_slice()));

        assert_eq!(snapshot.get(b"a"), Some(value.as_slice()));
        assert_eq!(snapshot.get(b"d"), Some(value.as_slice()));
        assert_eq!(snapshot.get(b"e"), None);
        assert_eq!(snapshot.range(Unbounded, Unbounded).len(), 4);
        assert_eq!(
            snapshot
                .range(Excluded(b"a"), Included(b"c"))
                .map(|(key, _)| key)
                .collect::<Vec<_>>(),
            [b"b", b"c"]
        );
        assert_eq!(snapshot.range(Included(b"b"), Included(b"b")).len(), 1);
        assert_eq!(snapshot.range(Included(b"b"), Excluded(b"b")).len(), 0);
        assert_eq!(snapshot.range(Included(b"d"), Included(b"a")).len(), 0);
    }

    #[test]
    fn read_snapshot_respects_entry_limit_and_refuses_a_poisoned_tree() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(
            tree.read_snapshot(0)
                .unwrap()
                .range(Bound::Unbounded, Bound::Unbounded)
                .len(),
            0
        );

        tree.insert(1, b"", b"first").unwrap();
        tree.insert(2, b"\xff", b"second").unwrap();
        assert!(matches!(
            tree.read_snapshot(1),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::LimitExceeded
            )))
        ));
        let snapshot = tree.read_snapshot(2).unwrap();

        tree.pager.require_reopen();
        assert!(matches!(
            tree.read_snapshot(2),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        assert_eq!(snapshot.get(b""), Some(b"first".as_slice()));
        assert_eq!(snapshot.get(b"\xff"), Some(b"second".as_slice()));
    }

    #[test]
    fn savepoint_discards_a_split_and_keeps_released_changes_in_one_commit() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        let position = tree.wal.next_position().unwrap();

        tree.write_transaction(1, |tx| {
            for key in [b"a", b"b", b"c"] {
                tx.insert(key, &value)?;
            }
            assert_eq!(
                tx.with_savepoint::<()>(|branch| {
                    branch.insert(b"d", &value)?;
                    assert_eq!(branch.get(b"d")?.as_deref(), Some(value.as_slice()));
                    Ok(None)
                })?,
                None
            );
            assert_eq!(tx.get(b"d")?, None);
            assert_eq!(
                tx.with_savepoint(|branch| {
                    assert_eq!(branch.get(b"a")?.as_deref(), Some(value.as_slice()));
                    branch.insert(b"b", b"kept")?;
                    Ok(Some(17))
                })?,
                Some(17)
            );
            assert_eq!(tx.get(b"b")?.as_deref(), Some(b"kept".as_slice()));
            Ok(Some(()))
        })
        .unwrap();
        assert_eq!(
            tree.wal.next_position().unwrap().commit_sequence,
            position.commit_sequence + 1
        );
        assert_eq!(tree.pager.physical_slots(), ROOT_ID);
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.get(b"d").unwrap(), None);
        assert_eq!(tree.get(b"b").unwrap().as_deref(), Some(b"kept".as_slice()));
        assert_eq!(tree.validate().unwrap().entries, 3);
    }

    #[test]
    fn savepoint_discards_reuse_and_poison_from_a_failed_branch() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [8; MAX_VALUE_SIZE];
        for (id, key) in [(1, b"a"), (2, b"b"), (3, b"c"), (4, b"d")] {
            tree.insert(id, key, &value).unwrap();
        }
        let slots = tree.pager.physical_slots();

        tree.write_transaction(5, |tx| {
            let failed = tx.with_savepoint(|branch| {
                branch.delete(b"d")?;
                branch.insert(b"e", &value)?;
                assert!(branch.insert(b"bad", &[0; MAX_VALUE_SIZE + 1]).is_err());
                Ok(Some(()))
            });
            assert!(matches!(
                failed,
                Err(WalTreeError::Page(FilePageError::StageFailed))
            ));
            assert_eq!(tx.get(b"d")?.as_deref(), Some(value.as_slice()));
            assert_eq!(tx.get(b"e")?, None);
            tx.delete(b"d")?;
            tx.insert(b"f", &value)?;
            Ok(Some(()))
        })
        .unwrap();

        assert_eq!(tree.pager.physical_slots(), slots);
        drop(tree);
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.get(b"d").unwrap(), None);
        assert_eq!(tree.get(b"e").unwrap(), None);
        assert_eq!(tree.get(b"f").unwrap().as_deref(), Some(value.as_slice()));
        assert_eq!(tree.validate().unwrap().entries, 4);
    }

    #[test]
    fn savepoint_cannot_nest_and_discards_a_panicking_callback() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.write_transaction(1, |tx| {
            tx.insert(b"outer", b"kept")?;
            let mut wrote_in_branch = false;
            let panic = catch_unwind(AssertUnwindSafe(|| {
                tx.with_savepoint::<()>(|branch| {
                    assert!(matches!(
                        branch.with_savepoint::<()>(|_| panic!("nested callback ran")),
                        Err(WalTreeError::NestedSavepoint)
                    ));
                    branch.insert(b"inner", b"discarded")?;
                    wrote_in_branch = true;
                    panic!("injected callback panic");
                })
            }));
            assert!(wrote_in_branch);
            assert!(panic.is_err());
            assert_eq!(tx.get(b"inner")?, None);
            assert_eq!(tx.with_savepoint::<()>(|_| Ok(None))?, None);
            Ok(Some(()))
        })
        .unwrap();
        assert_eq!(
            tree.get(b"outer").unwrap().as_deref(),
            Some(b"kept".as_slice())
        );
        assert_eq!(tree.get(b"inner").unwrap(), None);
    }

    #[test]
    fn write_transaction_can_read_staged_changes_before_committing() {
        use Bound::{Included, Unbounded};

        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        tree.insert(1, b"a", b"old").unwrap();
        tree.insert(2, b"c", b"untouched").unwrap();
        let position = tree.wal.next_position().unwrap();

        let result = tree
            .write_transaction(3, |tx| {
                assert_eq!(tx.get(b"a")?.as_deref(), Some(b"old".as_slice()));
                tx.delete(b"a")?;
                tx.insert(b"b", b"staged")?;
                assert_eq!(tx.get(b"a")?, None);

                let rows = tx
                    .range(Included(b"a"), Unbounded)?
                    .collect::<Result<Vec<_>, _>>()?;
                assert_eq!(
                    rows,
                    [
                        (b"b".to_vec(), b"staged".to_vec()),
                        (b"c".to_vec(), b"untouched".to_vec()),
                    ]
                );
                tx.insert(b"b", b"committed")?;
                Ok(Some(rows.len()))
            })
            .unwrap();
        assert_eq!(result, Some(2));
        assert_eq!(
            tree.wal.next_position().unwrap().commit_sequence,
            position.commit_sequence + 1
        );
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.get(b"a").unwrap(), None);
        assert_eq!(
            tree.get(b"b").unwrap().as_deref(),
            Some(b"committed".as_slice())
        );
        assert_eq!(tree.validate().unwrap().entries, 2);
    }

    #[test]
    fn write_transaction_rollback_discards_staged_changes() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        tree.insert(1, b"key", b"original").unwrap();
        let previous = tree.wal.next_position();

        let result: Option<()> = tree
            .write_transaction(2, |tx| {
                tx.insert(b"key", b"temporary")?;
                assert_eq!(tx.get(b"key")?.as_deref(), Some(b"temporary".as_slice()));
                Ok(None)
            })
            .unwrap();
        assert_eq!(result, None);
        let rejected: Result<Option<()>, _> = tree.write_transaction(2, |tx| {
            tx.delete(b"key")?;
            Err(WalTreeError::Page(FilePageError::Io(io::Error::other(
                "callback rejected the change",
            ))))
        });
        assert!(matches!(
            rejected,
            Err(WalTreeError::Page(FilePageError::Io(_)))
        ));
        assert_eq!(tree.wal.next_position(), previous);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"original".as_slice())
        );
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"original".as_slice())
        );
    }

    #[test]
    fn write_transaction_cannot_commit_after_a_caught_mutation_error() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let previous = tree.wal.next_position();

        let result = tree.write_transaction(1, |tx| {
            tx.insert(b"first", b"staged")?;
            assert!(tx.insert(b"second", &[0; MAX_VALUE_SIZE + 1]).is_err());
            Ok(Some(()))
        });
        assert!(matches!(
            result,
            Err(WalTreeError::Page(FilePageError::StageFailed))
        ));
        assert_eq!(tree.wal.next_position(), previous);
        assert_eq!(tree.get(b"first").unwrap(), None);

        tree.insert(1, b"next", b"committed").unwrap();
        assert_eq!(tree.validate().unwrap().entries, 1);
    }

    #[test]
    fn batch_sync_profile_reports_published_commits_and_resets_for_no_op() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let mut timings = WalCommitSyncTimings::default();

        let previous = tree
            .write_batch_profiled(
                1,
                &[
                    WalMutation::Insert {
                        key: b"a",
                        value: b"first",
                    },
                    WalMutation::Insert {
                        key: b"b",
                        value: b"second",
                    },
                ],
                &mut timings,
            )
            .unwrap();
        assert_eq!(previous, [None, None]);
        assert!(timings.wal.is_some());
        assert!(timings.journal.is_some());
        // Acknowledgment needs the synced WAL and boundary. The tree file
        // itself is flushed when checkpointed.
        assert_eq!(timings.tree, None);

        assert!(
            tree.write_batch_profiled(2, &[], &mut timings)
                .unwrap()
                .is_empty()
        );
        assert_eq!(timings, WalCommitSyncTimings::default());
        assert_eq!(tree.checkpoint().unwrap().unwrap().commit_sequence, 1);
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(
            tree.get(b"a").unwrap().as_deref(),
            Some(b"first".as_slice())
        );
        assert_eq!(
            tree.get(b"b").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
    }

    #[test]
    fn write_batch_commits_in_order_and_replays_a_split_as_one_commit() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let value = [9; MAX_VALUE_SIZE];
        tree.insert(1, b"a", &value).unwrap();
        tree.checkpoint().unwrap().unwrap();
        drop(tree);
        let before = fs::read(&main.path).unwrap();
        let mut tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        let position = tree.wal.next_position().unwrap();

        let previous = tree
            .write_batch(
                2,
                &[
                    WalMutation::Insert {
                        key: b"b",
                        value: b"short",
                    },
                    WalMutation::Insert {
                        key: b"b",
                        value: &value,
                    },
                    WalMutation::Delete { key: b"a" },
                    WalMutation::Insert {
                        key: b"c",
                        value: &value,
                    },
                    WalMutation::Insert {
                        key: b"d",
                        value: &value,
                    },
                    WalMutation::Insert {
                        key: b"e",
                        value: &value,
                    },
                ],
            )
            .unwrap();
        assert_eq!(
            previous,
            [
                None,
                Some(b"short".to_vec()),
                Some(value.to_vec()),
                None,
                None,
                None
            ]
        );
        let next = tree.wal.next_position().unwrap();
        assert_eq!(next.commit_sequence, position.commit_sequence + 1);
        assert_eq!(tree.validate().unwrap().height, 2);
        drop(tree);

        // The batch reached the WAL and journal while the main file still
        // held the pre-batch tree. Normal open must redo the entire split.
        fs::write(&main.path, before).unwrap();
        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.wal.next_position(), Some(next));
        assert_eq!(tree.get(b"a").unwrap(), None);
        for key in [b"b", b"c", b"d", b"e"] {
            assert_eq!(tree.get(key).unwrap().as_deref(), Some(value.as_slice()));
        }
        assert_eq!(tree.validate().unwrap().entries, 4);
    }

    #[test]
    fn write_batch_discards_a_staged_split_when_a_later_operation_fails() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let value = [8; MAX_VALUE_SIZE];
        for (id, key) in [(1, b"a"), (2, b"b"), (3, b"c")] {
            tree.insert(id, key, &value).unwrap();
        }
        let journal = journal_path(&log.path);
        let paths = [&main.path, &log.path, &journal];
        drop(tree);
        let before = paths.map(|path| fs::read(path).unwrap());
        let mut tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        let next = tree.wal.next_position();

        let invalid = [0; MAX_VALUE_SIZE + 1];
        assert!(
            tree.write_batch(
                4,
                &[
                    WalMutation::Insert {
                        key: b"d",
                        value: &value
                    },
                    WalMutation::Insert {
                        key: b"e",
                        value: &invalid
                    },
                ],
            )
            .is_err()
        );
        assert_eq!(tree.wal.next_position(), next);
        assert_eq!(tree.get(b"d").unwrap(), None);
        assert_eq!(tree.validate().unwrap().height, 1);
        drop(tree);
        assert_eq!(paths.map(|path| fs::read(path).unwrap()), before);

        let mut tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        tree.insert(4, b"d", &value).unwrap();
        assert_eq!(tree.validate().unwrap().height, 2);
    }

    #[test]
    fn write_batch_without_page_changes_does_not_advance_the_wal() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        let next = tree.wal.next_position();

        assert!(tree.write_batch(1, &[]).unwrap().is_empty());
        assert_eq!(
            tree.write_batch(1, &[WalMutation::Delete { key: b"absent" }])
                .unwrap(),
            [None]
        );
        assert!(tree.write_batch(0, &[]).is_err());
        assert_eq!(tree.wal.next_position(), next);
        assert!(tree.checkpoint().unwrap().is_none());
    }

    #[test]
    fn rotation_reclaims_the_retired_log_and_preserves_the_tree() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.rotate_wal().unwrap(), None);
        let value = [7; MAX_VALUE_SIZE];
        for index in 0..4 {
            tree.insert(u64::from(index) + 1, &[index], &value).unwrap();
        }
        let next = tree.wal.next_position().unwrap();
        let successor = tree.rotate_wal().unwrap().unwrap();
        assert_eq!(successor.position, next);
        assert_eq!(successor.identity.epoch, START.identity.epoch + 1);
        drop(tree);

        assert_eq!(fs::metadata(&log.path).unwrap().len(), 0);
        let mut tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.validate().unwrap().height, 2);
        assert_eq!(tree.get(&[3]).unwrap().as_deref(), Some(&value[..]));
        assert_eq!(tree.wal.next_position(), Some(next));
        tree.delete(5, &[3]).unwrap();
        let second = tree.rotate_wal().unwrap().unwrap();
        assert_eq!(second.identity.epoch, START.identity.epoch + 2);
        drop(tree);

        let tree = WalTree::open(&main.path, &log.path, 8, START).unwrap();
        assert_eq!(tree.get(&[3]).unwrap(), None);
        assert_eq!(tree.validate().unwrap().entries, 3);
        assert_eq!(tree.wal.next_position(), Some(second.position));
    }

    #[test]
    fn interruption_at_either_side_of_rotation_reopens_the_selected_wal() {
        for activated in [false, true] {
            let main = TempFile::new();
            let log = temp_log();
            let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
            tree.insert(1, b"key", b"previous").unwrap();
            let checkpoint = tree.checkpoint().unwrap().unwrap();
            let start = WalStart {
                identity: WalIdentity {
                    epoch: START.identity.epoch + 1,
                    ..START.identity
                },
                position: tree.wal.next_position().unwrap(),
            };
            WalFile::prepare_successor(tree.standby.as_mut().unwrap(), start, None).unwrap();
            if activated {
                tree.journal
                    .activate(ActiveGeneration {
                        start,
                        base_slots: checkpoint.page_count,
                        salt: None,
                    })
                    .unwrap();
            }
            // Model a crash before either activation or retirement. The old
            // WAL is intact even when the successor has already been selected.
            drop(tree);
            assert!(fs::metadata(&log.path).unwrap().len() > 0);

            let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
            let selected = tree.journal.active_generation().unwrap();
            assert_eq!(selected.start, if activated { start } else { START });
            assert_eq!(
                tree.get(b"key").unwrap().as_deref(),
                Some(b"previous".as_slice())
            );
            assert_eq!(tree.wal.next_position(), Some(start.position));
            tree.insert(2, b"key", b"next").unwrap();
            drop(tree);
            let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
            assert_eq!(
                tree.get(b"key").unwrap().as_deref(),
                Some(b"next".as_slice())
            );
        }
    }

    #[test]
    fn one_wal_trees_can_continue_writing() {
        let main = TempFile::new();
        let log = temp_log();
        let mut pager = FilePager::create(&main.path, 5).unwrap();
        pager
            .allocate(&encode_generation_header(START, LEGACY_BINDING_MAGIC).unwrap())
            .unwrap();
        BTree::create(&mut pager).unwrap();
        pager.sync().unwrap();
        drop(pager);
        drop(RecoveryJournal::create(journal_path(&log.path), START).unwrap());
        drop(WalFile::create(&log.path, START).unwrap());

        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        assert!(matches!(
            tree.rotate_wal(),
            Err(WalTreeError::RotationUnavailable)
        ));
        drop(tree);
        assert!(!alternate_wal_path(&log.path).exists());
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"value".as_slice())
        );
    }

    #[test]
    fn retry_rotation_finishes_interrupted_retirement_without_another_commit() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        let checkpoint = tree.checkpoint().unwrap().unwrap();
        let successor = WalStart {
            identity: WalIdentity {
                epoch: START.identity.epoch + 1,
                ..START.identity
            },
            position: tree.wal.next_position().unwrap(),
        };
        WalFile::prepare_successor(tree.standby.as_mut().unwrap(), successor, None).unwrap();
        tree.journal
            .activate(ActiveGeneration {
                start: successor,
                base_slots: checkpoint.page_count,
                salt: None,
            })
            .unwrap();
        drop(tree);
        assert!(fs::metadata(&log.path).unwrap().len() > 0);

        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.rotate_wal().unwrap(), None);
        assert_eq!(tree.journal.active_generation().unwrap().start, successor);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"value".as_slice())
        );
        drop(tree);
        assert_eq!(fs::metadata(&log.path).unwrap().len(), 0);
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.wal.next_position(), Some(successor.position));
    }

    #[test]
    fn empty_successor_requires_every_slot_of_its_checkpointed_base() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 8, START).unwrap();
        for index in 0..4 {
            tree.insert(u64::from(index) + 1, &[index], &[7; MAX_VALUE_SIZE])
                .unwrap();
        }
        tree.rotate_wal().unwrap().unwrap();
        drop(tree);

        let file = fs::OpenOptions::new().write(true).open(&main.path).unwrap();
        file.set_len(2 * crate::format::PAGE_SIZE as u64).unwrap();
        drop(file);
        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 8, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption(_)
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn tail_repair_keeps_complete_batches_beyond_the_journal() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"first").unwrap();
        tree.checkpoint().unwrap();
        let failed = tree.commit_with(
            2,
            |tree, stage| tree.insert(stage, b"key", b"second"),
            WalFile::append_with_boundary,
            |_, _| {
                Err(FilePageError::Io(io::Error::other(
                    "injected journal failure",
                )))
            },
            |_, _| panic!("publication ran after a journal failure"),
        );
        assert!(matches!(
            failed,
            Err(WalTreeError::BoundaryUpdateFailed { .. })
        ));
        drop(tree);

        let complete = fs::read(&log.path).unwrap();
        let mut torn = complete.clone();
        torn.extend_from_slice(b"PNW");
        fs::write(&log.path, &torn).unwrap();
        assert!(matches!(
            WalTree::open_strict(&main.path, &log.path, 4, START),
            Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
        ));
        assert_eq!(fs::read(&log.path).unwrap(), torn);

        let tree = WalTree::open_repairing_tail(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
        assert_eq!(tree.journal.current().unwrap().unwrap().commit_sequence, 2);
        drop(tree);
        assert_eq!(fs::read(&log.path).unwrap(), complete);

        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        tree.insert(3, b"key", b"third").unwrap();
    }

    #[test]
    fn repair_refuses_an_incomplete_acknowledged_commit() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        drop(tree);

        let mut severed = fs::read(&log.path).unwrap();
        severed.pop();
        fs::write(&log.path, &severed).unwrap();
        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open_repairing_tail(&main.path, &log.path, 4, START),
            Err(WalTreeError::Wal(WalFileError::Format(Error::Corruption(
                "WAL does not contain the recorded recovery boundary"
            ))))
        ));
        assert_eq!(fs::read(&log.path).unwrap(), severed);
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn repair_keeps_the_log_when_the_tree_extent_cannot_be_recovered() {
        use std::io::Write;

        let main = TempFile::new();
        let log = temp_log();
        drop(WalTree::create(&main.path, &log.path, 4, START).unwrap());
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&main.path)
            .unwrap();
        file.write_all(b"unlogged tree bytes").unwrap();
        drop(file);
        let mut file = fs::OpenOptions::new().append(true).open(&log.path).unwrap();
        file.write_all(b"PNW").unwrap();
        drop(file);
        let main_before = fs::read(&main.path).unwrap();
        let log_before = fs::read(&log.path).unwrap();

        assert!(matches!(
            WalTree::open_repairing_tail(&main.path, &log.path, 4, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("WAL does not cover tree file extent")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), main_before);
        assert_eq!(fs::read(&log.path).unwrap(), log_before);
    }

    #[test]
    fn tree_open_rejects_rollback_to_an_older_complete_log() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"first").unwrap();
        drop(tree);
        let older_log = fs::read(&log.path).unwrap();

        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        tree.insert(2, b"key", b"second").unwrap();
        drop(tree);
        let newer_log = fs::read(&log.path).unwrap();
        let main_before = fs::read(&main.path).unwrap();

        fs::write(&log.path, &older_log).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Wal(WalFileError::Format(Error::Corruption(
                "WAL does not contain the recorded recovery boundary"
            ))))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), main_before);
        fs::write(&log.path, &newer_log).unwrap();
        let tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
    }

    #[test]
    fn committed_splits_and_reclaims_reopen_after_clean_close() {
        let main = TempFile::new();
        let log = temp_log();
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
        let log = temp_log();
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
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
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
        let log = temp_log();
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
        let log = temp_log();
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
        let log = temp_log();
        let value = [7; MAX_VALUE_SIZE];
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let error = tree.commit_with(
            4,
            |tree, stage| tree.insert(stage, &[3], &value),
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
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
        let log = temp_log();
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
            WalTree::open_strict(&main.path, &log.path, 4, START),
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
        let log = temp_log();
        drop(BTree::create_file(&main.path, 4).unwrap());
        drop(WalFile::create(&log.path, START).unwrap());
        let before = fs::read(&main.path).unwrap();
        assert!(WalTree::open(&main.path, &log.path, 4, START).is_err());
        assert_eq!(fs::read(&main.path).unwrap(), before);

        let main = TempFile::new();
        let log = temp_log();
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
        let log = temp_log();
        let other_main = TempFile::new();
        let other_log = temp_log();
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
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let error = tree.commit_with(
            1,
            |tree, staged| tree.insert(staged, b"key", b"value"),
            |_, _, _| {
                Err(WalFileError::CommitUnknown(io::Error::other(
                    "injected WAL sync failure",
                )))
            },
            |_, _| panic!("journal update ran before confirmed WAL sync"),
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
    fn journal_update_failure_defers_publication_to_recovery() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"first").unwrap();
        drop(tree);
        let before = fs::read(&main.path).unwrap();

        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        let revision = tree.read_snapshot(1).unwrap().revision();
        let error = tree.commit_with(
            2,
            |tree, stage| tree.insert(stage, b"key", b"second"),
            WalFile::append_with_boundary,
            |_, _| {
                Err(FilePageError::Io(io::Error::other(
                    "injected journal failure",
                )))
            },
            |_, _| panic!("publication ran before confirmed journal sync"),
        );
        assert!(matches!(
            error,
            Err(WalTreeError::BoundaryUpdateFailed { commit, .. }) if commit.commit_sequence == 2
        ));
        assert!(matches!(
            tree.get(b"key"),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        drop(tree);
        assert_eq!(fs::read(&main.path).unwrap(), before);

        let journal = RecoveryJournal::open(journal_path(&log.path), START).unwrap();
        assert_eq!(journal.current().unwrap().unwrap().commit_sequence, 1);
        drop(journal);
        let mut tree = WalTree::open(&main.path, &log.path, 4, START).unwrap();
        assert_eq!(tree.journal.current().unwrap().unwrap().commit_sequence, 2);
        assert!(matches!(
            tree.write_transaction_at::<()>(3, revision, |_| panic!(
                "recovered commit was ignored"
            )),
            Err(WalTreeError::SnapshotConflict)
        ));
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
    }

    #[test]
    fn missing_journal_and_old_bindings_fail_without_modifying_main() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        drop(tree);
        let before = fs::read(&main.path).unwrap();
        fs::remove_file(journal_path(&log.path)).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Journal(FilePageError::Io(error))) if error.kind() == io::ErrorKind::NotFound
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);

        let main = TempFile::new();
        let log = temp_log();
        let mut pager = FilePager::create(&main.path, 5).unwrap();
        pager
            .allocate(&encode_generation_header(START, b"PNWT").unwrap())
            .unwrap();
        BTree::create(&mut pager).unwrap();
        pager.sync().unwrap();
        drop(pager);
        drop(WalFile::create(&log.path, START).unwrap());
        let before = fs::read(&main.path).unwrap();
        assert!(matches!(
            WalTree::open(&main.path, &log.path, 4, START),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::Corruption("tree and WAL binding mismatch")
            )))
        ));
        assert_eq!(fs::read(&main.path).unwrap(), before);
    }

    #[test]
    fn failed_staging_leaves_the_log_and_tree_usable() {
        let main = TempFile::new();
        let log = temp_log();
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
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let root = tree.tree.root();
        let error = tree.commit_with(
            4,
            |tree, staged| tree.insert(staged, &[3], &value),
            WalFile::append_with_boundary,
            RecoveryJournal::advance,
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

    /// The standby log name holds another file: the open refuses, before any rotation can
    /// write over it, and the file is unchanged.
    #[test]
    fn a_standby_log_that_is_another_file_is_refused() {
        const VICTIM: &[u8] = b"a file that is not part of the database";
        let mut cases = vec!["copy"];
        if cfg!(unix) {
            cases.extend(["hard link", "symbolic link"]);
        }
        for case in cases {
            let main = TempFile::new();
            let mut log = temp_log();
            let alternate = alternate_wal_path(&log.path);
            let victim = log.path.with_file_name("victim");
            log.track_extra(victim.clone());
            let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
            tree.insert(1, b"key", b"value").unwrap();
            drop(tree);
            fs::write(&victim, VICTIM).unwrap();
            fs::remove_file(&alternate).unwrap();
            match case {
                "copy" => drop(fs::copy(&victim, &alternate).unwrap()),
                "hard link" => fs::hard_link(&victim, &alternate).unwrap(),
                _ => {
                    #[cfg(unix)]
                    std::os::unix::fs::symlink(&victim, &alternate).unwrap();
                }
            }
            if let Ok(mut tree) = WalTree::open(&main.path, &log.path, 16, START) {
                tree.insert(2, b"key", b"other").unwrap();
                tree.checkpoint().unwrap();
                let rotated = tree.rotate_wal();
                drop(tree);
                panic!(
                    "{case}: opened, rotation {rotated:?}, file now {:?}",
                    fs::read(&victim)
                );
            }
            assert_eq!(fs::read(&victim).unwrap(), VICTIM, "{case}");
        }
    }

    /// An empty standby log is replaced by a new file when the database opens, so it is never
    /// a link to a file outside the database. Where the platform reports other names, a link
    /// is refused before that.
    #[test]
    fn an_empty_standby_log_is_made_again_on_open() {
        let main = TempFile::new();
        let mut log = temp_log();
        let alternate = alternate_wal_path(&log.path);
        let victim = log.path.with_file_name("victim");
        log.track_extra(victim.clone());
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        drop(tree);
        // A plain empty standby log: the open makes it again.
        fs::write(&alternate, b"").unwrap();
        let marker = fs::OpenOptions::new().read(true).open(&alternate).unwrap();
        let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let now = fs::metadata(&alternate).unwrap();
            let before = marker.metadata().unwrap();
            assert_ne!((now.dev(), now.ino()), (before.dev(), before.ino()));
        }
        drop(marker);
        tree.insert(2, b"key", b"newer").unwrap();
        tree.checkpoint().unwrap();
        assert!(tree.rotate_wal().unwrap().is_some());
        drop(tree);
        // A hard link to an empty file outside the database: the file stays empty.
        let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        drop(tree);
        fs::write(&victim, b"").unwrap();
        fs::remove_file(&log.path).unwrap();
        fs::hard_link(&victim, &log.path).unwrap();
        if let Ok(mut tree) = WalTree::open(&main.path, &log.path, 16, START) {
            tree.insert(3, b"key", b"third").unwrap();
            tree.checkpoint().unwrap();
            assert!(tree.rotate_wal().unwrap().is_some());
            tree.insert(4, b"key", b"fourth").unwrap();
        }
        assert_eq!(fs::read(&victim).unwrap(), b"");
    }

    /// A standby log that a rotation cut short, or a fresh one, still opens.
    #[test]
    fn a_standby_log_cut_inside_its_header_opens() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        tree.checkpoint().unwrap();
        tree.rotate_wal().unwrap().unwrap();
        tree.insert(2, b"key", b"newer").unwrap();
        drop(tree);
        // After one rotation the first log is the standby. Keep a prefix of its header.
        for keep in [0, 3, 7, 20] {
            let file = fs::OpenOptions::new().write(true).open(&log.path).unwrap();
            let length = file.metadata().unwrap().len();
            file.set_len(keep.min(length)).unwrap();
            drop(file);
            let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            assert_eq!(
                tree.get(b"key").unwrap().as_deref(),
                Some(b"newer".as_slice())
            );
        }
    }

    /// A power cut during a rotation can leave the standby log's header as zeros, in place or
    /// after a prefix of it. The database opens and the next rotation writes the header again.
    #[test]
    fn a_standby_log_whose_header_is_zeros_opens() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        tree.checkpoint().unwrap();
        tree.rotate_wal().unwrap().unwrap();
        tree.insert(2, b"key", b"newer").unwrap();
        drop(tree);
        let alternate = alternate_wal_path(&log.path);
        let cases = [("zeros", 0, 4096), ("prefix", 9, 64), ("short", 0, 10)];
        for (round, (case, keep, zeros)) in cases.into_iter().enumerate() {
            // Each rotation swaps the two: after the first, the first log is the standby. The
            // active one's header has the same start.
            let (standby, active) = if round % 2 == 0 {
                (&log.path, &alternate)
            } else {
                (&alternate, &log.path)
            };
            let mut bytes = fs::read(active).unwrap()[..keep].to_vec();
            bytes.resize(keep + zeros, 0);
            fs::write(standby, &bytes).unwrap();
            let mut tree = WalTree::open(&main.path, &log.path, 16, START)
                .unwrap_or_else(|error| panic!("{case}: {error}"));
            assert_eq!(
                tree.get(b"key").unwrap().as_deref(),
                Some(b"newer".as_slice()),
                "{case}"
            );
            tree.insert(3, b"other", case.as_bytes()).unwrap();
            assert!(tree.rotate_wal().unwrap().is_some(), "{case}");
            tree.insert(4, b"key", b"newer").unwrap();
            drop(tree);
            let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            assert_eq!(
                tree.get(b"key").unwrap().as_deref(),
                Some(b"newer".as_slice()),
                "{case} after the next rotation"
            );
        }
    }

    /// The size of the header of the record at the start of `bytes`.
    fn record_header_size(bytes: &[u8]) -> usize {
        if crate::wal_v2::is_v2(&bytes[..crate::wal::HEADER_SIZE]) {
            crate::wal_v2::HEADER_SIZE
        } else {
            crate::wal::HEADER_SIZE
        }
    }

    /// Zeros from a record boundary to the end of the file, written ahead of the log or left
    /// where a file system allocated space for an append that a power cut stopped, hold no
    /// record. Both opens end the log there, cut nothing, and later appends write over them.
    #[test]
    fn a_log_that_ends_in_unwritten_space_opens() {
        for (case, zeros) in [("short", 7_usize), ("one header", 72), ("pages", 3 * 4096)] {
            let main = TempFile::new();
            let log = temp_log();
            let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
            tree.insert(1, b"a", b"first").unwrap();
            tree.insert(2, b"b", b"second").unwrap();
            drop(tree);
            let length = fs::metadata(&log.path).unwrap().len();
            let file = fs::OpenOptions::new().write(true).open(&log.path).unwrap();
            file.set_len(length + zeros as u64).unwrap();
            drop(file);
            // Zeros hold no record: the log ends where they start, and nothing is cut.
            let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            assert_eq!(
                tree.get(b"b").unwrap().as_deref(),
                Some(b"second".as_slice()),
                "{case}"
            );
            assert!(tree.open_timings().unwrap().cut_tail.is_none(), "{case}");
            assert_eq!(
                fs::metadata(&log.path).unwrap().len(),
                length + zeros as u64,
                "{case}"
            );
            // The next commit writes over them, and both opens read it.
            tree.insert(3, b"c", b"third").unwrap();
            drop(tree);
            for strict in [false, true] {
                let tree = if strict {
                    WalTree::open_strict(&main.path, &log.path, 16, START)
                } else {
                    WalTree::open(&main.path, &log.path, 16, START)
                }
                .unwrap();
                assert_eq!(
                    tree.get(b"c").unwrap().as_deref(),
                    Some(b"third".as_slice()),
                    "{case} strict {strict}"
                );
                assert!(tree.open_timings().unwrap().cut_tail.is_none());
            }
        }
    }

    /// A record whose header reached the log but whose body did not, after the last commit the
    /// journal recorded, is cut off. The same record recorded as committed is refused, and so
    /// is a body with any written byte.
    #[test]
    fn a_record_with_an_unwritten_body_after_the_last_commit_is_cut_off() {
        let main = TempFile::new();
        let log = temp_log();
        let journal = journal_path(&log.path);
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"a", b"first").unwrap();
        // The journal is read with the tree closed: Windows does not share a locked file.
        drop(tree);
        let recorded = fs::read(&journal).unwrap();
        let committed = fs::metadata(&log.path).unwrap().len();
        let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        tree.insert(2, b"b", b"second").unwrap();
        drop(tree);
        let log_bytes = fs::read(&log.path).unwrap();
        let mut bytes = log_bytes.clone();
        let body = committed as usize + record_header_size(&bytes[committed as usize..]);
        bytes[body..].fill(0);
        fs::write(&log.path, &bytes).unwrap();

        // The journal still names the first commit: the second was never acknowledged.
        fs::write(&journal, &recorded).unwrap();
        let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        assert_eq!(
            tree.get(b"a").unwrap().as_deref(),
            Some(b"first".as_slice())
        );
        assert_eq!(tree.get(b"b").unwrap(), None);
        assert_eq!(
            tree.open_timings().unwrap().cut_tail.unwrap().offset,
            committed
        );
        drop(tree);
    }

    /// A record whose body was not written is refused if the journal recorded it. If it did
    /// not, the record is the final append, never acknowledged, and is cut off however its
    /// bytes reached the device: here only its last byte did (finding 42 of the second review).
    #[test]
    fn an_unwritten_body_is_refused_when_recorded_and_cut_when_partly_written() {
        for case in ["recorded", "partly written"] {
            let main = TempFile::new();
            let log = temp_log();
            let journal = journal_path(&log.path);
            let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
            tree.insert(1, b"a", b"first").unwrap();
            drop(tree);
            let recorded = fs::read(&journal).unwrap();
            let committed = fs::metadata(&log.path).unwrap().len() as usize;
            let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            tree.insert(2, b"b", b"second").unwrap();
            drop(tree);
            let mut bytes = fs::read(&log.path).unwrap();
            let body = committed + record_header_size(&bytes[committed..]);
            bytes[body..].fill(0);
            if case == "partly written" {
                fs::write(&journal, &recorded).unwrap();
                let last = bytes.len() - 1;
                bytes[last] = 1;
            }
            fs::write(&log.path, &bytes).unwrap();
            if case == "recorded" {
                assert!(WalTree::open(&main.path, &log.path, 16, START).is_err());
                continue;
            }
            assert!(matches!(
                WalTree::open_strict(&main.path, &log.path, 16, START),
                Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
            ));
            let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            assert_eq!(
                tree.get(b"a").unwrap().as_deref(),
                Some(b"first".as_slice())
            );
            assert_eq!(tree.get(b"b").unwrap(), None);
            let cut = tree.open_timings().unwrap().cut_tail.unwrap();
            assert!(cut.torn_record);
            assert_eq!(cut.offset as usize, committed);
        }
    }

    /// Any damage to the final record after the last recorded commit is a torn append, also
    /// with bytes after it, as a growing file can be left when later sectors of an append
    /// reach the device before earlier ones. Damage to a recorded commit is still refused.
    #[test]
    fn a_damaged_final_record_after_the_recorded_commit_is_cut() {
        let main = TempFile::new();
        let log = temp_log();
        let journal = journal_path(&log.path);
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"a", b"first").unwrap();
        drop(tree);
        let recorded = fs::read(&journal).unwrap();
        let committed = fs::metadata(&log.path).unwrap().len() as usize;
        let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        tree.insert(2, b"b", &[7; 800]).unwrap();
        drop(tree);
        let good = fs::read(&log.path).unwrap();
        for (case, at) in [
            ("header", committed + 9),
            ("body", committed + 300),
            ("trailer", good.len() - 2),
        ] {
            let mut bytes = good.clone();
            bytes[at] ^= 0x5a;
            fs::write(&log.path, &bytes).unwrap();
            fs::write(&journal, &recorded).unwrap();
            let tree = WalTree::open(&main.path, &log.path, 16, START)
                .unwrap_or_else(|error| panic!("{case}: {error}"));
            assert_eq!(tree.get(b"b").unwrap(), None, "{case}");
            assert_eq!(
                tree.open_timings().unwrap().cut_tail.unwrap().offset as usize,
                committed,
                "{case}"
            );
            drop(tree);
            // The cut log takes new commits.
            let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            tree.insert(3, b"c", b"third").unwrap();
            drop(tree);
            let tree = WalTree::open_strict(&main.path, &log.path, 16, START).unwrap();
            assert_eq!(
                tree.get(b"c").unwrap().as_deref(),
                Some(b"third".as_slice())
            );
            drop(tree);
            // Damage to the recorded commit itself is refused.
            let mut bytes = fs::read(&log.path).unwrap();
            bytes[committed - 20] ^= 0x5a;
            fs::write(&log.path, &bytes).unwrap();
            assert!(
                WalTree::open(&main.path, &log.path, 16, START).is_err(),
                "{case}"
            );
            fs::write(&log.path, &good).unwrap();
        }
        // A damaged record with another one after it is no torn append: refused, even past the
        // recorded commit.
        fs::write(&journal, &recorded).unwrap();
        let mut tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        tree.insert(4, b"d", b"fourth").unwrap();
        drop(tree);
        let mut bytes = fs::read(&log.path).unwrap();
        assert!(bytes.len() > good.len());
        bytes[committed + 300] ^= 0x5a;
        fs::write(&log.path, &bytes).unwrap();
        fs::write(&journal, &recorded).unwrap();
        assert!(WalTree::open(&main.path, &log.path, 16, START).is_err());
    }

    /// A clean-close record whose live count is off by one, too low or too high, no longer
    /// accounts for every slot: the open takes the full path and finds the tree as it is.
    #[test]
    fn a_clean_close_record_with_a_wrong_live_count_takes_the_full_open() {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 64, START).unwrap();
        for key in 0..200_u32 {
            tree.insert(1, &key.to_be_bytes(), &[7; 200]).unwrap();
        }
        for key in (0..200_u32).step_by(3) {
            tree.delete(1, &key.to_be_bytes()).unwrap();
        }
        tree.checkpoint().unwrap();
        tree.write_clean_close().unwrap();
        drop(tree);
        let tree = WalTree::open(&main.path, &log.path, 64, START).unwrap();
        assert!(tree.open_timings().unwrap().fast_path);
        tree.verify().unwrap();
        drop(tree);
        let record = clean_close::read(&main.path).unwrap();
        for live in [record.live_pages - 1, record.live_pages + 1] {
            let mut tampered = record.clone();
            tampered.live_pages = live;
            clean_close::write(&main.path, &tampered).unwrap();
            let tree = WalTree::open(&main.path, &log.path, 64, START).unwrap();
            assert!(!tree.open_timings().unwrap().fast_path, "live {live}");
            assert_eq!(
                tree.get(&1_u32.to_be_bytes()).unwrap().as_deref(),
                Some(&[7; 200][..])
            );
            tree.verify().unwrap();
        }
    }

    /// A WAL path that names the tree's clean-close record, or its temporary file, is refused,
    /// by create and by open.
    #[test]
    fn a_wal_path_that_overlaps_the_clean_close_record_is_refused() {
        let main = TempFile::new();
        for wal in [
            clean_close::path_for(&main.path),
            clean_close::temporary_path_for(&main.path),
        ] {
            assert!(matches!(
                WalTree::create(&main.path, &wal, 16, START),
                Err(WalTreeError::Page(FilePageError::Io(_)))
            ));
            assert!(!main.path.exists());
            assert!(!wal.exists());
        }
        // The same for an open: a clean shutdown would write the record over the log.
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.insert(1, b"key", b"value").unwrap();
        drop(tree);
        let wal = clean_close::path_for(&main.path);
        assert!(matches!(
            WalTree::open(&main.path, &wal, 16, START),
            Err(WalTreeError::Page(FilePageError::Io(_)))
        ));
    }

    /// A WAL path spelled another way, through `..`, still names the clean-close record.
    #[test]
    fn a_wal_path_that_names_the_record_another_way_is_refused() {
        let main = TempFile::new();
        let directory = main.path.parent().unwrap();
        let name = clean_close::path_for(&main.path);
        let name = name.file_name().unwrap();
        fs::create_dir(directory.join("sub")).unwrap();
        let wal = directory.join("sub").join("..").join(name);
        assert!(matches!(
            WalTree::create(&main.path, &wal, 16, START),
            Err(WalTreeError::Page(FilePageError::Io(_)))
        ));
        assert!(!main.path.exists());
        fs::remove_dir(directory.join("sub")).unwrap();
    }

    /// A database whose tree file is `app.clean` sits where the clean-close record of a
    /// database `app` would. Creating `app` does not delete it, and closing `app` cleanly does
    /// not write the record over it: `app` only loses its fast open.
    #[test]
    fn the_record_never_replaces_a_database_named_like_it() {
        let scratch = TempFile::new();
        let directory = scratch.path.parent().unwrap().to_path_buf();
        let app = directory.join("app");
        let neighbour = clean_close::path_for(&app);
        let (app_wal, neighbour_wal) = (directory.join("app.wal"), directory.join("n.wal"));
        let mut other = WalTree::create(&neighbour, &neighbour_wal, 16, START).unwrap();
        other.insert(1, b"kept", b"neighbour").unwrap();
        other.checkpoint().unwrap();
        drop(other);
        let image = fs::read(&neighbour).unwrap();

        let mut tree = WalTree::create(&app, &app_wal, 16, START).unwrap();
        assert_eq!(fs::read(&neighbour).unwrap(), image, "create removed it");
        tree.insert(1, b"app", b"value").unwrap();
        tree.checkpoint().unwrap();
        assert!(tree.write_clean_close().is_err());
        drop(tree);
        assert_eq!(
            fs::read(&neighbour).unwrap(),
            image,
            "the record replaced it"
        );

        let tree = WalTree::open(&app, &app_wal, 16, START).unwrap();
        assert_eq!(
            tree.get(b"app").unwrap().as_deref(),
            Some(b"value".as_slice())
        );
        drop(tree);
        let other = WalTree::open(&neighbour, &neighbour_wal, 16, START).unwrap();
        assert_eq!(
            other.get(b"kept").unwrap().as_deref(),
            Some(b"neighbour".as_slice())
        );
        drop(other);
        // Only this test's files are in its directory.
        for entry in fs::read_dir(&directory).unwrap().flatten() {
            fs::remove_file(entry.path()).unwrap();
        }
    }

    /// A create that fails leaves a file at the clean-close record's name alone.
    #[test]
    fn a_failed_create_removes_no_record() {
        let main = TempFile::new();
        let log = temp_log();
        fs::write(&main.path, b"an existing file").unwrap();
        let record = clean_close::path_for(&main.path);
        fs::write(&record, b"unrelated").unwrap();
        assert!(WalTree::create(&main.path, &log.path, 16, START).is_err());
        assert_eq!(fs::read(&record).unwrap(), b"unrelated");
        fs::remove_file(&record).unwrap();
    }
}
