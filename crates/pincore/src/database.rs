// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Transactional access to one WAL tree, with volatile page before-images.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    ops::Bound,
    path::Path,
    sync::{
        Arc, Mutex, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    btree::{
        BTree, BufferPoolConfig, BufferPoolStats, Cursor, Entry, EntryRef, LeafSet, MAX_KEY_SIZE,
        MAX_VALUE_SIZE, Node, NodeCache, ReadNode,
    },
    file_pager::{FilePager, PreparedStage},
    file_pages::{FilePageError, SnapshotFile},
    format::{HEADER_SIZE as PAGE_HEADER_SIZE, PAGE_SIZE, decode_page},
    pager::{PageRef, TreePager},
    profile::{self, Counter, Phase},
    relational::{META, is_catalog_key, is_reserved_key},
    wal::MAX_BATCH_PAGES,
    wal_file::{CutTail, WalCheckpoint, WalFileError, WalStart},
    wal_tree::{
        AnchorLag, MAX_GROUP_COMMITS, SharedReadParts, VerifyOnOpen, WalCommitPhaseTimings,
        WalMutation, WalTree, WalTreeError, WalWriteBatch,
    },
    wal_v2::WalFormat,
};

mod pins;
mod reader_cache;
mod write_set;
use pins::{Pin, Pins};
use reader_cache::{ReaderCache, Version};
use write_set::WriteSet;

thread_local! {
    static READER_CACHE: std::cell::RefCell<ReaderCache<ReadState>> =
        std::cell::RefCell::new(ReaderCache::default());
}

const PAGE_CHARGE: usize = PAGE_SIZE + 192;
const KEY_CHARGE: usize = 192;
const GC_BUDGET: usize = 64;
const MAX_RESOURCE_SLOTS: usize = 65_536;
/// The largest [`TransactionConfig::reader_cache_pages`]: 512 MiB of 8 KiB pages per thread.
pub const MAX_READER_CACHE_PAGES: usize = 65_536;
const DEFAULT_WAL_BYTES: u64 = 64 * 1024 * 1024;

/// Independent limits for buffer residency, retained history, and writes.
#[derive(Clone, Copy, Debug)]
pub struct TransactionConfig {
    pub buffer_pool: BufferPoolConfig,
    pub max_active_transactions: usize,
    pub max_pending_writes: usize,
    /// Accounts for before-images and conflict keys, including a pending commit.
    pub max_history_bytes: usize,
    pub max_write_bytes: usize,
    pub max_write_keys: usize,
    /// When the commit worker checkpoints on its own, and whether shutdown does.
    pub checkpoint: CheckpointPolicy,
    /// The WAL record format later commits are written in. [`WalFormat::DEFAULT_NEW`] (WAL v2)
    /// by default (ADR 0034); builds that predate WAL v2 refuse its records with
    /// `UnsupportedFormat(2)`. Set [`WalFormat::V1`] to keep a log those builds read.
    pub wal_format: WalFormat,
    /// Write each new WAL generation over the retired log instead of truncating it, which makes
    /// the commit flush cheaper where growing a file is expensive. On by default. Keeps up to
    /// two full logs on disk, and deleted data stays in the retired one until overwritten.
    /// Files rotated this way are refused by builds that predate the option; set `false` for
    /// files an older build must open, or to keep one log (see `WAL_SPACE_REUSE.md`).
    pub reuse_wal_space: bool,
    /// When opening runs the whole-file checks. By default they are skipped when the last
    /// shutdown wrote a clean-close record that still matches the files; run them on demand
    /// with [`Database::verify`]. The record is advisory: builds that predate it ignore it.
    pub verify_on_open: VerifyOnOpen,
    /// Pages each reading thread keeps a private decoded copy of, per database, in front of the
    /// shared buffer pool (rounded down to a power of two; 0 turns it off). A hit there touches
    /// no memory other reader threads write, which is what lets reads scale with threads.
    /// Copies are dropped at the next commit. Costs up to about this many 8 KiB pages for each
    /// thread that reads, for up to four databases per thread. At most
    /// [`MAX_READER_CACHE_PAGES`]; create and open refuse a larger value with `TransactionLimit`.
    pub reader_cache_pages: usize,
    /// Whether reads run every page check when they load a page. Off by default: a read checks
    /// the page's checksum, header, record bounds and record format, which keeps it inside the
    /// page, and leaves record overlap, zero free space and key order to the paths that write
    /// pages and to [`Database::verify`] (ADR 0026). Turn it on to have reads refuse such damage
    /// as soon as they load it, for example for files from an untrusted source.
    pub check_pages_on_read: bool,
    /// Opt-in one-flush commit (ADR 0028). `None`, the default, keeps the two-flush commit:
    /// the WAL sync, then a recovery-journal sync naming the new commit, both before the commit
    /// is acknowledged. With `Some(lag)` a commit is acknowledged after the WAL sync alone, and
    /// the journal records the newest commit every `lag.commits` commit groups, `lag.delay`
    /// after the first unrecorded one, and at every checkpoint, rotation and shutdown.
    /// Acknowledged commits survive a crash either way, and no file format changes, so builds
    /// that predate the option open these files. What it gives up: if the storage device drops
    /// flushed WAL writes, the loss of the last unrecorded commit groups goes unnoticed, the
    /// same detection window SQLite's WAL mode has. The database then opens at the newest
    /// commit that survived: an unrecorded group's pages stay in memory, up to 8 MiB of them,
    /// until the journal names the group, so the tree file never holds them first (ADR 0028).
    /// Physical power-loss testing is not done.
    pub one_flush_commit: Option<AnchorLag>,
}

/// Automatic checkpoint and WAL rotation thresholds.
///
/// After each commit group the worker compares the WAL bytes and commits accumulated since
/// the last checkpoint with these thresholds. When either is reached it rotates the WAL
/// (which checkpoints first) or, for a tree without an alternate WAL, only checkpoints.
/// Maintenance runs on the commit worker between groups, so it never overlaps a commit and
/// later writers wait for it: that wait is the backpressure that bounds WAL growth. Readers
/// keep running, because snapshots read the in-memory version history and the tree file.
///
/// A failed automatic checkpoint reports nothing to the commit that triggered it (that
/// commit is already durable). It closes the database like a failed manual checkpoint, so
/// every later call returns [`DatabaseError::Closed`] until the files are reopened, and it is
/// counted in [`CheckpointStats::failures`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckpointPolicy {
    /// WAL bytes appended since the last checkpoint that trigger one. `None` disables.
    pub wal_bytes: Option<u64>,
    /// Committed transactions since the last checkpoint that trigger one. `None` disables.
    pub commits: Option<u64>,
    /// Whether [`Database::shutdown`] checkpoints (and rotates) before joining the worker.
    pub on_shutdown: bool,
}

impl CheckpointPolicy {
    /// No automatic or shutdown checkpoints: the behaviour before Phase 13.6.
    pub const MANUAL: Self = Self {
        wal_bytes: None,
        commits: None,
        on_shutdown: false,
    };
}

impl Default for CheckpointPolicy {
    fn default() -> Self {
        Self {
            wal_bytes: Some(DEFAULT_WAL_BYTES),
            commits: None,
            on_shutdown: true,
        }
    }
}

/// Checkpoint activity of the commit worker since the database was opened.
///
/// The worker updates these after replying to a commit group and after any checkpoint that
/// group triggered, so a read made right after a commit returns can trail that commit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CheckpointStats {
    /// Checkpoints started by [`CheckpointPolicy`] thresholds.
    pub automatic: u64,
    /// Explicit `checkpoint` and `rotate_wal` calls that completed.
    pub manual: u64,
    /// Automatic or manual checkpoints that failed and closed the database.
    pub failures: u64,
    /// WAL bytes appended since the last checkpoint, as of the last commit group.
    pub wal_bytes_since: u64,
    /// Bytes in the active WAL generation, as of the last commit group or checkpoint.
    pub wal_bytes: u64,
    /// Commits since the last checkpoint.
    pub commits_since: u64,
    /// WAL bytes appended since open, across checkpoints and generations.
    pub wal_bytes_appended: u64,
    /// Total time the worker spent in automatic checkpoints, in microseconds.
    pub automatic_micros: u64,
    /// Longest single checkpoint (automatic, manual or shutdown), in microseconds.
    pub max_micros: u64,
    /// Shutdowns whose checkpoint succeeded but whose clean-close record could not be written.
    /// The next open then runs the full checks; nothing else is affected.
    pub clean_close_failures: u64,
    /// Journal records the one-flush commit wrote after [`AnchorLag::delay`] passed with no
    /// command waiting, off every commit's acknowledgment path.
    pub delayed_anchors: u64,
}

impl Default for TransactionConfig {
    fn default() -> Self {
        Self {
            buffer_pool: BufferPoolConfig::default(),
            max_active_transactions: 1024,
            max_pending_writes: 64,
            max_history_bytes: 64 * 1024 * 1024,
            max_write_bytes: 1024 * 1024,
            max_write_keys: 4096,
            checkpoint: CheckpointPolicy::default(),
            wal_format: WalFormat::DEFAULT_NEW,
            reuse_wal_space: true,
            verify_on_open: VerifyOnOpen::AfterUncleanShutdown,
            reader_cache_pages: 32,
            check_pages_on_read: false,
            one_flush_commit: None,
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum DatabaseError {
    Storage(Arc<WalTreeError>),
    /// No durable write was attempted for this transaction.
    Conflict,
    HistoryFull,
    SnapshotBusy,
    TransactionLimit,
    WriteLimit,
    /// The raw API may not write catalog or row keys of a relational database.
    /// The catalog metadata key is refused even on a non-relational database,
    /// so a raw handle cannot make one relational.
    ReservedKey,
    QueueFull,
    InvalidCommitWindow,
    /// A [`CheckpointPolicy`] threshold was zero.
    InvalidCheckpointPolicy,
    /// A [`TransactionConfig::one_flush_commit`] lag of zero commit groups.
    InvalidAnchorLag,
    Closed,
    InUse,
    /// Reopen is required. The operation may already be durable.
    OutcomeUnknown(Option<Arc<WalTreeError>>),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => error.fmt(f),
            Self::Conflict => f.write_str("a newer transaction wrote the same key"),
            Self::HistoryFull => f.write_str("snapshot history budget exhausted"),
            Self::SnapshotBusy => f.write_str("snapshot admission is paused for a bounded commit"),
            Self::TransactionLimit => f.write_str("active transaction or identifier limit reached"),
            Self::WriteLimit => f.write_str("transaction write-set or range-result limit reached"),
            Self::ReservedKey => f.write_str("key is reserved for the relational catalog or rows"),
            Self::QueueFull => f.write_str("transaction queue is full"),
            Self::InvalidCheckpointPolicy => f.write_str("checkpoint thresholds must be nonzero"),
            Self::InvalidAnchorLag => f.write_str("one-flush commit lag must be nonzero"),
            Self::InvalidCommitWindow => {
                f.write_str("commit coalescing window exceeds 250 microseconds")
            }
            Self::Closed => f.write_str("transaction manager is closed"),
            Self::InUse => f.write_str("database still has live handles or transactions"),
            Self::OutcomeUnknown(Some(error)) => {
                write!(f, "commit outcome requires recovery ({error})")
            }
            Self::OutcomeUnknown(None) => f.write_str("commit outcome requires recovery"),
        }
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) | Self::OutcomeUnknown(Some(error)) => Some(error.as_ref()),
            _ => None,
        }
    }
}

impl From<WalTreeError> for DatabaseError {
    fn from(error: WalTreeError) -> Self {
        Self::Storage(Arc::new(error))
    }
}
impl From<FilePageError> for DatabaseError {
    fn from(error: FilePageError) -> Self {
        WalTreeError::from(error).into()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CommitReceipt {
    /// Identity within the lifetime of this database handle.
    pub transaction_id: u64,
    /// No-op commits leave the durable sequence unchanged.
    pub commit_sequence: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct TransactionStats {
    pub commit_sequence: u64,
    pub active_readers: usize,
    pub active_writers: usize,
    pub oldest_snapshot: Option<u64>,
    pub retained_pages: usize,
    pub accounted_history_bytes: usize,
    pub reclaimed_entries: u64,
    pub historical_page_reads: u64,
    /// Snapshot page loads that read storage without holding the history lock.
    pub unlocked_page_loads: u64,
    /// Unlocked loads repeated because a commit was published during the read.
    pub page_load_retries: u64,
    /// Loads that fell back to reading storage under the history lock.
    pub locked_page_loads: u64,
    /// Commits made on the thread that committed, with no hand-off to the commit worker,
    /// because nothing else was committing or queued (ADR 0029).
    pub caller_commits: u64,
    pub buffer_pool: BufferPoolStats,
    pub checkpoint: CheckpointStats,
}

/// Worker timings for one drained group. Samples may be dropped if the
/// diagnostics receiver does not keep up. Unreached persistence phases are absent.
#[derive(Clone, Copy, Debug, Default)]
pub struct CommitGroupSample {
    pub requests: usize,
    pub first_transaction_id: u64,
    pub max_queue_wait: Duration,
    /// Time from the first dequeued request to the end of the drain.
    pub formation: Duration,
    pub service: Duration,
    /// True when a rejected preparation was retried as individual requests.
    /// The phase durations then describe only the original attempt.
    pub retried: bool,
    pub history_reservation: Duration,
    pub history_capture: Duration,
    pub publication_gate_wait: Duration,
    pub visibility: Duration,
    /// Includes reclamation triggered by releasing request snapshots.
    pub pin_release: Duration,
    pub persistence: WalCommitPhaseTimings,
}

/// A cloneable handle to a database opened by one transaction coordinator.
#[derive(Clone)]
pub struct Database {
    shared: Arc<Shared>,
}

struct Shared {
    read: Arc<ReadState>,
    commands: Option<SyncSender<Command>>,
    /// The coordinator thread, started by the first command (see [`IdleWorker`]).
    worker: OnceLock<JoinHandle<()>>,
    /// What the coordinator needs until it starts; empty once it has.
    idle: Mutex<Option<IdleWorker>>,
    /// The files and bookkeeping the coordinator owns, which a committing thread may borrow.
    coordinator: SharedCoordinator,
    profiled: bool,
    config: TransactionConfig,
    next_id: AtomicU64,
    /// Set when the committed catalog exists. Never cleared.
    relational: AtomicBool,
    cut_tail: Option<CutTail>,
}

/// The coordinator's state before its thread starts. Starting a thread costs about as much as
/// the rest of a clean open, and a database that is only read never needs one, so the thread
/// starts with the first command (a commit, checkpoint, rotation or verify). A shutdown that
/// finds it never started runs the final checkpoint on the calling thread instead.
struct IdleWorker {
    coordinator: SharedCoordinator,
    pending: Receiver<Command>,
    window: Duration,
}

impl IdleWorker {
    fn run(self, read: &ReadState) {
        coordinate(&self.coordinator, read, self.pending, self.window);
    }
}

/// What the commit worker owns: the files and the checkpoint bookkeeping. The worker holds it
/// while it serves a command. While it holds nothing and no command waits, a committing thread
/// takes it and commits its own transaction itself, which saves the two thread wake-ups of a
/// hand-off (ADR 0029). The worker empties it when it stops, which closes the files.
struct Coordinator {
    tree: WalTree,
    tracker: CheckpointTracker,
    history_limit: usize,
    samples: Option<SyncSender<CommitGroupSample>>,
}

type SharedCoordinator = Arc<Mutex<Option<Coordinator>>>;

impl Shared {
    /// Sends one maintenance command and waits for its reply, blocking on a full queue.
    fn request(
        &self,
        command: impl FnOnce(SyncSender<Result<(), DatabaseError>>) -> Command,
    ) -> Result<(), DatabaseError> {
        self.start_worker()?;
        let (reply, receive) = sync_channel(1);
        let commands = self.commands.as_ref().ok_or(DatabaseError::Closed)?;
        self.read.queued.fetch_add(1, Ordering::AcqRel);
        if commands.send(command(reply)).is_err() {
            self.read.queued.fetch_sub(1, Ordering::AcqRel);
            return Err(DatabaseError::Closed);
        }
        self.unpark();
        receive.recv().map_err(|_| DatabaseError::Closed)?
    }

    /// Starts the coordinator thread if no command has started it yet. If the thread cannot
    /// be started its state is lost with it, and every later command fails as closed.
    fn start_worker(&self) -> Result<(), DatabaseError> {
        if self.worker.get().is_some() {
            return Ok(());
        }
        self.start_worker_slow()
    }

    #[cold]
    fn start_worker_slow(&self) -> Result<(), DatabaseError> {
        let mut idle = self.idle.lock().map_err(|_| DatabaseError::Closed)?;
        if self.worker.get().is_some() {
            return Ok(());
        }
        let parts = idle.take().ok_or(DatabaseError::Closed)?;
        let read = Arc::clone(&self.read);
        let worker = thread::Builder::new()
            .name("pincore-transactions".into())
            .spawn(move || parts.run(&read))
            .map_err(FilePageError::Io)?;
        let _ = self.worker.set(worker);
        Ok(())
    }

    fn unpark(&self) {
        if let Some(worker) = self.worker.get() {
            worker.thread().unpark();
        }
    }

    /// Commits `request` on this thread if the coordinator is free and no command is queued,
    /// as the worker would commit a group of one, and returns `None`; otherwise hands it back
    /// to be queued. The worker keeps checkpoints and the delayed journal record: this thread
    /// wakes it when one is now due.
    fn commit_here(&self, request: WriteRequest) -> Option<WriteRequest> {
        if self.commands.is_none()
            || self.read.queued.load(Ordering::Acquire) != 0
            || self.start_worker().is_err()
        {
            return Some(request);
        }
        let Ok(mut guard) = self.coordinator.try_lock() else {
            return Some(request);
        };
        // Checked again under the lock: a command queued meanwhile goes first, and so does a
        // checkpoint an earlier commit made due, which the worker runs before the next commit.
        let Some(coordinator) = guard.as_mut().filter(|coordinator| {
            self.read.queued.load(Ordering::Acquire) == 0
                && (self.read.failed.load(Ordering::Acquire)
                    || !coordinator.tracker.due(&coordinator.tree))
        }) else {
            return Some(request);
        };
        let anchor_waited = coordinator.tree.anchor_due().is_some();
        let started = coordinator.samples.as_ref().map(|_| Instant::now());
        self.read.caller_commits.fetch_add(1, Ordering::Relaxed);
        serve_group(coordinator, &self.read, vec![request], started);
        let wake = (!anchor_waited && coordinator.tree.anchor_due().is_some())
            || (!self.read.failed.load(Ordering::Acquire)
                && coordinator.tracker.due(&coordinator.tree));
        drop(guard);
        if wake {
            self.read.nudged.store(true, Ordering::Release);
            self.unpark();
        }
        // This thread's heap now holds what the commit freed (ADR 0031).
        crate::release_memory::release_free_memory_periodically();
        None
    }

    fn close_commands(&mut self) {
        drop(self.commands.take());
        self.unpark();
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // Windows process teardown can destroy thread-local handles after it
        // has terminated the coordinator. Only explicit shutdown joins it.
        self.close_commands();
    }
}

impl Database {
    /// Runs `hook` twice during the next publication, while it holds the history gate and
    /// has written no image: with `false` before it counts snapshots, and with `true` once
    /// that is settled.
    #[cfg(test)]
    pub(crate) fn set_gated_hook(&self, hook: impl FnMut(bool) + Send + 'static) {
        *self.shared.read.gated_hook.lock().unwrap() = Some(Box::new(hook));
    }

    pub fn create(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        Self::create_with_leaves(tree, wal, max_pages, start, config, false)
    }

    /// As [`Self::create`], with compact leaves (layout 1) when `compact_leaves`: every leaf
    /// takes the layout of the root leaf created here.
    pub fn create_with_leaves(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
        compact_leaves: bool,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(
            WalTree::create_with_leaves(tree, wal, max_pages, start, compact_leaves)?,
            config,
        )
    }

    /// Opens and recovers the files. A torn final WAL record that recovery can prove was never
    /// acknowledged is cut off first; see [`WalTree::open`]. [`Self::cut_tail`] reports it, and
    /// [`Self::open_strict`] refuses it.
    pub fn open(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(
            WalTree::open_with(tree, wal, max_pages, start, config.verify_on_open)?,
            config,
        )
    }

    /// Like [`Self::open`], but refuses an incomplete final WAL record instead of repairing
    /// it, and then changes no file. It is not a read-only open; see [`WalTree::open_strict`].
    pub fn open_strict(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(
            WalTree::open_strict_with(tree, wal, max_pages, start, config.verify_on_open)?,
            config,
        )
    }

    /// The same as [`Self::open`], which repairs a provably unacknowledged WAL tail itself.
    pub fn open_repairing_tail(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(
            WalTree::open_repairing_tail_with(tree, wal, max_pages, start, config.verify_on_open)?,
            config,
        )
    }

    /// Transfers exclusive ownership of an initialized or recovered WalTree.
    pub fn from_tree(tree: WalTree, config: TransactionConfig) -> Result<Self, DatabaseError> {
        Self::start(tree, config, None, Duration::ZERO)
    }

    /// Starts a database that sends optional commit timings to a bounded channel.
    /// The worker never waits for the receiver.
    pub fn from_tree_profiled(
        tree: WalTree,
        config: TransactionConfig,
        samples: SyncSender<CommitGroupSample>,
    ) -> Result<Self, DatabaseError> {
        Self::start(tree, config, Some(samples), Duration::ZERO)
    }

    /// Enables a short yielding window after the immediate drain has found
    /// at least two requests. The worker polls until the target elapsed window
    /// or until it encounters a maintenance barrier or reaches the group cap.
    /// The maximum configurable window is 250 microseconds. OS scheduling can
    /// stretch the observed time beyond the requested window.
    pub fn from_tree_coalesced(
        tree: WalTree,
        config: TransactionConfig,
        window: Duration,
        samples: Option<SyncSender<CommitGroupSample>>,
    ) -> Result<Self, DatabaseError> {
        Self::start(tree, config, samples, window)
    }

    fn start(
        mut tree: WalTree,
        config: TransactionConfig,
        samples: Option<SyncSender<CommitGroupSample>>,
        window: Duration,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        tree.set_wal_format(config.wal_format)?;
        tree.set_anchor_lag(config.one_flush_commit)?;
        tree.set_wal_space_reuse(config.reuse_wal_space.then(|| {
            // The threshold is checked after a group, so a log can exceed it by one group.
            let threshold = config.checkpoint.wal_bytes.unwrap_or(DEFAULT_WAL_BYTES);
            threshold.saturating_add((MAX_BATCH_PAGES * (PAGE_SIZE + 128)) as u64)
        }))?;
        if window > Duration::from_micros(250) {
            return Err(DatabaseError::InvalidCommitWindow);
        }
        let cut_tail = tree.open_timings().and_then(|report| report.cut_tail);
        let SharedReadParts {
            tree: btree,
            file,
            sequence,
            pages,
            root,
        } = tree.shared_read_parts()?;
        let cache = NodeCache::with_config(btree.root(), config.buffer_pool)
            .map_err(FilePageError::from)?;
        if let Some(root) = root {
            // The open read and checked the root; the first reads use that node.
            cache.admit_loaded(btree.root(), root, true);
        }
        let read = Arc::new(ReadState {
            btree,
            file,
            epoch: Epoch {
                publications: AtomicU64::new(0),
                catalog: AtomicU64::new(sequence),
                instance: {
                    static NEXT: AtomicU64 = AtomicU64::new(1);
                    NEXT.fetch_add(1, Ordering::Relaxed)
                },
            },
            reader_cache_pages: config.reader_cache_pages,
            check_pages_on_read: config.check_pages_on_read,
            historical_reads: AtomicU64::new(0),
            unlocked_loads: AtomicU64::new(0),
            load_retries: AtomicU64::new(0),
            locked_loads: AtomicU64::new(0),
            checkpoints: CheckpointCounters::default(),
            load_gates: std::array::from_fn(|_| Mutex::new(())),
            failed: AtomicBool::new(false),
            queued: AtomicUsize::new(0),
            nudged: AtomicBool::new(false),
            caller_commits: AtomicU64::new(0),
            #[cfg(test)]
            publication_hook: std::sync::Mutex::new(None),
            #[cfg(test)]
            gated_hook: std::sync::Mutex::new(None),
            #[cfg(test)]
            captures: AtomicU64::new(0),
            #[cfg(test)]
            idle_wakes: AtomicU64::new(0),
            #[cfg(test)]
            fail_capture: AtomicBool::new(false),
            #[cfg(test)]
            fail_checkpoint: AtomicBool::new(false),
            #[cfg(test)]
            load_hook: std::sync::Mutex::new(None),
            #[cfg(test)]
            share_published: AtomicBool::new(true),
            pins: Pins::new(config.max_active_transactions, sequence, pages),
            current: RwLock::new(History {
                sequence,
                publications: 0,
                cache,
                prior: BTreeMap::new(),
                keys: BTreeMap::new(),
                retired: VecDeque::new(),
                bytes: 0,
                pending_bytes: 0,
                reclaimed: 0,
            }),
        });
        // Writers take committed nodes the readers hold instead of decoding them again, and
        // publication shares the nodes it wrote with the readers: one copy of each.
        let shared: std::sync::Weak<dyn crate::write_back::CommittedNodes> =
            Arc::downgrade(&read) as _;
        tree.share_committed_nodes(shared);
        // The coordinator publishes these itself once it starts; until then stats read the
        // values it would publish first.
        let tracker = CheckpointTracker::new(config.checkpoint, &tree);
        tracker.publish(&tree, &read.checkpoints);
        let (commands, pending) = sync_channel(config.max_pending_writes);
        let profiled = samples.is_some();
        let coordinator = Arc::new(Mutex::new(Some(Coordinator {
            tree,
            tracker,
            history_limit: config.max_history_bytes,
            samples,
        })));
        let idle = IdleWorker {
            coordinator: Arc::clone(&coordinator),
            pending,
            window,
        };
        let database = Self {
            shared: Arc::new(Shared {
                read,
                commands: Some(commands),
                worker: OnceLock::new(),
                idle: Mutex::new(Some(idle)),
                coordinator,
                profiled,
                config,
                next_id: AtomicU64::new(1),
                relational: AtomicBool::new(false),
                cut_tail,
            }),
        };
        // Read through the snapshot pager, so the pages this loads stay cached for the first
        // reads after open (they share the tree's top pages) instead of being loaded twice.
        if database.begin_read()?.with_value(META, |_| ())?.is_some() {
            database.mark_relational();
        }
        Ok(database)
    }

    /// Enables the reserved-key guard for this database. Called by the
    /// relational layer after its catalog commit and when a catalog is found at open.
    pub(crate) fn mark_relational(&self) {
        self.shared.relational.store(true, Ordering::Release);
    }

    /// What opening cut off behind the last complete WAL record; `None` if nothing was cut or
    /// the database was newly created. An application that wants to log a repaired crash
    /// should check [`CutTail::torn_record`].
    pub fn cut_tail(&self) -> Option<CutTail> {
        self.shared.cut_tail
    }

    /// Captures one committed sequence and pins the versions it can reference.
    pub fn begin_read(&self) -> Result<ReadTransaction, DatabaseError> {
        self.begin(false)
    }

    pub fn begin_write(&self) -> Result<WriteTransaction, DatabaseError> {
        let read = self.begin(true)?;
        let id = self
            .shared
            .next_id
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| DatabaseError::TransactionLimit)?;
        Ok(WriteTransaction {
            read,
            id,
            writes: WriteSet::new(),
            checked: BTreeSet::new(),
            checked_only: 0,
            ranges: Vec::new(),
            bytes: 0,
            undo: Vec::new(),
            undo_keys: Vec::new(),
            savepoints: 0,
            catalog_version: 0,
            near: LeafSet::default(),
            entries: Vec::new(),
        })
    }

    fn begin(&self, write: bool) -> Result<ReadTransaction, DatabaseError> {
        let read = &self.shared.read;
        let pin = read.pins.enter(write, || {
            !read.failed.load(Ordering::Acquire) && !read.current.is_poisoned()
        })?;
        Ok(ReadTransaction {
            pager: SnapshotPager {
                read: Arc::clone(read),
                root: OnceLock::new(),
                pin,
            },
            shared: Arc::clone(&self.shared),
        })
    }

    /// Serializes tree sync and WAL rotation with the durable commit queue.
    /// Active snapshots continue to refer to the in-memory version history.
    pub fn checkpoint(&self) -> Result<Option<WalCheckpoint>, DatabaseError> {
        let (reply, receive) = sync_channel(1);
        self.send(Command::Checkpoint(reply))?;
        receive.recv().map_err(|_| DatabaseError::Closed)?
    }

    /// Checkpoints and retires the prior WAL generation, in admission order.
    pub fn rotate_wal(&self) -> Result<Option<WalStart>, DatabaseError> {
        let (reply, receive) = sync_channel(1);
        self.send(Command::Rotate(reply))?;
        receive.recv().map_err(|_| DatabaseError::Closed)?
    }

    /// Runs the whole-file checks that an open after a clean shutdown skips: every page slot
    /// against the free list, and every tree page. Commits wait while it runs, in admission
    /// order like a checkpoint; reads continue.
    pub fn verify(&self) -> Result<(), DatabaseError> {
        let (reply, receive) = sync_channel(1);
        self.send(Command::Verify(reply))?;
        receive.recv().map_err(|_| DatabaseError::Closed)?
    }

    pub fn stats(&self) -> Result<TransactionStats, DatabaseError> {
        let state = self.shared.read.read()?;
        let active = self.shared.read.pins.stats()?;
        Ok(TransactionStats {
            commit_sequence: state.sequence,
            active_readers: active.readers,
            active_writers: active.writers,
            oldest_snapshot: active.oldest,
            retained_pages: state.prior.len(),
            accounted_history_bytes: state.bytes + state.pending_bytes,
            reclaimed_entries: state.reclaimed,
            historical_page_reads: self.shared.read.historical_reads.load(Ordering::Relaxed),
            unlocked_page_loads: self.shared.read.unlocked_loads.load(Ordering::Relaxed),
            page_load_retries: self.shared.read.load_retries.load(Ordering::Relaxed),
            locked_page_loads: self.shared.read.locked_loads.load(Ordering::Relaxed),
            caller_commits: self.shared.read.caller_commits.load(Ordering::Relaxed),
            buffer_pool: state.cache.details(),
            checkpoint: self.shared.read.checkpoints.snapshot(),
        })
    }

    /// Reclaims at most the given number of eligible history entries.
    pub fn reclaim_versions(&self, limit: usize) -> Result<usize, DatabaseError> {
        self.shared.read.reclaim(limit).map_err(Into::into)
    }

    /// Waits for the writer and releases the files when this is the sole handle.
    ///
    /// With [`CheckpointPolicy::on_shutdown`] the worker first checkpoints and rotates the WAL
    /// (or only checkpoints, without an alternate WAL), so the next open replays nothing. A
    /// failed final checkpoint is returned after the worker has been joined; every commit
    /// acknowledged before shutdown stays durable in the WAL either way.
    ///
    /// Once the files are released, the memory the database freed is handed back to the
    /// operating system where the allocator would keep it (glibc; ADR 0031).
    pub fn shutdown(self) -> Result<(), DatabaseError> {
        let Self { shared } = self;
        let shared = Arc::try_unwrap(shared).map_err(|_| DatabaseError::InUse)?;
        let result = Self::shut_down(shared);
        crate::release_memory::release_free_memory();
        result
    }

    /// Joins the writer and drops `shared`, so everything it owned is freed on return.
    fn shut_down(mut shared: Shared) -> Result<(), DatabaseError> {
        let idle = shared
            .idle
            .get_mut()
            .map_err(|_| DatabaseError::Closed)?
            .take();
        if let Some(idle) = idle {
            // No command ever started the coordinator: run its shutdown here, on this thread.
            let final_checkpoint = if shared.config.checkpoint.on_shutdown
                && !shared.read.failed.load(Ordering::Acquire)
            {
                let (reply, receive) = sync_channel(1);
                shared
                    .commands
                    .as_ref()
                    .ok_or(DatabaseError::Closed)?
                    .try_send(Command::Final(reply))
                    .map_err(|_| DatabaseError::Closed)?;
                shared.read.queued.fetch_add(1, Ordering::AcqRel);
                Some(receive)
            } else {
                None
            };
            shared.close_commands();
            idle.run(&shared.read);
            return match final_checkpoint {
                Some(receive) => receive.recv().map_err(|_| DatabaseError::Closed)?,
                None => Ok(()),
            };
        }
        let final_checkpoint = if shared.config.checkpoint.on_shutdown
            && !shared.read.failed.load(Ordering::Acquire)
        {
            shared.request(Command::Final)
        } else {
            Ok(())
        };
        shared.close_commands();
        if let Some(worker) = shared.worker.take() {
            worker.join().map_err(|_| DatabaseError::Closed)?;
        }
        final_checkpoint
    }

    fn send(&self, command: Command) -> Result<(), DatabaseError> {
        self.shared.start_worker()?;
        let queued = &self.shared.read.queued;
        queued.fetch_add(1, Ordering::AcqRel);
        let sent = self
            .shared
            .commands
            .as_ref()
            .ok_or(DatabaseError::Closed)
            .and_then(|commands| {
                commands.try_send(command).map_err(|error| match error {
                    TrySendError::Full(_) => DatabaseError::QueueFull,
                    TrySendError::Disconnected(_) => DatabaseError::Closed,
                })
            });
        if sent.is_err() {
            queued.fetch_sub(1, Ordering::AcqRel);
        }
        sent?;
        self.shared.unpark();
        Ok(())
    }
}

fn validate_config(config: TransactionConfig) -> Result<(), DatabaseError> {
    if !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_active_transactions)
        || !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_pending_writes)
        || !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_write_keys)
        || config.max_write_bytes == 0
        || config.max_history_bytes < PAGE_CHARGE
        || config.reader_cache_pages > MAX_READER_CACHE_PAGES
    {
        return Err(DatabaseError::TransactionLimit);
    }
    // Checked before `create` makes any file, so a corrected call can create them.
    if !NodeCache::fits(config.buffer_pool) {
        return Err(FilePageError::from(Error::LimitExceeded).into());
    }
    if config.checkpoint.wal_bytes == Some(0) || config.checkpoint.commits == Some(0) {
        return Err(DatabaseError::InvalidCheckpointPolicy);
    }
    if config.one_flush_commit.is_some_and(|lag| lag.commits == 0) {
        return Err(DatabaseError::InvalidAnchorLag);
    }
    if config.wal_format.validate().is_err() {
        return Err(DatabaseError::TransactionLimit);
    }
    Ok(())
}

struct ReadState {
    btree: BTree,
    file: SnapshotFile,
    /// `History::publications`, readable without the history lock. Stored under the history
    /// write lock in the same step that increments it, before any page is written.
    epoch: Epoch,
    reader_cache_pages: usize,
    check_pages_on_read: bool,
    historical_reads: AtomicU64,
    unlocked_loads: AtomicU64,
    load_retries: AtomicU64,
    locked_loads: AtomicU64,
    checkpoints: CheckpointCounters,
    /// Serializes concurrent misses on the same page so one of them reads storage. Always
    /// taken before, never while holding, the history lock.
    load_gates: [Mutex<()>; LOAD_GATES],
    failed: AtomicBool,
    /// Commands sent to the coordinator and not yet taken off its queue. A committing thread
    /// commits on its own only while this is zero, so queued work keeps its order and groups.
    queued: AtomicUsize,
    /// Set by a thread that committed on its own and left the worker something to do: a
    /// checkpoint threshold reached, or a journal record now waiting for its delay.
    nudged: AtomicBool,
    /// Commits made on the committing thread rather than the worker.
    caller_commits: AtomicU64,
    #[cfg(test)]
    publication_hook: std::sync::Mutex<Option<PublicationHook>>,
    /// Runs twice while the next publication holds the history gate and has written no image:
    /// with `false` before it counts snapshots, and with `true` once that is settled.
    #[cfg(test)]
    gated_hook: std::sync::Mutex<Option<GatedHook>>,
    /// Commits that read the versions they replaced.
    #[cfg(test)]
    captures: AtomicU64,
    /// Times the worker woke with no command, for a journal record or a nudge.
    #[cfg(test)]
    idle_wakes: AtomicU64,
    /// Makes reading the versions a commit replaces fail.
    #[cfg(test)]
    fail_capture: AtomicBool,
    /// Makes the next automatic or shutdown checkpoint fail before touching any file.
    #[cfg(test)]
    fail_checkpoint: AtomicBool,
    /// Runs after each unlocked snapshot read, before its publication count is rechecked.
    #[cfg(test)]
    load_hook: std::sync::Mutex<Option<Box<dyn FnMut() + Send>>>,
    /// Whether publication hands the nodes it wrote to the read cache (tests of missing reads
    /// turn it off).
    #[cfg(test)]
    share_published: AtomicBool,
    pins: Pins,
    current: RwLock<History>,
}

/// On a cache line of its own: every reader loads these, and only a publication writes them.
#[repr(align(128))]
struct Epoch {
    /// `History::publications`.
    publications: AtomicU64,
    /// The commit sequence of the latest commit that wrote a catalog key, or the sequence the
    /// database opened at. Stored before that commit becomes visible.
    catalog: AtomicU64,
    /// Distinguishes this database from every other one opened by the process, for caches
    /// kept outside it.
    instance: u64,
}

impl ReadState {
    fn read(&self) -> Result<RwLockReadGuard<'_, History>, FilePageError> {
        self.current.read().map_err(|_| FilePageError::NeedsReopen)
    }

    fn write(&self) -> Result<RwLockWriteGuard<'_, History>, FilePageError> {
        self.current.write().map_err(|_| FilePageError::NeedsReopen)
    }

    fn reclaim(&self, limit: usize) -> Result<usize, FilePageError> {
        self.reclaim_locked(&mut *self.write()?, limit)
    }

    fn reclaim_locked(&self, state: &mut History, limit: usize) -> Result<usize, FilePageError> {
        if limit == 0 || state.retired.is_empty() {
            return Ok(0);
        }
        Ok(state.reclaim(self.pins.oldest(state.sequence)?, limit))
    }
}

struct History {
    sequence: u64,
    /// Incremented by every publication, inside the section that writes committed images to
    /// the tree file. A snapshot load that sees the same count before and after reading
    /// storage read no image a publication was writing.
    publications: u64,
    cache: NodeCache,
    prior: BTreeMap<(PageId, u64), RetainedNode>,
    keys: BTreeMap<Arc<[u8]>, u64>,
    retired: VecDeque<(u64, Retired)>,
    bytes: usize,
    pending_bytes: usize,
    reclaimed: u64,
}

/// A replaced page version. Most are never read, so the payload is kept as the pager
/// verified it and decoded by the first snapshot that resolves it.
struct RetainedNode {
    generation: PageGeneration,
    image: Mutex<RetainedImage>,
}

/// Holds one form at a time, so a version never exceeds its `PAGE_CHARGE`.
enum RetainedImage {
    Payload(Box<[u8]>),
    Node(Arc<Node>),
}

impl RetainedNode {
    fn new(generation: PageGeneration, payload: Box<[u8]>) -> Self {
        Self {
            generation,
            image: Mutex::new(RetainedImage::Payload(payload)),
        }
    }

    fn node(&self, page: PageRef) -> Result<Arc<Node>, FilePageError> {
        if self.generation != page.generation() {
            return Err(Error::StalePage(page.id()).into());
        }
        // The payload is only replaced after a successful decode, so a poisoned lock still
        // guards a complete image.
        let mut image = self
            .image
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let node = match &*image {
            RetainedImage::Node(node) => return Ok(Arc::clone(node)),
            RetainedImage::Payload(payload) => Arc::new(Node::decode(payload)?),
        };
        *image = RetainedImage::Node(Arc::clone(&node));
        Ok(node)
    }
}

enum Retired {
    Page(PageId),
    Key(Arc<[u8]>),
}

impl History {
    fn prior(&self, page: PageRef, sequence: u64) -> Option<&RetainedNode> {
        if sequence == self.sequence {
            return None;
        }
        self.prior
            .range((
                Bound::Excluded((page.id(), sequence)),
                Bound::Included((page.id(), u64::MAX)),
            ))
            .next()
            .map(|(_, image)| image)
    }

    fn reclaim(&mut self, oldest: u64, limit: usize) -> usize {
        let mut removed = 0;
        while removed < limit && self.retired.front().is_some_and(|(end, _)| *end <= oldest) {
            let (end, entry) = self.retired.pop_front().expect("eligible history entry");
            match entry {
                Retired::Page(id) => {
                    self.prior.remove(&(id, end));
                    self.bytes -= PAGE_CHARGE;
                }
                Retired::Key(key) => {
                    if self.keys.get(key.as_ref()) == Some(&end) {
                        self.keys.remove(key.as_ref());
                    }
                    self.bytes -= KEY_CHARGE + key.len();
                }
            }
            removed += 1;
        }
        self.reclaimed = self.reclaimed.saturating_add(removed as u64);
        removed
    }
}

/// A repeatable read-only view. Drop releases its visibility boundary.
pub struct ReadTransaction {
    pager: SnapshotPager,
    // Keeps the worker and exclusive file ownership alive.
    shared: Arc<Shared>,
}

impl ReadTransaction {
    pub fn commit_sequence(&self) -> u64 {
        self.pager.pin.sequence
    }

    /// The commit sequence of the latest commit known to have written a catalog key (at least
    /// the sequence the database opened at), and an identifier unique to this open database.
    /// Catalog state validated at sequence `v` holds for this snapshot when the returned
    /// sequence is at most both `v` and [`Self::commit_sequence`].
    pub(crate) fn catalog_changed(&self) -> (u64, u64) {
        let epoch = &self.pager.read.epoch;
        (epoch.catalog.load(Ordering::Acquire), epoch.instance)
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, DatabaseError> {
        self.with_value(key, <[u8]>::to_vec)
    }

    /// Uses a borrowed value while its immutable decoded node is pinned.
    ///
    /// ```compile_fail
    /// fn escape(tx: &pincore::database::ReadTransaction) -> &[u8] {
    ///     tx.with_value(b"key", |value| value).unwrap().unwrap()
    /// }
    /// ```
    pub fn with_value<T>(
        &self,
        key: &[u8],
        get: impl FnOnce(&[u8]) -> T,
    ) -> Result<Option<T>, DatabaseError> {
        Ok(self.pager.read.btree.with_resolved_value(
            &self.pager,
            None,
            Some(SnapshotPager::resolve),
            key,
            get,
        )?)
    }

    /// [`ReadTransaction::with_value`], searching only a leaf in `near` when one covers the
    /// key. `near` must only ever be used with this transaction, whose snapshot never changes.
    pub(crate) fn with_value_near<T>(
        &self,
        near: &mut LeafSet,
        key: &[u8],
        get: impl FnOnce(&[u8]) -> T,
    ) -> Result<Option<T>, DatabaseError> {
        // A reused leaf skips the root, where a descent makes this check.
        if self.pager.read.failed.load(Ordering::Acquire) {
            return Err(FilePageError::NeedsReopen.into());
        }
        Ok(self.pager.read.btree.with_value_near(
            &self.pager,
            SnapshotPager::resolve,
            near,
            key,
            get,
        )?)
    }

    /// ```compile_fail
    /// fn escape(tx: pincore::database::ReadTransaction) {
    ///     use std::ops::Bound::Unbounded;
    ///     let mut cursor = tx.scan(Unbounded, Unbounded).unwrap();
    ///     drop(tx);
    ///     cursor.next_entry().unwrap();
    /// }
    /// ```
    pub fn scan(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<ReadCursor<'_>, DatabaseError> {
        Ok(ReadCursor(self.pager.read.btree.scan_resolved(
            &self.pager,
            None,
            Some(SnapshotPager::resolve),
            lower,
            upper,
        )?))
    }

    /// [`scan`](Self::scan) taking ownership of an encoded upper bound; the cursor keeps it
    /// instead of copying it.
    pub(crate) fn scan_owned(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<Vec<u8>>,
    ) -> Result<ReadCursor<'_>, DatabaseError> {
        Ok(ReadCursor(self.pager.read.btree.scan_resolved_owned(
            &self.pager,
            None,
            Some(SnapshotPager::resolve),
            lower,
            upper,
        )?))
    }
}

pub struct ReadCursor<'a>(Cursor<'a, SnapshotPager>);

impl ReadCursor<'_> {
    #[inline]
    pub fn next_entry(&mut self) -> Result<Option<EntryRef<'_>>, DatabaseError> {
        Ok(self.0.next_entry()?)
    }

    /// [`Cursor::visit_entries_marked`] over this snapshot, whose nodes never change.
    pub(crate) fn visit_entries_marked<B>(
        &mut self,
        mark: u64,
        check: impl FnMut(&[u8], &[u8]) -> bool,
        visit: impl FnMut(&[u8], &[u8], bool) -> std::ops::ControlFlow<B>,
    ) -> Result<Option<B>, DatabaseError> {
        Ok(self.0.visit_entries_marked(mark, check, visit)?)
    }

    /// Offers the remaining entries to `visit` a leaf at a time, until it breaks or the range
    /// ends. See [`Cursor::visit_entries`].
    #[inline]
    pub fn visit_entries<B>(
        &mut self,
        visit: impl FnMut(&[u8], &[u8]) -> std::ops::ControlFlow<B>,
    ) -> Result<Option<B>, DatabaseError> {
        Ok(self.0.visit_entries(visit)?)
    }

    #[must_use]
    pub fn without_sibling_admission(mut self) -> Self {
        self.0 = self.0.without_sibling_admission();
        self
    }
}

struct SnapshotPager {
    read: Arc<ReadState>,
    root: OnceLock<Arc<Node>>,
    pin: Pin,
}

impl Drop for SnapshotPager {
    fn drop(&mut self) {
        // Never take the version gate while holding a registry shard.
        if matches!(self.read.pins.leave(self.pin), Ok(true)) {
            let _ = self.read.reclaim(GC_BUDGET);
        }
    }
}

impl SnapshotPager {
    fn resolve(&self, page: PageRef, admit: bool) -> Result<ReadNode<'_>, FilePageError> {
        if page == self.read.btree.root() {
            if self.read.failed.load(Ordering::Acquire) {
                return Err(FilePageError::NeedsReopen);
            }
            if let Some(node) = self.root.get() {
                return Ok(ReadNode::Root(node));
            }
            let node = self.load(page, admit)?;
            return Ok(ReadNode::Root(self.root.get_or_init(|| node)));
        }
        self.load(page, admit).map(ReadNode::Shared)
    }

    /// Resolves a page for this snapshot. Storage is read without holding the history lock.
    ///
    /// Only a publication writes the tree file while the database is open, and it does so
    /// inside the history write lock, after incrementing `publications`. A load notes the
    /// count, reads and decodes the image unlocked, then retakes the read lock: an unchanged
    /// count means no publication overlapped the read, so the image is the committed one
    /// this snapshot sees (no retained prior image existed for it, and none can appear
    /// without a publication). Otherwise the page may have a prior image now, or the read
    /// may have seen a newer or partly written image: the load discards it and checks again.
    /// After [`UNLOCKED_ATTEMPTS`] it reads under the lock, as before, so it always finishes.
    fn load(&self, page: PageRef, admit: bool) -> Result<Arc<Node>, FilePageError> {
        if let Some(node) = self.private_copy(page) {
            return Ok(node);
        }
        if let Visible::Node(node) = self.visible(page, false)? {
            return Ok(node);
        }
        let _gate = self.read.load_gates[page.id().get() as usize % LOAD_GATES]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // A loader that held the gate may have admitted the page meanwhile.
        let mut publications = match self.visible(page, true)? {
            Visible::Node(node) => return Ok(node),
            Visible::Load(publications) => publications,
        };
        for _ in 0..UNLOCKED_ATTEMPTS {
            let loaded = self.read.load_node(page);
            #[cfg(test)]
            {
                // Taken out while it runs, so a hook may itself read through a snapshot.
                let hook = self.read.load_hook.lock().unwrap().take();
                if let Some(mut hook) = hook {
                    hook();
                    let mut slot = self.read.load_hook.lock().unwrap();
                    if slot.is_none() {
                        *slot = Some(hook);
                    }
                }
            }
            let state = self.read.read()?;
            if self.read.failed.load(Ordering::Acquire) {
                return Err(FilePageError::NeedsReopen);
            }
            if state.publications == publications {
                self.read.unlocked_loads.fetch_add(1, Ordering::Relaxed);
                let node = state.cache.admit_loaded(page, loaded?, admit);
                self.keep(&state, page, &node);
                return Ok(node);
            }
            self.read.load_retries.fetch_add(1, Ordering::Relaxed);
            if let Some(prior) = state.prior(page, self.pin.sequence) {
                self.read.historical_reads.fetch_add(1, Ordering::Relaxed);
                return prior.node(page);
            }
            if let Some(node) = state.cache.coalesced(page) {
                return Ok(node);
            }
            publications = state.publications;
        }
        let state = self.read.read()?;
        if self.read.failed.load(Ordering::Acquire) {
            return Err(FilePageError::NeedsReopen);
        }
        if let Some(prior) = state.prior(page, self.pin.sequence) {
            self.read.historical_reads.fetch_add(1, Ordering::Relaxed);
            return prior.node(page);
        }
        if let Some(node) = state.cache.coalesced(page) {
            return Ok(node);
        }
        self.read.locked_loads.fetch_add(1, Ordering::Relaxed);
        let node = self.read.load_node(page)?;
        let node = state.cache.admit_loaded(page, node, admit);
        self.keep(&state, page, &node);
        Ok(node)
    }

    /// This thread's private copy of `page`, if it took one from the committed state this
    /// snapshot sees and no commit has been published since. Takes no lock.
    fn private_copy(&self, page: PageRef) -> Option<Arc<Node>> {
        if self.read.reader_cache_pages == 0 || self.read.failed.load(Ordering::Acquire) {
            return None;
        }
        let version = Version {
            epoch: self.read.epoch.publications.load(Ordering::Acquire),
            sequence: self.pin.sequence,
        };
        READER_CACHE
            .try_with(|cache| cache.try_borrow().ok()?.get(&self.read, version, page))
            .ok()
            .flatten()
    }

    /// Takes a private copy of the committed `node` for this thread, when this snapshot sees
    /// the latest commit (so no older version can apply to it). The caller holds the history
    /// read lock that `state` came from.
    fn keep(&self, state: &History, page: PageRef, node: &Node) {
        // Leaves are many and each is rarely read twice in a row by one thread, so copying them
        // costs a page copy per miss for few hits. Interior nodes and the root are on every path.
        if self.read.reader_cache_pages == 0 || self.pin.sequence != state.sequence {
            return;
        }
        let second_touch = node.is_leaf() && page != self.read.btree.root();
        let version = Version {
            epoch: state.publications,
            sequence: state.sequence,
        };
        let _ = READER_CACHE.try_with(|cache| {
            if let Ok(mut cache) = cache.try_borrow_mut() {
                cache.insert(
                    &self.read,
                    version,
                    self.read.reader_cache_pages,
                    page,
                    node,
                    second_touch,
                );
            }
        });
    }

    /// The node this snapshot sees if it is retained or cached, or else the publication
    /// count to load it against.
    fn visible(&self, page: PageRef, recheck: bool) -> Result<Visible, FilePageError> {
        let state = self.read.read()?;
        if self.read.failed.load(Ordering::Acquire) {
            return Err(FilePageError::NeedsReopen);
        }
        if let Some(prior) = state.prior(page, self.pin.sequence) {
            self.read.historical_reads.fetch_add(1, Ordering::Relaxed);
            return prior.node(page).map(Visible::Node);
        }
        let cached = if recheck {
            state.cache.coalesced(page)
        } else {
            state.cache.lookup(page)
        };
        Ok(match cached {
            Some(node) => {
                self.keep(&state, page, &node);
                Visible::Node(node)
            }
            None => Visible::Load(state.publications),
        })
    }
}

enum Visible {
    Node(Arc<Node>),
    Load(u64),
}

/// Unlocked read attempts before a snapshot load reads under the history lock.
const UNLOCKED_ATTEMPTS: usize = 2;
/// Load gates shared by all pages; a collision only serializes two unrelated misses.
const LOAD_GATES: usize = 64;

struct ImageReader<'a>(&'a SnapshotFile);

impl ReadState {
    /// Reads and decodes a page for a snapshot, with the checks
    /// [`TransactionConfig::check_pages_on_read`] asks for. The node keeps the buffer the page was
    /// read into, so the load copies the page once, from the file.
    fn load_node(&self, page: PageRef) -> Result<Node, FilePageError> {
        let image = self.file.read_image_vec(page.id())?;
        let payload_len = decode_page(&image, page.id(), page.generation())?
            .payload
            .len();
        Ok(Node::from_image(
            image,
            PAGE_HEADER_SIZE,
            payload_len,
            self.check_pages_on_read,
        )?)
    }
}

impl crate::write_back::CommittedNodes for ReadState {
    fn committed(&self, page: PageRef) -> Option<Arc<Node>> {
        if self.failed.load(Ordering::Acquire) {
            return None;
        }
        self.read().ok()?.cache.peek(page)
    }
}

macro_rules! read_only_pager {
    () => {
        fn free_pages(&self) -> usize {
            0
        }
        fn allocate(&mut self, _: &[u8]) -> Result<PageRef, Self::Error> {
            Err(Error::LimitExceeded.into())
        }
        fn write(&mut self, _: PageRef, _: &[u8]) -> Result<(), Self::Error> {
            Err(Error::LimitExceeded.into())
        }
        fn free(&mut self, _: PageRef) -> Result<(), Self::Error> {
            Err(Error::LimitExceeded.into())
        }
        fn read(&self, page: PageRef) -> Result<std::borrow::Cow<'_, [u8]>, Self::Error> {
            self.read_with(page, |payload| {
                Ok(std::borrow::Cow::Owned(payload.to_vec()))
            })
        }
    };
}

impl TreePager for ImageReader<'_> {
    type Error = FilePageError;
    fn allocated_pages(&self) -> usize {
        0
    }
    read_only_pager!();

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, FilePageError> {
        let image = self.0.read_image(page.id())?;
        Ok(decode(
            decode_page(&image, page.id(), page.generation())?.payload,
        )?)
    }
}

impl TreePager for SnapshotPager {
    type Error = FilePageError;
    fn allocated_pages(&self) -> usize {
        self.pin.pages
    }
    read_only_pager!();

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, FilePageError> {
        let state = self.read.read()?;
        if self.read.failed.load(Ordering::Acquire) {
            return Err(FilePageError::NeedsReopen);
        }
        if let Some(prior) = state.prior(page, self.pin.sequence) {
            return Ok(decode(&prior.node(page)?.encode())?);
        }
        ImageReader(&self.read.file).read_with(page, decode)
    }
}

pub(crate) type Writes = BTreeMap<Vec<u8>, Option<Vec<u8>>>;

/// A private key overlay on a registered read snapshot. Commit consumes it.
pub struct WriteTransaction {
    read: ReadTransaction,
    id: u64,
    writes: WriteSet,
    checked: BTreeSet<Vec<u8>>,
    /// Keys in `checked` that are not also in `writes`. Maintained by every overlay change
    /// so the distinct-key limit costs O(1) per mutation instead of a scan of `checked`.
    checked_only: usize,
    ranges: Vec<CheckedRange>,
    bytes: usize,
    /// Overlay changes made while a savepoint is open, oldest first; empty otherwise. Rolling
    /// a savepoint back undoes the entries recorded after it opened, newest first.
    undo: Vec<Undo>,
    /// The keys of the `undo` entries, concatenated in the same order. One buffer, so recording
    /// a change does not allocate for its key.
    undo_keys: Vec<u8>,
    /// Open savepoints. Changes are recorded in `undo` only while this is non-zero.
    savepoints: usize,
    /// Bumped whenever a catalog record in `writes` is set or removed, savepoint rollback
    /// included. The snapshot never changes, so catalog reads made at one version stay valid
    /// until the next bump.
    catalog_version: u64,
    /// The snapshot leaves that `contains_near` searched: one per key range checked in a row
    /// (a primary key and each unique index).
    near: LeafSet,
    /// An empty list whose allocation the next [`WriteTransaction::apply_entries`] caller
    /// fills, so a row with indexes does not allocate one each time.
    entries: Vec<(Vec<u8>, Vec<u8>)>,
}

/// One recorded overlay change. Its key is the last `key_len` bytes of `undo_keys` once every
/// later entry has been popped.
struct Undo {
    key_len: usize,
    change: Change,
}

enum Change {
    /// `writes[key]` was set; the value is the entry it replaced (`None`: the key was absent).
    Write(Option<Option<Vec<u8>>>),
    /// The key was added to `checked`.
    Checked,
}

/// Undo key buffer kept between savepoints; a larger one is released when they close.
const UNDO_KEYS_KEPT: usize = 64 * 1024;

/// A half-open key range `[lower, upper)` validated at commit: the commit fails with
/// `Conflict` if any key in it was committed after this transaction's snapshot.
pub(crate) type CheckedRange = (Vec<u8>, Vec<u8>);

/// Where a savepoint opened: the undo log length, the number of check ranges and the byte
/// charge. Ranges and the log only grow while it is open, so these restore the overlay.
#[derive(Clone, Copy)]
struct Mark {
    undo: usize,
    ranges: usize,
    bytes: usize,
}

impl WriteTransaction {
    pub fn transaction_id(&self) -> u64 {
        self.id
    }
    pub fn snapshot_sequence(&self) -> u64 {
        self.read.commit_sequence()
    }

    /// [`ReadTransaction::catalog_changed`] for this transaction's snapshot. It says nothing
    /// about this transaction's own catalog writes; see [`Self::catalog_version`].
    pub(crate) fn catalog_changed(&self) -> (u64, u64) {
        self.read.catalog_changed()
    }

    /// Distinct keys held by the overlay or a commit-time check, each counted once.
    fn key_count(&self) -> usize {
        self.writes.len() + self.ranges.len() + self.checked_only
    }

    /// Recomputes `key_count` from scratch; test oracle for the maintained counter.
    #[cfg(test)]
    fn recount(&self) -> usize {
        self.writes.len()
            + self.ranges.len()
            + self
                .checked
                .iter()
                .filter(|key| !self.writes.contains_key(key.as_slice()))
                .count()
    }

    /// Identifies the catalog state this transaction sees; see the field.
    pub(crate) fn catalog_version(&self) -> u64 {
        self.catalog_version
    }

    fn note_catalog_change(&mut self, key: &[u8]) {
        if is_catalog_key(key) {
            self.catalog_version += 1;
        }
    }

    fn insert_write(&mut self, key: Vec<u8>, value: Option<Vec<u8>>) -> Option<Option<Vec<u8>>> {
        self.note_catalog_change(&key);
        let checked = self.checked.contains(&key);
        let previous = self.writes.insert(key, value);
        if checked && previous.is_none() {
            self.checked_only -= 1;
        }
        previous
    }

    fn remove_write(&mut self, key: &[u8]) {
        self.note_catalog_change(key);
        if self.writes.remove(key).is_some() && self.checked.contains(key) {
            self.checked_only += 1;
        }
    }

    fn insert_checked(&mut self, key: Vec<u8>) -> bool {
        let only = !self.writes.contains_key(&key);
        let inserted = self.checked.insert(key);
        if inserted && only {
            self.checked_only += 1;
        }
        inserted
    }

    fn remove_checked(&mut self, key: &[u8]) {
        if self.checked.remove(key) && !self.writes.contains_key(key) {
            self.checked_only -= 1;
        }
    }

    /// Stages a write. Keys reserved by the relational layer are refused with
    /// `ReservedKey` on relational databases. Reads of such keys remain allowed.
    pub fn put(&mut self, key: &[u8], bytes: &[u8]) -> Result<(), DatabaseError> {
        self.reject_reserved(key)?;
        self.set(key, Some(bytes))
    }

    /// Stages a deletion. Subject to the same reserved-key guard as `put`.
    pub fn delete(&mut self, key: &[u8]) -> Result<(), DatabaseError> {
        self.reject_reserved(key)?;
        self.set(key, None)
    }

    /// Relational layer only: stages a write to a reserved key, bypassing the guard.
    pub(crate) fn put_reserved(&mut self, key: &[u8], bytes: &[u8]) -> Result<(), DatabaseError> {
        self.set(key, Some(bytes))
    }

    /// Relational layer only: stages a deletion of a reserved key, bypassing the guard.
    pub(crate) fn delete_reserved(&mut self, key: &[u8]) -> Result<(), DatabaseError> {
        self.set(key, None)
    }

    fn reject_reserved(&self, key: &[u8]) -> Result<(), DatabaseError> {
        let relational = self.read.shared.relational.load(Ordering::Acquire);
        if key == META || (relational && is_reserved_key(key)) {
            Err(DatabaseError::ReservedKey)
        } else {
            Ok(())
        }
    }

    fn set(&mut self, key: &[u8], value: Option<&[u8]>) -> Result<(), DatabaseError> {
        let config = self.read.shared.config;
        let len = value.map_or(0, <[u8]>::len);
        if key.len() > MAX_KEY_SIZE || len > MAX_VALUE_SIZE {
            return Err(DatabaseError::WriteLimit);
        }
        let prior = self.writes.get(key);
        let known = prior.is_some() || self.checked.contains(key);
        if !known && self.key_count() >= config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        let old = match prior {
            Some(value) => key.len() + value.as_ref().map_or(0, Vec::len),
            None if self.checked.contains(key) => key.len(),
            None => 0,
        };
        let bytes = (self.bytes - old)
            .checked_add(key.len() + len)
            .ok_or(DatabaseError::WriteLimit)?;
        if bytes > config.max_write_bytes {
            return Err(DatabaseError::WriteLimit);
        }
        let key = key.to_vec();
        if self.savepoints == 0 {
            self.insert_write(key, value.map(<[u8]>::to_vec));
        } else {
            self.undo_keys.extend_from_slice(&key);
            let key_len = key.len();
            let prior = self.insert_write(key, value.map(<[u8]>::to_vec));
            self.undo.push(Undo {
                key_len,
                change: Change::Write(prior),
            });
        }
        self.bytes = bytes;
        Ok(())
    }

    /// Atomically stages a bounded relational operation and its catalog dependency.
    pub(crate) fn apply(
        &mut self,
        writes: Writes,
        check: Option<Vec<u8>>,
    ) -> Result<(), DatabaseError> {
        let config = self.read.shared.config;
        let check = check.filter(|key| !self.checked.contains(key));
        let mut bytes = self.bytes;
        let mut count = self.key_count();
        for (key, value) in &writes {
            let len = value.as_ref().map_or(0, Vec::len);
            if key.len() > MAX_KEY_SIZE || len > MAX_VALUE_SIZE {
                return Err(DatabaseError::WriteLimit);
            }
            match self.writes.get(key) {
                Some(old) => bytes -= key.len() + old.as_ref().map_or(0, Vec::len),
                None if self.checked.contains(key) => bytes -= key.len(),
                None => count += 1,
            }
            bytes = bytes
                .checked_add(key.len() + len)
                .ok_or(DatabaseError::WriteLimit)?;
        }
        // A check key already in the overlay or the batch is charged by that entry.
        if let Some(key) = &check
            && !self.writes.contains_key(key.as_slice())
            && !writes.contains_key(key.as_slice())
        {
            bytes = bytes
                .checked_add(key.len())
                .ok_or(DatabaseError::WriteLimit)?;
            count += 1;
        }
        if bytes > config.max_write_bytes || count > config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        if self.savepoints == 0 {
            for (key, value) in writes {
                self.insert_write(key, value);
            }
            if let Some(key) = check {
                self.insert_checked(key);
            }
        } else {
            for (key, value) in writes {
                self.undo_keys.extend_from_slice(&key);
                let key_len = key.len();
                let prior = self.insert_write(key, value);
                self.undo.push(Undo {
                    key_len,
                    change: Change::Write(prior),
                });
            }
            if let Some(key) = check {
                self.record_checked(&key);
                self.insert_checked(key);
            }
        }
        self.bytes = bytes;
        Ok(())
    }

    /// `apply` for one row with no index entries: same limits, charges, conflict check and undo,
    /// without building a map for the row or searching the overlay more than once.
    pub(crate) fn apply_row(
        &mut self,
        key: Vec<u8>,
        value: Vec<u8>,
        check: &[u8],
    ) -> Result<(), DatabaseError> {
        // Only a transaction's first write to a table adds the check key.
        if !self.checked.contains(check) {
            return self.apply(Writes::from([(key, Some(value))]), Some(check.to_vec()));
        }
        if key.len() > MAX_KEY_SIZE || value.len() > MAX_VALUE_SIZE {
            return Err(DatabaseError::WriteLimit);
        }
        let config = self.read.shared.config;
        let count = self.key_count();
        let key_len = key.len();
        let checked = self.checked.contains(&key);
        self.note_catalog_change(&key);
        let old = match self.writes.get(&key) {
            Some(prior) => key_len + prior.as_ref().map_or(0, Vec::len),
            None if checked => key_len,
            None if count >= config.max_write_keys => {
                return Err(DatabaseError::WriteLimit);
            }
            None => 0,
        };
        let bytes = (self.bytes - old)
            .checked_add(key_len + value.len())
            .ok_or(DatabaseError::WriteLimit)?;
        if bytes > config.max_write_bytes {
            return Err(DatabaseError::WriteLimit);
        }
        if self.savepoints > 0 {
            self.undo_keys.extend_from_slice(&key);
        }
        let prior = self.writes.insert(key, Some(value));
        if prior.is_none() && checked {
            self.checked_only -= 1;
        }
        if self.savepoints > 0 {
            self.undo.push(Undo {
                key_len,
                change: Change::Write(prior),
            });
        }
        self.bytes = bytes;
        Ok(())
    }

    /// `apply` for a row and its index entries, whose keys must be distinct: same limits, charges,
    /// conflict check and undo, without building a map or searching the overlay twice per key.
    /// An empty list to fill for [`Self::apply_entries`], which keeps its allocation.
    pub(crate) fn take_entries(&mut self) -> Vec<(Vec<u8>, Vec<u8>)> {
        std::mem::take(&mut self.entries)
    }

    pub(crate) fn apply_entries(
        &mut self,
        mut entries: Vec<(Vec<u8>, Vec<u8>)>,
        check: &[u8],
    ) -> Result<(), DatabaseError> {
        let config = self.read.shared.config;
        // Charging every key as new can only overestimate. When even that fits, nothing below
        // can fail; otherwise `apply` works out the exact charge before changing anything.
        let mut most = Some(self.bytes);
        for (key, value) in &entries {
            if key.len() > MAX_KEY_SIZE || value.len() > MAX_VALUE_SIZE {
                return Err(DatabaseError::WriteLimit);
            }
            most = most.and_then(|bytes| bytes.checked_add(key.len() + value.len()));
        }
        let fits = most.is_some_and(|bytes| bytes <= config.max_write_bytes)
            && self.key_count() + entries.len() <= config.max_write_keys;
        if !fits || !self.checked.contains(check) {
            let writes = entries
                .into_iter()
                .map(|(key, value)| (key, Some(value)))
                .collect();
            return self.apply(writes, Some(check.to_vec()));
        }
        for (key, value) in entries.drain(..) {
            let key_len = key.len();
            let added = key_len + value.len();
            if self.savepoints > 0 {
                self.undo_keys.extend_from_slice(&key);
            }
            let checked = self.checked.contains(&key);
            self.note_catalog_change(&key);
            let prior = self.writes.insert(key, Some(value));
            let old = match &prior {
                Some(old) => key_len + old.as_ref().map_or(0, Vec::len),
                None if checked => {
                    self.checked_only -= 1;
                    key_len
                }
                None => 0,
            };
            self.bytes = self.bytes - old + added;
            if self.savepoints > 0 {
                self.undo.push(Undo {
                    key_len,
                    change: Change::Write(prior),
                });
            }
        }
        self.entries = entries;
        Ok(())
    }

    /// Records that `key`, not yet in `checked`, is about to be added to it.
    fn record_checked(&mut self, key: &[u8]) {
        self.undo_keys.extend_from_slice(key);
        self.undo.push(Undo {
            key_len: key.len(),
            change: Change::Checked,
        });
    }

    /// Registers `key` as a commit-time read dependency: the commit fails with `Conflict` if a
    /// transaction that committed after this snapshot wrote it. Charged as `apply` charges its
    /// check key, and undone by savepoint rollback.
    pub(crate) fn check_key(&mut self, key: Vec<u8>) -> Result<(), DatabaseError> {
        if self.checked.contains(&key) || self.writes.contains_key(&key) {
            return Ok(());
        }
        let config = self.read.shared.config;
        let bytes = self
            .bytes
            .checked_add(key.len())
            .ok_or(DatabaseError::WriteLimit)?;
        if bytes > config.max_write_bytes || self.key_count() >= config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        if self.savepoints > 0 {
            self.record_checked(&key);
        }
        self.insert_checked(key);
        self.bytes = bytes;
        Ok(())
    }

    /// Registers a phantom check over `[lower, upper)`. The commit fails with `Conflict` if a
    /// transaction that committed after this snapshot wrote any key in the range. The range is
    /// charged as one key plus its bound bytes against the write limits. A range identical to one
    /// already registered is not charged again.
    pub(crate) fn check_range(
        &mut self,
        lower: Vec<u8>,
        upper: Vec<u8>,
    ) -> Result<(), DatabaseError> {
        if lower >= upper || self.ranges.iter().any(|(l, u)| *l == lower && *u == upper) {
            return Ok(());
        }
        let config = self.read.shared.config;
        let bytes = self
            .bytes
            .checked_add(lower.len() + upper.len())
            .ok_or(DatabaseError::WriteLimit)?;
        if bytes > config.max_write_bytes || self.key_count() >= config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        self.ranges.push((lower, upper));
        self.bytes = bytes;
        Ok(())
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, DatabaseError> {
        self.with_value(key, <[u8]>::to_vec)
    }

    pub fn with_value<T>(
        &self,
        key: &[u8],
        get: impl FnOnce(&[u8]) -> T,
    ) -> Result<Option<T>, DatabaseError> {
        match self.writes.get(key) {
            Some(value) => Ok(value.as_deref().map(get)),
            None => self.read.with_value(key, get),
        }
    }

    /// Whether `key` is visible. Remembers the snapshot leaf it searched, so a run of nearby
    /// keys descends the tree once per leaf. The snapshot is fixed and the overlay is consulted
    /// first, so neither this transaction's writes nor later commits make the leaf stale.
    pub(crate) fn contains_near(&mut self, key: &[u8]) -> Result<bool, DatabaseError> {
        if let Some(value) = self.writes.get(key) {
            return Ok(value.is_some());
        }
        let pager = &self.read.pager;
        // A reused leaf skips the root, where a descent makes this check.
        if pager.read.failed.load(Ordering::Acquire) {
            return Err(FilePageError::NeedsReopen.into());
        }
        Ok(pager
            .read
            .btree
            .with_value_near(pager, SnapshotPager::resolve, &mut self.near, key, |_| ())?
            .is_some())
    }

    /// Merges the private overlay with snapshot rows, returning at most limit.
    /// Prefer the lending read cursor when a write overlay is unnecessary.
    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
        limit: usize,
    ) -> Result<Vec<Entry>, DatabaseError> {
        if limit > self.read.shared.config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        let empty = match (lower, upper) {
            (Bound::Included(low), Bound::Included(high)) => low > high,
            (
                Bound::Included(low) | Bound::Excluded(low),
                Bound::Included(high) | Bound::Excluded(high),
            ) => low >= high,
            _ => false,
        };
        let mut result = Vec::new();
        if empty || limit == 0 {
            return Ok(result);
        }
        let mut snapshot = self.read.scan(lower, upper)?;
        let mut changes = self.writes.range(lower, upper).peekable();
        let mut row = snapshot.next_entry()?;
        while result.len() < limit {
            match (row, changes.peek()) {
                (Some((key, value)), overlay)
                    if overlay.is_none_or(|(other, _)| key < other.as_slice()) =>
                {
                    result.push((key.to_vec(), value.to_vec()));
                    if result.len() < limit {
                        row = snapshot.next_entry()?;
                    }
                }
                (base, Some((key, value))) => {
                    let consume_base = base.is_some_and(|(base, _)| base == key.as_slice());
                    if let Some(value) = value {
                        result.push((key.to_vec(), value.to_vec()));
                    }
                    changes.next();
                    if consume_base && result.len() < limit {
                        row = snapshot.next_entry()?;
                    }
                }
                _ => break,
            }
        }
        Ok(result)
    }

    /// Opens a savepoint. Dropping it restores the bounded write overlay.
    ///
    /// Opening costs O(1): changes made while it is open are recorded in an undo log, so a
    /// rollback costs O(changes since the savepoint), whatever the size of the overlay.
    pub fn savepoint(&mut self) -> WriteSavepoint<'_> {
        let mark = Mark {
            undo: self.undo.len(),
            ranges: self.ranges.len(),
            bytes: self.bytes,
        };
        self.savepoints += 1;
        WriteSavepoint {
            transaction: self,
            mark: Some(mark),
        }
    }

    /// Closes the innermost savepoint, keeping its changes. Its log entries stay while an outer
    /// savepoint is open, so that one can still roll them back.
    fn keep_savepoint(&mut self) {
        self.savepoints -= 1;
        if self.savepoints == 0 {
            self.undo.clear();
            self.undo_keys.clear();
            self.undo_keys.shrink_to(UNDO_KEYS_KEPT);
        }
    }

    /// Closes the innermost savepoint, undoing every change made since `mark`.
    fn undo_savepoint(&mut self, mark: Mark) {
        // Newest first. Popping keeps the log borrow short so each undo can use the helpers.
        while self.undo.len() > mark.undo {
            let entry = self.undo.pop().expect("undo entry above the mark");
            let key = self
                .undo_keys
                .split_off(self.undo_keys.len() - entry.key_len);
            match entry.change {
                Change::Write(Some(prior)) => {
                    self.insert_write(key, prior);
                }
                Change::Write(None) => self.remove_write(&key),
                Change::Checked => self.remove_checked(&key),
            }
        }
        self.ranges.truncate(mark.ranges);
        self.bytes = mark.bytes;
        self.savepoints -= 1;
        if self.savepoints == 0 {
            self.undo_keys.shrink_to(UNDO_KEYS_KEPT);
        }
    }

    /// Keeps savepoint changes on success and rolls them back on error or unwind.
    pub fn with_savepoint<T>(
        &mut self,
        operation: impl FnOnce(&mut WriteSavepoint<'_>) -> Result<T, DatabaseError>,
    ) -> Result<T, DatabaseError> {
        let mut savepoint = self.savepoint();
        let result = operation(&mut savepoint);
        if result.is_ok() {
            savepoint.release();
        }
        result
    }

    pub fn rollback(self) {}
    pub fn cancel(self) {
        self.rollback();
    }

    pub fn commit(self) -> Result<CommitReceipt, DatabaseError> {
        let Self {
            read,
            id,
            writes,
            checked,
            ranges,
            near,
            ..
        } = self;
        // Publication replaces these nodes; do not keep them alive while waiting for it.
        drop(near);
        let ReadTransaction { pager, shared } = read;
        let db = Database { shared };
        let (reply, result) = sync_channel(1);
        let request = WriteRequest {
            snapshot: pager,
            id,
            writes,
            checked,
            ranges,
            reply,
            submitted: db.shared.profiled.then(Instant::now),
        };
        if let Some(request) = db.shared.commit_here(request) {
            db.send(Command::Write(request))?;
        }
        let (outcome, spent) = result
            .recv()
            .map_err(|_| DatabaseError::OutcomeUnknown(None))?;
        // Freed here, on the thread that allocated it; see `CommitReply`.
        drop(spent);
        outcome
    }
}

/// A single private rollback boundary borrowing its write transaction.
pub struct WriteSavepoint<'a> {
    transaction: &'a mut WriteTransaction,
    /// `None` once released.
    mark: Option<Mark>,
}

impl WriteSavepoint<'_> {
    pub(crate) fn transaction_mut(&mut self) -> &mut WriteTransaction {
        self.transaction
    }

    pub fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), DatabaseError> {
        self.transaction.put(key, value)
    }

    pub fn delete(&mut self, key: &[u8]) -> Result<(), DatabaseError> {
        self.transaction.delete(key)
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, DatabaseError> {
        self.transaction.get(key)
    }

    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
        limit: usize,
    ) -> Result<Vec<Entry>, DatabaseError> {
        self.transaction.range(lower, upper, limit)
    }

    /// Retains the changes and returns control to the write transaction.
    pub fn release(mut self) {
        if self.mark.take().is_some() {
            self.transaction.keep_savepoint();
        }
    }

    pub fn rollback(self) {}
}

impl Drop for WriteSavepoint<'_> {
    fn drop(&mut self) {
        if let Some(mark) = self.mark.take() {
            self.transaction.undo_savepoint(mark);
        }
    }
}

struct WriteRequest {
    snapshot: SnapshotPager,
    id: u64,
    writes: WriteSet,
    checked: BTreeSet<Vec<u8>>,
    ranges: Vec<CheckedRange>,
    reply: SyncSender<CommitReply>,
    submitted: Option<Instant>,
}

/// A commit's outcome, with the write set handed back so that the committing thread frees it.
/// Its keys and values were allocated there; freeing them on the commit worker contends with
/// that thread's next allocations for the allocator's lock.
type CommitReply = (Result<CommitReceipt, DatabaseError>, Option<Spent>);

struct Spent {
    _writes: WriteSet,
    _checked: BTreeSet<Vec<u8>>,
}

impl WriteRequest {
    /// Releases the snapshot, then sends the outcome and hands the write set back.
    fn answer(
        self,
        outcome: Result<CommitReceipt, DatabaseError>,
        sample: Option<&mut CommitGroupSample>,
    ) {
        let Self {
            snapshot,
            writes,
            checked,
            reply,
            ..
        } = self;
        release_snapshot(snapshot, sample);
        let spent = Spent {
            _writes: writes,
            _checked: checked,
        };
        if let Err(std::sync::mpsc::SendError((_, spent))) = reply.send((outcome, Some(spent))) {
            drop(spent);
        }
    }
}

enum Command {
    Write(WriteRequest),
    Checkpoint(SyncSender<Result<Option<WalCheckpoint>, DatabaseError>>),
    Rotate(SyncSender<Result<Option<WalStart>, DatabaseError>>),
    /// Shutdown's checkpoint; the last command before the queue closes.
    Final(SyncSender<Result<(), DatabaseError>>),
    /// The whole-file checks a clean-close open skips.
    Verify(SyncSender<Result<(), DatabaseError>>),
}

/// Checkpoint counters shared between the commit worker and [`Database::stats`].
#[derive(Default)]
struct CheckpointCounters {
    automatic: AtomicU64,
    manual: AtomicU64,
    failures: AtomicU64,
    wal_bytes_since: AtomicU64,
    wal_bytes: AtomicU64,
    commits_since: AtomicU64,
    wal_bytes_appended: AtomicU64,
    automatic_micros: AtomicU64,
    max_micros: AtomicU64,
    clean_close_failures: AtomicU64,
    delayed_anchors: AtomicU64,
}

impl CheckpointCounters {
    fn record_duration(&self, started: Instant, automatic: bool) {
        let micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        if automatic {
            self.automatic_micros.fetch_add(micros, Ordering::Relaxed);
        }
        self.max_micros.fetch_max(micros, Ordering::Relaxed);
    }

    fn snapshot(&self) -> CheckpointStats {
        CheckpointStats {
            automatic: self.automatic.load(Ordering::Relaxed),
            manual: self.manual.load(Ordering::Relaxed),
            failures: self.failures.load(Ordering::Relaxed),
            wal_bytes_since: self.wal_bytes_since.load(Ordering::Relaxed),
            wal_bytes: self.wal_bytes.load(Ordering::Relaxed),
            commits_since: self.commits_since.load(Ordering::Relaxed),
            wal_bytes_appended: self.wal_bytes_appended.load(Ordering::Relaxed),
            automatic_micros: self.automatic_micros.load(Ordering::Relaxed),
            max_micros: self.max_micros.load(Ordering::Relaxed),
            clean_close_failures: self.clean_close_failures.load(Ordering::Relaxed),
            delayed_anchors: self.delayed_anchors.load(Ordering::Relaxed),
        }
    }
}

/// The worker's view of work since the last checkpoint.
struct CheckpointTracker {
    policy: CheckpointPolicy,
    /// WAL end offset right after the last checkpoint (or open).
    mark: u64,
    commits: u64,
    /// WAL bytes appended before the last reset.
    appended: u64,
    /// Bytes since the mark, captured just before a checkpoint changes the WAL.
    pending: u64,
}

impl CheckpointTracker {
    fn new(policy: CheckpointPolicy, tree: &WalTree) -> Self {
        Self {
            policy,
            mark: tree.wal_bytes(),
            commits: 0,
            appended: 0,
            pending: 0,
        }
    }

    fn bytes_since(&self, tree: &WalTree) -> u64 {
        tree.wal_bytes().saturating_sub(self.mark)
    }

    /// Captures the bytes since the mark before a checkpoint or rotation resets the WAL.
    fn note(&mut self, tree: &WalTree) {
        self.pending = self.bytes_since(tree);
    }

    fn due(&self, tree: &WalTree) -> bool {
        self.policy
            .wal_bytes
            .is_some_and(|limit| self.bytes_since(tree) >= limit)
            || self
                .policy
                .commits
                .is_some_and(|limit| self.commits >= limit)
    }

    fn publish(&self, tree: &WalTree, counters: &CheckpointCounters) {
        counters
            .wal_bytes_since
            .store(self.bytes_since(tree), Ordering::Relaxed);
        counters
            .wal_bytes
            .store(tree.wal_bytes(), Ordering::Relaxed);
        counters
            .commits_since
            .store(self.commits, Ordering::Relaxed);
        counters.wal_bytes_appended.store(
            self.appended.saturating_add(self.bytes_since(tree)),
            Ordering::Relaxed,
        );
    }

    /// Restarts the counts after a successful checkpoint or rotation.
    fn reset(&mut self, tree: &WalTree, counters: &CheckpointCounters) {
        self.appended = self.appended.saturating_add(self.pending);
        self.pending = 0;
        self.mark = tree.wal_bytes();
        self.commits = 0;
        self.publish(tree, counters);
    }
}

/// Rotates when the tree has an alternate WAL, otherwise only checkpoints.
fn checkpoint_or_rotate(read: &ReadState, tree: &mut WalTree) -> Result<(), WalTreeError> {
    #[cfg(test)]
    if read.fail_checkpoint.swap(false, Ordering::AcqRel) {
        return Err(FilePageError::Io(std::io::Error::other("injected checkpoint failure")).into());
    }
    #[cfg(not(test))]
    let _ = read;
    if tree.rotation_available() {
        tree.rotate_wal().map(drop)
    } else {
        tree.checkpoint().map(drop)
    }
}

fn coordinate(
    state: &SharedCoordinator,
    read: &ReadState,
    pending: Receiver<Command>,
    window: Duration,
) {
    let counters = &read.checkpoints;
    let mut barrier = None;
    loop {
        // Read under the lock, then released while waiting, so a committing thread can take it.
        // A failed database records nothing more, so its waiting boundary is no deadline: the
        // worker would wake for it at once, skip it and wake again, using a whole core.
        let anchor_due = match state.lock() {
            Ok(_) if read.failed.load(Ordering::Acquire) => None,
            Ok(guard) => guard.as_ref().and_then(|state| state.tree.anchor_due()),
            Err(_) => return,
        };
        let command = match barrier.take() {
            Some(command) => Some(command),
            None => match next_command(&pending, read, anchor_due) {
                Next::Command(command) => Some(command),
                Next::Closed => None,
                Next::AnchorDue | Next::Nudged => {
                    #[cfg(test)]
                    read.idle_wakes.fetch_add(1, Ordering::Relaxed);
                    let Ok(mut guard) = state.lock() else {
                        return;
                    };
                    if let Some(state) = guard.as_mut() {
                        idle_work(state, read);
                    }
                    continue;
                }
            },
        };
        let Ok(mut guard) = state.lock() else {
            return;
        };
        let Some(coordinator) = guard.as_mut() else {
            return;
        };
        let Coordinator { tree, tracker, .. } = coordinator;
        match command {
            Some(Command::Write(first)) => {
                // A commit made on its own thread may have reached a threshold; its checkpoint
                // runs before the next group, as it would have run right after that commit.
                maintain_if_due(coordinator, read);
                let mut group = Vec::with_capacity(MAX_GROUP_COMMITS);
                let drain_start = coordinator.samples.as_ref().map(|_| Instant::now());
                group.push(first);
                barrier = drain_group(&pending, read, &mut group, window);
                serve_group(coordinator, read, group, drain_start);
                // Never start maintenance ahead of a queued command (maintenance or a write
                // that already closed the drain). The next group re-checks the thresholds.
                if barrier.is_none() {
                    maintain_if_due(coordinator, read);
                }
            }
            Some(Command::Checkpoint(reply)) => {
                tracker.note(tree);
                let began = Instant::now();
                let result = maintenance(read, || tree.checkpoint());
                counters.record_duration(began, false);
                record_manual(&result, tracker, tree, counters);
                let _ = reply.send(result);
            }
            Some(Command::Rotate(reply)) => {
                tracker.note(tree);
                let began = Instant::now();
                let result = maintenance(read, || tree.rotate_wal());
                counters.record_duration(began, false);
                record_manual(&result, tracker, tree, counters);
                let _ = reply.send(result);
            }
            Some(Command::Final(reply)) => {
                let result = if read.failed.load(Ordering::Acquire) {
                    Err(DatabaseError::Closed)
                } else {
                    tracker.note(tree);
                    let began = Instant::now();
                    let result = maintenance(read, || checkpoint_or_rotate(read, tree));
                    counters.record_duration(began, false);
                    // Only a checkpoint that left nothing after it may be recorded. A failed
                    // write costs the next open its fast path, not this shutdown.
                    if result.is_ok() && tree.write_clean_close().is_err() {
                        counters
                            .clean_close_failures
                            .fetch_add(1, Ordering::Relaxed);
                    }
                    result
                };
                record_manual(&result, tracker, tree, counters);
                let _ = reply.send(result);
            }
            Some(Command::Verify(reply)) => {
                let result = if read.failed.load(Ordering::Acquire) {
                    Err(DatabaseError::Closed)
                } else {
                    tree.verify().map(drop).map_err(DatabaseError::from)
                };
                let _ = reply.send(result);
            }
            None => {
                // The handles are gone. Record the last commits so the next open finds the
                // journal current; they are in the synced WAL either way.
                if !read.failed.load(Ordering::Acquire) {
                    let _ = tree.anchor();
                }
                // Dropping the tree here closes the files, as when the worker owned it.
                *guard = None;
                return;
            }
        }
    }
}

/// Commits one group of requests and answers each, then publishes the checkpoint counters.
/// The worker calls it for a drained group, a committing thread for its own request.
fn serve_group(
    coordinator: &mut Coordinator,
    read: &ReadState,
    mut group: Vec<WriteRequest>,
    drain_start: Option<Instant>,
) {
    let Coordinator {
        tree,
        tracker,
        history_limit,
        samples,
    } = coordinator;
    let history_limit = *history_limit;
    let started = samples.as_ref().map(|_| Instant::now());
    let mut sample = started.map(|start| CommitGroupSample {
        requests: group.len(),
        first_transaction_id: group[0].id,
        formation: drain_start.map_or(Duration::ZERO, |received| start - received),
        max_queue_wait: group
            .iter()
            .filter_map(|request| request.submitted)
            .map(|submitted| start.saturating_duration_since(submitted))
            .max()
            .unwrap_or_default(),
        ..CommitGroupSample::default()
    });
    match commit_group(tree, read, &group, history_limit, sample.as_mut()) {
        Ok(outcomes) => {
            let _tail = profile::scope(Phase::CommitTail);
            for (request, outcome) in group.into_iter().zip(outcomes) {
                if outcome.is_ok() {
                    tracker.commits += 1;
                }
                request.answer(outcome, sample.as_mut());
            }
        }
        Err(NotPersisted(error)) if group.len() == 1 => {
            let request = group.pop().expect("single request");
            request.answer(Err(error), sample.as_mut());
        }
        Err(NotPersisted(_)) => {
            // The failed attempt did not append WAL. Resolve each
            // accepted request independently in admission order.
            if let Some(sample) = &mut sample {
                sample.retried = true;
            }
            for request in group {
                let outcome = commit_group(
                    tree,
                    read,
                    std::slice::from_ref(&request),
                    history_limit,
                    None,
                )
                .map_err(|NotPersisted(error)| error)
                .and_then(|mut result| result.pop().expect("single outcome"));
                if outcome.is_ok() {
                    tracker.commits += 1;
                }
                request.answer(outcome, sample.as_mut());
            }
        }
    }
    if let (Some(samples), Some(started), Some(mut sample)) = (samples.as_ref(), started, sample) {
        sample.service = started.elapsed();
        let _ = samples.try_send(sample);
    }
    tracker.publish(tree, &read.checkpoints);
}

/// Runs an automatic checkpoint or rotation if a threshold is reached.
fn maintain_if_due(coordinator: &mut Coordinator, read: &ReadState) {
    let Coordinator { tree, tracker, .. } = coordinator;
    let counters = &read.checkpoints;
    if read.failed.load(Ordering::Acquire) || !tracker.due(tree) {
        return;
    }
    tracker.note(tree);
    let began = Instant::now();
    let result = maintenance(read, || checkpoint_or_rotate(read, tree));
    counters.record_duration(began, true);
    match result {
        Ok(()) => {
            counters.automatic.fetch_add(1, Ordering::Relaxed);
            tracker.reset(tree, counters);
        }
        Err(_) => {
            counters.failures.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// What the worker does with no command waiting: write a journal record whose delay has
/// passed, and run maintenance that a commit on another thread left due.
fn idle_work(coordinator: &mut Coordinator, read: &ReadState) {
    let counters = &read.checkpoints;
    if !read.failed.load(Ordering::Acquire)
        && coordinator
            .tree
            .anchor_due()
            .is_some_and(|due| due <= Instant::now())
    {
        // The commits are acknowledged and their WAL bytes synced; only the journal record
        // naming them waited. A failure closes the database like a failed checkpoint.
        match maintenance(read, || coordinator.tree.anchor()) {
            Ok(()) => counters.delayed_anchors.fetch_add(1, Ordering::Relaxed),
            Err(_) => counters.failures.fetch_add(1, Ordering::Relaxed),
        };
    }
    maintain_if_due(coordinator, read);
}

fn record_manual<T>(
    result: &Result<T, DatabaseError>,
    tracker: &mut CheckpointTracker,
    tree: &WalTree,
    counters: &CheckpointCounters,
) {
    match result {
        Ok(_) => {
            counters.manual.fetch_add(1, Ordering::Relaxed);
            tracker.reset(tree, counters);
        }
        Err(DatabaseError::Closed) => {}
        Err(_) => {
            counters.failures.fetch_add(1, Ordering::Relaxed);
        }
    }
}

enum Next {
    Command(Command),
    Closed,
    /// No command arrived before the waiting journal record was due.
    AnchorDue,
    /// A thread that committed on its own left the worker something to do.
    Nudged,
}

fn next_command(
    pending: &Receiver<Command>,
    read: &ReadState,
    anchor_due: Option<Instant>,
) -> Next {
    // Parking outside the channel keeps its receiver-waiter lock off the
    // destruction path. Unpark supplies a token even before the worker parks.
    loop {
        match pending.try_recv() {
            Ok(command) => {
                read.queued.fetch_sub(1, Ordering::AcqRel);
                return Next::Command(command);
            }
            Err(TryRecvError::Disconnected) => return Next::Closed,
            Err(TryRecvError::Empty) => {
                if read.nudged.swap(false, Ordering::AcqRel) {
                    return Next::Nudged;
                }
                match anchor_due {
                    None => thread::park(),
                    Some(due) => {
                        let now = Instant::now();
                        if now >= due {
                            return Next::AnchorDue;
                        }
                        thread::park_timeout(due - now);
                    }
                }
            }
        }
    }
}

fn drain_group(
    pending: &Receiver<Command>,
    read: &ReadState,
    group: &mut Vec<WriteRequest>,
    window: Duration,
) -> Option<Command> {
    let mut idle_since = None;
    while group.len() < MAX_GROUP_COMMITS {
        let command = match pending.try_recv() {
            Ok(command) => {
                read.queued.fetch_sub(1, Ordering::AcqRel);
                command
            }
            Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) if group.len() >= 2 && !window.is_zero() => {
                let idle = idle_since.get_or_insert_with(Instant::now);
                if idle.elapsed() >= window {
                    break;
                }
                thread::yield_now();
                continue;
            }
            Err(TryRecvError::Empty) => break,
        };
        match command {
            Command::Write(request) => group.push(request),
            // Keep the first maintenance command as a FIFO barrier.
            other => return Some(other),
        }
    }
    None
}

fn release_snapshot(snapshot: SnapshotPager, sample: Option<&mut CommitGroupSample>) {
    if let Some(sample) = sample {
        let start = Instant::now();
        drop(snapshot);
        sample.pin_release += start.elapsed();
    } else {
        drop(snapshot);
    }
}

fn maintenance<T>(
    read: &ReadState,
    operation: impl FnOnce() -> Result<T, WalTreeError>,
) -> Result<T, DatabaseError> {
    if read.failed.load(Ordering::Acquire) {
        return Err(DatabaseError::Closed);
    }
    operation().map_err(|error| {
        // Tree sync or an uncertain generation change can poison the writer.
        // Close the shared view conservatively until the files are reopened.
        read.failed.store(true, Ordering::Release);
        error.into()
    })
}

fn select_requests(read: &ReadState, group: &[WriteRequest]) -> Result<Vec<usize>, DatabaseError> {
    let state = read.read()?;
    if read.failed.load(Ordering::Acquire) {
        return Err(DatabaseError::Closed);
    }
    // A lone writer at the published boundary has neither a newer commit
    // nor an earlier group member to conflict with (including range checks).
    if let [request] = group
        && request.snapshot.pin.sequence == state.sequence
    {
        return Ok(vec![0]);
    }
    let mut earlier = BTreeSet::new();
    let mut selected = Vec::new();
    for (index, request) in group.iter().enumerate() {
        let sequence = request.snapshot.pin.sequence;
        let conflict = request.writes.keys().chain(&request.checked).any(|key| {
            earlier.contains(key.as_slice())
                || state
                    .keys
                    .get(key.as_slice())
                    .is_some_and(|version| *version > sequence)
        }) || request.ranges.iter().any(|(lower, upper)| {
            let bounds = (
                Bound::Included(lower.as_slice()),
                Bound::Excluded(upper.as_slice()),
            );
            earlier.range::<[u8], _>(bounds).next().is_some()
                || state
                    .keys
                    .range::<[u8], _>(bounds)
                    .any(|(_, version)| *version > sequence)
        });
        if !conflict {
            selected.push(index);
            // Only subsequent requests can conflict with this group's writes.
            if index + 1 < group.len() {
                earlier.extend(request.writes.keys().map(Vec::as_slice));
            }
        }
    }
    Ok(selected)
}

type Outcomes = Vec<Result<CommitReceipt, DatabaseError>>;

/// A group failure proven to have occurred before any WAL append for the group, so no
/// member can be durable. Only this type lets the coordinator retry group members.
/// Failures after persistence begins are never returned as `Err`; they become per-request
/// `Storage` or `OutcomeUnknown` outcomes inside `Ok`.
struct NotPersisted(DatabaseError);

/// Selection and staging finished without touching the WAL.
enum Prepared<'a> {
    /// Nothing to persist: every request conflicted or no request wrote a key.
    Done(Outcomes),
    Persist(Box<PreparedGroup<'a>>),
}

struct PreparedGroup<'a> {
    selected: Vec<usize>,
    sequences: Vec<Option<u64>>,
    outcomes: Outcomes,
    wal: crate::wal_file::PreparedWalGroup,
    stage: PreparedStage,
    end: u64,
    reservation: HistoryReservation<'a>,
    /// The versions this group replaces, read now because another snapshot was already open.
    /// `None` leaves the decision to publication, which reads them only if one arrives.
    before: Option<Vec<(PageId, RetainedNode)>>,
    key_charge: usize,
}

/// Reads the committed version of every page the stage replaces.
fn capture_history(
    read: &ReadState,
    group: &[WriteRequest],
    pager: &FilePager,
    stage: &PreparedStage,
    end: u64,
) -> Result<Vec<(PageId, RetainedNode)>, FilePageError> {
    let _scope = profile::scope(Phase::HistCapture);
    #[cfg(test)]
    read.captures.fetch_add(1, Ordering::Relaxed);
    #[cfg(test)]
    if read.fail_capture.load(Ordering::Relaxed) {
        return Err(FilePageError::Io(std::io::Error::other(
            "injected capture failure",
        )));
    }
    #[cfg(feature = "staging-profile")]
    let observers = other_snapshots(read, group);
    #[cfg(not(feature = "staging-profile"))]
    let _ = (read, group, end);
    let mut before = Vec::new();
    for frame in stage.frames() {
        let image = pager.before_image(frame.id, |generation, payload| {
            Ok(RetainedNode::new(generation, payload.into()))
        })?;
        if let Some(image) = image {
            profile::count(Counter::HistoryCaptured, 1);
            #[cfg(feature = "staging-profile")]
            {
                let observable = note_version(frame.id.get(), end, &observers);
                profile::count(
                    if observable {
                        Counter::HistoryObservablePages
                    } else {
                        Counter::HistoryUnobservablePages
                    },
                    1,
                );
            }
            before.push((frame.id, image));
        }
    }
    Ok(before)
}

fn commit_group(
    tree: &mut WalTree,
    read: &ReadState,
    group: &[WriteRequest],
    limit: usize,
    mut sample: Option<&mut CommitGroupSample>,
) -> Result<Outcomes, NotPersisted> {
    let mut clock = sample.as_ref().map(|_| Instant::now());
    let prepared =
        prepare_commit(tree, read, group, limit, &mut sample, &mut clock).map_err(NotPersisted)?;
    Ok(match prepared {
        Prepared::Done(outcomes) => outcomes,
        // Infallible at the group level by construction: there is no `?` past this point.
        Prepared::Persist(prepared) => persist_commit(tree, read, group, *prepared, sample, clock),
    })
}

/// Everything before the WAL append. Any error here leaves every request unpersisted.
fn prepare_commit<'a>(
    tree: &mut WalTree,
    read: &'a ReadState,
    group: &[WriteRequest],
    limit: usize,
    sample: &mut Option<&mut CommitGroupSample>,
    clock: &mut Option<Instant>,
) -> Result<Prepared<'a>, DatabaseError> {
    let selected = {
        let _scope = profile::scope(Phase::CommitSelect);
        select_requests(read, group)?
    };
    let mut outcomes: Outcomes = group.iter().map(|_| Err(DatabaseError::Conflict)).collect();
    if selected.is_empty() {
        return Ok(Prepared::Done(outcomes));
    }
    let batch_scope = profile::scope(Phase::CommitBatch);
    let borrowed: Vec<Vec<_>> = selected
        .iter()
        .map(|&index| {
            group[index]
                .writes
                .iter()
                .map(|(key, value)| match value {
                    Some(value) => WalMutation::Insert { key, value },
                    None => WalMutation::Delete { key },
                })
                .collect()
        })
        .collect();
    let batches: Vec<_> = selected
        .iter()
        .zip(&borrowed)
        .map(|(&index, mutations)| WalWriteBatch {
            transaction_id: group[index].id,
            mutations,
        })
        .collect();
    let mut sequences = Vec::with_capacity(selected.len());
    drop(batch_scope);
    profile::count(Counter::Commits, 1);
    let (wal, stage) = tree.prepare_shared_group(&batches, |seq| sequences.push(seq))?;
    if let Some(sample) = sample {
        sample.persistence.staging = lap(clock);
    }
    let Some(end) = wal.last_sequence() else {
        for &index in &selected {
            outcomes[index] = Ok(CommitReceipt {
                transaction_id: group[index].id,
                commit_sequence: None,
            });
        }
        return Ok(Prepared::Done(outcomes));
    };

    // Reserve space before allocating any historical images. This upper bound
    // also charges overwritten free slots, which cannot be reached by a snapshot.
    let slots = tree.shared_page_slots();
    let page_count = stage
        .frames()
        .filter(|frame| frame.id.get() <= slots)
        .count();
    let key_charge = selected
        .iter()
        .zip(&sequences)
        .filter(|(_, sequence)| sequence.is_some())
        .flat_map(|(&index, _)| group[index].writes.keys())
        .try_fold(0usize, |bytes, key| {
            bytes.checked_add(KEY_CHARGE + key.len())
        });
    let worst_case =
        key_charge.and_then(|keys| page_count.checked_mul(PAGE_CHARGE)?.checked_add(keys));
    let reservation = {
        let _scope = profile::scope(Phase::HistReserve);
        HistoryReservation::new(read, worst_case, limit, group.len())?
    };
    if let Some(sample) = sample {
        sample.history_reservation = lap(clock);
    }

    profile::count(Counter::FramesStaged, page_count as u64);
    #[cfg(feature = "staging-profile")]
    profile::count(
        if other_snapshots(read, group).is_empty() {
            Counter::HistoryUnobservableCommits
        } else {
            Counter::HistoryObservableCommits
        },
        1,
    );
    // Most versions are replaced while no other snapshot is open, so nobody can ever read them.
    // Read them ahead of the flushes only if someone can already see them; otherwise
    // publication checks again.
    let before = if reservation.retain && read.pins.has_outside(group.len())? {
        Some(capture_history(
            read,
            group,
            tree.shared_pager(),
            &stage,
            end,
        )?)
    } else {
        None
    };
    Ok(Prepared::Persist(Box::new(PreparedGroup {
        selected,
        sequences,
        outcomes,
        wal,
        stage,
        end,
        reservation,
        before,
        // Validated by the reservation, or unused because it retains nothing.
        key_charge: key_charge.unwrap_or(0),
    })))
}

/// The WAL append, journal advance and publication. Returns one outcome per request and
/// never a group-level error, so no caller can mistake a persisted group for a retryable one.
fn persist_commit(
    tree: &mut WalTree,
    read: &ReadState,
    group: &[WriteRequest],
    prepared: PreparedGroup<'_>,
    mut sample: Option<&mut CommitGroupSample>,
    mut clock: Option<Instant>,
) -> Outcomes {
    let PreparedGroup {
        selected,
        sequences,
        mut outcomes,
        wal,
        stage,
        end,
        mut reservation,
        mut before,
        key_charge,
    } = prepared;
    let mut io = WalCommitPhaseTimings::default();
    if let Some(sample) = &mut sample {
        sample.history_capture = lap(&mut clock);
    }
    let persist_timings = sample.as_ref().map(|_| &mut io);
    let persisted = tree.publish_shared_group(wal, stage, persist_timings, |pager, stage| {
        // The physical page write and the visibility switch are indivisible
        // to page resolution and snapshot acquisition. WAL and journal I/O
        // already completed without taking this gate.
        #[cfg(test)]
        let hook = read.publication_hook.lock().unwrap().take();
        #[cfg(test)]
        let fail = hook.is_some_and(|hook| (hook.before)());
        // A snapshot that arrived during the flushes needs the versions being replaced. Read
        // them before taking the gate, so that other readers do not wait for it.
        if before.is_none() && read.pins.has_outside(group.len())? {
            let started = sample.as_ref().map(|_| Instant::now());
            before = Some(capture_history(read, group, pager, &stage, end)?);
            if let (Some(sample), Some(started)) = (&mut sample, started) {
                sample.history_capture += started.elapsed();
            }
        }
        let mut gate_clock = sample.as_ref().map(|_| Instant::now());
        let mut state = {
            let _scope = profile::scope(Phase::PubGate);
            read.write()?
        };
        if let Some(sample) = &mut sample {
            sample.publication_gate_wait = lap(&mut gate_clock);
        }
        #[cfg(test)]
        let mut gated = read.gated_hook.lock().unwrap().take();
        #[cfg(test)]
        if let Some(hook) = &mut gated {
            hook(false);
        }
        // A schema change is recorded before any snapshot can start at `end`: a snapshot that
        // starts there and reads the old value would trust a table descriptor it validated
        // before this commit. Older snapshots that read the new value only re-read the
        // catalog. The write set is ordered, so a catalog key is among its first two (after an
        // empty key).
        if selected.iter().zip(&sequences).any(|(&index, sequence)| {
            sequence.is_some()
                && group[index]
                    .writes
                    .keys()
                    .take(2)
                    .any(|key| is_catalog_key(key))
        }) {
            read.epoch.catalog.store(end, Ordering::Release);
        }
        // Without captured versions, the boundary has to move before any image is written, and
        // only while no other snapshot exists. One that arrives later starts at the new
        // boundary and waits for this gate. One that arrived just before it is served by
        // reading the versions here.
        let mut advanced = false;
        if before.is_none() {
            advanced = {
                let _scope = profile::scope(Phase::PubPins);
                read.pins
                    .publish_if_owned(end, stage.allocated_pages(), group.len())?
            };
            if !advanced {
                before = Some(capture_history(read, group, pager, &stage, end)?);
            }
        }
        #[cfg(test)]
        if let Some(mut hook) = gated {
            hook(true);
        }
        // Before any image is written: an unlocked snapshot load overlapping this section
        // sees a different count afterwards, even if the write fails part way.
        state.publications = state.publications.wrapping_add(1);
        read.epoch
            .publications
            .store(state.publications, Ordering::Release);
        {
            let _scope = profile::scope(Phase::PubInvalidate);
            state.cache.invalidate(stage.frames().map(|frame| frame.id));
        }
        let published = stage.published_nodes();
        let result = pager.publish(stage);
        if let Some(sample) = &mut sample {
            sample.persistence.publication = Some(lap(&mut gate_clock));
        }
        #[cfg(test)]
        let result = result.and_then(|()| {
            if fail {
                return Err(FilePageError::Io(std::io::Error::other(
                    "injected pre-visibility failure",
                )));
            }
            Ok(())
        });
        if let Err(error) = result {
            read.failed.store(true, Ordering::Release);
            return Err(error);
        }
        #[cfg(test)]
        let published = if read.share_published.load(Ordering::Relaxed) {
            published
        } else {
            Vec::new()
        };
        {
            let _scope = profile::scope(Phase::PubAdmit);
            for (page, node) in &published {
                state.cache.admit_published(*page, node);
            }
        }
        drop(published);
        // Keep the history write gate until all images and conflict keys are
        // installed. New pins can register, but cannot resolve pages through
        // this gate until publication completes. Group pins never read again.
        let retain = !advanced && {
            let _scope = profile::scope(Phase::PubPins);
            read.pins
                .publish(end, pager.allocated_pages(), group.len())
                .inspect_err(|_| {
                    read.failed.store(true, Ordering::Release);
                })?
        };
        if retain {
            let _history_scope = profile::scope(Phase::PubHistory);
            let before = before.unwrap_or_default();
            state.bytes += key_charge + before.len() * PAGE_CHARGE;
            for (id, image) in before {
                state.prior.insert((id, end), image);
                state.retired.push_back((end, Retired::Page(id)));
            }
            for (&index, sequence) in selected.iter().zip(&sequences) {
                if sequence.is_some() {
                    for key in group[index].writes.keys() {
                        let key = Arc::<[u8]>::from(key.as_slice());
                        state.keys.insert(Arc::clone(&key), end);
                        state.retired.push_back((end, Retired::Key(key)));
                        profile::count(Counter::HistoryKeys, 1);
                    }
                }
            }
        }
        state.pending_bytes = 0;
        state.sequence = end;
        reservation.armed = false;
        if let Some(sample) = &mut sample {
            sample.visibility = lap(&mut gate_clock);
        }
        Ok(())
    });
    if let Some(sample) = &mut sample {
        sample.persistence.wal_append = io.wal_append;
        sample.persistence.wal_sync = io.wal_sync;
        sample.persistence.journal = io.journal;
    }

    match persisted {
        Ok(()) => {
            for (&index, commit_sequence) in selected.iter().zip(sequences) {
                outcomes[index] = Ok(CommitReceipt {
                    transaction_id: group[index].id,
                    commit_sequence,
                });
            }
        }
        Err(error) => {
            let uncertain = matches!(
                error,
                WalTreeError::Wal(WalFileError::CommitUnknown(_) | WalFileError::NeedsReopen)
                    | WalTreeError::Page(FilePageError::NeedsReopen)
                    | WalTreeError::BoundaryUpdateFailed { .. }
                    | WalTreeError::RecoveryRequired { .. }
            );
            if uncertain {
                read.failed.store(true, Ordering::Release);
            }
            let error = Arc::new(error);
            for &index in &selected {
                outcomes[index] = Err(if uncertain {
                    DatabaseError::OutcomeUnknown(Some(Arc::clone(&error)))
                } else {
                    DatabaseError::Storage(Arc::clone(&error))
                });
            }
        }
    }
    outcomes
}

/// Snapshot sequences pinned by anything other than this group's own writers (profiling only).
#[cfg(feature = "staging-profile")]
fn other_snapshots(read: &ReadState, group: &[WriteRequest]) -> Vec<u64> {
    let mut all = read.pins.sequences().unwrap_or_default();
    for request in group {
        if let Some(at) = all.iter().position(|&s| s == request.snapshot.pin.sequence) {
            all.swap_remove(at);
        }
    }
    all
}

/// Records that `page` gets a new version at `end` and returns whether the replaced version
/// could be read by any snapshot in `observers` (profiling only).
#[cfg(feature = "staging-profile")]
fn note_version(page: u64, end: u64, observers: &[u64]) -> bool {
    use std::{collections::HashMap, sync::Mutex};
    static CREATED: Mutex<Option<HashMap<u64, u64>>> = Mutex::new(None);
    let mut guard = CREATED.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let created = map.insert(page, end).unwrap_or(0);
    observers.iter().any(|&s| s >= created && s < end)
}

fn lap(clock: &mut Option<Instant>) -> Duration {
    let now = Instant::now();
    let previous = clock.replace(now).expect("profiling start");
    now.duration_since(previous)
}

/// The only writer can reserve at most one pending set. On pressure,
/// a group that owns all existing pins may publish without retaining history.
struct HistoryReservation<'a> {
    read: &'a ReadState,
    retain: bool,
    armed: bool,
}

impl<'a> HistoryReservation<'a> {
    fn new(
        read: &'a ReadState,
        bytes: Option<usize>,
        limit: usize,
        group_pins: usize,
    ) -> Result<Self, DatabaseError> {
        let mut state = read.write()?;
        read.reclaim_locked(&mut state, GC_BUDGET)?;
        // The routine budget keeps commits short. When the charge still does not fit, keep
        // reclaiming eligible history before rejecting: rejection would otherwise depend on
        // how much reclaimable history happened to be queued, not on what live readers need.
        // Each round removes at least one entry and the queue is bounded by the history
        // limit. The gate is released between rounds so page resolution never waits for more
        // than one round. Only this worker reserves, so nothing else can claim the space.
        if let Some(charge) = bytes {
            while charge > limit - state.bytes && read.reclaim_locked(&mut state, GC_BUDGET)? > 0 {
                drop(state);
                std::thread::yield_now();
                state = read.write()?;
            }
        }
        let mut retain = true;
        if let Some(bytes) = bytes.filter(|&charge| charge <= limit - state.bytes) {
            state.pending_bytes = bytes;
        } else if read.pins.pause_if_owned(group_pins)? {
            // Every existing pin belongs to a request owned by this worker.
            // Pause admission until the commit finishes or fails.
            retain = false;
        } else {
            return Err(DatabaseError::HistoryFull);
        }
        Ok(Self {
            read,
            retain,
            armed: true,
        })
    }
}

impl Drop for HistoryReservation<'_> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        if let Ok(mut state) = self.read.write() {
            state.pending_bytes = 0;
            if !self.retain && self.read.pins.resume().is_err() {
                self.read.failed.store(true, Ordering::Release);
            }
        }
    }
}

#[cfg(test)]
type GatedHook = Box<dyn FnMut(bool) + Send>;

#[cfg(test)]
struct PublicationHook {
    before: Box<dyn FnOnce() -> bool + Send>,
}

#[cfg(test)]
mod tests;
