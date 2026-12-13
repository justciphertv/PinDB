// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Transactional access to one WAL tree, with volatile page before-images.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    ops::Bound,
    path::Path,
    sync::{
        Arc, RwLock, RwLockReadGuard, RwLockWriteGuard,
        atomic::{AtomicU64, Ordering},
        mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
    },
    thread::{self, JoinHandle},
};

use pindb_types::{Error, PageId};

use crate::{
    btree::{
        BTree, BufferPoolConfig, BufferPoolStats, Cursor, Entry, EntryRef, MAX_KEY_SIZE,
        MAX_VALUE_SIZE, Node, NodeCache, read_node,
    },
    file_pages::{FilePageError, SnapshotFile},
    format::{PAGE_SIZE, PageImage, decode_page},
    pager::{PageRef, TreePager},
    wal_file::{WalCheckpoint, WalFileError, WalStart},
    wal_tree::{MAX_GROUP_COMMITS, WalMutation, WalTree, WalTreeError, WalWriteBatch},
};

const PAGE_CHARGE: usize = PAGE_SIZE + 192;
const KEY_CHARGE: usize = 192;
const GC_BUDGET: usize = 64;
const MAX_RESOURCE_SLOTS: usize = 65_536;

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
    TransactionLimit,
    WriteLimit,
    QueueFull,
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
            Self::TransactionLimit => f.write_str("active transaction or identifier limit reached"),
            Self::WriteLimit => f.write_str("transaction write-set or range-result limit reached"),
            Self::QueueFull => f.write_str("transaction queue is full"),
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
    pub buffer_pool: BufferPoolStats,
}

/// A cloneable handle to a database opened by one transaction coordinator.
#[derive(Clone)]
pub struct Database {
    shared: Arc<Shared>,
}

struct Shared {
    read: Arc<ReadState>,
    commands: Option<SyncSender<Command>>,
    worker: Option<JoinHandle<()>>,
    config: TransactionConfig,
    next_id: AtomicU64,
}

impl Drop for Shared {
    fn drop(&mut self) {
        self.commands.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Database {
    pub fn create(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(WalTree::create(tree, wal, max_pages, start)?, config)
    }

    pub fn open(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        Self::from_tree(WalTree::open(tree, wal, max_pages, start)?, config)
    }

    /// Transfers exclusive ownership of an initialized or recovered WalTree.
    pub fn from_tree(tree: WalTree, config: TransactionConfig) -> Result<Self, DatabaseError> {
        validate_config(config)?;
        let (btree, file, sequence, pages) = tree.shared_read_parts()?;
        let cache = NodeCache::with_config(btree.root(), config.buffer_pool)
            .map_err(FilePageError::from)?;
        let read = Arc::new(ReadState {
            btree,
            file,
            historical_reads: AtomicU64::new(0),
            current: RwLock::new(History {
                sequence,
                pages,
                cache,
                active: BTreeMap::new(),
                readers: 0,
                writers: 0,
                prior: BTreeMap::new(),
                keys: BTreeMap::new(),
                retired: VecDeque::new(),
                bytes: 0,
                pending_bytes: 0,
                reclaimed: 0,
                healthy: true,
            }),
        });
        let (commands, pending) = sync_channel(config.max_pending_writes);
        let worker_read = Arc::clone(&read);
        let worker = thread::Builder::new()
            .name("pincore-transactions".into())
            .spawn(move || coordinate(tree, &worker_read, pending, config.max_history_bytes))
            .map_err(FilePageError::Io)?;
        Ok(Self {
            shared: Arc::new(Shared {
                read,
                commands: Some(commands),
                worker: Some(worker),
                config,
                next_id: AtomicU64::new(1),
            }),
        })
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
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| DatabaseError::TransactionLimit)?;
        Ok(WriteTransaction {
            read,
            id,
            writes: BTreeMap::new(),
            bytes: 0,
        })
    }

    fn begin(&self, write: bool) -> Result<ReadTransaction, DatabaseError> {
        let read = &self.shared.read;
        let mut state = read.write()?;
        if !state.healthy {
            return Err(DatabaseError::Closed);
        }
        if state.readers + state.writers >= self.shared.config.max_active_transactions {
            return Err(DatabaseError::TransactionLimit);
        }
        let (sequence, pages) = (state.sequence, state.pages);
        *state.active.entry(sequence).or_default() += 1;
        if write {
            state.writers += 1;
        } else {
            state.readers += 1;
        }
        Ok(ReadTransaction {
            pager: SnapshotPager {
                read: Arc::clone(read),
                sequence,
                pages,
                write,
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

    pub fn stats(&self) -> Result<TransactionStats, DatabaseError> {
        let state = self.shared.read.read()?;
        Ok(TransactionStats {
            commit_sequence: state.sequence,
            active_readers: state.readers,
            active_writers: state.writers,
            oldest_snapshot: state.active.first_key_value().map(|(&key, _)| key),
            retained_pages: state.prior.len(),
            accounted_history_bytes: state.bytes + state.pending_bytes,
            reclaimed_entries: state.reclaimed,
            historical_page_reads: self.shared.read.historical_reads.load(Ordering::Relaxed),
            buffer_pool: state.cache.details(),
        })
    }

    /// Reclaims at most the given number of eligible history entries.
    pub fn reclaim_versions(&self, limit: usize) -> Result<usize, DatabaseError> {
        Ok(self.shared.read.write()?.reclaim(limit))
    }

    /// Waits for the writer and releases the files when this is the sole handle.
    pub fn shutdown(self) -> Result<(), DatabaseError> {
        let mut shared = Arc::try_unwrap(self.shared).map_err(|_| DatabaseError::InUse)?;
        shared.commands.take();
        if let Some(worker) = shared.worker.take() {
            worker.join().map_err(|_| DatabaseError::Closed)?;
        }
        Ok(())
    }

    fn send(&self, command: Command) -> Result<(), DatabaseError> {
        self.shared
            .commands
            .as_ref()
            .ok_or(DatabaseError::Closed)?
            .try_send(command)
            .map_err(|error| match error {
                TrySendError::Full(_) => DatabaseError::QueueFull,
                TrySendError::Disconnected(_) => DatabaseError::Closed,
            })
    }
}

fn validate_config(config: TransactionConfig) -> Result<(), DatabaseError> {
    if !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_active_transactions)
        || !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_pending_writes)
        || !(1..=MAX_RESOURCE_SLOTS).contains(&config.max_write_keys)
        || config.max_write_bytes == 0
        || config.max_history_bytes < PAGE_CHARGE
    {
        return Err(DatabaseError::TransactionLimit);
    }
    Ok(())
}

struct ReadState {
    btree: BTree,
    file: SnapshotFile,
    historical_reads: AtomicU64,
    current: RwLock<History>,
}

impl ReadState {
    fn read(&self) -> Result<RwLockReadGuard<'_, History>, FilePageError> {
        self.current.read().map_err(|_| FilePageError::NeedsReopen)
    }

    fn write(&self) -> Result<RwLockWriteGuard<'_, History>, FilePageError> {
        self.current.write().map_err(|_| FilePageError::NeedsReopen)
    }
}

struct History {
    sequence: u64,
    pages: usize,
    cache: NodeCache,
    active: BTreeMap<u64, usize>,
    readers: usize,
    writers: usize,
    prior: BTreeMap<(PageId, u64), Box<PageImage>>,
    keys: BTreeMap<Arc<[u8]>, u64>,
    retired: VecDeque<(u64, Retired)>,
    bytes: usize,
    pending_bytes: usize,
    reclaimed: u64,
    healthy: bool,
}

enum Retired {
    Page(PageId),
    Key(Arc<[u8]>),
}

impl History {
    fn remove_pin(&mut self, sequence: u64, write: bool) {
        let count = self.active.get_mut(&sequence).expect("registered snapshot");
        *count -= 1;
        if *count == 0 {
            self.active.remove(&sequence);
        }
        if write {
            self.writers -= 1;
        } else {
            self.readers -= 1;
        }
        self.reclaim(GC_BUDGET);
    }

    fn prior(&self, page: PageRef, sequence: u64) -> Option<&PageImage> {
        if sequence == self.sequence {
            return None;
        }
        self.prior
            .range((
                Bound::Excluded((page.id(), sequence)),
                Bound::Included((page.id(), u64::MAX)),
            ))
            .next()
            .map(|(_, image)| image.as_ref())
    }

    fn reclaim(&mut self, limit: usize) -> usize {
        let oldest = self
            .active
            .first_key_value()
            .map_or(self.sequence, |(&oldest, _)| oldest);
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
        self.pager.sequence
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
}

pub struct ReadCursor<'a>(Cursor<'a, SnapshotPager>);

impl ReadCursor<'_> {
    pub fn next_entry(&mut self) -> Result<Option<EntryRef<'_>>, DatabaseError> {
        Ok(self.0.next_entry()?)
    }

    #[must_use]
    pub fn without_sibling_admission(mut self) -> Self {
        self.0 = self.0.without_sibling_admission();
        self
    }
}

struct SnapshotPager {
    read: Arc<ReadState>,
    sequence: u64,
    pages: usize,
    write: bool,
}

impl Drop for SnapshotPager {
    fn drop(&mut self) {
        if let Ok(mut state) = self.read.write() {
            state.remove_pin(self.sequence, self.write);
        }
    }
}

impl SnapshotPager {
    fn resolve(&self, page: PageRef, admit: bool) -> Result<Arc<Node>, FilePageError> {
        let state = self.read.read()?;
        if !state.healthy {
            return Err(FilePageError::NeedsReopen);
        }
        let prior = state.prior(page, self.sequence);
        let pager = ImageReader {
            file: &self.read.file,
            prior,
        };
        if prior.is_some() {
            self.read.historical_reads.fetch_add(1, Ordering::Relaxed);
            return read_node(&pager, page).map(Arc::new);
        }
        state.cache.load_guard(&pager, page, admit)
    }
}

struct ImageReader<'a> {
    file: &'a SnapshotFile,
    prior: Option<&'a PageImage>,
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
        if let Some(image) = self.prior {
            return Ok(decode(
                decode_page(image, page.id(), page.generation())?.payload,
            )?);
        }
        let image = self.file.read_image(page.id())?;
        Ok(decode(
            decode_page(&image, page.id(), page.generation())?.payload,
        )?)
    }
}

impl TreePager for SnapshotPager {
    type Error = FilePageError;
    fn allocated_pages(&self) -> usize {
        self.pages
    }
    read_only_pager!();

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, FilePageError> {
        let state = self.read.read()?;
        if !state.healthy {
            return Err(FilePageError::NeedsReopen);
        }
        ImageReader {
            file: &self.read.file,
            prior: state.prior(page, self.sequence),
        }
        .read_with(page, decode)
    }
}

type Writes = BTreeMap<Vec<u8>, Option<Vec<u8>>>;

/// A private key overlay on a registered read snapshot. Commit consumes it.
pub struct WriteTransaction {
    read: ReadTransaction,
    id: u64,
    writes: Writes,
    bytes: usize,
}

impl WriteTransaction {
    pub fn transaction_id(&self) -> u64 {
        self.id
    }
    pub fn snapshot_sequence(&self) -> u64 {
        self.read.commit_sequence()
    }

    pub fn put(&mut self, key: &[u8], bytes: &[u8]) -> Result<(), DatabaseError> {
        self.set(key, Some(bytes))
    }

    pub fn delete(&mut self, key: &[u8]) -> Result<(), DatabaseError> {
        self.set(key, None)
    }

    fn set(&mut self, key: &[u8], value: Option<&[u8]>) -> Result<(), DatabaseError> {
        let config = self.read.shared.config;
        let len = value.map_or(0, <[u8]>::len);
        if key.len() > MAX_KEY_SIZE || len > MAX_VALUE_SIZE {
            return Err(DatabaseError::WriteLimit);
        }
        let prior = self.writes.get(key);
        if prior.is_none() && self.writes.len() >= config.max_write_keys {
            return Err(DatabaseError::WriteLimit);
        }
        let old = prior.map_or(0, |value| key.len() + value.as_ref().map_or(0, Vec::len));
        let bytes = (self.bytes - old)
            .checked_add(key.len() + len)
            .ok_or(DatabaseError::WriteLimit)?;
        if bytes > config.max_write_bytes {
            return Err(DatabaseError::WriteLimit);
        }
        self.writes.insert(key.to_vec(), value.map(<[u8]>::to_vec));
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
        let mut changes = self.writes.range::<[u8], _>((lower, upper)).peekable();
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
    pub fn savepoint(&mut self) -> WriteSavepoint<'_> {
        let original = Some((self.writes.clone(), self.bytes));
        WriteSavepoint {
            transaction: self,
            original,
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
            read, id, writes, ..
        } = self;
        let ReadTransaction { pager, shared } = read;
        let db = Database { shared };
        let (reply, result) = sync_channel(1);
        db.send(Command::Write(WriteRequest {
            snapshot: pager,
            id,
            writes,
            reply,
        }))?;
        result
            .recv()
            .map_err(|_| DatabaseError::OutcomeUnknown(None))?
    }
}

/// A single private rollback boundary borrowing its write transaction.
pub struct WriteSavepoint<'a> {
    transaction: &'a mut WriteTransaction,
    original: Option<(Writes, usize)>,
}

impl WriteSavepoint<'_> {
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
        self.original.take();
    }

    pub fn rollback(self) {}
}

impl Drop for WriteSavepoint<'_> {
    fn drop(&mut self) {
        if let Some((writes, bytes)) = self.original.take() {
            self.transaction.writes = writes;
            self.transaction.bytes = bytes;
        }
    }
}

struct WriteRequest {
    snapshot: SnapshotPager,
    id: u64,
    writes: Writes,
    reply: SyncSender<Result<CommitReceipt, DatabaseError>>,
}

enum Command {
    Write(WriteRequest),
    Checkpoint(SyncSender<Result<Option<WalCheckpoint>, DatabaseError>>),
    Rotate(SyncSender<Result<Option<WalStart>, DatabaseError>>),
}

fn coordinate(
    mut tree: WalTree,
    read: &ReadState,
    pending: Receiver<Command>,
    history_limit: usize,
) {
    let mut barrier = None;
    loop {
        match barrier.take().or_else(|| pending.recv().ok()) {
            Some(Command::Write(first)) => {
                let mut group = Vec::with_capacity(MAX_GROUP_COMMITS);
                group.push(first);
                while group.len() < MAX_GROUP_COMMITS {
                    match pending.try_recv() {
                        Ok(Command::Write(request)) => group.push(request),
                        Ok(command) => {
                            barrier = Some(command);
                            break;
                        }
                        Err(_) => break,
                    }
                }
                match commit_group(&mut tree, read, &group, history_limit) {
                    Ok(outcomes) => {
                        for (request, outcome) in group.into_iter().zip(outcomes) {
                            let WriteRequest {
                                snapshot, reply, ..
                            } = request;
                            drop(snapshot);
                            let _ = reply.send(outcome);
                        }
                    }
                    Err(error) if group.len() == 1 => {
                        let request = group.pop().expect("single request");
                        drop(request.snapshot);
                        let _ = request.reply.send(Err(error));
                    }
                    Err(_) => {
                        // The failed attempt did not append WAL. Resolve each
                        // accepted request independently in admission order.
                        for request in group {
                            let outcome = commit_group(
                                &mut tree,
                                read,
                                std::slice::from_ref(&request),
                                history_limit,
                            )
                            .and_then(|mut result| result.pop().expect("single outcome"));
                            drop(request.snapshot);
                            let _ = request.reply.send(outcome);
                        }
                    }
                }
            }
            Some(Command::Checkpoint(reply)) => {
                let _ = reply.send(maintenance(read, || tree.checkpoint()));
            }
            Some(Command::Rotate(reply)) => {
                let _ = reply.send(maintenance(read, || tree.rotate_wal()));
            }
            None => return,
        }
    }
}

fn maintenance<T>(
    read: &ReadState,
    operation: impl FnOnce() -> Result<T, WalTreeError>,
) -> Result<T, DatabaseError> {
    if !read.read()?.healthy {
        return Err(DatabaseError::Closed);
    }
    operation().map_err(|error| {
        // Tree sync or an uncertain generation change can poison the writer.
        // Close the shared view conservatively until the files are reopened.
        if let Ok(mut state) = read.write() {
            state.healthy = false;
        }
        error.into()
    })
}

fn select_requests(read: &ReadState, group: &[WriteRequest]) -> Result<Vec<usize>, DatabaseError> {
    let state = read.read()?;
    if !state.healthy {
        return Err(DatabaseError::Closed);
    }
    let mut earlier = BTreeSet::new();
    let mut selected = Vec::new();
    for (index, request) in group.iter().enumerate() {
        let conflict = request.writes.keys().any(|key| {
            earlier.contains(key.as_slice())
                || state
                    .keys
                    .get(key.as_slice())
                    .is_some_and(|version| *version > request.snapshot.sequence)
        });
        if !conflict {
            selected.push(index);
            earlier.extend(request.writes.keys().map(Vec::as_slice));
        }
    }
    Ok(selected)
}

type Outcomes = Vec<Result<CommitReceipt, DatabaseError>>;

fn commit_group(
    tree: &mut WalTree,
    read: &ReadState,
    group: &[WriteRequest],
    limit: usize,
) -> Result<Outcomes, DatabaseError> {
    let selected = select_requests(read, group)?;
    let mut outcomes: Outcomes = group.iter().map(|_| Err(DatabaseError::Conflict)).collect();
    if selected.is_empty() {
        return Ok(outcomes);
    }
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
    let (wal, stage, _) = tree.prepare_shared_group(&batches, |seq| sequences.push(seq))?;
    let Some(end) = wal.last_sequence() else {
        for &index in &selected {
            outcomes[index] = Ok(CommitReceipt {
                transaction_id: group[index].id,
                commit_sequence: None,
            });
        }
        return Ok(outcomes);
    };

    // Capture only the live images that will be displaced. This step reads
    // the old tree while its committed state is still available to readers.
    let mut before = Vec::new();
    let mut charge = 0usize;
    for frame in stage.frames() {
        if let Some(image) = tree.shared_before_image(frame.id)? {
            charge = add_charge(charge, PAGE_CHARGE, limit)?;
            before.push((frame.id, Box::new(image)));
        }
    }
    let mut keys = Vec::new();
    for (&index, sequence) in selected.iter().zip(&sequences) {
        if sequence.is_some() {
            for key in group[index].writes.keys() {
                charge = add_charge(charge, KEY_CHARGE + key.len(), limit)?;
                keys.push(Arc::<[u8]>::from(key.as_slice()));
            }
        }
    }
    {
        let mut state = read.write()?;
        state.reclaim(GC_BUDGET);
        add_charge(state.bytes, charge, limit)?;
        state.pending_bytes = charge;
    }

    let persisted = tree.publish_shared_group(wal, stage, |pager, stage| {
        // The physical page write and the visibility switch are indivisible
        // to page resolution and snapshot acquisition. WAL and journal I/O
        // already completed without taking this gate.
        let mut state = read.write()?;
        state.cache.invalidate(stage.frames().map(|frame| frame.id));
        if let Err(error) = pager.publish(stage) {
            state.healthy = false;
            return Err(error);
        }
        for (id, image) in before {
            state.prior.insert((id, end), image);
            state.retired.push_back((end, Retired::Page(id)));
        }
        for key in keys {
            state.keys.insert(Arc::clone(&key), end);
            state.retired.push_back((end, Retired::Key(key)));
        }
        state.bytes += charge;
        state.pending_bytes = 0;
        state.sequence = end;
        state.pages = pager.allocated_pages();
        Ok(())
    });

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
            if let Ok(mut state) = read.write() {
                state.pending_bytes = 0;
                if uncertain {
                    state.healthy = false;
                }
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
    Ok(outcomes)
}

fn add_charge(current: usize, additional: usize, limit: usize) -> Result<usize, DatabaseError> {
    current
        .checked_add(additional)
        .filter(|total| *total <= limit)
        .ok_or(DatabaseError::HistoryFull)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition};
    use std::ops::Bound::Unbounded;

    fn files() -> (TempFile, TempFile, WalStart) {
        let main = TempFile::new();
        let mut wal = TempFile::new();
        wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
        wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
        let start = WalStart {
            identity: WalIdentity {
                database_id: [89; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        };
        (main, wal, start)
    }

    #[test]
    fn snapshots_isolate_updates_and_checkpoints() {
        let (main, wal, start) = files();
        let db = Database::create(
            &main.path,
            &wal.path,
            256,
            start,
            TransactionConfig::default(),
        )
        .unwrap();
        let mut seed = db.begin_write().unwrap();
        seed.put(b"a", b"old").unwrap();
        seed.put(b"z", b"last").unwrap();
        let sequence = seed.commit().unwrap().commit_sequence.unwrap();
        let old = db.begin_read().unwrap();
        assert_eq!(old.commit_sequence(), sequence);
        let mut writer = db.begin_write().unwrap();
        writer.put(b"a", b"new").unwrap();
        writer.delete(b"z").unwrap();
        writer.put(b"b", b"insert").unwrap();
        assert_eq!(writer.get(b"a").unwrap().unwrap(), b"new");
        assert_eq!(old.get(b"a").unwrap().unwrap(), b"old");
        std::thread::scope(|scope| {
            scope
                .spawn(move || writer.commit().unwrap())
                .join()
                .unwrap();
        });
        db.checkpoint().unwrap();
        let now = db.begin_read().unwrap();
        assert!(now.get(b"z").unwrap().is_none());
        assert_eq!(now.get(b"b").unwrap().unwrap(), b"insert");
        let mut cursor = old.scan(Unbounded, Unbounded).unwrap();
        assert_eq!(
            cursor.next_entry().unwrap().unwrap(),
            (&b"a"[..], &b"old"[..])
        );
        assert_eq!(
            cursor.next_entry().unwrap().unwrap(),
            (&b"z"[..], &b"last"[..])
        );
        assert!(cursor.next_entry().unwrap().is_none());
    }

    #[test]
    fn first_committer_wins_even_through_aba_but_disjoint_writes_can_skew() {
        let (main, wal, start) = files();
        let db = Database::create(
            &main.path,
            &wal.path,
            256,
            start,
            TransactionConfig::default(),
        )
        .unwrap();
        let mut seed = db.begin_write().unwrap();
        seed.put(b"x", b"1").unwrap();
        seed.put(b"y", b"1").unwrap();
        seed.commit().unwrap();

        let mut stale = db.begin_write().unwrap();
        let mut a = db.begin_write().unwrap();
        let mut b = db.begin_write().unwrap();
        assert_eq!(a.get(b"y").unwrap().unwrap(), b"1");
        assert_eq!(b.get(b"x").unwrap().unwrap(), b"1");
        a.put(b"x", b"0").unwrap();
        b.put(b"y", b"0").unwrap();
        a.commit().unwrap();
        b.commit().unwrap();
        let mut aba = db.begin_write().unwrap();
        aba.put(b"x", b"1").unwrap();
        aba.commit().unwrap();
        stale.put(b"x", b"2").unwrap();
        assert!(matches!(stale.commit(), Err(DatabaseError::Conflict)));

        let latest = db.begin_read().unwrap();
        assert_eq!(latest.get(b"x").unwrap().unwrap(), b"1");
        assert_eq!(latest.get(b"y").unwrap().unwrap(), b"0");
        let mut identical = db.begin_write().unwrap();
        identical.put(b"x", b"1").unwrap();
        assert_eq!(identical.commit().unwrap().commit_sequence, None);
        assert_eq!(
            db.stats().unwrap().commit_sequence,
            latest.commit_sequence()
        );
    }

    #[test]
    fn savepoint_rollback_and_ordered_overlay_keep_private_writes() {
        let (main, wal, start) = files();
        let db = Database::create(
            &main.path,
            &wal.path,
            256,
            start,
            TransactionConfig::default(),
        )
        .unwrap();
        let mut seed = db.begin_write().unwrap();
        for key in [b"", b"a" as &[u8], b"c", b"z"] {
            seed.put(key, key).unwrap();
        }
        seed.commit().unwrap();
        let mut edit = db.begin_write().unwrap();
        edit.delete(b"a").unwrap();
        edit.put(b"b", b"new").unwrap();
        edit.put(b"c", b"changed").unwrap();
        let scope: Result<(), DatabaseError> = edit.with_savepoint(|save| {
            save.delete(b"b")?;
            save.put(b"d", b"transient")?;
            assert!(save.get(b"b")?.is_none());
            Err(DatabaseError::Conflict)
        });
        assert!(scope.is_err());
        let expected = [b"", b"b" as &[u8], b"c", b"z"];
        let range = edit.range(Unbounded, Unbounded, 10).unwrap();
        assert_eq!(
            range.iter().map(|row| row.0.as_slice()).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(range[2].1, b"changed");
        let reader = db.begin_read().unwrap();
        assert_eq!(reader.get(b"c").unwrap().unwrap(), b"c");
        edit.cancel();
        assert_eq!(db.begin_read().unwrap().get(b"a").unwrap().unwrap(), b"a");
    }

    #[test]
    fn old_cursor_remains_structurally_valid_through_contraction_reuse_and_rotation() {
        let (main, wal, start) = files();
        let config = TransactionConfig {
            buffer_pool: BufferPoolConfig {
                memory_budget_bytes: 256 * 1024,
                ..BufferPoolConfig::default()
            },
            ..TransactionConfig::default()
        };
        let db = Database::create(&main.path, &wal.path, 512, start, config).unwrap();
        fn key(index: u16) -> [u8; 192] {
            let mut key = [0xff; 192];
            key[..2].copy_from_slice(&index.to_be_bytes());
            key
        }
        let value = [23; 1500];
        for batch in 0..8 {
            let mut edit = db.begin_write().unwrap();
            for index in batch * 50..batch * 50 + 50 {
                edit.put(&key(index), &value).unwrap();
            }
            edit.commit().unwrap();
        }
        let original = db.begin_read().unwrap();
        let mut scan = original
            .scan(Unbounded, Unbounded)
            .unwrap()
            .without_sibling_admission();
        assert_eq!(scan.next_entry().unwrap().unwrap().0, key(0));
        for batch in 0..8 {
            let mut edit = db.begin_write().unwrap();
            for index in batch * 50..batch * 50 + 50 {
                edit.delete(&key(index)).unwrap();
            }
            edit.commit().unwrap();
        }
        for batch in 0..8 {
            let mut edit = db.begin_write().unwrap();
            for index in batch * 50..batch * 50 + 50 {
                edit.put(&key(400 + index), b"reuse").unwrap();
            }
            edit.commit().unwrap();
        }
        db.rotate_wal().unwrap();
        for index in 1..400 {
            assert_eq!(
                scan.next_entry().unwrap().unwrap(),
                (key(index).as_slice(), value.as_slice())
            );
        }
        assert!(scan.next_entry().unwrap().is_none());
        assert_eq!(original.get(&key(200)).unwrap().unwrap(), value);
        let now = db.begin_read().unwrap();
        assert!(now.get(&key(200)).unwrap().is_none());
        assert_eq!(now.get(&key(600)).unwrap().unwrap(), b"reuse");
        let held = db.stats().unwrap();
        assert!(held.retained_pages >= 100 && held.historical_page_reads >= 100);
        drop(now);
        drop(original);
        assert!(db.reclaim_versions(16_384).unwrap() > 0);
        assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
    }

    #[test]
    fn bounded_history_rejects_before_wal_and_releases_after_last_old_reader() {
        let (main, wal, start) = files();
        let config = TransactionConfig {
            max_history_bytes: 2 * (PAGE_CHARGE + KEY_CHARGE + 1),
            max_active_transactions: 2,
            ..TransactionConfig::default()
        };
        let db = Database::create(&main.path, &wal.path, 128, start, config).unwrap();
        let reader = db.begin_read().unwrap();
        let write = |value: &[u8]| {
            let mut edit = db.begin_write()?;
            edit.put(b"k", value)?;
            edit.commit()
        };
        let second_reader = db.begin_read().unwrap();
        assert!(matches!(
            db.begin_write(),
            Err(DatabaseError::TransactionLimit)
        ));
        assert!(matches!(db.clone().shutdown(), Err(DatabaseError::InUse)));
        drop(second_reader);
        write(b"1").unwrap();
        write(b"2").unwrap();
        let before = db.stats().unwrap();
        assert_eq!(before.retained_pages, 2);
        assert!(matches!(write(b"3"), Err(DatabaseError::HistoryFull)));
        assert_eq!(db.stats().unwrap().commit_sequence, before.commit_sequence);
        assert!(reader.get(b"k").unwrap().is_none());
        drop(reader);
        assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
        assert_eq!(
            write(b"3").unwrap().commit_sequence,
            Some(before.commit_sequence + 1)
        );
        db.shutdown().unwrap();
        let reopened = Database::open(&main.path, &wal.path, 128, start, config).unwrap();
        assert_eq!(
            reopened.begin_read().unwrap().get(b"k").unwrap().unwrap(),
            b"3"
        );
    }

    #[test]
    fn compact_wal_and_history_survive_checkpoint_then_reopen_current_tree() {
        let (main, wal, start) = files();
        let mut tree = WalTree::create(&main.path, &wal.path, 64, start).unwrap();
        tree.enable_wal_deltas().unwrap();
        let db = Database::from_tree(tree, TransactionConfig::default()).unwrap();
        let old = db.begin_read().unwrap();
        for byte in [1, 2, 3, 4] {
            let mut edit = db.begin_write().unwrap();
            edit.put(b"x", &[byte; 64]).unwrap();
            edit.commit().unwrap();
        }
        assert!(old.get(b"x").unwrap().is_none());
        let sequence = db.stats().unwrap().commit_sequence;
        drop(old);
        db.shutdown().unwrap();
        assert!(
            std::fs::read(&wal.path)
                .unwrap()
                .windows(4)
                .any(|window| window == b"PNWD")
        );
        let reopened = Database::open(
            &main.path,
            &wal.path,
            64,
            start,
            TransactionConfig::default(),
        )
        .unwrap();
        let reader = reopened.begin_read().unwrap();
        assert_eq!(reader.commit_sequence(), sequence);
        assert_eq!(reader.get(b"x").unwrap().unwrap(), [4; 64]);
        reopened.rotate_wal().unwrap();
    }
}
