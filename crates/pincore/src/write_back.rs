// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Node buffering while one batch of mutations is staged.
//!
//! Through a plain pager, the B+ tree decodes every node on its path for each key and encodes
//! the changed leaf, and the root (whose entry count changes on every insert), after each key.
//! Every encode builds a page image and computes its checksum. A [`NodeBuffer`] keeps the
//! decoded node of every page changed during the batch. Later keys read those nodes without
//! decoding them again, and each changed page is encoded once, at [`finish`](NodeBuffer::finish).
//!
//! Pages the batch did not change are read through the pager's [`StagingCache`]: decoded,
//! validated nodes of committed pages, so the root and interior nodes are not read, checksummed
//! and decoded from the file for every key.
//!
//! The batch is all-or-nothing at the stage level: the caller runs it inside the stage's
//! `apply_mutation`, so any error, including one from a deferred write, fails the whole stage
//! and nothing is published.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

use pindb_types::PageId;

use crate::{
    btree::{InsertGap, Node, NodeStore, own_node_keeping, read_node, share_node},
    pager::{PageRef, TreePager},
    profile::Phase,
};

/// Pages held by a [`StagingCache`]: 2,048 decoded nodes, about 16 MiB. Tests use a tiny
/// cache so that every test also exercises eviction and collisions.
pub(crate) const STAGING_CACHE_PAGES: usize = if cfg!(test) { 7 } else { 256 };

/// Decoded nodes of committed pages, owned by the file pager and used only by staging.
///
/// Correctness rests on two rules. A node is admitted only when it was read from committed
/// state: never from a page staged by the current group. And every path that changes a
/// committed page (publication, direct writes and frees) invalidates that page first. Entries
/// carry their page generation, so a reallocated slot never matches an old node.
///
/// One cache slot: the cached page reference (with its generation) and its decoded node.
type CacheSlot = Option<(PageRef, Arc<Node>)>;

/// Direct-mapped by page identifier. Interior nodes may replace leaves, but a leaf never
/// replaces an interior node, so the upper levels stay resident.
///
/// The slots are allocated when the first node is admitted, so opening a database that only
/// reads never builds them.
pub(crate) struct StagingCache {
    slots: Mutex<Vec<CacheSlot>>,
    pages: usize,
    hits: AtomicU64,
    misses: AtomicU64,
    /// Where else committed nodes are held: a database's read cache. A miss here takes a
    /// fully checked node from it before the writer reads storage, so this cache can stay
    /// small without decoding a page the readers already hold.
    committed: OnceLock<Weak<dyn CommittedNodes>>,
    shared_hits: AtomicU64,
}

/// Committed nodes held outside a [`StagingCache`], such as a database's read cache.
pub(crate) trait CommittedNodes: Send + Sync {
    /// A node for exactly this committed reference, if one is held. It may not have had every
    /// check a writer needs; the staging cache checks [`Node::fully_checked`].
    fn committed(&self, page: PageRef) -> Option<Arc<Node>>;
}

impl StagingCache {
    pub(crate) fn new(pages: usize) -> Self {
        Self {
            slots: Mutex::new(Vec::new()),
            pages: pages.max(1),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            committed: OnceLock::new(),
            shared_hits: AtomicU64::new(0),
        }
    }

    /// Also looks for committed nodes in `source` (set once; later calls are ignored).
    pub(crate) fn share_committed(&self, source: Weak<dyn CommittedNodes>) {
        let _ = self.committed.set(source);
    }

    fn slot(&self, id: PageId) -> usize {
        (id.get() % self.pages as u64) as usize
    }

    fn get(&self, page: PageRef) -> Option<Arc<Node>> {
        let slots = self.slots.lock().ok()?;
        let found = slots
            .get(self.slot(page.id()))
            .and_then(Option::as_ref)
            .filter(|(cached, _)| *cached == page)
            .map(|(_, node)| Arc::clone(node));
        drop(slots);
        // Only a node with every check a writer needs may be changed (ADR 0026).
        let found = found.or_else(|| {
            let shared = self
                .committed
                .get()
                .and_then(Weak::upgrade)?
                .committed(page)
                .filter(|node| node.fully_checked())?;
            self.shared_hits.fetch_add(1, Ordering::Relaxed);
            Some(shared)
        });
        let counter = if found.is_some() {
            &self.hits
        } else {
            &self.misses
        };
        counter.fetch_add(1, Ordering::Relaxed);
        found
    }

    pub(crate) fn admit(&self, page: PageRef, node: Arc<Node>) {
        let Ok(mut slots) = self.slots.lock() else {
            return;
        };
        if slots.is_empty() {
            slots.resize_with(self.pages, || None);
        }
        let index = self.slot(page.id());
        let keep = slots[index].as_ref().is_some_and(|(cached, resident)| {
            cached.id() != page.id() && !resident.is_leaf() && node.is_leaf()
        });
        if !keep {
            slots[index] = Some((page, node));
        }
    }

    /// Drops any node held for these pages.
    pub(crate) fn invalidate(&self, ids: impl IntoIterator<Item = PageId>) {
        let Ok(mut slots) = self.slots.lock() else {
            return;
        };
        if slots.is_empty() {
            return;
        }
        for id in ids {
            let slot = &mut slots[self.slot(id)];
            if slot.as_ref().is_some_and(|(page, _)| page.id() == id) {
                *slot = None;
            }
        }
    }

    /// Drops every node.
    pub(crate) fn clear(&self) {
        if let Ok(mut slots) = self.slots.lock() {
            slots.iter_mut().for_each(|slot| *slot = None);
        }
    }

    /// Whether committed nodes are also looked for in a shared source.
    pub(crate) fn shares_committed(&self) -> bool {
        self.committed.get().is_some()
    }

    /// Hits found in the shared source since creation, counted among the hits.
    pub(crate) fn shared_hits(&self) -> u64 {
        self.shared_hits.load(Ordering::Relaxed)
    }

    /// Hits and misses since creation.
    pub(crate) fn stats(&self) -> (u64, u64) {
        (
            self.hits.load(Ordering::Relaxed),
            self.misses.load(Ordering::Relaxed),
        )
    }
}

/// A pager that stages changes over committed state and can say which pages it has staged.
pub(crate) trait StagedView: TreePager {
    /// Whether this page's current image comes from the stage rather than committed state.
    fn is_staged(&self, id: PageId) -> bool;
    /// The committed-node cache, if the pager has one.
    fn staging_cache(&self) -> Option<&StagingCache>;
    /// Records the decoded node a staged page was just written from, for the cache to admit
    /// once the stage is published.
    fn record_node(&mut self, page: PageRef, node: Arc<Node>);
    /// Writes `node` to `page`, with the checks of [`TreePager::write`]. `base_checked`
    /// promises that this exact reference was read and validated from committed state (or
    /// served by the staging cache, which holds only such nodes) during this stage, so a
    /// pager may skip re-reading committed state to check it again.
    fn write_node(
        &mut self,
        page: PageRef,
        node: &Node,
        base_checked: bool,
    ) -> PagerResult<Self, ()> {
        let _ = base_checked;
        self.write(page, &node.encode())
    }
}

/// Process-wide staging counters, for profiling: how often staging reads and rewrites pages.
/// Relaxed atomics; readers take differences between snapshots.
pub(crate) struct StageCounters {
    pub(crate) base_reads: AtomicU64,
    pub(crate) staged_reads: AtomicU64,
    pub(crate) check_reads: AtomicU64,
    pub(crate) checks_skipped: AtomicU64,
    pub(crate) encoded_in_place: AtomicU64,
    pub(crate) node_copies: AtomicU64,
    pub(crate) node_moves: AtomicU64,
    pub(crate) stage_ns: AtomicU64,
    pub(crate) read_ns: AtomicU64,
    pub(crate) flush_ns: AtomicU64,
    pub(crate) alloc_ns: AtomicU64,
    pub(crate) fork_ns: AtomicU64,
    pub(crate) frames_ns: AtomicU64,
    pub(crate) prepare_ns: AtomicU64,
    pub(crate) allocations: AtomicU64,
}

pub(crate) static STAGE_COUNTERS: StageCounters = StageCounters {
    base_reads: AtomicU64::new(0),
    staged_reads: AtomicU64::new(0),
    check_reads: AtomicU64::new(0),
    checks_skipped: AtomicU64::new(0),
    encoded_in_place: AtomicU64::new(0),
    node_copies: AtomicU64::new(0),
    node_moves: AtomicU64::new(0),
    stage_ns: AtomicU64::new(0),
    read_ns: AtomicU64::new(0),
    flush_ns: AtomicU64::new(0),
    alloc_ns: AtomicU64::new(0),
    fork_ns: AtomicU64::new(0),
    frames_ns: AtomicU64::new(0),
    prepare_ns: AtomicU64::new(0),
    allocations: AtomicU64::new(0),
};

/// A snapshot of the staging counters, cumulative since process start (profiling only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StagingCounters {
    /// Node reads of committed pages during staging (each reads, checksums and decodes).
    pub base_reads: u64,
    /// Node reads of pages the same stage had already staged.
    pub staged_reads: u64,
    /// Committed images re-read only to check a page reference before rewriting it.
    pub check_reads: u64,
    /// Rewrites of unstaged pages whose reference the stage had already validated.
    pub checks_skipped: u64,
    /// Staged images rewritten in their own buffer rather than a new one.
    pub encoded_in_place: u64,
    /// Full copies of a decoded node (an 8 KiB page area each) made during staging.
    pub node_copies: u64,
    /// Decoded nodes taken for modification without a copy.
    pub node_moves: u64,
    /// Time staging batches through the B+ tree, including reads and encodes (ns). Zero unless pincore is built with `staging-profile`.
    pub stage_ns: u64,
    /// Time reading, checksumming and decoding committed pages during staging (ns). Zero unless pincore is built with `staging-profile`.
    pub read_ns: u64,
    /// Time encoding and checksumming changed nodes into staged images (ns). Zero unless pincore is built with `staging-profile`.
    pub flush_ns: u64,
    /// Time allocating and encoding new pages (splits) (ns). Zero unless pincore is built with `staging-profile`.
    pub alloc_ns: u64,
    /// Time forking the stage per transaction of a group (ns). Zero unless pincore is built with `staging-profile`.
    pub fork_ns: u64,
    /// Time collecting changed frames and serializing them into the WAL group (ns). Zero unless pincore is built with `staging-profile`.
    pub frames_ns: u64,
    /// Time preparing the stage for publication (ns). Zero unless pincore is built with `staging-profile`.
    pub prepare_ns: u64,
    /// Pages allocated during staging (splits and new roots). Zero unless pincore is built with `staging-profile`.
    pub allocations: u64,
}

/// The current staging counters (profiling only).
pub fn staging_counters() -> StagingCounters {
    let c = &STAGE_COUNTERS;
    StagingCounters {
        base_reads: c.base_reads.load(Ordering::Relaxed),
        staged_reads: c.staged_reads.load(Ordering::Relaxed),
        check_reads: c.check_reads.load(Ordering::Relaxed),
        checks_skipped: c.checks_skipped.load(Ordering::Relaxed),
        encoded_in_place: c.encoded_in_place.load(Ordering::Relaxed),
        node_copies: c.node_copies.load(Ordering::Relaxed),
        node_moves: c.node_moves.load(Ordering::Relaxed),
        stage_ns: c.stage_ns.load(Ordering::Relaxed),
        read_ns: c.read_ns.load(Ordering::Relaxed),
        flush_ns: c.flush_ns.load(Ordering::Relaxed),
        alloc_ns: c.alloc_ns.load(Ordering::Relaxed),
        fork_ns: c.fork_ns.load(Ordering::Relaxed),
        frames_ns: c.frames_ns.load(Ordering::Relaxed),
        prepare_ns: c.prepare_ns.load(Ordering::Relaxed),
        allocations: c.allocations.load(Ordering::Relaxed),
    }
}

/// Runs `work`, adding its duration to `slot` when built with `staging-profile`.
#[cfg(feature = "staging-profile")]
pub(crate) fn timed<T>(slot: &AtomicU64, phase: Phase, work: impl FnOnce() -> T) -> T {
    let _scope = crate::profile::scope(phase);
    let started = std::time::Instant::now();
    let result = work();
    let nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    slot.fetch_add(nanos, Ordering::Relaxed);
    result
}

/// Runs `work` (staging timers are compiled out).
#[cfg(not(feature = "staging-profile"))]
#[inline(always)]
pub(crate) fn timed<T>(_slot: &AtomicU64, _phase: Phase, work: impl FnOnce() -> T) -> T {
    work()
}

type PagerResult<P, T> = std::result::Result<T, <P as TreePager>::Error>;

/// Buffered nodes are flushed early beyond this many, bounding memory to about
/// `FLUSH_PAGES` decoded nodes (8 KiB each) per batch. Tests flush after a few pages so that
/// every test also reads pages the batch has already flushed to the stage.
const FLUSH_PAGES: usize = if cfg!(test) { 3 } else { 1024 };

/// At most this many validated committed references are remembered per batch (16 bytes
/// each). Beyond it, rewrites fall back to re-reading committed state to check the page.
const VALIDATED_LIMIT: usize = if cfg!(test) { 5 } else { 8 * FLUSH_PAGES };

pub(crate) struct NodeBuffer<'pager, P: StagedView> {
    inner: &'pager mut P,
    /// Keyed by page identity and generation, so a reallocated slot never sees a stale node.
    dirty: BTreeMap<(u64, u64), (PageRef, Arc<Node>)>,
    /// Committed references this batch read and validated (or took from the staging cache),
    /// so rewriting them need not check committed state again.
    validated: RefCell<BTreeSet<(u64, u64)>>,
    stats: BufferStats,
    decoded: Cell<u64>,
    reused: Cell<u64>,
    cached: Cell<u64>,
    /// The batch's previous inserted key, the gap's lower bound and a split-placement hint.
    last_insert: Option<Vec<u8>>,
    gap: Option<InsertGap>,
    /// Consecutive adjacent inserts ending at `last_insert`.
    run: usize,
    /// The shared allocation of the last node taken for change, reused by the next `put`.
    spare: Option<Arc<Node>>,
    /// An empty tree path whose allocation the next insert reuses.
    path: Vec<(PageRef, Arc<Node>)>,
}

/// Counters for one batch, used by tests and profiling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BufferStats {
    /// Nodes read from the pager (decoded and validated).
    pub decoded: u64,
    /// Node reads served from this batch's changed nodes.
    pub reused: u64,
    /// Node reads served from the staging cache.
    pub cached: u64,
    /// Node writes requested by the tree.
    pub puts: u64,
    /// Page writes issued to the pager (each encodes and checksums one image).
    pub encoded: u64,
}

fn key(page: PageRef) -> (u64, u64) {
    (page.id().get(), page.generation().get())
}

impl<P: StagedView> NodeBuffer<'_, P> {
    fn note_validated(&self, page: PageRef) {
        let mut validated = self.validated.borrow_mut();
        if validated.len() < VALIDATED_LIMIT {
            validated.insert(key(page));
        }
    }
}

impl<'pager, P: StagedView> NodeBuffer<'pager, P> {
    pub(crate) fn new(inner: &'pager mut P) -> Self {
        Self {
            inner,
            dirty: BTreeMap::new(),
            validated: RefCell::new(BTreeSet::new()),
            stats: BufferStats::default(),
            decoded: Cell::new(0),
            reused: Cell::new(0),
            cached: Cell::new(0),
            last_insert: None,
            gap: None,
            run: 0,
            spare: None,
            path: Vec::new(),
        }
    }

    fn flush(&mut self) -> PagerResult<P, ()> {
        while let Some((key, (page, node))) = self.dirty.pop_first() {
            let checked = self.validated.borrow().contains(&key);
            timed(&STAGE_COUNTERS.flush_ns, Phase::EncodeCrc, || {
                self.inner.write_node(page, &node, checked)
            })?;
            self.inner.record_node(page, node);
            self.stats.encoded += 1;
        }
        Ok(())
    }

    /// Writes every buffered node and returns the batch counters.
    pub(crate) fn finish(mut self) -> PagerResult<P, BufferStats> {
        self.flush()?;
        Ok(BufferStats {
            decoded: self.decoded.get(),
            reused: self.reused.get(),
            cached: self.cached.get(),
            ..self.stats
        })
    }
}

impl<P: StagedView> NodeStore for NodeBuffer<'_, P> {
    type Pager = P;

    fn take_gap(&mut self) -> Option<InsertGap> {
        self.gap.take()
    }

    fn remember_gap(&mut self, gap: InsertGap) {
        self.gap = Some(gap);
    }

    fn dirty_mut(&mut self, page: PageRef) -> Option<&mut Node> {
        let node = Arc::get_mut(&mut self.dirty.get_mut(&key(page))?.1)?;
        node.unmark();
        Some(node)
    }

    fn previous_insert(&self) -> Option<&[u8]> {
        self.last_insert.as_deref()
    }

    fn note_insert(&mut self, key: &[u8], adjacent: bool) {
        let last = self.last_insert.get_or_insert_with(Vec::new);
        last.clear();
        last.extend_from_slice(key);
        self.run = if adjacent { self.run + 1 } else { 0 };
    }

    fn run_length(&self) -> usize {
        self.run
    }

    fn node(&self, page: PageRef) -> PagerResult<P, Arc<Node>> {
        if let Some((_, node)) = self.dirty.get(&key(page)) {
            self.reused.set(self.reused.get() + 1);
            return Ok(Arc::clone(node));
        }
        // A staged page (written by an earlier batch of the group, or flushed early by this
        // one) is newer than any committed node: read it from the stage, and never cache it.
        let cache = self
            .inner
            .staging_cache()
            .filter(|_| !self.inner.is_staged(page.id()));
        if let Some(node) = cache.and_then(|cache| cache.get(page)) {
            self.cached.set(self.cached.get() + 1);
            self.note_validated(page);
            return Ok(node);
        }
        let node = Arc::new(timed(&STAGE_COUNTERS.read_ns, Phase::BaseRead, || {
            read_node(self.inner, page)
        })?);
        self.decoded.set(self.decoded.get() + 1);
        if let Some(cache) = cache {
            // Only a committed page is admitted, so only then is the reference known to
            // match committed state. A staged page's rewrite is checked against the stage.
            self.note_validated(page);
            cache.admit(page, Arc::clone(&node));
        }
        Ok(node)
    }

    fn put(&mut self, page: PageRef, node: Node) -> PagerResult<P, ()> {
        self.stats.puts += 1;
        if self.dirty.len() >= FLUSH_PAGES && !self.dirty.contains_key(&key(page)) {
            self.flush()?;
        }
        let node = share_node(node, &mut self.spare);
        self.dirty.insert(key(page), (page, node));
        Ok(())
    }

    fn take_path(&mut self) -> Vec<(PageRef, Arc<Node>)> {
        std::mem::take(&mut self.path)
    }

    fn keep_path(&mut self, mut path: Vec<(PageRef, Arc<Node>)>) {
        path.clear();
        self.path = path;
    }

    fn own(&mut self, page: PageRef, node: Arc<Node>) -> Node {
        // A node this batch changed is held only here and by the caller: drop the buffered
        // reference so the caller takes it without a copy. The caller stores it back (or
        // frees the page), or the batch fails and this buffer is discarded with the stage.
        let key = key(page);
        if self
            .dirty
            .get(&key)
            .is_some_and(|(_, held)| Arc::ptr_eq(held, &node))
        {
            self.dirty.remove(&key);
        }
        own_node_keeping(node, &mut self.spare)
    }

    fn allocate(&mut self, node: Node) -> PagerResult<P, PageRef> {
        // Allocation is rare (splits) and must reserve a slot now.
        self.stats.encoded += 1;
        #[cfg(feature = "staging-profile")]
        STAGE_COUNTERS.allocations.fetch_add(1, Ordering::Relaxed);
        timed(&STAGE_COUNTERS.alloc_ns, Phase::PageAlloc, || {
            self.inner.allocate(&node.encode())
        })
    }

    fn free(&mut self, page: PageRef) -> PagerResult<P, ()> {
        // A freed page's pending node is dropped: the slot's next image is its free marker.
        self.dirty.remove(&key(page));
        self.inner.free(page)
    }

    fn free_pages(&self) -> usize {
        self.inner.free_pages()
    }

    fn settle(&mut self) -> PagerResult<P, &P> {
        self.flush()?;
        Ok(self.inner)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn staging_takes_only_fully_checked_nodes_from_the_shared_source() {
        use super::{CommittedNodes, StagingCache};
        use crate::{
            btree::{BTree, Node},
            pager::{MemoryPager, PageRef},
        };
        use std::sync::{Arc, Mutex};

        struct Source(Mutex<Option<Arc<Node>>>);
        impl CommittedNodes for Source {
            fn committed(&self, _: PageRef) -> Option<Arc<Node>> {
                self.0.lock().unwrap().clone()
            }
        }

        let mut pager = MemoryPager::new(8).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        tree.insert(&mut pager, b"key", b"value").unwrap();
        let root = tree.root();
        let payload = pager.read(root).unwrap().to_vec();

        let source = Arc::new(Source(Mutex::new(None)));
        let shared: Arc<dyn CommittedNodes> = source.clone();
        let cache = StagingCache::new(4);
        cache.share_committed(Arc::downgrade(&shared));
        assert!(cache.get(root).is_none());
        *source.0.lock().unwrap() = Some(Arc::new(Node::decode_for_read(&payload).unwrap()));
        assert!(
            cache.get(root).is_none(),
            "a node with the lighter read checks is refused"
        );
        *source.0.lock().unwrap() = Some(Arc::new(Node::decode(&payload).unwrap()));
        assert!(cache.get(root).is_some());
        assert_eq!(cache.shared_hits(), 1);
        assert_eq!(cache.stats(), (1, 2));
        drop((shared, source));
        assert!(cache.get(root).is_none(), "a dropped source is not used");
    }

    use crate::{
        file_pages::tests::TempFile,
        wal::WalIdentity,
        wal_file::{WalPosition, WalStart},
        wal_tree::{WalMutation, WalTree, WalWriteBatch},
    };

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [41; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    struct Files {
        main: TempFile,
        log: TempFile,
    }

    fn files() -> Files {
        let main = TempFile::new();
        let mut log = TempFile::new();
        log.track_extra(log.path.with_file_name(format!(
            "{}.boundary",
            log.path.file_name().unwrap().to_string_lossy()
        )));
        log.track_extra(log.path.with_file_name(format!(
            "{}.alternate",
            log.path.file_name().unwrap().to_string_lossy()
        )));
        Files { main, log }
    }

    fn key(n: u64) -> Vec<u8> {
        // Clustered and scattered keys share one tree.
        format!("k{:06}", n * 7919 % 4000).into_bytes()
    }

    /// Values from 1 to ~700 bytes, so replacements grow and shrink records and pages split
    /// and merge.
    fn value(rng: &mut Rng) -> Vec<u8> {
        let len = match rng.below(10) {
            0 => 600 + rng.below(100),
            1..=3 => 1 + rng.below(8),
            _ => 20 + rng.below(120),
        } as usize;
        vec![b'a' + rng.below(26) as u8; len]
    }

    enum Op {
        Put(Vec<u8>, Vec<u8>),
        Del(Vec<u8>),
    }

    fn mutations(ops: &[Op]) -> Vec<WalMutation<'_>> {
        ops.iter()
            .map(|op| match op {
                Op::Put(key, value) => WalMutation::Insert { key, value },
                Op::Del(key) => WalMutation::Delete { key },
            })
            .collect()
    }

    /// A batch with repeated keys, insert-delete-insert sequences and growing and shrinking
    /// values, drawn from a small key space so that most operations hit existing keys.
    fn batch(rng: &mut Rng, keys: u64, len: u64) -> Vec<Op> {
        let mut ops = Vec::new();
        let mut last = None;
        for _ in 0..len {
            let n = match last {
                // Repeat the previous key a third of the time.
                Some(n) if rng.below(3) == 0 => n,
                _ => rng.below(keys),
            };
            last = Some(n);
            ops.push(if rng.below(4) == 0 {
                Op::Del(key(n))
            } else {
                Op::Put(key(n), value(rng))
            });
        }
        ops
    }

    fn contents(tree: &WalTree) -> Vec<(Vec<u8>, Vec<u8>)> {
        tree.range(std::ops::Bound::Unbounded, std::ops::Bound::Unbounded)
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    #[test]
    fn adjacent_inserts_respect_existing_keys_deletes_and_leaf_fences() {
        let f = files();
        let mut tree = WalTree::create(&f.main.path, &f.log.path, 4096, START).unwrap();
        let mut model = BTreeMap::new();
        // Leave holes in a multi-leaf tree. Fill them in ascending order,
        // hitting existing separator keys as well as splitting full leaves.
        let put = |n: u32, byte| Op::Put(n.to_be_bytes().to_vec(), vec![byte; 100]);
        let seed = (0..600).step_by(4).map(|n| put(n, 1)).collect::<Vec<_>>();
        let mut fill = (0..600).map(|n| put(n, 2)).collect::<Vec<_>>();
        fill.extend([
            put(601, 3),
            put(602, 4),
            Op::Del(601u32.to_be_bytes().to_vec()),
            put(603, 5),
            put(601, 6),
            put(601, 7),
            put(604, 8),
        ]);
        for (id, ops) in [(1, seed), (2, fill)] {
            let previous = tree.write_batch(id, &mutations(&ops)).unwrap();
            assert_eq!(previous.len(), ops.len());
            for (op, old) in ops.into_iter().zip(previous) {
                let expected = match op {
                    Op::Put(key, value) => model.insert(key, value),
                    Op::Del(key) => model.remove(&key),
                };
                assert_eq!(old, expected);
            }
            assert_eq!(tree.validate().unwrap().entries, model.len());
        }
        drop(tree);
        let reopened = WalTree::open(&f.main.path, &f.log.path, 4096, START).unwrap();
        reopened.validate().unwrap();
        assert_eq!(contents(&reopened), model.into_iter().collect::<Vec<_>>());
    }

    /// Buffered batches against the model and against the same operations committed one key
    /// at a time through the unbuffered path: same previous values, same final contents, same
    /// tree shape, and a valid tree after every batch and after reopening.
    #[test]
    fn buffered_batches_match_unbuffered_commits_and_the_model() {
        let (a, b) = (files(), files());
        let mut buffered = WalTree::create(&a.main.path, &a.log.path, 4096, START).unwrap();
        let mut single = WalTree::create(&b.main.path, &b.log.path, 4096, START).unwrap();
        let mut model = BTreeMap::<Vec<u8>, Vec<u8>>::new();
        let mut rng = Rng(0x51ab_1e5e_ed00_0001);
        let (mut id_a, mut id_b) = (1, 1);
        for round in 0..60 {
            let len = 1 + rng.below(400);
            let ops = batch(&mut rng, if round < 30 { 4000 } else { 300 }, len);
            let previous = buffered.write_batch(id_a, &mutations(&ops)).unwrap();
            id_a += 1;
            for (op, previous) in ops.iter().zip(&previous) {
                let (expected, actual) = match op {
                    Op::Put(key, value) => (
                        model.insert(key.clone(), value.clone()),
                        single_put(&mut single, &mut id_b, key, value),
                    ),
                    Op::Del(key) => (model.remove(key), single_del(&mut single, &mut id_b, key)),
                };
                assert_eq!(previous, &expected, "round {round}");
                assert_eq!(actual, expected, "round {round}");
            }
            let stats = buffered.validate().unwrap();
            assert_eq!(stats, single.validate().unwrap(), "round {round}");
            assert_eq!(stats.entries, model.len());
        }
        let (hits, misses) = buffered.staging_cache_stats();
        assert!(hits > 100 && misses > 100, "hits {hits}, misses {misses}");
        let expected: Vec<_> = model.into_iter().collect();
        assert_eq!(contents(&buffered), expected);
        assert_eq!(contents(&single), expected);
        drop(buffered);
        let reopened = WalTree::open(&a.main.path, &a.log.path, 4096, START).unwrap();
        reopened.validate().unwrap();
        assert_eq!(contents(&reopened), expected);
    }

    fn single_put(tree: &mut WalTree, id: &mut u64, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        *id += 1;
        tree.insert(*id, key, value).unwrap()
    }

    fn single_del(tree: &mut WalTree, id: &mut u64, key: &[u8]) -> Option<Vec<u8>> {
        *id += 1;
        tree.delete(*id, key).unwrap()
    }

    /// Group commits: each transaction stages over the previous ones in the same group, so
    /// later batches read pages that earlier batches staged. The staging cache must never
    /// serve a committed node for a staged page.
    #[test]
    fn grouped_batches_see_earlier_staged_pages() {
        let (a, b) = (files(), files());
        let mut grouped = WalTree::create(&a.main.path, &a.log.path, 4096, START).unwrap();
        let mut serial = WalTree::create(&b.main.path, &b.log.path, 4096, START).unwrap();
        let mut rng = Rng(0x0dd5_eed5_0000_0002);
        let mut id = 1;
        for _ in 0..40 {
            let count = 1 + rng.below(4);
            let batches: Vec<Vec<Op>> = (0..count)
                .map(|_| {
                    let len = 1 + rng.below(120);
                    batch(&mut rng, 600, len)
                })
                .collect();
            let owned: Vec<Vec<WalMutation<'_>>> =
                batches.iter().map(|ops| mutations(ops)).collect();
            let group: Vec<WalWriteBatch<'_>> = owned
                .iter()
                .map(|mutations| {
                    id += 1;
                    WalWriteBatch {
                        transaction_id: id,
                        mutations,
                    }
                })
                .collect();
            let grouped_results = grouped.write_group(&group).unwrap();
            for (batch, results) in group.iter().zip(grouped_results) {
                assert_eq!(
                    serial
                        .write_batch(batch.transaction_id, batch.mutations)
                        .unwrap(),
                    results
                );
            }
            assert_eq!(grouped.validate().unwrap(), serial.validate().unwrap());
        }
        assert_eq!(contents(&grouped), contents(&serial));
    }

    /// A batch that fails part-way (a value over the size limit) publishes nothing and leaves
    /// no stale cached node: later batches still match the model.
    #[test]
    fn failed_batches_leave_tree_and_cache_consistent() {
        let a = files();
        let mut tree = WalTree::create(&a.main.path, &a.log.path, 4096, START).unwrap();
        let mut model = BTreeMap::<Vec<u8>, Vec<u8>>::new();
        let mut rng = Rng(0xfa11_ed00_0000_0003);
        let oversized = vec![0u8; crate::btree::MAX_VALUE_SIZE + 1];
        for round in 1..=60u64 {
            let len = 1 + rng.below(200);
            let mut ops = batch(&mut rng, 800, len);
            let fail = round % 3 == 0;
            if fail {
                let at = rng.below(ops.len() as u64) as usize;
                ops.insert(at, Op::Put(key(1), oversized.clone()));
                assert!(tree.write_batch(round, &mutations(&ops)).is_err());
                continue;
            }
            tree.write_batch(round, &mutations(&ops)).unwrap();
            for op in ops {
                match op {
                    Op::Put(key, value) => model.insert(key, value),
                    Op::Del(key) => model.remove(&key),
                };
            }
            tree.validate().unwrap();
            assert_eq!(
                contents(&tree),
                model.clone().into_iter().collect::<Vec<_>>(),
                "round {round}"
            );
        }
    }
}
