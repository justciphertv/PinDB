// SPDX-License-Identifier: MPL-2.0
// Copyright Â© 2026 Hive Foundry LLC

//! A paged B+ tree over byte-string keys and values.
//!
//! Each node occupies one page. Leaves hold `(key, value)` records in key
//! order and link to their right sibling. Interior nodes hold a leftmost child
//! and `(separator, child)` records; a child holds keys greater than or equal
//! to its separator and less than the next separator. The root page never
//! moves: splits and merges can change its height in place. Deletion merges
//! adjacent siblings when their records fit and the parent can be kept valid.
//! The node layout is specified in
//! `docs/specs/btree-node.md`.

use std::{
    cmp::Ordering,
    collections::BTreeMap,
    ops::ControlFlow,
    ops::{Bound, Deref},
    path::Path,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering as AtomicOrdering},
    },
};

use pindb_types::{Error, PageGeneration, PageId, Result};

use crate::{
    file_pager::FilePager,
    file_pages::FilePageError,
    format::MAX_PAYLOAD_SIZE,
    pager::{MemoryPager, PageRef, TreePager},
    slotted::{
        self, COMPACT_SLOT_SIZE, MAX_PREFIX, SLOT_SIZE, SlottedPage, compact_parts,
        compact_record_len, compact_suffix, compare_keys, write_compact_parts,
        write_compact_record,
    },
    write_back::STAGE_COUNTERS,
};

/// Largest accepted key, in bytes.
pub const MAX_KEY_SIZE: usize = 1024;
/// Largest accepted value, in bytes.
pub const MAX_VALUE_SIZE: usize = 2048;

/// A key and its value, as returned by range scans.
pub type Entry = (Vec<u8>, Vec<u8>);

/// A key and value borrowed from the cursor's current leaf.
pub type EntryRef<'a> = (&'a [u8], &'a [u8]);

type PagerResult<P, T> = std::result::Result<T, <P as TreePager>::Error>;

const NODE_HEADER_SIZE: usize = 24;
#[cfg(test)]
pub(crate) const NODE_HEADER_SIZE_FOR_TESTS: usize = NODE_HEADER_SIZE;
const AREA_SIZE: usize = MAX_PAYLOAD_SIZE - NODE_HEADER_SIZE;
const NODE_CAPACITY: usize = AREA_SIZE - slotted::HEADER_SIZE;
const LEAF: u8 = 1;
const INTERIOR: u8 = 2;
const KEY_LENGTH_SIZE: usize = 2;
const CHILD_SIZE: usize = 16;
const MAX_LEAF_RECORD: usize = KEY_LENGTH_SIZE + MAX_KEY_SIZE + MAX_VALUE_SIZE;
const MAX_INTERIOR_RECORD: usize = KEY_LENGTH_SIZE + MAX_KEY_SIZE + CHILD_SIZE;

// A node that overflows by one record can always be split into two halves
// that fit: a leaf needs at most two maximum records per half, and an
// interior split also removes the promoted record, so three must fit.
const _: () = assert!(2 * (MAX_LEAF_RECORD + SLOT_SIZE) <= NODE_CAPACITY);
const _: () = assert!(3 * (MAX_INTERIOR_RECORD + SLOT_SIZE) <= NODE_CAPACITY);
const _: () = assert!(MAX_KEY_SIZE <= u16::MAX as usize);
const _: () = assert!(slotted::COMPACT_MAX_KEY == MAX_KEY_SIZE);
const _: () = assert!(slotted::COMPACT_MAX_VALUE == MAX_VALUE_SIZE);

/// Shape of a tree reported by [`BTree::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeStats {
    pub height: usize,
    pub leaf_pages: usize,
    pub interior_pages: usize,
    pub entries: usize,
    /// Record and slot bytes held by leaves; with `leaf_pages` this gives leaf fill.
    pub leaf_bytes: usize,
    /// Record and slot bytes held by interior nodes.
    pub interior_bytes: usize,
    /// Record and slot bytes held by the root node.
    pub root_bytes: usize,
}

impl TreeStats {
    /// Average fraction of leaf record capacity in use.
    pub fn leaf_fill(&self) -> f64 {
        self.leaf_bytes as f64 / (self.leaf_pages.max(1) * NODE_CAPACITY) as f64
    }

    /// Average fraction of interior record capacity in use.
    pub fn interior_fill(&self) -> f64 {
        self.interior_bytes as f64 / (self.interior_pages.max(1) * NODE_CAPACITY) as f64
    }

    /// Interior fill without the root, whose fill depends only on how many children the
    /// level below happens to have. `None` when the root is the only interior node.
    pub fn nonroot_interior_fill(&self) -> Option<f64> {
        let pages = self.interior_pages.checked_sub(1).filter(|&n| n > 0)?;
        let bytes = self.interior_bytes.saturating_sub(self.root_bytes);
        Some(bytes as f64 / (pages * NODE_CAPACITY) as f64)
    }
}

/// A handle to a tree whose root page never moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BTree {
    root: PageRef,
}

/// The next slot after a successful insert in the same staged tree.
/// At a leaf boundary, retain the exclusive fence from its descent.
pub(crate) struct InsertGap {
    page: PageRef,
    slot: usize,
    fence: Option<Vec<u8>>,
}

impl BTree {
    /// Allocates an empty root leaf.
    pub fn create<P: TreePager>(pager: &mut P) -> PagerResult<P, Self> {
        // Tests run every tree they create with compact leaves when asked to, so the whole
        // suite covers both layouts.
        #[cfg(test)]
        let compact = std::env::var_os("PINDB_TEST_COMPACT_LEAVES").is_some();
        #[cfg(not(test))]
        let compact = false;
        Self::create_with_leaves(pager, compact)
    }

    /// Allocates an empty root leaf, compact (layout 1) when `compact`. Every leaf a split or
    /// a merge builds takes the layout of the leaf it came from, so the root's layout is the
    /// tree's.
    pub fn create_with_leaves<P: TreePager>(pager: &mut P, compact: bool) -> PagerResult<P, Self> {
        let root = pager.allocate(&Node::empty_leaf(compact)?.encode())?;
        Ok(Self { root })
    }

    /// Creates a dedicated prototype tree file with its root in slot one.
    pub fn create_file(
        path: impl AsRef<Path>,
        max_pages: usize,
    ) -> std::result::Result<(Self, FilePager), FilePageError> {
        if max_pages == 0 {
            return Err(Error::LimitExceeded.into());
        }
        let mut pager = FilePager::create(path, max_pages)?;
        let tree = Self::create(&mut pager)?;
        Ok((tree, pager))
    }

    /// Opens a dedicated tree file and validates its entire tree and allocation.
    pub fn open_file(
        path: impl AsRef<Path>,
        max_pages: usize,
    ) -> std::result::Result<(Self, FilePager), FilePageError> {
        let pager = FilePager::open(path, max_pages)?;
        let root = PageRef::from_parts(PageId::new(1).unwrap(), PageGeneration::INITIAL);
        let tree = Self::open(root);
        let stats = tree.validate(&pager)?;
        if stats.leaf_pages + stats.interior_pages != pager.allocated_pages() {
            return Err(Error::Corruption("tree file has unreachable live pages").into());
        }
        Ok((tree, pager))
    }

    /// Opens a tree previously created in the same pager.
    pub fn open(root: PageRef) -> Self {
        Self { root }
    }

    pub fn root(self) -> PageRef {
        self.root
    }

    pub fn get<P: TreePager>(self, pager: &P, key: &[u8]) -> PagerResult<P, Option<Vec<u8>>> {
        self.with_value_from(pager, None, key, <[u8]>::to_vec)
    }

    pub(crate) fn with_value_from<P: TreePager, T>(
        self,
        pager: &P,
        cache: Option<&NodeCache>,
        key: &[u8],
        read: impl FnOnce(&[u8]) -> T,
    ) -> PagerResult<P, Option<T>> {
        self.with_resolved_value(pager, cache, None, key, read)
    }

    pub(crate) fn with_resolved_value<P: TreePager, T>(
        self,
        pager: &P,
        cache: Option<&NodeCache>,
        resolve: Option<NodeResolver<P>>,
        key: &[u8],
        read: impl FnOnce(&[u8]) -> T,
    ) -> PagerResult<P, Option<T>> {
        let leaf = self.read_leaf(pager, cache, resolve, Some(key))?;
        Ok(leaf.search(key).ok().map(|slot| read(leaf.value_at(slot))))
    }

    fn read_leaf<'cache, P: TreePager>(
        self,
        pager: &'cache P,
        cache: Option<&'cache NodeCache>,
        resolve: Option<NodeResolver<P>>,
        key: Option<&[u8]>,
    ) -> PagerResult<P, ReadNode<'cache>> {
        let mut node = load_read_node(pager, cache, resolve, self.root, true)?;
        while !node.is_leaf() {
            let child = match key {
                Some(key) => node.child_for(key)?,
                None => node.leftmost()?,
            };
            let next = load_read_node(pager, cache, resolve, child, true)?;
            next.check_parent(&node)?;
            node = next;
        }
        Ok(node)
    }

    /// The stored value for `key`, searching only a leaf in `near` when one covers the key, and
    /// otherwise descending and adding the leaf to `near`. Every call with one `near` must read
    /// the same immutable version of the tree.
    pub(crate) fn with_value_near<P: TreePager, T>(
        self,
        pager: &P,
        resolve: NodeResolver<P>,
        near: &mut LeafSet,
        key: &[u8],
        read: impl FnOnce(&[u8]) -> T,
    ) -> PagerResult<P, Option<T>> {
        if let Some(range) = near.find(key) {
            let leaf = &range.leaf;
            return Ok(leaf.search(key).ok().map(|slot| read(leaf.value_at(slot))));
        }
        let range = self.leaf_range(pager, resolve, key)?;
        let leaf = &range.leaf;
        let value = leaf.search(key).ok().map(|slot| read(leaf.value_at(slot)));
        near.insert(range);
        Ok(value)
    }

    /// The leaf a descent for `key` ends at, with the separators around it.
    fn leaf_range<P: TreePager>(
        self,
        pager: &P,
        resolve: NodeResolver<P>,
        key: &[u8],
    ) -> PagerResult<P, LeafRange> {
        let mut node = resolve(pager, self.root, true)?.into_shared();
        let (mut lower, mut upper) = (None, None);
        while !node.is_leaf() {
            let index = node.child_index(key);
            let next = resolve(pager, node.child_at(index)?, true)?.into_shared();
            next.check_parent(&node)?;
            if index < node.area.len() {
                upper = Some((Arc::clone(&node), index));
            }
            if let Some(slot) = index.checked_sub(1) {
                lower = Some((node, slot));
            }
            node = next;
        }
        Ok(LeafRange {
            leaf: node,
            lower,
            upper,
        })
    }

    /// Inserts or replaces a value and returns the previous value. Fails with
    /// [`Error::LimitExceeded`] for oversized keys or values, or when the pager
    /// cannot supply the pages a split could need; the tree is then unchanged.
    pub fn insert<P: TreePager>(
        self,
        pager: &mut P,
        key: &[u8],
        value: &[u8],
    ) -> PagerResult<P, Option<Vec<u8>>> {
        pager.apply_mutation(|pager| self.insert_entry(&mut Direct(pager), key, value))
    }

    pub(crate) fn insert_entry<S: NodeStore>(
        self,
        store: &mut S,
        key: &[u8],
        value: &[u8],
    ) -> PagerResult<S::Pager, Option<Vec<u8>>> {
        if key.len() > MAX_KEY_SIZE || value.len() > MAX_VALUE_SIZE {
            return Err(Error::LimitExceeded.into());
        }
        if let Some(gap) = store.take_gap()
            && self.insert_adjacent(store, gap, key, value)?
        {
            return Ok(None);
        }
        let mut path = {
            let _scope = crate::profile::scope(crate::profile::Phase::TreeDescend);
            let path = store.take_path();
            self.descend_into(store, Some(key), path)?
        };
        let (page, leaf) = path.pop().ok_or(Error::Corruption("empty tree path"))?;
        let (slot, previous) = match leaf.search(key) {
            Ok(slot) => {
                let old_value = leaf.value_at(slot);
                if value == old_value {
                    return Ok(Some(old_value.to_vec()));
                }
                (slot, Some(old_value.to_vec()))
            }
            Err(slot) => (slot, None),
        };

        // The batch's previous insert is the record just before this one: keys are arriving
        // in order (staging applies a transaction's writes sorted).
        let adjacent = previous.is_none()
            && slot > 0
            && store
                .previous_insert()
                .is_some_and(|last| leaf.key_at(slot - 1).cmp_full(last).is_eq());
        let root = path.first().map_or(&*leaf, |(_, root)| &**root);
        let entries = self
            .entry_count(store, root)?
            .checked_add(u32::from(previous.is_none()))
            .ok_or(Error::LimitExceeded)?;
        let root_count_changed = path
            .first()
            .is_some_and(|(_, root)| root.root_entries != entries);
        // From here the leaf is rewritten (in place or by a split), so take it to modify.
        let own_scope = crate::profile::scope(crate::profile::Phase::TreeOwn);
        let mut leaf = store.own(page, leaf);
        drop(own_scope);
        let edit_scope = crate::profile::scope(crate::profile::Phase::TreeEdit);
        // Ordinary inserts need no temporary record. Splits and replacements
        // still need a standalone image while rearranging the existing heap.
        let replacement = previous.as_ref().map(|_| leaf_record(key, value));
        let stored = if replacement.is_some() {
            leaf.replace_value(slot, key, value)
        } else {
            leaf.insert_record(slot, key, value)
        };
        match stored {
            Ok(()) => {
                if previous.is_none() {
                    // Inside the leaf the next record is the upper bound.
                    // Otherwise the nearest ancestor with a child to our
                    // right supplies it. Only the rightmost path has none.
                    let fence = if slot + 1 == leaf.area.len() {
                        path.iter().rev().find_map(|(_, node)| {
                            let child = node.child_index(key);
                            (child < node.area.len())
                                .then(|| record_key(node.record(child)).to_vec())
                        })
                    } else {
                        None
                    };
                    store.remember_gap(InsertGap {
                        page,
                        slot: slot + 1,
                        fence,
                    });
                }
                store.put(page, leaf)?;
                store.note_insert(key, adjacent);
                self.write_root_count(store, &mut path, root_count_changed, entries)?;
                store.keep_path(path);
                return Ok(previous);
            }
            Err(Error::PageFull) => {}
            Err(error) => return Err(error.into()),
        }
        drop(edit_scope);

        // Every level may split, and splitting the root takes two pages.
        if store.free_pages() < path.len() + 2 {
            return Err(Error::LimitExceeded.into());
        }
        let logical = leaf.logical_records();
        let mut records: Vec<&[u8]> = logical.slices();
        let record = replacement.unwrap_or_else(|| leaf_record(key, value));
        // A long run of adjacent inserts is a table or index appended to in key order, even
        // with other namespaces after it in the leaf. Short runs (clustered writes) are not.
        let sequential = adjacent && store.run_length() >= SEQUENTIAL_RUN;
        let hint = if previous.is_some() {
            Split::Balanced
        } else if slot == records.len() {
            // Past the leaf's last key: the right edge of the tree, or the end of a run whose
            // successors live in the next leaf.
            Split::Append
        } else if sequential {
            Split::After(slot + 1)
        } else if run_end(&records, slot, key) {
            // The new key ends a run of related keys (in the shared tree, a table or index
            // appended to in key order with other namespaces after it). Keep the run's page full.
            Split::RunEnd(slot + 1)
        } else {
            Split::Balanced
        };
        if previous.is_some() {
            records[slot] = &record;
        } else {
            records.insert(slot, &record);
        }
        // A random insert first tries to move records into a sibling with room, which keeps
        // random-insert leaves well above the half-full pages a split leaves behind.
        let rebalanced = if hint == Split::Balanced && page != self.root {
            redistribute(
                store, &mut path, self.root, key, page, &leaf, &records, entries,
            )?
        } else {
            Rebalanced::No
        };
        let mut split = match rebalanced {
            Rebalanced::Done => {
                store.note_insert(key, adjacent);
                self.write_root_count(store, &mut path, root_count_changed, entries)?;
                return Ok(previous);
            }
            Rebalanced::Third(separator, right) => Some((separator, right)),
            Rebalanced::No => {
                BALANCE.splits.fetch_add(1, AtomicOrdering::Relaxed);
                self.split(store, page, &leaf, &records, entries, hint)?
            }
        };
        let run = matches!(hint, Split::Append | Split::After(_));
        while let Some((separator, right)) = split {
            let (page, parent) = path.pop().ok_or(Error::Corruption("empty tree path"))?;
            let mut parent = store.own(page, parent);
            if page == self.root {
                parent.root_entries = entries;
            }
            let slot = parent
                .search(&separator)
                .err()
                .ok_or(Error::Corruption("duplicate separator"))?;
            let record = interior_record(&separator, right);
            match parent.area.insert(slot, &record) {
                Ok(()) => {
                    parent.check_order_at(slot)?;
                    store.put(page, parent)?;
                    split = None;
                }
                Err(Error::PageFull) => {
                    let mut records: Vec<_> = parent.area.iter().collect();
                    // Separators of an appended run arrive at the end of the node, or just
                    // after the previous separator of the run: keep interiors full too.
                    let hint = if slot == records.len() {
                        Split::Append
                    } else if run {
                        Split::After(slot + 1)
                    } else {
                        Split::Balanced
                    };
                    records.insert(slot, &record);
                    BALANCE.splits.fetch_add(1, AtomicOrdering::Relaxed);
                    split = self.split(store, page, &parent, &records, entries, hint)?;
                }
                Err(error) => return Err(error.into()),
            }
        }
        store.note_insert(key, adjacent);
        self.write_root_count(store, &mut path, root_count_changed, entries)?;
        Ok(previous)
    }

    /// Only the immediately preceding, non-structural insert can establish
    /// this gap. Do not touch shared images or nodes flushed out of the batch.
    fn insert_adjacent<S: NodeStore>(
        self,
        store: &mut S,
        mut gap: InsertGap,
        key: &[u8],
        value: &[u8],
    ) -> PagerResult<S::Pager, bool> {
        let (page, slot) = (gap.page, gap.slot);
        if store.previous_insert().is_none_or(|last| key <= last)
            || gap.fence.as_deref().is_some_and(|end| key >= end)
        {
            return Ok(false);
        }
        let Some(leaf) = store.dirty_mut(page) else {
            return Ok(false);
        };
        if slot < leaf.area.len() && leaf.key_at(slot).cmp_full(key).is_le() {
            return Ok(false);
        }
        match leaf.insert_record(slot, key, value) {
            Err(Error::PageFull) => return Ok(false),
            Err(error) => return Err(error.into()),
            Ok(()) => {}
        }
        if page != self.root {
            // The preceding insert wrote the root count last. No buffer
            // operation between these two in-place edits can evict it.
            let root = store
                .dirty_mut(self.root)
                .ok_or(Error::Corruption("missing staged root"))?;
            root.root_entries = root
                .root_entries
                .checked_add(1)
                .ok_or(Error::LimitExceeded)?;
        }
        store.note_insert(key, true);
        gap.slot += 1;
        store.remember_gap(gap);
        Ok(true)
    }

    fn write_root_count<S: NodeStore>(
        self,
        store: &mut S,
        path: &mut Vec<(PageRef, Arc<Node>)>,
        changed: bool,
        entries: u32,
    ) -> PagerResult<S::Pager, ()> {
        // If the split reached the root, its new count was already stored.
        if changed && !path.is_empty() {
            let (page, root) = path.swap_remove(0);
            let mut root = store.own(page, root);
            root.root_entries = entries;
            store.put(self.root, root)?;
        }
        Ok(())
    }

    fn entry_count<S: NodeStore>(self, store: &mut S, root: &Node) -> PagerResult<S::Pager, u32> {
        if root.is_leaf() {
            return u32::try_from(root.area.len()).map_err(|_| Error::LimitExceeded.into());
        }
        if root.root_entries != 0 {
            return Ok(root.root_entries);
        }
        // A zero count on an interior root identifies an older node.
        let entries = self.inspect(store.settle()?)?.stats.entries;
        u32::try_from(entries).map_err(|_| Error::LimitExceeded.into())
    }

    /// Removes a key and returns its value, reclaiming pages through sibling
    /// merges and shrinking the root in place when possible.
    pub fn delete<P: TreePager>(
        self,
        pager: &mut P,
        key: &[u8],
    ) -> PagerResult<P, Option<Vec<u8>>> {
        pager.apply_mutation(|pager| self.delete_entry(&mut Direct(pager), key))
    }

    pub(crate) fn delete_entry<S: NodeStore>(
        self,
        store: &mut S,
        key: &[u8],
    ) -> PagerResult<S::Pager, Option<Vec<u8>>> {
        store.take_gap();
        let mut path = self.descend(store, Some(key))?;
        let (page, leaf) = path.pop().ok_or(Error::Corruption("empty tree path"))?;
        let Ok(slot) = leaf.search(key) else {
            return Ok(None);
        };
        let root = path.first().map_or(&*leaf, |(_, root)| &**root);
        let entries = self
            .entry_count(store, root)?
            .checked_sub(1)
            .ok_or(Error::Corruption(
                "root count is below the leaf record count",
            ))?;
        let previous = leaf.value_at(slot).to_vec();
        // Verify every reachable page and the count before releasing any branch. This is the
        // only traversal on deletion of a counted tree. It runs before the leaf is taken for
        // the edit: in a transaction's store that takes the leaf out of the pages a traversal
        // reads, and the check then failed on a healthy tree.
        let visited = if page != self.root && entries == 0 {
            Some(self.inspect(store.settle()?)?.visited)
        } else {
            None
        };
        let mut leaf = store.own(page, leaf);
        leaf.area.delete(slot)?;

        let mut edits = DeleteEdits::default();
        if page == self.root {
            edits.writes.push((page, leaf));
        } else if let Some(visited) = visited {
            edits
                .frees
                .extend(visited.into_values().filter(|&page| page != self.root));
            edits
                .writes
                .push((self.root, Node::empty_leaf(leaf.area.is_compact())?));
        } else {
            // A merge is tried only once the leaf is under half full, as SQLite does: a fuller
            // leaf rarely fits beside a sibling, and testing that loads the sibling, often from
            // the file, on every delete.
            let underfull = leaf.area.free_space() * 2 > NODE_CAPACITY;
            if !underfull || !plan_merge(store, &mut path, key, page, &leaf, &mut edits)? {
                edits.writes.push((page, leaf));
            }
            if let Some((_, root)) = edits.writes.iter_mut().find(|(page, _)| *page == self.root) {
                if !root.is_leaf() {
                    root.root_entries = entries;
                }
            } else {
                // Take the root from the path when merging left it there, so a buffered root
                // has no second reference and is not copied.
                let root = match path.first() {
                    Some((page, _)) if *page == self.root => path.swap_remove(0).1,
                    _ => store.node(self.root)?,
                };
                let mut root = store.own(self.root, root);
                root.root_entries = entries;
                edits.writes.push((self.root, root));
            }
        }
        edits.apply(store)?;
        Ok(Some(previous))
    }

    /// Scans entries in key order between two bounds. Inverted or empty bounds
    /// yield nothing.
    pub fn range<'pager, P: TreePager>(
        self,
        pager: &'pager P,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> PagerResult<P, Range<'pager, P>> {
        self.scan_from(pager, None, lower, upper).map(Range)
    }

    pub(crate) fn scan_from<'pager, P: TreePager>(
        self,
        pager: &'pager P,
        cache: Option<&'pager NodeCache>,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> PagerResult<P, Cursor<'pager, P>> {
        self.scan_resolved(pager, cache, None, lower, upper)
    }

    pub(crate) fn scan_resolved<'pager, P: TreePager>(
        self,
        pager: &'pager P,
        cache: Option<&'pager NodeCache>,
        resolve: Option<NodeResolver<P>>,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> PagerResult<P, Cursor<'pager, P>> {
        self.scan_resolved_owned(pager, cache, resolve, lower, upper.map(<[u8]>::to_vec))
    }

    /// [`scan_resolved`](Self::scan_resolved) taking ownership of an already encoded upper
    /// bound, so the cursor does not copy it.
    pub(crate) fn scan_resolved_owned<'pager, P: TreePager>(
        self,
        pager: &'pager P,
        cache: Option<&'pager NodeCache>,
        resolve: Option<NodeResolver<P>>,
        lower: Bound<&[u8]>,
        upper: Bound<Vec<u8>>,
    ) -> PagerResult<P, Cursor<'pager, P>> {
        let empty = match (lower, upper.as_ref().map(Vec::as_slice)) {
            (Bound::Included(low), Bound::Included(high)) => low > high,
            (
                Bound::Included(low) | Bound::Excluded(low),
                Bound::Included(high) | Bound::Excluded(high),
            ) => low >= high,
            _ => false,
        };
        let start_key = match lower {
            Bound::Included(key) | Bound::Excluded(key) => Some(key),
            Bound::Unbounded => None,
        };
        let leaf = self.read_leaf(pager, cache, resolve, start_key)?;
        let slot = match lower {
            Bound::Included(key) => leaf.search(key).unwrap_or_else(|slot| slot),
            Bound::Excluded(key) => leaf.search(key).map_or_else(|slot| slot, |slot| slot + 1),
            Bound::Unbounded => 0,
        };
        Ok(Cursor {
            pager,
            cache,
            resolve,
            admit_siblings: true,
            next_leaf: leaf.link,
            leaf,
            slot,
            upper,
            within_to: 0,
            leaves_left: pager.allocated_pages(),
            finished: empty,
            key: Vec::new(),
            key_prefixed: false,
        })
    }

    /// Checks every reachable page: each decodes, keys ascend within nodes and
    /// lie within their parent's separator bounds, every leaf sits at the same
    /// depth, no page is reachable twice, and the sibling chain links the
    /// leaves in key order.
    pub fn validate<P: TreePager>(self, pager: &P) -> PagerResult<P, TreeStats> {
        Ok(self.inspect(pager)?.stats)
    }

    /// Reads the root and checks only what [`Self::validate`] checks of it before descending:
    /// its checksum and generation, its height against the page count, and that a root leaf
    /// has no sibling.
    pub(crate) fn check_root<P: TreePager>(self, pager: &P) -> PagerResult<P, ()> {
        Self::check_root_node(pager, &read_node(pager, self.root)?)
    }

    /// [`Self::check_root`] for a root node the caller has already read and decoded.
    pub(crate) fn check_loaded_root<P: TreePager>(pager: &P, root: &Node) -> PagerResult<P, ()> {
        Self::check_root_node(pager, root)
    }

    fn check_root_node<P: TreePager>(pager: &P, root: &Node) -> PagerResult<P, ()> {
        // Every interior node has at least two children. Bound recursion by
        // the minimum possible number of leaves for the claimed height.
        if pager
            .allocated_pages()
            .checked_ilog2()
            .is_none_or(|max_level| u32::from(root.level) > max_level)
        {
            return Err(Error::Corruption("tree height exceeds page count").into());
        }
        if root.is_leaf() && root.link.is_some() {
            return Err(Error::Corruption("root leaf has a sibling").into());
        }
        Ok(())
    }

    fn inspect<P: TreePager>(self, pager: &P) -> PagerResult<P, Validation<'_, P>> {
        let root = read_node(pager, self.root)?;
        Self::check_root_node(pager, &root)?;
        let mut validation = Validation {
            pager,
            visited: BTreeMap::new(),
            leaves: Vec::new(),
            stats: TreeStats {
                height: usize::from(root.level) + 1,
                leaf_pages: 0,
                interior_pages: 0,
                entries: 0,
                leaf_bytes: 0,
                interior_bytes: 0,
                root_bytes: NODE_CAPACITY - root.area.free_space(),
            },
        };
        validation.subtree(self.root, &root, None, None)?;
        let links = validation.leaves.iter().map(|&(_, next)| next);
        let successors = validation
            .leaves
            .iter()
            .skip(1)
            .map(|&(page, _)| Some(page));
        if !links.eq(successors.chain([None])) {
            return Err(Error::Corruption("leaf sibling chain out of order").into());
        }
        if root.root_entries != 0
            && usize::try_from(root.root_entries).ok() != Some(validation.stats.entries)
        {
            return Err(Error::Corruption("root count disagrees with reachable entries").into());
        }
        Ok(validation)
    }

    /// Reads the nodes from the root to the leaf that would hold `key`, or to
    /// the leftmost leaf when `key` is `None`.
    fn descend<S: NodeStore>(
        self,
        store: &S,
        key: Option<&[u8]>,
    ) -> PagerResult<S::Pager, Vec<(PageRef, Arc<Node>)>> {
        self.descend_into(store, key, Vec::new())
    }

    /// [`Self::descend`] into `path`, an empty vector whose allocation it reuses.
    fn descend_into<S: NodeStore>(
        self,
        store: &S,
        key: Option<&[u8]>,
        mut path: Vec<(PageRef, Arc<Node>)>,
    ) -> PagerResult<S::Pager, Vec<(PageRef, Arc<Node>)>> {
        debug_assert!(path.is_empty());
        let mut page = self.root;
        let mut node = store.node(page)?;
        while !node.is_leaf() {
            let child = match key {
                Some(key) => node.child_for(key)?,
                None => node.leftmost()?,
            };
            let child_node = store.node(child)?;
            if child_node.root_entries != 0 {
                return Err(Error::Corruption("entry count on non-root node").into());
            }
            if child_node.level.checked_add(1) != Some(node.level) {
                return Err(Error::Corruption("child level mismatch").into());
            }
            path.push((page, node));
            (page, node) = (child, child_node);
        }
        path.push((page, node));
        Ok(path)
    }

    /// Splits an overflowing node whose full record list is `records`. Returns
    /// the separator and new right page for the parent, or `None` after the
    /// root has grown in place.
    fn split<S: NodeStore>(
        self,
        store: &mut S,
        page: PageRef,
        node: &Node,
        records: &[&[u8]],
        entries: u32,
        hint: Split,
    ) -> PagerResult<S::Pager, Option<(Vec<u8>, PageRef)>> {
        let costing = Costing::leaves(node.is_leaf() && node.area.is_compact(), records);
        let middle = split_point(records, !node.is_leaf(), hint, costing)?;
        let (left_records, right_records) = records.split_at(middle);
        let (separator, right_link, right_records) = if node.is_leaf() {
            (
                record_key(right_records[0]).to_vec(),
                node.link,
                right_records,
            )
        } else {
            let promoted = right_records[0];
            (
                record_key(promoted).to_vec(),
                Some(child_ref(promoted)?),
                &right_records[1..],
            )
        };
        let compact = node.area.is_compact();
        let right = store.allocate(Node::with_layout(
            node.level,
            right_link,
            right_records,
            compact,
        )?)?;
        let left_link = if node.is_leaf() {
            Some(right)
        } else {
            node.link
        };
        let left = Node::with_layout(node.level, left_link, left_records, compact)?;
        if page != self.root {
            store.put(page, left)?;
            return Ok(Some((separator, right)));
        }
        let left = store.allocate(left)?;
        let level = node.level.checked_add(1).ok_or(Error::LimitExceeded)?;
        let mut root = Node::with_layout(
            level,
            Some(left),
            &[interior_record(&separator, right)],
            false,
        )?;
        root.root_entries = entries;
        store.put(page, root)?;
        Ok(None)
    }
}

/// An ordered scan returning owned entries.
pub struct Range<'pager, P: TreePager = MemoryPager>(pub(crate) Cursor<'pager, P>);

impl<P: TreePager> Iterator for Range<'_, P> {
    type Item = PagerResult<P, Entry>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next_entry()
            .map(|entry| entry.map(|(key, value)| (key.to_vec(), value.to_vec())))
            .transpose()
    }
}

/// An ordered scan that lends one entry at a time from its current leaf.
/// The borrowed entry cannot outlive the cursor or be held while advancing it.
pub struct Cursor<'pager, P: TreePager = MemoryPager> {
    pager: &'pager P,
    cache: Option<&'pager NodeCache>,
    resolve: Option<NodeResolver<P>>,
    admit_siblings: bool,
    leaf: ReadNode<'pager>,
    slot: usize,
    next_leaf: Option<PageRef>,
    upper: Bound<Vec<u8>>,
    /// Slots of the current leaf below this are known to be within `upper`.
    within_to: usize,
    leaves_left: usize,
    finished: bool,
    /// The key last lent from a compact leaf, rebuilt from its prefix and suffix.
    key: Vec<u8>,
    /// Whether `key` starts with the current leaf's prefix.
    key_prefixed: bool,
}

/// Whether `key` is within the upper bound of a scan.
#[inline]
fn within(upper: &Bound<Vec<u8>>, key: &[u8]) -> bool {
    match upper {
        Bound::Included(upper) => key <= upper.as_slice(),
        Bound::Excluded(upper) => key < upper.as_slice(),
        Bound::Unbounded => true,
    }
}

/// [`within`] for a key in its stored parts.
#[inline]
fn within_key(upper: &Bound<Vec<u8>>, key: Key<'_>) -> bool {
    match upper {
        Bound::Included(upper) => key.cmp_full(upper).is_le(),
        Bound::Excluded(upper) => key.cmp_full(upper).is_lt(),
        Bound::Unbounded => true,
    }
}

/// The full key and the value of `slot` of `leaf`, which must be below its length. A compact
/// leaf's key is rebuilt in `buf`; a layout 0 leaf lends its own.
#[inline(always)]
fn lend_entry<'a>(leaf: &'a Node, slot: usize, buf: &'a mut Vec<u8>) -> (&'a [u8], &'a [u8]) {
    let (stored, value) = leaf.entry_in(slot);
    let prefix = leaf.area.prefix();
    if prefix.is_empty() {
        return (stored, value);
    }
    // The caller filled `buf` with this leaf's prefix ([`lend_prefix`]); replace the rest.
    debug_assert!(buf.starts_with(prefix));
    buf.truncate(prefix.len());
    extend_short(buf, stored);
    (buf.as_slice(), value)
}

/// Starts `buf` with the prefix of `leaf`, for [`lend_entry`] to complete keys after it.
#[inline]
fn lend_prefix(leaf: &Node, buf: &mut Vec<u8>) {
    buf.clear();
    buf.extend_from_slice(leaf.area.prefix());
}

/// `buf.extend_from_slice(bytes)` for the few bytes of a key suffix, eight at a time rather
/// than through a `memcpy` call.
#[inline(always)]
fn extend_short(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.reserve(bytes.len());
    let (chunks, tail) = bytes.as_chunks::<8>();
    for chunk in chunks {
        buf.extend_from_slice(chunk);
    }
    for &byte in tail {
        buf.push(byte);
    }
}

impl<P: TreePager> Cursor<'_, P> {
    /// Reuses cached leaves while skipping admission for uncached sibling pages.
    ///
    /// Intended for one-pass scans. The initial tree traversal still uses normal
    /// admission. Repeated scans can benefit from leaving admission enabled.
    #[must_use]
    pub fn without_sibling_admission(mut self) -> Self {
        self.admit_siblings = false;
        self
    }

    /// Returns the next key and value without allocating or copying the row.
    #[inline]
    pub fn next_entry(&mut self) -> PagerResult<P, Option<EntryRef<'_>>> {
        if self.finished || !self.advance_to_record()? {
            return Ok(None);
        }
        // `advance_to_record` left `slot` below the leaf's count.
        if self.slot >= self.within_to {
            if !within_key(&self.upper, self.leaf.key_at(self.slot)) {
                self.finished = true;
                return Ok(None);
            }
            // Keys ascend within a leaf, so if its last key is in range, all of the rest is and
            // needs no comparison with the bound.
            let last = self.leaf.area.len() - 1;
            self.within_to = if within_key(&self.upper, self.leaf.key_at(last)) {
                last + 1
            } else {
                self.slot + 1
            };
        }
        let slot = self.slot;
        self.slot += 1;
        if !self.key_prefixed {
            lend_prefix(&self.leaf, &mut self.key);
            self.key_prefixed = true;
        }
        Ok(Some(lend_entry(&self.leaf, slot, &mut self.key)))
    }

    /// Offers the remaining in-range entries to `visit` a leaf at a time, until it breaks or
    /// the range ends. Within a leaf the entries go out in one loop, with the range end checked
    /// once per leaf when the leaf's last key is in range. After a break the cursor resumes
    /// after the entry that broke.
    pub fn visit_entries<B>(
        &mut self,
        mut visit: impl FnMut(&[u8], &[u8]) -> ControlFlow<B>,
    ) -> PagerResult<P, Option<B>> {
        loop {
            if self.finished || !self.advance_to_record()? {
                return Ok(None);
            }
            let leaf: &Node = &self.leaf;
            if !self.key_prefixed {
                lend_prefix(leaf, &mut self.key);
                self.key_prefixed = true;
            }
            let count = leaf.area.len();
            let whole = within_key(&self.upper, leaf.key_at(count - 1));
            let mut slot = self.slot;
            let mut outcome = None;
            let mut ended = false;
            while slot < count {
                // `slot < count`: read it without the range check, and split it without
                // building an error (a record `split_record` rejects reads as empty, as before).
                let (key, value) = lend_entry(leaf, slot, &mut self.key);
                if !whole && !within(&self.upper, key) {
                    ended = true;
                    break;
                }
                slot += 1;
                if let ControlFlow::Break(value) = visit(key, value) {
                    outcome = Some(value);
                    break;
                }
            }
            self.slot = slot;
            if whole {
                self.within_to = count;
            }
            if ended {
                self.finished = true;
                return Ok(None);
            }
            if outcome.is_some() {
                return Ok(outcome);
            }
        }
    }

    /// [`Cursor::visit_entries`] for a caller that checks records itself and can skip the check
    /// for a leaf it has checked before. On reaching a leaf not marked with `mark` that this
    /// visit reads whole, it offers each of the leaf's records to `check`, and marks the leaf
    /// when `check` accepts them all.
    /// `visit` is told whether the record's leaf carries the mark. A leaf that fails a check is
    /// not marked, so its records are passed on unchecked and the caller's own check reports
    /// the fault, at the record it is in. `check` sees every record of the leaf, also those
    /// outside the cursor's range, and must accept the records it does not care about.
    ///
    /// `mark` must be nonzero, and identify the check: one mark for one way of checking. Only
    /// a cursor over immutable shared nodes may mark them.
    pub(crate) fn visit_entries_marked<B>(
        &mut self,
        mark: u64,
        mut check: impl FnMut(&[u8], &[u8]) -> bool,
        mut visit: impl FnMut(&[u8], &[u8], bool) -> ControlFlow<B>,
    ) -> PagerResult<P, Option<B>> {
        debug_assert_ne!(mark, 0);
        loop {
            if self.finished || !self.advance_to_record()? {
                return Ok(None);
            }
            let leaf: &Node = &self.leaf;
            if !self.key_prefixed {
                lend_prefix(leaf, &mut self.key);
                self.key_prefixed = true;
            }
            let count = leaf.area.len();
            let whole = within_key(&self.upper, leaf.key_at(count - 1));
            let mut checked = leaf.mark.load(AtomicOrdering::Acquire) == mark;
            // Only a visit of the whole leaf checks it: then the check reads no record the visit
            // would not, and a short range never pays for the rest of its leaf.
            if !checked && whole && self.slot == 0 {
                let buf = &mut self.key;
                checked = (0..count).all(|slot| {
                    let (key, value) = lend_entry(leaf, slot, buf);
                    check(key, value)
                });
                if checked {
                    leaf.mark.store(mark, AtomicOrdering::Release);
                }
            }
            let mut slot = self.slot;
            let mut outcome = None;
            let mut ended = false;
            while slot < count {
                let (key, value) = lend_entry(leaf, slot, &mut self.key);
                if !whole && !within(&self.upper, key) {
                    ended = true;
                    break;
                }
                slot += 1;
                if let ControlFlow::Break(value) = visit(key, value, checked) {
                    outcome = Some(value);
                    break;
                }
            }
            self.slot = slot;
            if whole {
                self.within_to = count;
            }
            if ended {
                self.finished = true;
                return Ok(None);
            }
            if outcome.is_some() {
                return Ok(outcome);
            }
        }
    }

    fn advance_to_record(&mut self) -> PagerResult<P, bool> {
        while self.slot >= self.leaf.area.len() {
            let Some(page) = self.next_leaf.take() else {
                return Ok(false);
            };
            self.leaves_left = self
                .leaves_left
                .checked_sub(1)
                .ok_or(Error::Corruption("leaf sibling cycle"))?;
            let leaf = load_read_node(
                self.pager,
                self.cache,
                self.resolve,
                page,
                self.admit_siblings,
            )?;
            if !leaf.is_leaf() {
                return Err(Error::Corruption("sibling link to an interior node").into());
            }
            self.next_leaf = leaf.link;
            if leaf.area.is_empty() {
                continue;
            }
            if self
                .leaf
                .area
                .len()
                .checked_sub(1)
                .is_some_and(|slot| leaf.key_at(0).cmp_key(self.leaf.key_at(slot)).is_le())
            {
                self.next_leaf = None;
                return Err(Error::Corruption("leaf siblings out of order").into());
            }
            self.leaf = leaf;
            self.slot = 0;
            self.within_to = 0;
            self.key_prefixed = false;
        }
        Ok(true)
    }
}

/// Lifetime counters for page accesses through the WAL tree's read cache.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReadCacheStats {
    pub hits: u64,
    pub misses: u64,
    pub resident_pages: usize,
}

const READ_CACHE_SLOTS: usize = 512;
const READ_CACHE_SHARDS: usize = 16;
// Includes the decoded bytes, allocation and reference-count bookkeeping,
// the directory entry and a per-set loading lock. See the buffer-pool ADR.
const CACHE_PAGE_CHARGE: usize =
    AREA_SIZE + size_of::<Node>() + size_of::<Option<CacheEntry>>() + size_of::<Mutex<()>>() + 64;

/// Placement policy for nonroot nodes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BufferPoolPolicy {
    /// One candidate slot per page, picked by page ID.
    Direct,
    /// Four-way placement, the default (ADR 0030). Evicts the least recently used unpinned
    /// leaf of a set, or an internal node when no leaf can go.
    #[default]
    Associative,
}

/// Budget for resident decoded nodes and associated cache storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BufferPoolConfig {
    pub memory_budget_bytes: usize,
    pub policy: BufferPoolPolicy,
}

impl Default for BufferPoolConfig {
    fn default() -> Self {
        Self {
            memory_budget_bytes: size_of::<NodeCache>()
                + (READ_CACHE_SLOTS + 1) * CACHE_PAGE_CHARGE,
            policy: BufferPoolPolicy::default(),
        }
    }
}

/// Counters since the pool was configured. Coalesced reads are counted as misses.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BufferPoolStats {
    pub reads: ReadCacheStats,
    pub capacity_pages: usize,
    pub accounted_capacity_bytes: usize,
    pub collisions: u64,
    pub evictions: u64,
    pub coalesced_loads: u64,
    pub pinned_bypasses: u64,
    pub internal_loads: u64,
    pub leaf_loads: u64,
}

pub(crate) struct NodeCache {
    root_page: PageRef,
    root: OnceLock<Arc<Node>>,
    root_loading: Mutex<()>,
    root_hits: AtomicU64,
    root_misses: AtomicU64,
    root_coalesced: AtomicU64,
    sets_per_shard: usize,
    ways: usize,
    shards: [CacheShard; READ_CACHE_SHARDS],
}

#[derive(Default)]
struct CacheShard {
    resident: Mutex<CacheState>,
    loading: Vec<Mutex<()>>,
}

#[derive(Default)]
struct CacheState {
    slots: Vec<Option<CacheEntry>>,
    next_stamp: u64,
    stats: BufferPoolStats,
}

impl CacheState {
    /// The resident node for exactly `page` within its set. A set with several ways records
    /// the use, so its stamps order by recency.
    fn resident(&mut self, set: std::ops::Range<usize>, page: PageRef) -> Option<Arc<Node>> {
        let recency = set.len() > 1;
        let entry = self.slots[set]
            .iter_mut()
            .flatten()
            .find(|entry| entry.page == page)?;
        if recency {
            entry.stamp = self.next_stamp;
            self.next_stamp = self.next_stamp.wrapping_add(1);
        }
        Some(Arc::clone(&entry.node))
    }
}

struct CacheEntry {
    page: PageRef,
    node: Arc<Node>,
    stamp: u64,
}

impl NodeCache {
    pub(crate) fn new(root_page: PageRef) -> Self {
        Self::with_config(root_page, BufferPoolConfig::default()).expect("default pool capacity")
    }

    /// Whether `config`'s budget holds at least one slot in every shard, as
    /// [`Self::with_config`] needs.
    pub(crate) fn fits(config: BufferPoolConfig) -> bool {
        let available = config.memory_budget_bytes.saturating_sub(size_of::<Self>());
        (available / CACHE_PAGE_CHARGE).saturating_sub(1) >= READ_CACHE_SHARDS
    }

    pub(crate) fn with_config(root_page: PageRef, config: BufferPoolConfig) -> Result<Self> {
        let available = config.memory_budget_bytes.saturating_sub(size_of::<Self>());
        let pages = (available / CACHE_PAGE_CHARGE).saturating_sub(1);
        // A budget too small for one four-way set in every shard keeps one slot per set, so
        // the smallest budget that worked before four-way became the default still works.
        let ways = match config.policy {
            BufferPoolPolicy::Associative if pages >= READ_CACHE_SHARDS * 4 => 4,
            BufferPoolPolicy::Direct | BufferPoolPolicy::Associative => 1,
        };
        let sets_per_shard = pages / (READ_CACHE_SHARDS * ways);
        if sets_per_shard == 0 {
            return Err(Error::LimitExceeded);
        }
        let mut shards: [_; READ_CACHE_SHARDS] = std::array::from_fn(|_| CacheShard::default());
        for shard in &mut shards {
            let state = shard.resident.get_mut().expect("new cache shard");
            state
                .slots
                .try_reserve_exact(sets_per_shard * ways)
                .map_err(|_| Error::LimitExceeded)?;
            state.slots.resize_with(sets_per_shard * ways, || None);
            shard
                .loading
                .try_reserve_exact(sets_per_shard)
                .map_err(|_| Error::LimitExceeded)?;
            shard.loading.resize_with(sets_per_shard, Mutex::default);
        }
        Ok(Self {
            root_page,
            root: OnceLock::new(),
            root_loading: Mutex::default(),
            root_hits: AtomicU64::new(0),
            root_misses: AtomicU64::new(0),
            root_coalesced: AtomicU64::new(0),
            sets_per_shard,
            ways,
            shards,
        })
    }

    fn index(&self, id: PageId) -> (usize, usize) {
        let raw = id.get();
        let shard = (raw % READ_CACHE_SHARDS as u64) as usize;
        let set = (raw / READ_CACHE_SHARDS as u64 % self.sets_per_shard as u64) as usize;
        (shard, set)
    }

    pub(crate) fn details(&self) -> BufferPoolStats {
        let capacity_pages = self.sets_per_shard * self.ways * READ_CACHE_SHARDS + 1;
        let root = self.root.get();
        let mut stats = BufferPoolStats {
            reads: ReadCacheStats {
                hits: self.root_hits.load(AtomicOrdering::Relaxed),
                misses: self.root_misses.load(AtomicOrdering::Relaxed),
                resident_pages: usize::from(root.is_some()),
            },
            capacity_pages,
            accounted_capacity_bytes: size_of::<Self>() + capacity_pages * CACHE_PAGE_CHARGE,
            coalesced_loads: self.root_coalesced.load(AtomicOrdering::Relaxed),
            ..BufferPoolStats::default()
        };
        for shard in &self.shards {
            let active = lock_cache(&shard.resident).stats;
            stats.reads.hits += active.reads.hits;
            stats.reads.misses += active.reads.misses;
            stats.reads.resident_pages += active.reads.resident_pages;
            stats.collisions += active.collisions;
            stats.evictions += active.evictions;
            stats.pinned_bypasses += active.pinned_bypasses;
            stats.coalesced_loads += active.coalesced_loads;
            stats.internal_loads += active.internal_loads;
            stats.leaf_loads += active.leaf_loads;
        }
        stats
    }

    pub(crate) fn invalidate(&mut self, ids: impl Iterator<Item = PageId>) {
        for id in ids {
            if id == self.root_page.id() {
                self.root.take();
                continue;
            }
            let (shard, set) = self.index(id);
            let state = self.shards[shard]
                .resident
                .get_mut()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let start = set * self.ways;
            for slot in &mut state.slots[start..start + self.ways] {
                if slot.as_ref().is_some_and(|entry| entry.page.id() == id) {
                    *slot = None;
                    state.stats.reads.resident_pages -= 1;
                }
            }
        }
    }

    /// A resident node for exactly this reference, without loading anything. Counts a hit or
    /// a miss.
    pub(crate) fn lookup(&self, page: PageRef) -> Option<Arc<Node>> {
        if page == self.root_page {
            let root = self.root.get().map(Arc::clone);
            let counter = if root.is_some() {
                &self.root_hits
            } else {
                &self.root_misses
            };
            counter.fetch_add(1, AtomicOrdering::Relaxed);
            return root;
        }
        let (shard, set) = self.index(page.id());
        let mut state = lock_cache(&self.shards[shard].resident);
        let start = set * self.ways;
        let found = state.resident(start..start + self.ways, page);
        if found.is_some() {
            state.stats.reads.hits += 1;
        } else {
            state.stats.reads.misses += 1;
            if state.slots[start..start + self.ways]
                .iter()
                .all(Option::is_some)
            {
                state.stats.collisions += 1;
            }
        }
        found
    }

    /// A resident node for exactly this reference, without loading anything or counting a
    /// lookup. For a writer that looks for a committed node before it reads storage.
    pub(crate) fn peek(&self, page: PageRef) -> Option<Arc<Node>> {
        if page == self.root_page {
            return self.root.get().map(Arc::clone);
        }
        let (shard, set) = self.index(page.id());
        let mut state = lock_cache(&self.shards[shard].resident);
        let start = set * self.ways;
        state.resident(start..start + self.ways, page)
    }

    /// Admits a node that a commit just published for exactly this reference, sharing it with
    /// the writer that built it, so readers and writers hold one copy. The caller holds the
    /// history write lock and has invalidated the page's older entries. A set whose every way is
    /// in use keeps its nodes, so publication never pushes out what readers use.
    pub(crate) fn admit_published(&self, page: PageRef, node: &Arc<Node>) {
        if page == self.root_page {
            let _ = self.root.set(Arc::clone(node));
            return;
        }
        let (shard, set) = self.index(page.id());
        let mut state = lock_cache(&self.shards[shard].resident);
        let start = set * self.ways;
        let entries = &state.slots[start..start + self.ways];
        if entries.iter().flatten().any(|entry| entry.page == page) {
            return;
        }
        // Only a free way: a published node never evicts what readers loaded. The way this
        // page's older version held, invalidated before publication, is free again.
        let Some(way) = entries.iter().position(Option::is_none) else {
            return;
        };
        let stamp = state.next_stamp;
        state.next_stamp = stamp.wrapping_add(1);
        state.slots[start + way] = Some(CacheEntry {
            page,
            node: Arc::clone(node),
            stamp,
        });
        state.stats.reads.resident_pages += 1;
    }

    /// A node for this reference that another loader admitted after this caller's miss, without
    /// counting a second lookup.
    pub(crate) fn coalesced(&self, page: PageRef) -> Option<Arc<Node>> {
        if page == self.root_page {
            let root = self.root.get().map(Arc::clone);
            if root.is_some() {
                self.root_coalesced.fetch_add(1, AtomicOrdering::Relaxed);
            }
            return root;
        }
        let (shard, set) = self.index(page.id());
        let mut state = lock_cache(&self.shards[shard].resident);
        let start = set * self.ways;
        let found = state.resident(start..start + self.ways, page);
        if found.is_some() {
            state.stats.coalesced_loads += 1;
        }
        found
    }

    /// Admits a node the caller loaded for exactly this reference from the state the cache
    /// describes, as `load_with_admission` would after its own read. The caller
    /// must exclude invalidation of this page between its read and this call.
    pub(crate) fn admit_loaded(&self, page: PageRef, node: Node, admit: bool) -> Arc<Node> {
        if page == self.root_page {
            return Arc::clone(self.root.get_or_init(|| Arc::new(node)));
        }
        let (shard, set) = self.index(page.id());
        let mut state = lock_cache(&self.shards[shard].resident);
        if node.is_leaf() {
            state.stats.leaf_loads += 1;
        } else {
            state.stats.internal_loads += 1;
        }
        let start = set * self.ways;
        // Another loader may have admitted the same page meanwhile; share its node.
        if let Some(entry) = state.slots[start..start + self.ways]
            .iter()
            .flatten()
            .find(|entry| entry.page == page)
        {
            return Arc::clone(&entry.node);
        }
        if !admit {
            return Arc::new(node);
        }
        let entries = &state.slots[start..start + self.ways];
        let free = entries.iter().position(Option::is_none);
        let victim = free.or_else(|| {
            entries
                .iter()
                .enumerate()
                .filter_map(|(slot, entry)| entry.as_ref().map(|entry| (slot, entry)))
                .filter(|(_, entry)| Arc::strong_count(&entry.node) == 1)
                .min_by_key(|(_, entry)| (self.ways > 1 && !entry.node.is_leaf(), entry.stamp))
                .map(|(slot, _)| slot)
        });
        let node = Arc::new(node);
        let Some(victim) = victim else {
            state.stats.pinned_bypasses += 1;
            return node;
        };
        let stamp = state.next_stamp;
        state.next_stamp = stamp.wrapping_add(1);
        let old = state.slots[start + victim].replace(CacheEntry {
            page,
            node: Arc::clone(&node),
            stamp,
        });
        if old.is_some() {
            state.stats.evictions += 1;
        } else {
            state.stats.reads.resident_pages += 1;
        }
        drop(state);
        recycle_evicted(old);
        node
    }

    #[cfg(test)]
    fn load<'cache, P: TreePager>(
        &'cache self,
        pager: &P,
        page: PageRef,
    ) -> PagerResult<P, ReadNode<'cache>> {
        self.load_with_admission(pager, page, true)
    }

    fn load_with_admission<'cache, P: TreePager>(
        &'cache self,
        pager: &P,
        page: PageRef,
        admit: bool,
    ) -> PagerResult<P, ReadNode<'cache>> {
        if page == self.root_page {
            if let Some(root) = self.root.get() {
                self.root_hits.fetch_add(1, AtomicOrdering::Relaxed);
                return Ok(ReadNode::Root(root));
            }
            self.root_misses.fetch_add(1, AtomicOrdering::Relaxed);
            let _load = lock_cache(&self.root_loading);
            if let Some(root) = self.root.get() {
                self.root_coalesced.fetch_add(1, AtomicOrdering::Relaxed);
                return Ok(ReadNode::Root(root));
            }
            let root = read_node(pager, page)?;
            // This is the only loader holding the root mutex. A committed
            // write cannot invalidate the root during a shared read.
            return Ok(ReadNode::Root(self.root.get_or_init(|| Arc::new(root))));
        }

        let (shard, set) = self.index(page.id());
        let shard = &self.shards[shard];
        let start = set * self.ways;
        let slots = start..start + self.ways;
        {
            let mut state = lock_cache(&shard.resident);
            if let Some(node) = state.resident(slots.clone(), page) {
                state.stats.reads.hits += 1;
                return Ok(ReadNode::Shared(node));
            }
            state.stats.reads.misses += 1;
            if state.slots[slots.clone()].iter().all(Option::is_some) {
                state.stats.collisions += 1;
            }
        }

        // A set's load guard is released on errors and unwinding. Hits use
        // only the short resident lock, which is never held during file I/O.
        let _load = lock_cache(&shard.loading[set]);
        {
            let mut state = lock_cache(&shard.resident);
            if let Some(node) = state.resident(slots.clone(), page) {
                state.stats.coalesced_loads += 1;
                return Ok(ReadNode::Shared(node));
            }
        }
        let node = read_node(pager, page)?;
        let mut state = lock_cache(&shard.resident);
        let is_leaf = node.is_leaf();
        if is_leaf {
            state.stats.leaf_loads += 1;
        } else {
            state.stats.internal_loads += 1;
        }
        if !admit {
            return Ok(ReadNode::Owned(node));
        }
        let entries = &state.slots[slots];
        let free = entries.iter().position(Option::is_none);
        let victim = free.or_else(|| {
            entries
                .iter()
                .enumerate()
                .filter_map(|(slot, entry)| entry.as_ref().map(|entry| (slot, entry)))
                .filter(|(_, entry)| Arc::strong_count(&entry.node) == 1)
                .min_by_key(|(_, entry)| (self.ways > 1 && !entry.node.is_leaf(), entry.stamp))
                .map(|(slot, _)| slot)
        });
        let Some(victim) = victim else {
            state.stats.pinned_bypasses += 1;
            return Ok(ReadNode::Owned(node));
        };
        let node = Arc::new(node);
        let stamp = state.next_stamp;
        state.next_stamp = stamp.wrapping_add(1);
        let old = state.slots[start + victim].replace(CacheEntry {
            page,
            node: Arc::clone(&node),
            stamp,
        });
        if old.is_some() {
            state.stats.evictions += 1;
        } else {
            state.stats.reads.resident_pages += 1;
        }
        drop(state);
        recycle_evicted(old);
        Ok(ReadNode::Shared(node))
    }
}

/// Hands the page buffer of an evicted node that nobody else holds to the next page read on
/// this thread, which then reads into it without allocating and zeroing a new one.
impl Drop for NodeCache {
    /// Hands a few unshared nodes' page buffers to this thread's spares, so a database opened
    /// again on this thread reads its first pages into memory it already holds instead of
    /// fresh memory (which, after the release at shutdown, the system must map in again).
    fn drop(&mut self) {
        for shard in &mut self.shards {
            if crate::file_pages::spare_page_buffers_full() {
                return;
            }
            let state = shard
                .resident
                .get_mut()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            for slot in &mut state.slots {
                if crate::file_pages::spare_page_buffers_full() {
                    return;
                }
                recycle_evicted(slot.take());
            }
        }
    }
}

fn recycle_evicted(old: Option<CacheEntry>) {
    if let Some(entry) = old
        && let Ok(node) = Arc::try_unwrap(entry.node)
        && let Some(image) = node.into_image()
    {
        crate::file_pages::recycle_page_buffer(image);
    }
}

fn lock_cache<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    lock.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) enum ReadNode<'cache> {
    Owned(Node),
    Shared(Arc<Node>),
    Root(&'cache Arc<Node>),
}

impl Deref for ReadNode<'_> {
    type Target = Node;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Owned(node) => node,
            Self::Shared(node) => node,
            Self::Root(node) => node,
        }
    }
}

impl ReadNode<'_> {
    fn into_shared(self) -> Arc<Node> {
        match self {
            Self::Owned(node) => Arc::new(node),
            Self::Shared(node) => node,
            Self::Root(node) => Arc::clone(node),
        }
    }
}

/// A leaf and the separators around it, each held as its interior node and slot. A missing
/// separator means the leaf is at that edge of the tree. Keeps at most three nodes alive.
pub(crate) struct LeafRange {
    leaf: Arc<Node>,
    lower: Option<(Arc<Node>, usize)>,
    upper: Option<(Arc<Node>, usize)>,
}

impl LeafRange {
    /// Whether `key` is below the upper separator (there is none at the right edge).
    fn below(&self, key: &[u8]) -> bool {
        self.upper
            .as_ref()
            .is_none_or(|separator| compare_keys(separator_key(separator), key).is_gt())
    }

    /// Whether the lower separator is at or before `key` (there is none at the left edge).
    fn starts_at_or_before(&self, key: &[u8]) -> bool {
        self.lower
            .as_ref()
            .is_none_or(|separator| compare_keys(separator_key(separator), key).is_le())
    }
}

fn separator_key((node, slot): &(Arc<Node>, usize)) -> &[u8] {
    record_key(node.record(*slot))
}

/// Leaves of one immutable tree version that a run of point reads has visited, each with the
/// separators around it, in key order. The leaves are disjoint, so a key falls in at most one,
/// found by a binary search over their lower separators. Holds at most [`LEAF_SET_CAPACITY`]
/// leaves; when full it starts over.
#[derive(Default)]
pub(crate) struct LeafSet {
    ranges: Vec<LeafRange>,
}

/// Leaves a [`LeafSet`] keeps alive at most: 512 KiB of 8 KiB pages, plus the interior nodes
/// around them.
const LEAF_SET_CAPACITY: usize = 64;

impl LeafSet {
    /// Whether a visited leaf covers `key`.
    #[cfg(test)]
    pub(crate) fn covers(&self, key: &[u8]) -> bool {
        self.find(key).is_some()
    }

    /// The visited leaf a descent for `key` ends at, if any.
    fn find(&self, key: &[u8]) -> Option<&LeafRange> {
        let after = self
            .ranges
            .partition_point(|range| range.starts_at_or_before(key));
        let range = &self.ranges[after.checked_sub(1)?];
        range.below(key).then_some(range)
    }

    /// Adds a leaf that no visited leaf covers.
    fn insert(&mut self, range: LeafRange) {
        if self.ranges.len() >= LEAF_SET_CAPACITY {
            self.ranges.clear();
        }
        let at = match &range.lower {
            None => 0,
            Some(separator) => {
                let lower = separator_key(separator);
                self.ranges
                    .partition_point(|visited| visited.starts_at_or_before(lower))
            }
        };
        self.ranges.insert(at, range);
    }
}

pub(crate) type NodeResolver<P> = for<'a> fn(&'a P, PageRef, bool) -> PagerResult<P, ReadNode<'a>>;

fn load_read_node<'cache, P: TreePager>(
    pager: &'cache P,
    cache: Option<&'cache NodeCache>,
    resolve: Option<NodeResolver<P>>,
    page: PageRef,
    admit: bool,
) -> PagerResult<P, ReadNode<'cache>> {
    if let Some(resolve) = resolve {
        return resolve(pager, page, admit);
    }
    match cache {
        Some(cache) => cache.load_with_admission(pager, page, admit),
        None => read_node(pager, page).map(ReadNode::Owned),
    }
}

struct Validation<'pager, P: TreePager> {
    pager: &'pager P,
    visited: BTreeMap<PageId, PageRef>,
    leaves: Vec<(PageRef, Option<PageRef>)>,
    stats: TreeStats,
}

impl<P: TreePager> Validation<'_, P> {
    /// Checks a subtree whose keys must satisfy `lower <= key < upper`.
    fn subtree(
        &mut self,
        page: PageRef,
        node: &Node,
        lower: Option<&[u8]>,
        upper: Option<&[u8]>,
    ) -> PagerResult<P, ()> {
        if self.visited.insert(page.id(), page).is_some() {
            return Err(Error::Corruption("page reachable twice").into());
        }
        for slot in 0..node.area.len() {
            let key = node.key_at(slot);
            if lower.is_some_and(|lower| key.cmp_full(lower).is_lt())
                || upper.is_some_and(|upper| key.cmp_full(upper).is_ge())
            {
                return Err(Error::Corruption("key outside separator bounds").into());
            }
        }
        if node.is_leaf() {
            self.stats.leaf_pages += 1;
            self.stats.entries += node.area.len();
            self.stats.leaf_bytes += NODE_CAPACITY - node.area.free_space();
            self.leaves.push((page, node.link));
            return Ok(());
        }
        self.stats.interior_pages += 1;
        self.stats.interior_bytes += NODE_CAPACITY - node.area.free_space();
        let mut child = node.leftmost()?;
        let mut child_lower = lower;
        for slot in 0..=node.area.len() {
            let child_upper = if slot < node.area.len() {
                Some(record_key(node.record(slot)))
            } else {
                upper
            };
            let child_node = read_child(self.pager, child)?;
            if child_node.level.checked_add(1) != Some(node.level) {
                return Err(Error::Corruption("child level mismatch").into());
            }
            self.subtree(child, &child_node, child_lower, child_upper)?;
            if slot < node.area.len() {
                child = child_ref(node.record(slot))?;
                child_lower = child_upper;
            }
        }
        Ok(())
    }
}

/// A decoded node. Records are validated on decode, so accessors may slice
/// them without further checks.
pub(crate) struct Node {
    level: u16,
    /// Nonzero only on a counted interior root.
    root_entries: u32,
    /// The right sibling of a leaf, or the leftmost child of an interior node.
    link: Option<PageRef>,
    area: SlottedPage,
    /// A caller's mark that it has checked the records of this leaf it cares about, as
    /// [`Cursor::visit_entries_marked`] sets it; 0 for none. A node is immutable while it is
    /// shared, and both ways of taking one for change ([`own_node`] and a store's `dirty_mut`)
    /// clear the mark, so a mark always describes the records as they are.
    mark: AtomicU64,
    /// Whether the node had every check a writer needs: built in memory, or decoded with the
    /// layout checks that reads may skip (ADR 0026). Only such a node may be changed.
    checked: bool,
}

impl Node {
    /// A node with no records that no operation may read. It only holds a shared allocation
    /// kept for reuse ([`own_node_keeping`]), and building it allocates nothing.
    const fn vacant() -> Self {
        Self {
            level: 0,
            root_entries: 0,
            link: None,
            area: SlottedPage::vacant(),
            mark: AtomicU64::new(0),
            checked: false,
        }
    }
}

impl Clone for Node {
    /// A copy holds the same records, so it keeps the mark (a reader's private copy of a
    /// checked leaf stays checked). A copy taken for change is unmarked by [`own_node`].
    fn clone(&self) -> Self {
        Self {
            level: self.level,
            root_entries: self.root_entries,
            link: self.link,
            area: self.area.clone(),
            mark: AtomicU64::new(self.mark.load(AtomicOrdering::Acquire)),
            checked: self.checked,
        }
    }
}

impl Node {
    fn new(level: u16, link: Option<PageRef>) -> Result<Self> {
        Ok(Self {
            level,
            root_entries: 0,
            link,
            area: SlottedPage::new(AREA_SIZE)?,
            mark: AtomicU64::new(0),
            checked: true,
        })
    }

    /// Whether the node had every check a writer needs (see the field).
    pub(crate) fn fully_checked(&self) -> bool {
        self.checked
    }

    /// Clears the mark before the node is changed.
    pub(crate) fn unmark(&mut self) {
        *self.mark.get_mut() = 0;
    }

    /// [`Self::with_layout`] in layout 0.
    #[cfg(test)]
    fn with_records(
        level: u16,
        link: Option<PageRef>,
        records: &[impl AsRef<[u8]>],
    ) -> Result<Self> {
        Self::with_layout(level, link, records, false)
    }

    /// An empty leaf, compact (layout 1) when `compact`.
    fn empty_leaf(compact: bool) -> Result<Self> {
        if compact {
            Self::with_layout(0, None, &[] as &[&[u8]], true)
        } else {
            Self::new(0, None)
        }
    }

    /// A node of `records` (layout 0 framing, in key order). A leaf is compact (layout 1) when
    /// `compact`, storing once the prefix its first and last keys share; interior nodes are
    /// always layout 0.
    fn with_layout(
        level: u16,
        link: Option<PageRef>,
        records: &[impl AsRef<[u8]>],
        compact: bool,
    ) -> Result<Self> {
        // Records must come in strictly ascending key order: see `ordered`.
        let mut previous = None;
        if !compact || level != 0 {
            let mut node = Self::new(level, link)?;
            for record in records {
                ordered(&mut previous, record.as_ref())?;
                node.area.push(record.as_ref())?;
            }
            return Ok(node);
        }
        let shared = match (records.first(), records.last()) {
            (Some(first), Some(last)) => {
                shared_prefix(record_key(first.as_ref()), record_key(last.as_ref()))
            }
            _ => 0,
        };
        let prefix = records
            .first()
            .map_or(&[][..], |first| &record_key(first.as_ref())[..shared]);
        let mut node = Self {
            level,
            root_entries: 0,
            link,
            area: SlottedPage::new_compact(AREA_SIZE, prefix)?,
            mark: AtomicU64::new(0),
            checked: true,
        };
        for record in records {
            ordered(&mut previous, record.as_ref())?;
            let (key, value) = split_record(record.as_ref())?;
            let suffix = key
                .strip_prefix(prefix)
                .ok_or(Error::Corruption("node keys out of order"))?;
            let slot = node.area.len();
            let dst = node
                .area
                .insert_space(slot, compact_record_len(suffix.len(), value.len()))?;
            write_compact_record(dst, suffix, value);
        }
        Ok(node)
    }

    pub(crate) fn decode(payload: &[u8]) -> Result<Self> {
        Self::decode_checked(payload, true)
    }

    /// The checks a read snapshot runs on a page it loads, on a copy of `payload`; reads use
    /// [`Self::from_image`], which keeps the buffer instead.
    #[cfg(test)]
    pub(crate) fn decode_for_read(payload: &[u8]) -> Result<Self> {
        Self::decode_checked(payload, false)
    }

    fn decode_checked(payload: &[u8], layout: bool) -> Result<Self> {
        let header = Self::decode_header(payload)?;
        let area = &payload[NODE_HEADER_SIZE..];
        let area = if layout {
            SlottedPage::decode(area)?
        } else {
            SlottedPage::decode_bounds(area)?
        };
        Self::with_area(header, area, layout)
    }

    /// Decodes the payload that starts at `payload_start` of a page image read into `image` and
    /// is `payload_len` bytes long, keeping the image as the node's area instead of copying it.
    /// With `layout` it runs every check of [`Self::decode`]. Without it, as a read snapshot
    /// loads pages (ADR 0026), it skips the checks that records are disjoint, that free space is
    /// zero and that keys are in order; record bounds and record format are still checked, so
    /// reads stay inside the page. Every path that changes a page decodes it with
    /// [`Self::decode`], and every change that places a record checks its key against its
    /// neighbours ([`Self::check_order_at`]).
    pub(crate) fn from_image(
        image: Vec<u8>,
        payload_start: usize,
        payload_len: usize,
        layout: bool,
    ) -> Result<Self> {
        let payload = image
            .get(payload_start..payload_start + payload_len)
            .ok_or(Error::Corruption("invalid node size"))?;
        let header = Self::decode_header(payload)?;
        if payload_start + payload_len != image.len() {
            return Err(Error::Corruption("invalid node size"));
        }
        let area = SlottedPage::from_image(image, payload_start + NODE_HEADER_SIZE, layout)?;
        Self::with_area(header, area, layout)
    }

    /// The page image a node loaded by [`Self::from_image`] still keeps, for reuse as a read
    /// buffer; `None` for a node built in memory.
    pub(crate) fn into_image(self) -> Option<Vec<u8>> {
        self.area.into_image()
    }

    /// The checked node header of a payload: level, root entry count and link.
    fn decode_header(payload: &[u8]) -> Result<(u16, u32, Option<PageRef>)> {
        let header = payload
            .first_chunk::<NODE_HEADER_SIZE>()
            .filter(|_| payload.len() == MAX_PAYLOAD_SIZE)
            .ok_or(Error::Corruption("invalid node size"))?;
        let level = u16::from_le_bytes([header[2], header[3]]);
        let leaf = match header[0] {
            LEAF => true,
            INTERIOR => false,
            _ => return Err(Error::Corruption("unknown node kind")),
        };
        if header[1] != 0 || (leaf && header[4..8] != [0; 4]) {
            return Err(Error::Corruption("nonzero node reserved bytes"));
        }
        if leaf != (level == 0) {
            return Err(Error::Corruption("node kind does not match level"));
        }
        let link = decode_ref(&header[8..])?;
        if !leaf && link.is_none() {
            return Err(Error::Corruption("interior node without leftmost child"));
        }
        let root_entries = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        Ok((level, root_entries, link))
    }

    /// A node from its checked header and area, after the record checks.
    fn with_area(
        (level, root_entries, link): (u16, u32, Option<PageRef>),
        area: SlottedPage,
        layout: bool,
    ) -> Result<Self> {
        let leaf = level == 0;
        let node = Self {
            level,
            root_entries,
            link,
            area,
            mark: AtomicU64::new(0),
            checked: layout,
        };
        if !leaf && node.area.is_empty() {
            return Err(Error::Corruption("interior node without separators"));
        }
        if node.area.is_compact() {
            // The area's checks covered each record's bounds, its limits and, with `layout`,
            // key order.
            if !leaf {
                return Err(Error::Corruption("compact interior node"));
            }
            return Ok(node);
        }
        let mut previous: Option<&[u8]> = None;
        for record in node.area.iter() {
            let (key, rest) = split_record(record)?;
            let valid = if leaf {
                rest.len() <= MAX_VALUE_SIZE
            } else {
                rest.len() == CHILD_SIZE && decode_ref(rest)?.is_some()
            };
            if !valid {
                return Err(Error::Corruption("malformed node record"));
            }
            if layout && previous.is_some_and(|previous| compare_keys(previous, key).is_ge()) {
                return Err(Error::Corruption("node keys out of order"));
            }
            previous = Some(key);
        }
        Ok(node)
    }

    /// The whole key in `slot`.
    #[cfg(test)]
    pub(crate) fn key_for_tests(&self, slot: usize) -> Vec<u8> {
        self.key_at(slot).to_vec()
    }

    /// Refuses a record just placed in `slot` whose key is not strictly between its neighbours'.
    /// Every change that places a record calls it, or, when a split or merge builds a node from
    /// records in order, checks each against the one before it ([`ordered`]), so a node the
    /// tree builds keeps its keys in order without a check of the whole node when it is
    /// written. Reads leave key order to this (ADR 0026).
    fn check_order_at(&self, slot: usize) -> Result<()> {
        // The keys of one node share its prefix, so their stored parts order like them.
        let key = |slot: usize| self.stored_key(slot);
        let (len, current) = (self.area.len(), key(slot));
        if (slot > 0 && compare_keys(key(slot - 1), current).is_ge())
            || (slot + 1 < len && compare_keys(current, key(slot + 1)).is_ge())
        {
            return Err(Error::Corruption("node keys out of order"));
        }
        Ok(())
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut payload = vec![0; self.encoded_len()];
        self.encode_into(&mut payload);
        payload
    }

    /// The length of [`encode`](Self::encode)'s payload.
    pub(crate) fn encoded_len(&self) -> usize {
        NODE_HEADER_SIZE + self.area.as_bytes().len()
    }

    /// Writes the payload of [`encode`](Self::encode) into `out`, which must be exactly
    /// [`encoded_len`](Self::encoded_len) bytes.
    pub(crate) fn encode_into(&self, out: &mut [u8]) {
        let (header, area) = out.split_at_mut(NODE_HEADER_SIZE);
        header[0] = if self.is_leaf() { LEAF } else { INTERIOR };
        header[1] = 0;
        header[2..4].copy_from_slice(&self.level.to_le_bytes());
        header[4..8].copy_from_slice(&self.root_entries.to_le_bytes());
        header[8..].copy_from_slice(&encode_ref(self.link));
        area.copy_from_slice(self.area.as_bytes());
    }

    pub(crate) fn is_leaf(&self) -> bool {
        self.level == 0
    }

    /// Height above the leaves: 0 for a leaf.
    pub(crate) fn level(&self) -> u16 {
        self.level
    }

    #[cfg(test)]
    pub(crate) fn set_level_for_tests(&mut self, level: u16) {
        self.level = level;
    }

    /// Checks a non-root node against the node that points to it.
    fn check_parent(&self, parent: &Self) -> Result<()> {
        if self.root_entries != 0 {
            return Err(Error::Corruption("entry count on non-root node"));
        }
        if self.level.checked_add(1) != Some(parent.level) {
            return Err(Error::Corruption("child level mismatch"));
        }
        Ok(())
    }

    fn insert_record(&mut self, slot: usize, key: &[u8], value: &[u8]) -> Result<()> {
        if self.area.is_compact() {
            if strip_key_prefix(key, self.area.prefix()).is_none() {
                // A key outside the leaf's prefix: keep less of it, once, if the leaf still
                // fits; otherwise the caller splits.
                let area = self.widened_area(key)?;
                if !area.can_insert(compact_record_len(
                    key.len() - area.prefix().len(),
                    value.len(),
                )) {
                    return Err(Error::PageFull);
                }
                self.area = area;
            }
            let suffix = &key[self.area.prefix().len()..];
            let dst = self
                .area
                .insert_space(slot, compact_record_len(suffix.len(), value.len()))?;
            write_compact_record(dst, suffix, value);
            return self.check_order_at(slot);
        }
        let dst = self
            .area
            .insert_space(slot, KEY_LENGTH_SIZE + key.len() + value.len())?;
        let (len, body) = dst.split_at_mut(KEY_LENGTH_SIZE);
        len.copy_from_slice(&key_length(key));
        let (k, v) = body.split_at_mut(key.len());
        k.copy_from_slice(key);
        v.copy_from_slice(value);
        self.check_order_at(slot)
    }

    fn record(&self, slot: usize) -> &[u8] {
        self.area.get(slot).unwrap_or_default()
    }

    /// The stored key and the value of the record in `slot`, which must be below the length:
    /// the key after the prefix in a compact leaf, the whole key otherwise.
    #[inline(always)]
    fn entry_in(&self, slot: usize) -> (&[u8], &[u8]) {
        if self.area.is_compact() {
            compact_parts(self.area.compact_record_from(slot))
        } else {
            split_entry(self.area.record_in(slot))
        }
    }

    /// The stored part of the key in `slot`, which must be below the length.
    #[inline(always)]
    fn stored_key(&self, slot: usize) -> &[u8] {
        if self.area.is_compact() {
            compact_suffix(self.area.compact_record_from(slot))
        } else {
            record_key(self.area.record_in(slot))
        }
    }

    /// The key in `slot`, which must be below the length.
    #[inline(always)]
    pub(crate) fn key_at(&self, slot: usize) -> Key<'_> {
        Key {
            prefix: self.area.prefix(),
            rest: self.stored_key(slot),
        }
    }

    /// The value of the leaf record in `slot`, or nothing for a slot past the end.
    fn value_at(&self, slot: usize) -> &[u8] {
        if slot >= self.area.len() {
            return &[];
        }
        self.entry_in(slot).1
    }

    /// Every record in layout 0 framing (`key length, key, value`), the form balancing moves
    /// between pages: a layout 0 node lends its own, a compact leaf rebuilds each.
    fn logical_records(&self) -> LogicalRecords<'_> {
        if !self.area.is_compact() {
            return LogicalRecords::Lent(&self.area);
        }
        let prefix = self.area.prefix();
        let count = self.area.len();
        // One buffer for all of them: a compact leaf holds hundreds of short records.
        let mut bytes = Vec::with_capacity(
            self.area.as_bytes().len() + count * (KEY_LENGTH_SIZE + prefix.len()),
        );
        let mut ends = Vec::with_capacity(count);
        for slot in 0..count {
            let (rest, value) = self.entry_in(slot);
            bytes.extend_from_slice(&key_length_of(prefix.len() + rest.len()));
            bytes.extend_from_slice(prefix);
            bytes.extend_from_slice(rest);
            bytes.extend_from_slice(value);
            ends.push(bytes.len());
        }
        LogicalRecords::Rebuilt { bytes, ends }
    }

    /// Replaces the value of the record in `slot`, whose key is `key`.
    fn replace_value(&mut self, slot: usize, key: &[u8], value: &[u8]) -> Result<()> {
        if !self.area.is_compact() {
            return self.area.update(slot, &leaf_record(key, value));
        }
        let suffix = &key[self.area.prefix().len()..];
        let mut record = vec![0; compact_record_len(suffix.len(), value.len())];
        write_compact_record(&mut record, suffix, value);
        self.area.update(slot, &record)
    }

    /// This compact leaf's records in an area whose prefix is also a prefix of `key`;
    /// `PageFull` when they do not fit.
    fn widened_area(&self, key: &[u8]) -> Result<SlottedPage> {
        let keep = shared_prefix(self.area.prefix(), key);
        let mut area = SlottedPage::new_compact(AREA_SIZE, &self.area.prefix()[..keep])?;
        let old = self.area.prefix();
        for slot in 0..self.area.len() {
            let (rest, value) = self.entry_in(slot);
            let added = &old[keep..];
            let dst = area.insert_space(
                slot,
                compact_record_len(added.len() + rest.len(), value.len()),
            )?;
            write_compact_parts(dst, added, rest, value);
        }
        Ok(area)
    }

    /// Binary search over keys: `Ok(slot)` on a match, otherwise the slot at
    /// which the key would be inserted.
    fn search(&self, key: &[u8]) -> std::result::Result<usize, usize> {
        let (mut low, mut high) = (0, self.area.len());
        let prefix = self.area.prefix();
        let key = if prefix.is_empty() {
            key
        } else if let Some(rest) = strip_key_prefix(key, prefix) {
            rest
        } else {
            // Every key here starts with the prefix, so `key` sorts before or after them all.
            return Err(if compare_keys(key, prefix).is_lt() {
                0
            } else {
                high
            });
        };
        while low < high {
            let middle = low + (high - low) / 2;
            // `middle < len`, so the slot is there: no range check or `Result` per probe.
            match compare_keys(self.stored_key(middle), key) {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => return Ok(middle),
            }
        }
        Err(low)
    }

    fn leftmost(&self) -> Result<PageRef> {
        self.link
            .ok_or(Error::Corruption("interior node without leftmost child"))
    }

    fn child_for(&self, key: &[u8]) -> Result<PageRef> {
        self.child_at(self.child_index(key))
    }

    fn child_index(&self, key: &[u8]) -> usize {
        self.search(key).map_or_else(|slot| slot, |slot| slot + 1)
    }

    fn child_at(&self, index: usize) -> Result<PageRef> {
        match index.checked_sub(1) {
            Some(slot) => child_ref(self.area.get(slot)?),
            None => self.leftmost(),
        }
    }
}

/// Node-level storage for one mutation. [`Direct`] decodes and encodes on every access; the
/// staged write path buffers decoded nodes for a whole batch (`write_back::NodeBuffer`).
///
/// A store must return, for any page, the node most recently `put` or `allocate`d for it, or
/// else the pager's current node.
pub(crate) trait NodeStore {
    type Pager: TreePager;

    /// A page's node, shared: reading never copies it.
    fn node(&self, page: PageRef) -> PagerResult<Self::Pager, Arc<Node>>;
    /// Takes `node`, just read from `page`, for modification. A store that holds the only
    /// other reference (a node it buffered as changed) releases it, so the caller owns the
    /// node without a copy; a node also held elsewhere (a cached committed node) is copied,
    /// leaving the shared one unchanged. The caller must store the result back to `page`
    /// (or free the page), or fail the whole batch.
    fn own(&mut self, page: PageRef, node: Arc<Node>) -> Node {
        let _ = page;
        own_node(node)
    }
    fn put(&mut self, page: PageRef, node: Node) -> PagerResult<Self::Pager, ()>;
    fn allocate(&mut self, node: Node) -> PagerResult<Self::Pager, PageRef>;
    fn free(&mut self, page: PageRef) -> PagerResult<Self::Pager, ()>;
    fn free_pages(&self) -> usize;
    /// Writes any buffered nodes and returns the pager, for whole-tree inspection.
    fn settle(&mut self) -> PagerResult<Self::Pager, &Self::Pager>;
    /// A gap is valid for one mutation only, within a single batch.
    fn take_gap(&mut self) -> Option<InsertGap> {
        None
    }
    fn remember_gap(&mut self, _gap: InsertGap) {}
    /// An empty vector for a tree path, in an allocation [`NodeStore::keep_path`] kept.
    fn take_path(&mut self) -> Vec<(PageRef, Arc<Node>)> {
        Vec::new()
    }
    /// Keeps the allocation of a path the caller is done with, for [`NodeStore::take_path`].
    /// The nodes in it are released at once: holding them would make nodes look shared.
    fn keep_path(&mut self, path: Vec<(PageRef, Arc<Node>)>) {
        drop(path);
    }
    fn dirty_mut(&mut self, _page: PageRef) -> Option<&mut Node> {
        None
    }
    /// The key of the previous successful insert through this store, if it remembers one.
    /// When a gap is returned this must be its exact lower bound.
    fn previous_insert(&self) -> Option<&[u8]> {
        None
    }
    /// Records a successful insert of `key`; `adjacent` when it landed right after the
    /// previous insert, which extends [`NodeStore::run_length`].
    fn note_insert(&mut self, key: &[u8], adjacent: bool) {
        let _ = (key, adjacent);
    }
    /// Consecutive adjacent inserts so far in this store.
    fn run_length(&self) -> usize {
        0
    }
}

/// Like [`own_node`], except that when `node` is the only reference and `spare` is empty, the
/// node's shared allocation is kept there (holding a [`Node::vacant`]) for [`share_node`]
/// to fill, so a store that takes and puts back the same pages allocates nothing for them.
pub(crate) fn own_node_keeping(mut node: Arc<Node>, spare: &mut Option<Arc<Node>>) -> Node {
    if spare.is_none()
        && let Some(held) = Arc::get_mut(&mut node)
    {
        STAGE_COUNTERS
            .node_moves
            .fetch_add(1, AtomicOrdering::Relaxed);
        let mut taken = std::mem::replace(held, Node::vacant());
        taken.unmark();
        *spare = Some(node);
        return taken;
    }
    own_node(node)
}

/// Shares `node`, in the allocation kept in `spare` by [`own_node_keeping`] when there is one.
pub(crate) fn share_node(node: Node, spare: &mut Option<Arc<Node>>) -> Arc<Node> {
    if let Some(mut shared) = spare.take()
        && let Some(held) = Arc::get_mut(&mut shared)
    {
        *held = node;
        return shared;
    }
    Arc::new(node)
}

/// Takes a shared node for modification: moved out when this is the only reference, copied
/// otherwise. Counted for staging profiles.
pub(crate) fn own_node(node: Arc<Node>) -> Node {
    match Arc::try_unwrap(node) {
        Ok(mut node) => {
            STAGE_COUNTERS
                .node_moves
                .fetch_add(1, AtomicOrdering::Relaxed);
            node.unmark();
            node
        }
        Err(shared) => {
            STAGE_COUNTERS
                .node_copies
                .fetch_add(1, AtomicOrdering::Relaxed);
            let mut node = Node::clone(&shared);
            node.unmark();
            node
        }
    }
}

/// Unbuffered node access straight through a pager.
pub(crate) struct Direct<'pager, P>(pub(crate) &'pager mut P);

impl<P: TreePager> NodeStore for Direct<'_, P> {
    type Pager = P;

    fn node(&self, page: PageRef) -> PagerResult<P, Arc<Node>> {
        read_node(self.0, page).map(Arc::new)
    }

    fn put(&mut self, page: PageRef, node: Node) -> PagerResult<P, ()> {
        self.0.write(page, &node.encode())
    }

    fn allocate(&mut self, node: Node) -> PagerResult<P, PageRef> {
        self.0.allocate(&node.encode())
    }

    fn free(&mut self, page: PageRef) -> PagerResult<P, ()> {
        self.0.free(page)
    }

    fn free_pages(&self) -> usize {
        self.0.free_pages()
    }

    fn settle(&mut self) -> PagerResult<P, &P> {
        Ok(self.0)
    }
}

#[derive(Default)]
struct DeleteEdits {
    writes: Vec<(PageRef, Node)>,
    frees: Vec<PageRef>,
}

impl DeleteEdits {
    fn apply<S: NodeStore>(self, store: &mut S) -> PagerResult<S::Pager, ()> {
        // All touched pages were read while planning, and encoding fits a
        // fixed page. Publish links before returning any slots to the pager.
        for (page, node) in self.writes {
            store.put(page, node)?;
        }
        for page in self.frees {
            store.free(page)?;
        }
        Ok(())
    }
}

/// Structural change counters, cumulative since process start (profiling only).
struct BalanceCounters {
    splits: AtomicU64,
    three_way: AtomicU64,
    redistributions: AtomicU64,
    moved_records: AtomicU64,
    merges: AtomicU64,
}

static BALANCE: BalanceCounters = BalanceCounters {
    splits: AtomicU64::new(0),
    three_way: AtomicU64::new(0),
    redistributions: AtomicU64::new(0),
    moved_records: AtomicU64::new(0),
    merges: AtomicU64::new(0),
};

/// A snapshot of the B+ tree balancing counters (profiling only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BalanceStats {
    /// Two-way node splits (leaf and interior, including root splits).
    pub splits: u64,
    /// Leaf pairs re-spread across three pages instead of splitting one leaf.
    pub three_way: u64,
    /// Overflowing leaves resolved by moving records into a sibling.
    pub redistributions: u64,
    /// Records moved between siblings by redistribution and three-way splits.
    pub moved_records: u64,
    /// Sibling merges.
    pub merges: u64,
}

/// The current balancing counters (profiling only).
pub fn balance_stats() -> BalanceStats {
    let c = &BALANCE;
    BalanceStats {
        splits: c.splits.load(AtomicOrdering::Relaxed),
        three_way: c.three_way.load(AtomicOrdering::Relaxed),
        redistributions: c.redistributions.load(AtomicOrdering::Relaxed),
        moved_records: c.moved_records.load(AtomicOrdering::Relaxed),
        merges: c.merges.load(AtomicOrdering::Relaxed),
    }
}

/// How an overflowing leaf was resolved without a plain split.
enum Rebalanced {
    /// Neither redistribution nor a three-way split applied; split the leaf.
    No,
    /// Records moved into a sibling; nothing more to do.
    Done,
    /// The leaf and a sibling now span three pages. The parent on top of the path already
    /// has its old separator rewritten; this separator and right child must be inserted.
    Third(Vec<u8>, PageRef),
}

/// Splits `records` into three runs of about equal size, each fitting a page.
fn three_cuts(records: &[&[u8]], costing: Costing) -> Option<(usize, usize)> {
    let cost = |record: &&[u8]| costing.cost(record);
    let mut prefix = Vec::with_capacity(records.len() + 1);
    prefix.push(0);
    for record in records {
        prefix.push(prefix.last().copied().unwrap_or(0) + cost(record));
    }
    let total = *prefix.last()?;
    let at_least = |target: usize| prefix.partition_point(|&sum| sum < target);
    let mut best: Option<((usize, usize), usize)> = None;
    let first = at_least(total / 3);
    for a in first.saturating_sub(1)..=first + 1 {
        if a == 0 || a + 2 > records.len() {
            continue;
        }
        let second = at_least(prefix[a] + (total - prefix[a]) / 2);
        for b in second.saturating_sub(1)..=second + 1 {
            if b <= a || b >= records.len() {
                continue;
            }
            let parts = [prefix[a], prefix[b] - prefix[a], total - prefix[b]];
            if parts.iter().any(|&part| part > costing.capacity()) {
                continue;
            }
            let largest = parts.into_iter().max().unwrap_or(0);
            if best.is_none_or(|(_, worst)| largest < worst) {
                best = Some(((a, b), largest));
            }
        }
    }
    best.map(|(cuts, _)| cuts)
}

/// Moves records between an overflowing leaf and its right or left sibling (same parent) so
/// that both fit, evening their use, and rewrites the separator between them. `records` is
/// the leaf's records with the new one in place. Returns `false`, changing nothing, when no
/// sibling has enough room or the parent cannot hold the new separator.
#[allow(clippy::too_many_arguments)]
fn redistribute<S: NodeStore>(
    store: &mut S,
    path: &mut Vec<(PageRef, Arc<Node>)>,
    root: PageRef,
    key: &[u8],
    page: PageRef,
    leaf: &Node,
    records: &[&[u8]],
    entries: u32,
) -> PagerResult<S::Pager, Rebalanced> {
    let Some((parent_page, parent)) = path.last() else {
        return Ok(Rebalanced::No);
    };
    let (parent_page, parent) = (*parent_page, Arc::clone(parent));
    let index = parent.child_index(key);
    if parent.child_at(index)? != page {
        return Err(Error::Corruption("parent does not reference child").into());
    }
    let compact = leaf.area.is_compact();
    // Right sibling first: an insert into a leaf splits toward the right anyway.
    let candidates = [
        (index < parent.area.len()).then_some((index, true)),
        index.checked_sub(1).map(|separator| (separator, false)),
    ];
    let mut full_pair = None;
    for (separator, right) in candidates.into_iter().flatten() {
        let sibling_page = parent.child_at(if right { separator + 1 } else { separator })?;
        let sibling = store.node(sibling_page)?;
        if !sibling.is_leaf() || sibling.root_entries != 0 {
            return Err(Error::Corruption("leaf sibling is not a leaf").into());
        }
        let sibling_logical = sibling.logical_records();
        let sibling_records: Vec<&[u8]> = sibling_logical.slices();
        // Both pages are built from this costing: the prefix of the two pages' records together.
        let costing = {
            let (first, last) = if right {
                (records.first(), sibling_records.last().or(records.last()))
            } else {
                (sibling_records.first().or(records.first()), records.last())
            };
            let ends: Vec<&[u8]> = first.into_iter().chain(last).copied().collect();
            Costing::leaves(compact, &ends)
        };
        let cost = |record: &&[u8]| costing.cost(record);
        let capacity = costing.capacity();
        let total: usize = records.iter().map(cost).sum();
        let used: usize = sibling_records.iter().map(cost).sum();
        // Leaves whose combined use is above this share of two pages split instead of
        // redistributing: moving records then frees too little to be worth a sibling rewrite.
        if total + used > capacity * 2 * 15 / 16 {
            drop(sibling_records);
            drop(sibling_logical);
            full_pair.get_or_insert((separator, right, sibling_page, sibling));
            continue;
        }
        // Keep `records[..keep]` (moving the rest right) or move `records[..keep]` left;
        // choose the boundary that evens the two pages.
        let mut best: Option<(usize, usize)> = None;
        let mut prefix = 0;
        for keep in 1..records.len() {
            prefix += cost(&records[keep - 1]);
            let (stays, moves) = if right {
                (prefix, total - prefix)
            } else {
                (total - prefix, prefix)
            };
            if stays > capacity || used + moves > capacity {
                continue;
            }
            let imbalance = stays.abs_diff(used + moves);
            if best.is_none_or(|(_, worst)| imbalance < worst) {
                best = Some((keep, imbalance));
            }
        }
        let Some((keep, _)) = best else {
            continue;
        };
        let new_separator = record_key(records[keep]);
        let (right_child, left_node, right_node) = if right {
            let mut moved: Vec<&[u8]> = records[keep..].to_vec();
            moved.extend(&sibling_records);
            (
                sibling_page,
                Node::with_layout(leaf.level, leaf.link, &records[..keep], compact)?,
                Node::with_layout(sibling.level, sibling.link, &moved, compact)?,
            )
        } else {
            let mut joined: Vec<&[u8]> = sibling_records.clone();
            joined.extend_from_slice(&records[..keep]);
            (
                page,
                Node::with_layout(sibling.level, sibling.link, &joined, compact)?,
                Node::with_layout(leaf.level, leaf.link, &records[keep..], compact)?,
            )
        };
        let separator_record = interior_record(new_separator, right_child);
        // `SlottedPage::update` fits a record no longer than its free space plus the old one.
        if separator_record.len() > parent.area.free_space() + parent.record(separator).len() {
            continue;
        }
        drop(sibling_records);
        drop(sibling_logical);
        drop(sibling);
        path.pop();
        // Take the parent through the store (moving a buffered one) to change its separator.
        let mut parent_node = store.own(parent_page, parent);
        parent_node.area.update(separator, &separator_record)?;
        parent_node.check_order_at(separator)?;
        if parent_page == root {
            parent_node.root_entries = entries;
        }
        let (left_page, right_page) = if right {
            (page, sibling_page)
        } else {
            (sibling_page, page)
        };
        BALANCE
            .redistributions
            .fetch_add(1, AtomicOrdering::Relaxed);
        let moved = if right { records.len() - keep } else { keep };
        BALANCE
            .moved_records
            .fetch_add(moved as u64, AtomicOrdering::Relaxed);
        store.put(left_page, left_node)?;
        store.put(right_page, right_node)?;
        store.put(parent_page, parent_node)?;
        return Ok(Rebalanced::Done);
    }
    // Both candidate pairs are too full to share: spread the leaf and a full sibling over
    // three pages (each about two thirds full) instead of leaving two half-full ones.
    let Some((separator, right, sibling_page, sibling)) = full_pair else {
        return Ok(Rebalanced::No);
    };
    let (lower_page, lower_link, upper_page) = if right {
        (page, leaf.link, sibling_page)
    } else {
        (sibling_page, sibling.link, page)
    };
    if lower_link != Some(upper_page) {
        return Err(Error::Corruption("leaf sibling link disagrees with parent").into());
    }
    let sibling_logical = sibling.logical_records();
    let (upper_link, mut all) = if right {
        (sibling.link, records.to_vec())
    } else {
        (leaf.link, sibling_logical.slices())
    };
    if right {
        all.extend(sibling_logical.slices());
    } else {
        all.extend_from_slice(records);
    }
    let Some((a, b)) = three_cuts(&all, Costing::leaves(compact, &all)) else {
        return Ok(Rebalanced::No);
    };
    let middle_key = record_key(all[a]).to_vec();
    let upper_key = record_key(all[b]).to_vec();
    let rewritten = interior_record(&middle_key, upper_page);
    if rewritten.len() > parent.area.free_space() + parent.record(separator).len() {
        return Ok(Rebalanced::No);
    }
    let middle = store.allocate(Node::with_layout(
        leaf.level,
        Some(upper_page),
        &all[a..b],
        compact,
    )?)?;
    let lower = Node::with_layout(leaf.level, Some(middle), &all[..a], compact)?;
    let upper = Node::with_layout(leaf.level, upper_link, &all[b..], compact)?;
    drop(all);
    drop(sibling_logical);
    drop(sibling);
    path.pop();
    let mut parent_node = store.own(parent_page, parent);
    // The old separator now bounds the middle page; the upper page's separator follows it.
    parent_node
        .area
        .update(separator, &interior_record(&middle_key, middle))?;
    store.put(lower_page, lower)?;
    store.put(upper_page, upper)?;
    path.push((parent_page, Arc::new(parent_node)));
    BALANCE.three_way.fetch_add(1, AtomicOrdering::Relaxed);
    BALANCE
        .moved_records
        .fetch_add((b - a) as u64, AtomicOrdering::Relaxed);
    Ok(Rebalanced::Third(upper_key, upper_page))
}

/// Tries the right sibling, then the left. A merge consumes the right page
/// and its separator. A unary non-root parent must merge or borrow a child
/// before either change can be published.
fn plan_merge<S: NodeStore>(
    store: &S,
    path: &mut Vec<(PageRef, Arc<Node>)>,
    key: &[u8],
    page: PageRef,
    node: &Node,
    edits: &mut DeleteEdits,
) -> PagerResult<S::Pager, bool> {
    let Some((parent_page, parent)) = path.pop() else {
        return Ok(false);
    };
    // Merges are rare, so the parent is only taken for change (copied if it is shared) once a
    // merge or a borrow is certain; the edits then replace it.
    let index = parent.child_index(key);
    let separators = [
        Some(index).filter(|&slot| slot < parent.area.len()),
        index.checked_sub(1),
    ];
    for separator in separators.into_iter().flatten() {
        let left_page = parent.child_at(separator)?;
        let right_page = parent.child_at(separator + 1)?;
        let (is_left, sibling_page) = if left_page == page {
            (true, right_page)
        } else if right_page == page {
            (false, left_page)
        } else {
            return Err(Error::Corruption("parent does not reference child").into());
        };
        if sibling_page.id() == page.id() {
            return Err(Error::Corruption("siblings share a page").into());
        }
        let sibling = store.node(sibling_page)?;
        if sibling.root_entries != 0 {
            return Err(Error::Corruption("entry count on non-root node").into());
        }
        let (left, right) = if is_left {
            (node, &*sibling)
        } else {
            (&*sibling, node)
        };
        let Some(merged) = merge_nodes(
            left,
            right,
            right_page,
            record_key(parent.record(separator)),
        )?
        else {
            if !node.is_leaf()
                && node.area.is_empty()
                && let mut changed = Node::clone(&parent)
                && let Some((borrower, donor)) = borrow_child(
                    node,
                    own_node(sibling),
                    is_left,
                    &mut changed,
                    separator,
                    right_page,
                )?
            {
                edits.writes.extend([
                    (parent_page, changed),
                    (page, borrower),
                    (sibling_page, donor),
                ]);
                return Ok(true);
            }
            continue;
        };

        BALANCE.merges.fetch_add(1, AtomicOrdering::Relaxed);
        let mut parent = own_node(parent);
        parent.area.delete(separator)?;
        let unary = parent.area.is_empty();
        if unary && path.is_empty() {
            edits.writes.push((parent_page, merged));
            edits.frees.extend([left_page, right_page]);
            return Ok(true);
        }
        if !plan_merge(store, path, key, parent_page, &parent, edits)? {
            if unary {
                return Ok(false);
            }
            edits.writes.push((parent_page, parent));
        }
        edits.writes.push((left_page, merged));
        edits.frees.push(right_page);
        return Ok(true);
    }
    Ok(false)
}

/// Rotates a child through the parent to repair a unary interior node. The
/// donor retains at least two children, and the parent must fit the new key.
fn borrow_child(
    borrower: &Node,
    mut donor: Node,
    borrower_is_left: bool,
    parent: &mut Node,
    separator: usize,
    right_page: PageRef,
) -> Result<Option<(Node, Node)>> {
    let old_key = record_key(parent.record(separator));
    let donor_count = donor.area.len();
    if donor_count < 2 {
        return Ok(None);
    }
    let donor_slot = if borrower_is_left { 0 } else { donor_count - 1 };
    let promoted = donor.area.get(donor_slot)?;
    let new_key = record_key(promoted);
    if new_key == old_key {
        return Ok(None);
    }

    let child = child_ref(promoted)?;
    let (leftmost, moved_child) = if borrower_is_left {
        (borrower.leftmost()?, donor.leftmost()?)
    } else {
        (child, borrower.leftmost()?)
    };
    let repaired = Node::with_layout(
        borrower.level,
        Some(leftmost),
        &[interior_record(old_key, moved_child)],
        false,
    )?;
    match parent
        .area
        .update(separator, &interior_record(new_key, right_page))
    {
        Ok(()) => {}
        Err(Error::PageFull) => return Ok(None),
        Err(error) => return Err(error),
    }
    if borrower_is_left {
        donor.link = Some(child);
    }
    donor.area.delete(donor_slot)?;
    Ok(Some((repaired, donor)))
}

fn merge_nodes(
    left: &Node,
    right: &Node,
    right_page: PageRef,
    separator: &[u8],
) -> Result<Option<Node>> {
    if left.level != right.level {
        return Err(Error::Corruption("sibling level mismatch"));
    }
    let (link, middle) = if left.is_leaf() {
        if left.link != Some(right_page) {
            return Err(Error::Corruption("leaf sibling link disagrees with parent"));
        }
        (right.link, None)
    } else {
        (
            left.link,
            Some(interior_record(separator, right.leftmost()?)),
        )
    };
    let left_last = left.area.len().checked_sub(1).map(|slot| left.key_at(slot));
    let right_first = (!right.area.is_empty()).then(|| right.key_at(0));
    if left_last.is_some_and(|key| key.cmp_full(separator).is_ge())
        || right_first.is_some_and(|key| key.cmp_full(separator).is_lt())
    {
        return Err(Error::Corruption("sibling keys outside separator bounds"));
    }
    if middle.is_some() && right_first.is_some_and(|key| key.cmp_full(separator).is_eq()) {
        return Ok(None);
    }
    let compact = left.is_leaf() && left.area.is_compact();
    let (left_logical, right_logical) = (left.logical_records(), right.logical_records());
    let records: Vec<&[u8]> = left_logical
        .slices()
        .into_iter()
        .chain(middle.as_deref())
        .chain(right_logical.slices())
        .collect();
    let costing = Costing::leaves(compact, &records);
    if records
        .iter()
        .map(|record| costing.cost(record))
        .sum::<usize>()
        > costing.capacity()
    {
        return Ok(None);
    }
    Node::with_layout(left.level, link, &records, compact).map(Some)
}

pub(crate) fn read_node<P: TreePager>(pager: &P, page: PageRef) -> PagerResult<P, Node> {
    pager.read_with(page, Node::decode)
}

fn read_child<P: TreePager>(pager: &P, page: PageRef) -> PagerResult<P, Node> {
    let child = read_node(pager, page)?;
    if child.root_entries != 0 {
        return Err(Error::Corruption("entry count on non-root node").into());
    }
    Ok(child)
}

/// Adjacent inserts in a row after which a split treats the keys as an appended run.
const SEQUENTIAL_RUN: usize = 32;

/// How a full leaf should split.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Split {
    /// The fullness of both halves is balanced.
    Balanced,
    /// An insert past the last key of the tree: pack the left leaf to about 98%.
    Append,
    /// An insert that ends a run of related keys: split right after it (this record index), or
    /// right before it when that does not fit, if the left leaf stays at least 7/8 full.
    RunEnd(usize),
    /// A sequential insert (it follows the batch's previous insert) inside a node: split right
    /// after it, or right before it when that does not fit, whatever the fill. The run's next
    /// inserts then land at the end of the left node, which appends pack to about 98%.
    After(usize),
}

/// Whether inserting `key` at `slot` of `records` (before the insert) ends a run: it shares a
/// longer prefix with the key before it than with the key after it. Sequential keys followed by
/// another namespace match; random keys match about half the time, but [`Split::RunEnd`] then
/// only applies when the insert is in the last eighth of the leaf.
fn run_end(records: &[&[u8]], slot: usize, key: &[u8]) -> bool {
    let shared = |a: &[u8], b: &[u8]| a.iter().zip(b).take_while(|(x, y)| x == y).count();
    match (slot.checked_sub(1).map(|p| records[p]), records.get(slot)) {
        (Some(before), Some(after)) => {
            shared(record_key(before), key) > shared(key, record_key(after))
        }
        _ => false,
    }
}

/// Picks a split that fits both pages. Appends on the right edge can
/// pack the left leaf to about 98%, with a balanced fallback when the record
/// sizes leave no split near that fill. A run end splits right after the inserted record, or
/// right before it, when the left leaf stays at least 7/8 full. Interior nodes promote the
/// middle record.
fn split_point(records: &[&[u8]], interior: bool, hint: Split, costing: Costing) -> Result<usize> {
    let append = hint == Split::Append;
    let cost = |record: &&[u8]| costing.cost(record);
    let capacity = costing.capacity();
    let total: usize = records.iter().map(cost).sum();
    let mut left = 0;
    let mut best: Option<(usize, usize)> = None;
    let mut dense = None;
    // Close an ascending leaf near capacity. Interior nodes still need room
    // for new separators from splits anywhere in their subtree.
    let target = if interior {
        capacity * 9 / 10
    } else {
        capacity * 98 / 100
    };
    let append_fill = capacity * 7 / 8..=target;
    for (middle, record) in records.iter().enumerate() {
        let promoted = if interior { cost(record) } else { 0 };
        let right = total - left - promoted;
        let feasible = middle > 0
            && left <= capacity
            && right <= capacity
            && (!interior || middle + 1 < records.len());
        if feasible {
            if append && append_fill.contains(&left) {
                dense = Some(middle);
            }
            // A run end splits right after the inserted record if that fits, otherwise right
            // before it; later inserts of the run then go to the right page.
            if let Split::RunEnd(after) = hint
                && (middle == after || middle + 1 == after)
                && left >= capacity * 7 / 8
            {
                dense = Some(middle);
            }
            if let Split::After(after) = hint
                && (middle == after || middle + 1 == after)
            {
                dense = Some(middle);
            }
            if best.is_none_or(|(_, larger)| left.max(right) < larger) {
                best = Some((middle, left.max(right)));
            }
        }
        left += cost(record);
    }
    dense
        .or(best.map(|(middle, _)| middle))
        .ok_or(Error::PageFull)
}

/// The entries of a leaf page's payload, or `None` for an interior node.
#[cfg(test)]
pub(crate) fn leaf_entries_for_test(payload: &[u8]) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let node = Node::decode(payload).ok()?;
    (node.level == 0).then(|| {
        (0..node.area.len())
            .map(|slot| (node.key_at(slot).to_vec(), node.value_at(slot).to_vec()))
            .collect()
    })
}

/// A leaf payload with the sibling link of `payload` and `entries`, in the given order even
/// if it is not key order: damage only a crafted file can hold.
#[cfg(test)]
pub(crate) fn crafted_leaf_for_test(payload: &[u8], entries: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let old = Node::decode(payload).unwrap();
    let mut node = Node::new(0, old.link).unwrap();
    if old.area.is_compact() {
        // The prefix all the entries share, in whatever order they come.
        let prefix = entries.iter().fold(None::<&[u8]>, |prefix, (key, _)| {
            Some(prefix.map_or(&key[..], |prefix| &prefix[..shared_prefix(prefix, key)]))
        });
        node.area = SlottedPage::new_compact(AREA_SIZE, prefix.unwrap_or_default()).unwrap();
        let skip = node.area.prefix().len();
        // Without the prefix the entries can outgrow the page: keep those that fit.
        for (key, value) in entries {
            if node
                .area
                .push(&compact_record_for_test(&key[skip..], value))
                .is_err()
            {
                break;
            }
        }
        return node.encode();
    }
    for (key, value) in entries {
        node.area.push(&leaf_record(key, value)).unwrap();
    }
    node.encode()
}

#[cfg(test)]
fn compact_record_for_test(suffix: &[u8], value: &[u8]) -> Vec<u8> {
    let mut record = vec![0; compact_record_len(suffix.len(), value.len())];
    write_compact_record(&mut record, suffix, value);
    record
}

fn leaf_record(key: &[u8], value: &[u8]) -> Vec<u8> {
    let mut record = Vec::with_capacity(KEY_LENGTH_SIZE + key.len() + value.len());
    record.extend_from_slice(&key_length(key));
    record.extend_from_slice(key);
    record.extend_from_slice(value);
    record
}

fn interior_record(key: &[u8], child: PageRef) -> Vec<u8> {
    let mut record = Vec::with_capacity(KEY_LENGTH_SIZE + key.len() + CHILD_SIZE);
    record.extend_from_slice(&key_length(key));
    record.extend_from_slice(key);
    record.extend_from_slice(&encode_ref(Some(child)));
    record
}

/// Keys are limited to `MAX_KEY_SIZE` bytes, which fits in 16 bits.
fn key_length(key: &[u8]) -> [u8; KEY_LENGTH_SIZE] {
    key_length_of(key.len())
}

fn key_length_of(length: usize) -> [u8; KEY_LENGTH_SIZE] {
    u16::try_from(length).unwrap_or(u16::MAX).to_le_bytes()
}

/// Splits a record into its key and the bytes after it.
fn split_record(record: &[u8]) -> Result<(&[u8], &[u8])> {
    let (length, rest) = record
        .split_first_chunk::<KEY_LENGTH_SIZE>()
        .ok_or(Error::Corruption("truncated node record"))?;
    let length = usize::from(u16::from_le_bytes(*length));
    if length > MAX_KEY_SIZE || length > rest.len() {
        return Err(Error::Corruption("invalid key length"));
    }
    Ok(rest.split_at(length))
}

/// A node's records in layout 0 framing ([`Node::logical_records`]): lent by a layout 0 area,
/// rebuilt into one buffer for a compact one.
enum LogicalRecords<'a> {
    Lent(&'a SlottedPage),
    Rebuilt { bytes: Vec<u8>, ends: Vec<usize> },
}

impl LogicalRecords<'_> {
    fn slices(&self) -> Vec<&[u8]> {
        match self {
            Self::Lent(area) => area.iter().collect(),
            Self::Rebuilt { bytes, ends } => {
                let mut start = 0;
                ends.iter()
                    .map(|&end| {
                        let record = &bytes[start..end];
                        start = end;
                        record
                    })
                    .collect()
            }
        }
    }
}

/// A key as a node stores it: the prefix a compact leaf keeps once, and the rest in the
/// record. In layout 0 the prefix is empty.
#[derive(Clone, Copy)]
pub(crate) struct Key<'a> {
    prefix: &'a [u8],
    rest: &'a [u8],
}

impl Key<'_> {
    /// This key against a whole key, in byte order.
    #[inline]
    pub(crate) fn cmp_full(self, other: &[u8]) -> Ordering {
        if self.prefix.is_empty() {
            return compare_keys(self.rest, other);
        }
        let shared = self.prefix.len().min(other.len());
        match compare_keys(self.prefix, &other[..shared]) {
            Ordering::Equal if shared == self.prefix.len() => {
                compare_keys(self.rest, &other[shared..])
            }
            // `other` is a strict prefix of the prefix: it sorts first.
            Ordering::Equal => Ordering::Greater,
            unequal => unequal,
        }
    }

    /// This key against another stored key.
    pub(crate) fn cmp_key(self, other: Key<'_>) -> Ordering {
        if other.prefix.is_empty() {
            return self.cmp_full(other.rest);
        }
        self.cmp_full(&other.to_vec())
    }

    pub(crate) fn len(self) -> usize {
        self.prefix.len() + self.rest.len()
    }

    pub(crate) fn to_vec(self) -> Vec<u8> {
        let mut key = Vec::with_capacity(self.len());
        key.extend_from_slice(self.prefix);
        key.extend_from_slice(self.rest);
        key
    }
}

/// `key` after `prefix` when it starts with it: `strip_prefix` with [`compare_keys`]'s
/// comparison rather than a `memcmp` call.
#[inline(always)]
fn strip_key_prefix<'a>(key: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    let (head, rest) = key.split_at_checked(prefix.len())?;
    compare_keys(head, prefix).is_eq().then_some(rest)
}

/// The length of the longest prefix two keys share, at most [`MAX_PREFIX`].
fn shared_prefix(a: &[u8], b: &[u8]) -> usize {
    a.iter()
        .zip(b)
        .take(MAX_PREFIX)
        .take_while(|(x, y)| x == y)
        .count()
}

/// How balancing sizes the records of the pages it builds from one list of records. Layout 0
/// pages cost a record its length and a 4-byte slot. A compact leaf stores the prefix its first
/// and last keys share once, so a record costs a 2-byte slot and its compact form without the
/// prefix; any run of the list shares at least the prefix of the whole list, so costs taken
/// with that prefix never fall short for a page built from part of it.
#[derive(Clone, Copy)]
struct Costing {
    compact: bool,
    prefix: usize,
}

impl Costing {
    const LAYOUT_0: Self = Self {
        compact: false,
        prefix: 0,
    };

    /// The costing for leaf records `records` (layout 0 framing, in key order) placed on
    /// compact pages when `compact`.
    fn leaves(compact: bool, records: &[&[u8]]) -> Self {
        if !compact {
            return Self::LAYOUT_0;
        }
        let prefix = match (records.first(), records.last()) {
            (Some(first), Some(last)) => shared_prefix(record_key(first), record_key(last)),
            _ => 0,
        };
        Self { compact, prefix }
    }

    #[inline]
    fn cost(self, record: &[u8]) -> usize {
        if !self.compact {
            return record.len() + SLOT_SIZE;
        }
        let (key, value) = split_entry(record);
        COMPACT_SLOT_SIZE + compact_record_len(key.len().saturating_sub(self.prefix), value.len())
    }

    /// Bytes a page has for records and their slots.
    #[inline]
    fn capacity(self) -> usize {
        NODE_CAPACITY - if self.compact { self.prefix } else { 0 }
    }
}

/// A record's key and value, or two empty slices for a record [`split_record`] would reject.
/// Same result as `split_record(record).unwrap_or_default()`, without building the error.
#[inline]
fn split_entry(record: &[u8]) -> (&[u8], &[u8]) {
    let Some((length, rest)) = record.split_first_chunk::<KEY_LENGTH_SIZE>() else {
        return (&[], &[]);
    };
    let length = usize::from(u16::from_le_bytes(*length));
    if length > MAX_KEY_SIZE || length > rest.len() {
        return (&[], &[]);
    }
    rest.split_at(length)
}

/// Refuses `record` unless its key is above the key of the record before it, which `previous`
/// holds and then takes `record`'s. Checking each record of a node being built against the one
/// before it, in full, is the same check as [`Node::check_order_at`] on the placed node (the
/// keys of one node share its prefix) without reading the node back.
#[inline]
fn ordered<'a>(previous: &mut Option<&'a [u8]>, record: &'a [u8]) -> Result<()> {
    let key = record_key(record);
    if previous.is_some_and(|previous| compare_keys(previous, key).is_ge()) {
        return Err(Error::Corruption("node keys out of order"));
    }
    *previous = Some(key);
    Ok(())
}

/// The key of a record, or nothing for a record [`split_record`] would reject. Same result as
/// `split_record(record).map_or(&[], |(key, _)| key)`, without building the error.
#[inline]
fn record_key(record: &[u8]) -> &[u8] {
    let Some((length, rest)) = record.split_first_chunk::<KEY_LENGTH_SIZE>() else {
        return &[];
    };
    let length = usize::from(u16::from_le_bytes(*length));
    if length > MAX_KEY_SIZE {
        return &[];
    }
    rest.get(..length).unwrap_or(&[])
}

fn child_ref(record: &[u8]) -> Result<PageRef> {
    let (_, child) = split_record(record)?;
    decode_ref(child)?.ok_or(Error::Corruption("missing child reference"))
}

pub(crate) fn encode_ref(page: Option<PageRef>) -> [u8; CHILD_SIZE] {
    let mut bytes = [0; CHILD_SIZE];
    if let Some(page) = page {
        bytes[..8].copy_from_slice(&page.id().get().to_le_bytes());
        bytes[8..].copy_from_slice(&page.generation().get().to_le_bytes());
    }
    bytes
}

/// Decodes a reference where all-zero bytes mean "none".
pub(crate) fn decode_ref(bytes: &[u8]) -> Result<Option<PageRef>> {
    let (id, rest) = bytes
        .split_first_chunk::<8>()
        .ok_or(Error::Corruption("truncated page reference"))?;
    let generation = rest
        .first_chunk::<8>()
        .ok_or(Error::Corruption("truncated page reference"))?;
    let (id, generation) = (u64::from_le_bytes(*id), u64::from_le_bytes(*generation));
    match (PageId::new(id), PageGeneration::new(generation)) {
        (Some(id), Some(generation)) => Ok(Some(PageRef::from_parts(id, generation))),
        (None, None) => Ok(None),
        _ => Err(Error::Corruption("invalid page reference")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pindb_types::Error;
    use std::ops::Bound::{Excluded, Included, Unbounded};

    fn key(index: u32) -> Vec<u8> {
        format!("key-{index:06}").into_bytes()
    }

    #[test]
    fn a_node_read_into_its_image_matches_a_decoded_copy() {
        let mut node = Node::new(0, None).unwrap();
        for (slot, key) in [b"a", b"c", b"e"].iter().enumerate() {
            node.insert_record(slot, *key, b"value").unwrap();
        }
        node.insert_record(1, b"b", b"other").unwrap();
        let id = PageId::new(7).unwrap();
        let image =
            crate::format::encode_page(id, PageGeneration::INITIAL, &node.encode()).unwrap();
        let payload = crate::format::decode_page(&image, id, PageGeneration::INITIAL)
            .unwrap()
            .payload;
        let decoded = Node::decode(payload).unwrap();
        for layout in [true, false] {
            let kept = Node::from_image(
                image.to_vec(),
                crate::format::HEADER_SIZE,
                payload.len(),
                layout,
            )
            .unwrap();
            assert_eq!(kept.area, decoded.area);
            assert_eq!(kept.encode(), node.encode());
            assert_eq!((kept.level, kept.link), (decoded.level, decoded.link));
        }
        // A payload that does not end the image is refused, as a short node is.
        assert!(
            Node::from_image(
                image.to_vec(),
                crate::format::HEADER_SIZE,
                payload.len() - 1,
                false
            )
            .is_err()
        );
    }

    #[test]
    fn a_node_with_keys_out_of_order_is_not_written() {
        let mut node = Node::new(0, None).unwrap();
        node.insert_record(0, b"b", b"1").unwrap();
        assert!(matches!(
            node.insert_record(1, b"a", b"2"),
            Err(Error::Corruption("node keys out of order"))
        ));
        assert!(
            Node::with_records(0, None, &[leaf_record(b"b", b"1"), leaf_record(b"a", b"2")])
                .is_err()
        );
        // The misordered node left behind: a read decode leaves key order to the writers
        // (ADR 0026), the full decode refuses it.
        assert!(Node::decode_for_read(&node.encode()).is_ok());
        assert!(Node::decode(&node.encode()).is_err());
    }

    #[test]
    fn a_node_taken_for_change_loses_its_mark_and_a_plain_copy_keeps_it() {
        let node = Node::new(0, None).unwrap();
        node.mark.store(7, AtomicOrdering::Release);
        assert_eq!(node.clone().mark.load(AtomicOrdering::Acquire), 7);
        let shared = Arc::new(node);
        let held = Arc::clone(&shared);
        // Shared: copied for change.
        let copied = own_node(shared);
        assert_eq!(copied.mark.load(AtomicOrdering::Acquire), 0);
        assert_eq!(held.mark.load(AtomicOrdering::Acquire), 7);
        // Sole reference: moved out for change.
        let moved = own_node(held);
        assert_eq!(moved.mark.load(AtomicOrdering::Acquire), 0);
    }

    #[test]
    fn a_node_taken_whole_leaves_its_allocation_for_the_next_one_shared() {
        let mut spare = None;
        let mut node = Node::new(0, None).unwrap();
        node.insert_record(0, b"k", b"v").unwrap();
        node.mark.store(7, AtomicOrdering::Release);
        let shared = Arc::new(node);
        let allocation = Arc::as_ptr(&shared);
        // Held elsewhere too: copied, and nothing kept.
        let held = Arc::clone(&shared);
        let copied = own_node_keeping(shared, &mut spare);
        assert!(spare.is_none());
        assert_eq!(copied.mark.load(AtomicOrdering::Acquire), 0);
        // Sole reference: moved out unmarked, its allocation kept.
        let moved = own_node_keeping(held, &mut spare);
        assert_eq!(moved.mark.load(AtomicOrdering::Acquire), 0);
        assert_eq!(moved.area.len(), 1);
        assert!(
            spare
                .as_ref()
                .is_some_and(|kept| Arc::as_ptr(kept) == allocation)
        );
        // A second sole reference is not kept over the first.
        let other = own_node_keeping(Arc::new(copied), &mut spare);
        assert!(
            spare
                .as_ref()
                .is_some_and(|kept| Arc::as_ptr(kept) == allocation)
        );
        // The next share fills the kept allocation with the node, and the one after allocates.
        let back = share_node(moved, &mut spare);
        assert_eq!(Arc::as_ptr(&back), allocation);
        assert!(spare.is_none());
        assert_eq!(back.value_at(0), b"v");
        let fresh = share_node(other, &mut spare);
        assert_ne!(Arc::as_ptr(&fresh), allocation);
    }

    fn scan(
        tree: BTree,
        pager: &MemoryPager,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Vec<Entry> {
        tree.range(pager, lower, upper)
            .unwrap()
            .collect::<Result<_>>()
            .unwrap()
    }

    #[test]
    fn file_tree_reopens_and_reuses_pages_after_deletion() {
        use crate::file_pages::tests::TempFile;

        let temp = TempFile::new();
        let capacity = 72;
        let (tree, mut pager) = BTree::create_file(&temp.path, capacity).unwrap();
        let root = tree.root();
        let key = |index: u8| [index; MAX_KEY_SIZE];
        let value = [7; MAX_VALUE_SIZE];
        for index in 0..48 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        assert!(tree.validate(&pager).unwrap().height >= 3);
        pager.sync().unwrap();
        drop(pager);

        let (tree, mut pager) = BTree::open_file(&temp.path, capacity).unwrap();
        assert_eq!(tree.root(), root);
        assert_eq!(
            tree.get(&pager, &key(16)).unwrap().as_deref(),
            Some(&value[..])
        );
        let entries = tree
            .range(&pager, Excluded(&key(15)), Included(&key(18)))
            .unwrap()
            .collect::<std::result::Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            entries,
            (16..=18)
                .map(|index| (key(index).to_vec(), value.to_vec()))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            tree.insert(&mut pager, &key(16), b"replacement")
                .unwrap()
                .as_deref(),
            Some(&value[..])
        );

        for index in (0..48).rev() {
            assert!(tree.delete(&mut pager, &key(index)).unwrap().is_some());
        }
        assert_eq!(pager.allocated_pages(), 1);
        pager.sync().unwrap();
        let physical_before = std::fs::metadata(&temp.path).unwrap().len();
        drop(pager);

        let (tree, mut pager) = BTree::open_file(&temp.path, capacity).unwrap();
        assert_eq!(tree.root(), root);
        assert_eq!(tree.validate(&pager).unwrap().entries, 0);
        for index in 0..48 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        pager.sync().unwrap();
        assert_eq!(
            std::fs::metadata(&temp.path).unwrap().len(),
            physical_before
        );
        assert_eq!(tree.validate(&pager).unwrap().entries, 48);
    }

    #[test]
    fn file_tree_rejects_allocated_pages_outside_the_tree() {
        use crate::file_pages::{FilePageError, tests::TempFile};

        let temp = TempFile::new();
        let (_, mut pager) = BTree::create_file(&temp.path, 2).unwrap();
        pager.allocate(b"unlinked page").unwrap();
        pager.sync().unwrap();
        drop(pager);

        assert!(matches!(
            BTree::open_file(&temp.path, 2),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
    }

    #[test]
    fn file_tree_mutation_errors_invalidate_only_after_a_write() {
        use crate::file_pages::tests::TempFile;

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 2).unwrap();
        let fail = || FilePageError::Io(std::io::Error::other("injected I/O failure"));

        let result = pager.apply_mutation(|_| Err::<(), _>(fail()));
        assert!(matches!(result, Err(FilePageError::Io(_))));
        assert_eq!(tree.get(&pager, b"missing").unwrap(), None);
        assert!(matches!(
            tree.insert(&mut pager, b"too big", &[0; MAX_VALUE_SIZE + 1]),
            Err(FilePageError::Storage(Error::LimitExceeded))
        ));

        let result = pager.apply_mutation(|pager| {
            pager.allocate(b"unpublished page")?;
            Err::<(), _>(fail())
        });
        assert!(matches!(result, Err(FilePageError::Io(_))));
        assert!(matches!(
            tree.get(&pager, b"missing"),
            Err(FilePageError::NeedsReopen)
        ));
        assert!(matches!(pager.sync(), Err(FilePageError::NeedsReopen)));
        drop(pager);
        assert!(BTree::open_file(&temp.path, 2).is_err());
    }

    #[test]
    fn file_tree_rejects_impossible_height_before_descending() {
        use crate::file_pages::tests::TempFile;

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 4).unwrap();
        for _ in 0..3 {
            pager.allocate(b"unlinked page").unwrap();
        }
        let missing = PageRef::from_parts(PageId::new(5).unwrap(), PageGeneration::INITIAL);
        let oversized =
            Node::with_records(3, Some(missing), &[interior_record(b"x", missing)]).unwrap();
        pager.write(tree.root(), &oversized.encode()).unwrap();
        pager.sync().unwrap();
        drop(pager);

        assert!(matches!(
            BTree::open_file(&temp.path, 4),
            Err(FilePageError::Storage(Error::Corruption(
                "tree height exceeds page count"
            )))
        ));
    }

    #[test]
    fn file_tree_readers_share_the_cursor_safely() {
        use crate::file_pages::tests::TempFile;

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 24).unwrap();
        for index in 0..12 {
            tree.insert(&mut pager, &[index], &[index; MAX_VALUE_SIZE])
                .unwrap();
        }
        let pager = &pager;
        std::thread::scope(|scope| {
            for start in 0..4 {
                scope.spawn(move || {
                    for offset in 0..24 {
                        let index = (start + offset) % 12;
                        assert_eq!(
                            tree.get(pager, &[index]).unwrap().as_deref(),
                            Some(&[index; MAX_VALUE_SIZE][..])
                        );
                    }
                });
            }
        });
    }

    #[test]
    fn append_reserves_more_space_for_interior_separators_than_leaf_records() {
        let cost = 64;
        let record = vec![0; cost - SLOT_SIZE];
        let records = vec![record.as_slice(); NODE_CAPACITY / cost + 1];
        let leaf = split_point(&records, false, Split::Append, Costing::LAYOUT_0).unwrap();
        let interior = split_point(&records, true, Split::Append, Costing::LAYOUT_0).unwrap();
        assert_eq!(leaf, NODE_CAPACITY * 98 / 100 / cost);
        assert_eq!(interior, NODE_CAPACITY * 9 / 10 / cost);
    }

    #[test]
    fn runs_inside_the_tree_pack_leaves_like_appends_at_the_right_edge() {
        // In the shared tree a table or index appended in key order is followed by other
        // namespaces, so its inserts never land past the tree's last key. They must still pack
        // leaves densely instead of splitting them in half.
        let leaves = |sentinel: bool, keys: &mut dyn Iterator<Item = u64>| {
            let mut pager = MemoryPager::new(2048).unwrap();
            let tree = BTree::create(&mut pager).unwrap();
            if sentinel {
                tree.insert(&mut pager, &[0xff; 9], b"x").unwrap();
            }
            let mut count = 0;
            for key in keys {
                tree.insert(&mut pager, &key.to_be_bytes(), &[7u8; 40])
                    .unwrap();
                count += 1;
            }
            let stats = tree.validate(&pager).unwrap();
            assert_eq!(stats.entries, count + usize::from(sentinel));
            stats.leaf_pages
        };
        let n = 12_000u64;
        let edge = leaves(false, &mut (0..n));
        let middle = leaves(true, &mut (0..n));
        let random = leaves(
            true,
            &mut (0..n).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 8),
        );
        assert!(middle <= edge + edge / 8, "middle {middle} vs edge {edge}");
        // Random inserts still split near the middle, leaving pages about 70% full.
        assert!(random > middle, "random {random} vs middle {middle}");
    }

    #[test]
    fn redistribution_and_three_way_splits_keep_random_leaves_full_and_correct() {
        // Random inserts of mixed sizes (and replacements that grow or shrink records), then
        // random deletes, against a model. Every leaf link and separator is checked by
        // `validate` after each phase.
        let mut pager = MemoryPager::new(4096).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let mut model = std::collections::BTreeMap::new();
        let mut state = 0x5eed_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..30_000 {
            let id = next() % 20_000;
            let key = id.to_be_bytes().to_vec();
            let value = vec![(id % 251) as u8; (next() % 120) as usize];
            tree.insert(&mut pager, &key, &value).unwrap();
            model.insert(key, value);
        }
        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, model.len());
        // Two-way splits alone leave random-insert leaves about 68% full.
        assert!(stats.leaf_fill() > 0.72, "{stats:?}");
        for (key, value) in &model {
            assert_eq!(
                tree.get(&pager, key).unwrap().as_deref(),
                Some(value.as_slice())
            );
        }
        let doomed: Vec<_> = model.keys().filter(|_| next() % 3 != 0).cloned().collect();
        for key in &doomed {
            assert!(tree.delete(&mut pager, key).unwrap().is_some());
            model.remove(key);
        }
        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, model.len());
        let scanned: Vec<_> = tree
            .range(&pager, Bound::Unbounded, Bound::Unbounded)
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let expected: Vec<_> = model.into_iter().collect();
        assert_eq!(scanned, expected);
    }

    #[test]
    fn empty_tree_reads_nothing_and_validates() {
        let mut pager = MemoryPager::new(4).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        assert_eq!(tree.get(&pager, b"missing").unwrap(), None);
        assert!(scan(tree, &pager, Unbounded, Unbounded).is_empty());
        assert_eq!(tree.delete(&mut pager, b"missing").unwrap(), None);
        assert_eq!(
            tree.validate(&pager).unwrap(),
            TreeStats {
                height: 1,
                leaf_pages: 1,
                interior_pages: 0,
                entries: 0,
                leaf_bytes: 0,
                interior_bytes: 0,
                root_bytes: 0,
            }
        );
        assert_eq!(BTree::open(tree.root()), tree);
    }

    #[test]
    fn insert_upserts_and_delete_returns_previous_values() {
        let mut pager = MemoryPager::new(4).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        assert_eq!(tree.insert(&mut pager, b"b", b"2").unwrap(), None);
        assert_eq!(tree.insert(&mut pager, b"a", b"1").unwrap(), None);
        assert_eq!(tree.insert(&mut pager, b"", b"empty").unwrap(), None);
        assert_eq!(
            tree.insert(&mut pager, b"b", b"two").unwrap(),
            Some(b"2".to_vec())
        );
        assert_eq!(tree.get(&pager, b"b").unwrap(), Some(b"two".to_vec()));
        assert_eq!(tree.get(&pager, b"").unwrap(), Some(b"empty".to_vec()));
        assert_eq!(tree.delete(&mut pager, b"a").unwrap(), Some(b"1".to_vec()));
        assert_eq!(tree.delete(&mut pager, b"a").unwrap(), None);
        assert_eq!(
            scan(tree, &pager, Unbounded, Unbounded),
            [
                (b"".to_vec(), b"empty".to_vec()),
                (b"b".to_vec(), b"two".to_vec())
            ]
        );
        assert_eq!(tree.validate(&pager).unwrap().entries, 2);
    }

    #[test]
    fn enforces_documented_key_and_value_limits() {
        let mut pager = MemoryPager::new(8).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let max_key = vec![b'k'; MAX_KEY_SIZE];
        let max_value = vec![b'v'; MAX_VALUE_SIZE];
        assert_eq!(
            tree.insert(&mut pager, &[0; MAX_KEY_SIZE + 1], b""),
            Err(Error::LimitExceeded)
        );
        assert_eq!(
            tree.insert(&mut pager, b"k", &[0; MAX_VALUE_SIZE + 1]),
            Err(Error::LimitExceeded)
        );
        for index in 0..4u8 {
            let mut key = max_key.clone();
            key[0] = index;
            tree.insert(&mut pager, &key, &max_value).unwrap();
        }
        assert_eq!(tree.validate(&pager).unwrap().entries, 4);
        assert!(tree.validate(&pager).unwrap().leaf_pages >= 2);
    }

    #[test]
    fn splits_leaves_and_interiors_and_grows_the_root_in_place() {
        let mut pager = MemoryPager::new(256).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let root = tree.root();
        // Long keys keep interior fan-out small so interior nodes split too.
        let long_key = |index: u32| {
            let mut key = key(index);
            key.resize(900, b'.');
            key
        };
        // Insert in a scrambled but deterministic order.
        for step in 0..300u32 {
            let index = (step * 7919) % 300;
            tree.insert(&mut pager, &long_key(index), &index.to_le_bytes())
                .unwrap();
        }
        let stats = tree.validate(&pager).unwrap();
        assert!(stats.height >= 3, "{stats:?}");
        assert_eq!(stats.entries, 300);
        assert_eq!(tree.root(), root);
        for index in 0..300 {
            assert_eq!(
                tree.get(&pager, &long_key(index)).unwrap(),
                Some(index.to_le_bytes().to_vec())
            );
        }
        let all = scan(tree, &pager, Unbounded, Unbounded);
        assert_eq!(all.len(), 300);
        assert!(all.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    #[test]
    fn concurrent_buffer_pool_misses_share_one_page_read() {
        use std::{
            borrow::Cow,
            sync::{Barrier, atomic::AtomicUsize},
            thread,
        };

        struct CountedPager {
            pager: MemoryPager,
            reads: AtomicUsize,
        }

        impl TreePager for CountedPager {
            type Error = Error;
            fn allocated_pages(&self) -> usize {
                self.pager.allocated_pages()
            }
            fn free_pages(&self) -> usize {
                self.pager.free_pages()
            }
            fn allocate(&mut self, payload: &[u8]) -> Result<PageRef> {
                self.pager.allocate(payload)
            }
            fn read(&self, page: PageRef) -> Result<std::borrow::Cow<'_, [u8]>> {
                self.reads.fetch_add(1, AtomicOrdering::Relaxed);
                Ok(Cow::Borrowed(self.pager.read(page)?))
            }
            fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<()> {
                self.pager.write(page, payload)
            }
            fn free(&mut self, page: PageRef) -> Result<()> {
                self.pager.free(page)
            }
        }

        let mut pager = CountedPager {
            pager: MemoryPager::new(4).unwrap(),
            reads: AtomicUsize::new(0),
        };
        let tree = BTree::create(&mut pager).unwrap();
        let page = pager
            .allocate(&Node::new(0, None).unwrap().encode())
            .unwrap();
        let cache = NodeCache::new(tree.root());
        let ready = Barrier::new(8);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    ready.wait();
                    assert!(cache.load(&pager, page).unwrap().is_leaf());
                });
            }
        });
        assert_eq!(pager.reads.load(AtomicOrdering::Relaxed), 1);
        assert_eq!(cache.details().leaf_loads, 1);
    }

    #[test]
    fn buffer_pool_respects_capacity_and_preserves_a_pinned_page() {
        let mut pager = MemoryPager::new(40).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let payload = Node::new(0, None).unwrap().encode();
        let pages: Vec<_> = (0..33).map(|_| pager.allocate(&payload).unwrap()).collect();
        let cache = NodeCache::with_config(
            tree.root(),
            BufferPoolConfig {
                memory_budget_bytes: size_of::<NodeCache>() + 17 * CACHE_PAGE_CHARGE,
                policy: BufferPoolPolicy::Direct,
            },
        )
        .unwrap();
        let held = cache.load(&pager, pages[0]).unwrap();
        let other = cache.load(&pager, pages[16]).unwrap();
        assert!(other.is_leaf());
        assert!(held.is_leaf());
        assert_eq!(cache.details().pinned_bypasses, 1);
        drop(held);
        cache.load(&pager, pages[16]).unwrap();
        assert_eq!(cache.details().evictions, 1);
        assert_eq!(cache.details().reads.resident_pages, 1);
        assert!(
            cache.details().accounted_capacity_bytes
                <= size_of::<NodeCache>() + 17 * CACHE_PAGE_CHARGE
        );
    }

    #[test]
    fn four_way_is_the_default_and_a_small_budget_keeps_one_slot_per_set() {
        assert_eq!(BufferPoolPolicy::default(), BufferPoolPolicy::Associative);
        assert_eq!(
            BufferPoolConfig::default().policy,
            BufferPoolPolicy::Associative
        );
        let mut pager = MemoryPager::new(4).unwrap();
        let root = BTree::create(&mut pager).unwrap().root();
        let pool = |pages: usize| {
            NodeCache::with_config(
                root,
                BufferPoolConfig {
                    memory_budget_bytes: size_of::<NodeCache>() + (pages + 1) * CACHE_PAGE_CHARGE,
                    policy: BufferPoolPolicy::Associative,
                },
            )
            .unwrap()
        };
        // Too small for one four-way set per shard: the 17-page budget that direct placement
        // accepts still opens, with one slot per set.
        let small = pool(17);
        assert_eq!(small.ways, 1);
        assert_eq!(small.details().capacity_pages, 17);
        let large = pool(64);
        assert_eq!(large.ways, 4);
        assert_eq!(large.details().capacity_pages, 65);
    }

    #[test]
    fn four_way_sets_evict_the_least_recently_used_leaf() {
        let mut pager = MemoryPager::new(200).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let leaf = Node::new(0, None).unwrap().encode();
        let pages: Vec<_> = (0..97).map(|_| pager.allocate(&leaf).unwrap()).collect();
        // One set per shard, so every sixteenth page shares a set.
        let cache = NodeCache::with_config(
            tree.root(),
            BufferPoolConfig {
                memory_budget_bytes: size_of::<NodeCache>() + 65 * CACHE_PAGE_CHARGE,
                policy: BufferPoolPolicy::Associative,
            },
        )
        .unwrap();
        for index in [0, 16, 32, 48] {
            drop(cache.load(&pager, pages[index]).unwrap());
        }
        // Both hit paths refresh the two oldest admissions.
        drop(cache.load(&pager, pages[0]).unwrap());
        assert!(cache.lookup(pages[16]).is_some());
        drop(cache.load(&pager, pages[64]).unwrap());
        drop(cache.load(&pager, pages[80]).unwrap());
        for (index, resident) in [
            (0, true),
            (16, true),
            (32, false),
            (48, false),
            (64, true),
            (80, true),
        ] {
            assert_eq!(cache.lookup(pages[index]).is_some(), resident, "{index}");
        }
        assert_eq!(cache.details().evictions, 2);
        // A pinned node survives further admissions.
        let held = cache.load(&pager, pages[0]).unwrap();
        for index in [32, 48, 96, 16] {
            drop(cache.load(&pager, pages[index]).unwrap());
        }
        assert!(held.is_leaf());
        assert!(cache.lookup(pages[0]).is_some());
    }

    #[test]
    fn streaming_scan_validates_rows_without_admitting_cold_siblings() {
        let mut pager = MemoryPager::new(128).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; 1024];
        for index in 0..300 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        let cache = NodeCache::with_config(
            tree.root(),
            BufferPoolConfig {
                memory_budget_bytes: size_of::<NodeCache>() + 17 * CACHE_PAGE_CHARGE,
                policy: BufferPoolPolicy::Direct,
            },
        )
        .unwrap();
        let mut scan = tree
            .scan_from(
                &pager,
                Some(&cache),
                Bound::Included(&key(20)),
                Bound::Excluded(&key(280)),
            )
            .unwrap()
            .without_sibling_admission();
        let before = cache.details();
        for index in 20..280 {
            assert_eq!(
                scan.next_entry().unwrap(),
                Some((key(index).as_slice(), value.as_slice()))
            );
        }
        assert!(scan.next_entry().unwrap().is_none());
        let after = cache.details();
        assert_eq!(after.reads.resident_pages, before.reads.resident_pages);
        assert_eq!(after.evictions, before.evictions);
        assert!(after.leaf_loads > before.leaf_loads);
        let before = cache.details().reads.hits;
        assert!(
            tree.with_value_from(&pager, Some(&cache), &key(20), |_| ())
                .unwrap()
                .is_some()
        );
        assert!(cache.details().reads.hits >= before + 2);
    }

    #[test]
    fn cache_collision_keeps_the_root_resident() {
        let mut pager = MemoryPager::new(READ_CACHE_SLOTS + 1).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let payload = Node::new(0, None).unwrap().encode();
        let mut collision = tree.root();
        for _ in 0..READ_CACHE_SLOTS {
            collision = pager.allocate(&payload).unwrap();
        }
        let cache = NodeCache::new(tree.root());
        cache.load(&pager, tree.root()).unwrap();
        cache.load(&pager, collision).unwrap();
        cache.load(&pager, tree.root()).unwrap();
        assert_eq!(cache.details().reads.hits, 1);
        assert_eq!(cache.details().reads.misses, 2);
    }

    #[test]
    fn leaf_at_a_time_visits_match_entry_by_entry_reads() {
        let mut pager = MemoryPager::new(64).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; 200];
        for index in 0..200 {
            tree.insert(&mut pager, &key(index * 2), &value).unwrap();
        }
        let mut seed = 5u64;
        let mut next = |below: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) % below
        };
        for _ in 0..300 {
            let (start, end) = (next(410) as u32, next(410) as u32);
            let (lower, upper) = (key(start), key(end));
            let upper_bound = match next(3) {
                0 => Included(upper.as_slice()),
                1 => Excluded(upper.as_slice()),
                _ => Unbounded,
            };
            let expected = scan(tree, &pager, Included(lower.as_slice()), upper_bound);
            // Visits that break every few entries, each resumed by the next visit or by one
            // entry-by-entry read, must see every entry once, in order.
            let mut cursor = tree
                .scan_from(&pager, None, Included(lower.as_slice()), upper_bound)
                .unwrap();
            let mut seen: Vec<Vec<u8>> = Vec::new();
            loop {
                let stop_after = next(50) as usize;
                let mut taken = 0;
                let broke = cursor
                    .visit_entries(|key, value| {
                        assert_eq!(value, &[7; 200][..]);
                        seen.push(key.to_vec());
                        taken += 1;
                        if taken > stop_after {
                            ControlFlow::Break(taken)
                        } else {
                            ControlFlow::Continue(())
                        }
                    })
                    .unwrap();
                match broke {
                    None => break,
                    Some(count) => assert_eq!(count, stop_after + 1),
                }
                if next(2) == 0 {
                    match cursor.next_entry().unwrap() {
                        Some((key, _)) => seen.push(key.to_vec()),
                        None => break,
                    }
                }
            }
            let expected: Vec<Vec<u8>> = expected.into_iter().map(|(key, _)| key).collect();
            assert_eq!(seen, expected, "{start}..{end}");
            assert!(cursor.next_entry().unwrap().is_none());
            assert!(
                cursor
                    .visit_entries(|_, _| ControlFlow::Break(()))
                    .unwrap()
                    .is_none()
            );
        }
    }

    #[test]
    fn range_scans_stop_at_every_upper_bound_across_leaves() {
        // 200-byte values put about 35 keys in a leaf, so the bounds below fall at the first,
        // last and middle keys of leaves, between leaves and past the end.
        let mut pager = MemoryPager::new(64).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; 200];
        for index in 0..200 {
            tree.insert(&mut pager, &key(index * 2), &value).unwrap();
        }
        for start in [0, 37, 141] {
            let lower = key(start);
            for end in 0..402 {
                let upper = key(end);
                for inclusive in [true, false] {
                    let bound = if inclusive {
                        Included(upper.as_slice())
                    } else {
                        Excluded(upper.as_slice())
                    };
                    let found: Vec<Vec<u8>> = scan(tree, &pager, Included(lower.as_slice()), bound)
                        .into_iter()
                        .map(|(key, _)| key)
                        .collect();
                    let expected: Vec<Vec<u8>> = (0..200)
                        .map(|index| index * 2)
                        .filter(|&k| k >= start && (k < end || (inclusive && k == end)))
                        .map(key)
                        .collect();
                    assert_eq!(found, expected, "{start}..{end} inclusive {inclusive}");
                }
            }
        }
    }

    #[test]
    fn range_scans_honor_inclusive_exclusive_and_inverted_bounds() {
        let mut pager = MemoryPager::new(64).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; 200];
        for index in 0..200 {
            tree.insert(&mut pager, &key(index * 2), &value).unwrap();
        }
        let keys = |lower: Bound<&[u8]>, upper: Bound<&[u8]>| -> Vec<Vec<u8>> {
            scan(tree, &pager, lower, upper)
                .into_iter()
                .map(|(key, _)| key)
                .collect()
        };
        let [k4, k10, k11, k14, k20, k394, k999] = [4, 10, 11, 14, 20, 394, 999].map(key);
        let (k4, k10, k11, k14) = (
            k4.as_slice(),
            k10.as_slice(),
            k11.as_slice(),
            k14.as_slice(),
        );
        let (k20, k394, k999) = (k20.as_slice(), k394.as_slice(), k999.as_slice());
        let expected =
            |indices: &[u32]| -> Vec<Vec<u8>> { indices.iter().map(|&i| key(i)).collect() };
        assert_eq!(
            keys(Included(k10), Included(k20)),
            expected(&[10, 12, 14, 16, 18, 20])
        );
        assert_eq!(
            keys(Excluded(k10), Excluded(k20)),
            expected(&[12, 14, 16, 18])
        );
        assert_eq!(keys(Included(k11), Excluded(k14)), expected(&[12]));
        assert_eq!(keys(Unbounded, Excluded(k4)), expected(&[0, 2]));
        assert_eq!(keys(Excluded(k394), Unbounded), expected(&[396, 398]));
        assert_eq!(keys(Unbounded, Unbounded).len(), 200);
        assert!(keys(Included(k20), Included(k10)).is_empty());
        assert!(keys(Included(k10), Excluded(k10)).is_empty());
        assert!(keys(Excluded(k10), Included(k10)).is_empty());
        assert_eq!(keys(Included(k10), Included(k10)), expected(&[10]));
        assert!(keys(Included(k999), Unbounded).is_empty());
    }

    #[test]
    fn chunked_key_comparison_matches_byte_order() {
        let mut keys: Vec<Vec<u8>> = vec![Vec::new()];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        for length in 0..40 {
            for _ in 0..6 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                // Few distinct byte values, so long shared prefixes are common.
                keys.push(
                    (0..length)
                        .map(|i| ((state >> (i % 60)) & 3) as u8 * 85)
                        .collect(),
                );
            }
        }
        keys.push(vec![0xff; 17]);
        keys.push(vec![0; 17]);
        for a in &keys {
            for b in &keys {
                assert_eq!(
                    compare_keys(a, b),
                    a.as_slice().cmp(b.as_slice()),
                    "{a:?} {b:?}"
                );
            }
        }
    }

    #[test]
    fn scans_stay_correct_across_emptied_leaves() {
        let mut pager = MemoryPager::new(64).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [1; 300];
        for index in 0..150 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        for index in 20..130 {
            assert!(tree.delete(&mut pager, &key(index)).unwrap().is_some());
        }
        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, 40);
        let keys: Vec<_> = scan(
            tree,
            &pager,
            Included(&key(10)[..]),
            Excluded(&key(140)[..]),
        )
        .into_iter()
        .map(|(key, _)| key)
        .collect();
        let expected: Vec<_> = (10..20).chain(130..140).map(key).collect();
        assert_eq!(keys, expected);
        // Emptied leaves accept new keys again.
        tree.insert(&mut pager, &key(75), b"back").unwrap();
        assert_eq!(tree.get(&pager, &key(75)).unwrap(), Some(b"back".to_vec()));
        assert_eq!(tree.validate(&pager).unwrap().entries, 41);
    }

    #[test]
    fn delete_with_a_corrupt_sibling_leaves_the_record_intact() {
        let mut pager = MemoryPager::new(3).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for index in 0..4 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        let root = read_node(&pager, tree.root()).unwrap();
        let right = root.child_at(1).unwrap();
        pager.write(right, b"invalid node").unwrap();

        assert!(matches!(
            tree.delete(&mut pager, &key(0)),
            Err(Error::Corruption(_))
        ));
        assert_eq!(
            tree.get(&pager, &key(0)).unwrap().as_deref(),
            Some(&value[..])
        );
        assert_eq!(pager.allocated_pages(), 3);
    }

    #[test]
    fn full_interior_sibling_can_lend_in_either_direction() {
        for boundary in [2, 8] {
            let mut pager = MemoryPager::new(13).unwrap();
            let tree = BTree::create(&mut pager).unwrap();
            let key = |index: u8| [index; MAX_KEY_SIZE];
            let mut leaves = Vec::new();
            let mut next = None;
            for index in (0..10).rev() {
                let leaf = Node::with_records(0, next, &[leaf_record(&key(index), b"v")]).unwrap();
                let page = pager.allocate(&leaf.encode()).unwrap();
                leaves.push(page);
                next = Some(page);
            }
            leaves.reverse();

            let mut parents = Vec::new();
            for (start, end) in [(0, boundary), (boundary, 10)] {
                let records: Vec<_> = (start + 1..end)
                    .map(|index| interior_record(&key(index as u8), leaves[index]))
                    .collect();
                let parent = Node::with_records(1, Some(leaves[start]), &records).unwrap();
                parents.push(pager.allocate(&parent.encode()).unwrap());
            }
            let root = Node::with_records(
                2,
                Some(parents[0]),
                &[interior_record(&key(boundary as u8), parents[1])],
            )
            .unwrap();
            pager.write(tree.root(), &root.encode()).unwrap();
            assert_eq!(tree.validate(&pager).unwrap().leaf_pages, 10);
            assert_eq!(pager.free_pages(), 0);

            let deleted = if boundary == 2 { 0 } else { 9 };
            assert_eq!(
                tree.delete(&mut pager, &key(deleted)).unwrap(),
                Some(b"v".to_vec())
            );

            let stats = tree.validate(&pager).unwrap();
            assert_eq!(stats.leaf_pages, 9);
            assert_eq!(stats.interior_pages, 3);
            assert_eq!(stats.entries, 9);
            assert_eq!(pager.free_pages(), 1);
            let expected: Vec<_> = (0..10)
                .filter(|&index| index != deleted)
                .map(|index| (key(index).to_vec(), b"v".to_vec()))
                .collect();
            assert_eq!(scan(tree, &pager, Unbounded, Unbounded), expected);
        }
    }

    #[test]
    fn borrowing_defers_when_the_replacement_separator_overflows() {
        let mut pager = MemoryPager::new(2).unwrap();
        let left_page = pager.allocate(b"left").unwrap();
        let right_page = pager.allocate(b"right").unwrap();
        let borrower = Node::new(1, Some(left_page)).unwrap();
        let donor = Node::with_records(
            1,
            Some(right_page),
            &[
                interior_record(&[b'c'; MAX_KEY_SIZE], left_page),
                interior_record(&[b'd'; MAX_KEY_SIZE], right_page),
            ],
        )
        .unwrap();
        let records: Vec<_> = std::iter::once(interior_record(b"b", right_page))
            .chain((b'e'..=b'k').map(|prefix| interior_record(&[prefix; MAX_KEY_SIZE], right_page)))
            .collect();
        let mut parent = Node::with_records(2, Some(left_page), &records).unwrap();
        assert!(parent.area.free_space() < MAX_KEY_SIZE - 1);
        let before = parent.encode();

        assert!(
            borrow_child(&borrower, donor, true, &mut parent, 0, right_page)
                .unwrap()
                .is_none()
        );
        assert_eq!(parent.encode(), before);
    }

    /// Counts page reads, so a test can see which pages an operation loads.
    struct CountingPager<'a>(&'a mut MemoryPager, std::cell::Cell<usize>);

    impl TreePager for CountingPager<'_> {
        type Error = Error;
        fn allocated_pages(&self) -> usize {
            self.0.allocated_pages()
        }
        fn free_pages(&self) -> usize {
            self.0.free_pages()
        }
        fn allocate(&mut self, payload: &[u8]) -> Result<PageRef> {
            self.0.allocate(payload)
        }
        fn read(&self, page: PageRef) -> Result<std::borrow::Cow<'_, [u8]>> {
            self.1.set(self.1.get() + 1);
            self.0.read(page).map(std::borrow::Cow::Borrowed)
        }
        fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<()> {
            self.0.write(page, payload)
        }
        fn free(&mut self, page: PageRef) -> Result<()> {
            self.0.free(page)
        }
    }

    /// A delete that leaves its leaf at least half full loads no sibling; one that leaves it
    /// under half full still merges it with a sibling that has room.
    #[test]
    fn deletes_try_a_merge_only_under_half_full() {
        let mut pager = MemoryPager::new(256).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        for key in 0..2_000u64 {
            tree.insert(&mut pager, &key.to_be_bytes(), &[7u8; 40])
                .unwrap();
        }
        let before = tree.validate(&pager).unwrap().leaf_pages;
        let mut counting = CountingPager(&mut pager, std::cell::Cell::new(0));
        tree.get(&counting, &1_000u64.to_be_bytes()).unwrap();
        let lookup = counting.1.replace(0);
        tree.delete(&mut counting, &1_000u64.to_be_bytes()).unwrap();
        // The delete reads the path a lookup reads, and the root once more for its count.
        assert!(
            counting.1.get() <= lookup + 1,
            "{} reads, lookup {lookup}",
            counting.1.get()
        );
        assert_eq!(tree.validate(&pager).unwrap().leaf_pages, before);

        // Deleting most keys leaves leaves under half full, and those merge.
        for key in (0..2_000u64).filter(|key| key % 4 != 0 && *key != 1_000) {
            tree.delete(&mut pager, &key.to_be_bytes()).unwrap();
        }
        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, 499);
        assert!(
            stats.leaf_pages * 2 < before,
            "{} leaves of {before}",
            stats.leaf_pages
        );
    }

    #[test]
    fn leaf_merge_accounts_for_every_byte_and_slot() {
        let mut pager = MemoryPager::new(1).unwrap();
        let right_page = pager.allocate(b"right").unwrap();
        let value = [0; MAX_VALUE_SIZE];
        let left = Node::with_records(
            0,
            Some(right_page),
            &[leaf_record(b"a", &value), leaf_record(b"b", &value)],
        )
        .unwrap();
        let record_overhead = KEY_LENGTH_SIZE + 1 + SLOT_SIZE;
        let remainder = NODE_CAPACITY - 3 * (MAX_VALUE_SIZE + record_overhead) - record_overhead;
        for extra in [0, 1] {
            let right = Node::with_records(
                0,
                None,
                &[
                    leaf_record(b"c", &value),
                    leaf_record(b"d", &value[..remainder + extra]),
                ],
            )
            .unwrap();
            let merged = merge_nodes(&left, &right, right_page, b"c").unwrap();
            if extra == 0 {
                assert_eq!(merged.unwrap().area.free_space(), 0);
            } else {
                assert!(merged.is_none());
            }
        }
    }

    #[test]
    fn interior_root_counts_inserts_replacements_and_deletes() {
        let mut pager = MemoryPager::new(16).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        let count = |pager: &MemoryPager| {
            u32::from_le_bytes(pager.read(tree.root()).unwrap()[4..8].try_into().unwrap())
        };
        for index in 0..12 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }
        assert_eq!(count(&pager), 12);
        let mut root = read_node(&pager, tree.root()).unwrap();
        root.root_entries = 0;
        pager.write(tree.root(), &root.encode()).unwrap();
        assert_eq!(tree.validate(&pager).unwrap().entries, 12);
        tree.insert(&mut pager, &key(5), b"replacement").unwrap();
        assert_eq!(count(&pager), 12);
        assert_eq!(tree.delete(&mut pager, b"absent").unwrap(), None);
        assert_eq!(count(&pager), 12);
        tree.delete(&mut pager, &key(6)).unwrap();
        assert_eq!(count(&pager), 11);
        assert_eq!(tree.validate(&pager).unwrap().entries, 11);

        let mut root = read_node(&pager, tree.root()).unwrap();
        root.root_entries = 1;
        pager.write(tree.root(), &root.encode()).unwrap();
        let live_pages = pager.allocated_pages();
        assert!(matches!(
            tree.delete(&mut pager, &key(7)),
            Err(Error::Corruption(_))
        ));
        assert_eq!(
            tree.get(&pager, &key(7)).unwrap().as_deref(),
            Some(&value[..])
        );
        assert_eq!(pager.allocated_pages(), live_pages);
    }

    #[test]
    fn deleting_a_nonfinal_entry_skips_unrelated_leaves() {
        let mut pager = MemoryPager::new(4).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let right = Node::with_records(0, None, &[leaf_record(b"b", b"right")]).unwrap();
        let right = pager.allocate(&right.encode()).unwrap();
        let middle = Node::with_records(0, Some(right), &[leaf_record(b"a", b"middle")]).unwrap();
        let middle = pager.allocate(&middle.encode()).unwrap();
        let prefix = Node::new(0, Some(middle)).unwrap().encode();
        let left = pager.allocate(&prefix).unwrap();
        let mut root = Node::with_records(
            1,
            Some(left),
            &[interior_record(b"a", middle), interior_record(b"b", right)],
        )
        .unwrap();
        root.root_entries = 2;
        pager.write(tree.root(), &root.encode()).unwrap();
        assert_eq!(tree.validate(&pager).unwrap().entries, 2);

        // The damaged prefix detects any scan from the start of the tree.
        pager.write(left, b"invalid node").unwrap();
        assert_eq!(
            tree.delete(&mut pager, b"a").unwrap(),
            Some(b"middle".to_vec())
        );
        assert_eq!(pager.allocated_pages(), 3);
        assert_eq!(tree.get(&pager, b"b").unwrap(), Some(b"right".to_vec()));
        assert!(matches!(
            tree.delete(&mut pager, b"b"),
            Err(Error::Corruption(_))
        ));
        assert_eq!(tree.get(&pager, b"b").unwrap(), Some(b"right".to_vec()));

        pager.write(left, &prefix).unwrap();
        assert_eq!(
            tree.delete(&mut pager, b"b").unwrap(),
            Some(b"right".to_vec())
        );
        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(tree.validate(&pager).unwrap().entries, 0);
    }

    #[test]
    fn last_delete_reclaims_preexisting_empty_leaves() {
        let mut pager = MemoryPager::new(5).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let other = pager.allocate(b"unrelated page").unwrap();
        let right = pager
            .allocate(&Node::new(0, None).unwrap().encode())
            .unwrap();
        let middle = pager
            .allocate(&Node::new(0, Some(right)).unwrap().encode())
            .unwrap();
        let left_node =
            Node::with_records(0, Some(middle), &[leaf_record(b"a", b"value")]).unwrap();
        let left = pager.allocate(&left_node.encode()).unwrap();
        let root = Node::with_records(
            1,
            Some(left),
            &[interior_record(b"b", middle), interior_record(b"c", right)],
        )
        .unwrap();
        pager.write(tree.root(), &root.encode()).unwrap();
        assert_eq!(tree.validate(&pager).unwrap().entries, 1);

        assert_eq!(
            tree.delete(&mut pager, b"a").unwrap(),
            Some(b"value".to_vec())
        );
        assert_eq!(tree.validate(&pager).unwrap().height, 1);
        assert_eq!(pager.allocated_pages(), 2);
        assert_eq!(pager.read(other).unwrap(), b"unrelated page");
        for page in [left, middle, right] {
            assert_eq!(pager.read(page), Err(Error::PageNotFound(page.id())));
        }
    }

    #[test]
    fn root_split_uses_reclaimed_slots() {
        let mut pager = MemoryPager::new(3).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let first = pager.allocate(b"temporary").unwrap();
        let second = pager.allocate(b"temporary").unwrap();
        pager.free(first).unwrap();
        pager.free(second).unwrap();

        let value = [7; MAX_VALUE_SIZE];
        for index in 0..4 {
            tree.insert(&mut pager, &key(index), &value).unwrap();
        }

        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, 4);
        assert_eq!(pager.allocated_pages(), 3);
        assert_eq!(pager.free_pages(), 0);
        assert_eq!(pager.read(first), Err(Error::StalePage(first.id())));
        assert_eq!(pager.read(second), Err(Error::StalePage(second.id())));
        for index in 0..4 {
            assert_eq!(
                tree.get(&pager, &key(index)).unwrap().as_deref(),
                Some(&value[..])
            );
        }
    }

    #[test]
    fn pager_exhaustion_fails_before_modifying_the_tree() {
        let mut pager = MemoryPager::new(6).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        let value = [3; 1000];
        let mut inserted = 0;
        let failure = loop {
            match tree.insert(&mut pager, &key(inserted), &value) {
                Ok(_) => inserted += 1,
                Err(error) => break error,
            }
        };
        assert_eq!(failure, Error::LimitExceeded);
        assert_eq!(tree.validate(&pager).unwrap().entries, inserted as usize);
        assert_eq!(tree.get(&pager, &key(inserted)).unwrap(), None);
        for index in 0..inserted {
            assert!(tree.get(&pager, &key(index)).unwrap().is_some());
        }
        // Updates that fit in place still succeed when no pages are free.
        tree.insert(&mut pager, &key(0), b"small").unwrap();
        assert_eq!(tree.get(&pager, &key(0)).unwrap(), Some(b"small".to_vec()));
    }

    #[test]
    fn corrupt_nodes_are_reported_not_trusted() {
        let mut pager = MemoryPager::new(64).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        for index in 0..100 {
            tree.insert(&mut pager, &key(index), &[9; 200]).unwrap();
        }
        let root = tree.root();
        let image = pager.read(root).unwrap().to_vec();

        let mut corrupt = |offset: usize, value: u8| {
            let mut bytes = image.clone();
            bytes[offset] = value;
            pager.write(root, &bytes).unwrap();
            let failed = tree.validate(&pager).is_err() && tree.get(&pager, &key(1)).is_err();
            pager.write(root, &image).unwrap();
            failed
        };
        assert!(corrupt(0, 9), "unknown node kind");
        assert!(corrupt(1, 1), "reserved byte");
        assert!(corrupt(2, 0), "interior root claiming leaf level");
        assert!(corrupt(2, 7), "level mismatch with children");
        assert!(
            corrupt(8, 0) || corrupt(9, 0xff),
            "leftmost child reference"
        );
        assert!(tree.validate(&pager).is_ok());

        // A truncated payload is rejected.
        pager.write(root, &image[..100]).unwrap();
        assert!(matches!(tree.get(&pager, b"x"), Err(Error::Corruption(_))));
        assert!(matches!(tree.validate(&pager), Err(Error::Corruption(_))));
        assert!(tree.range(&pager, Unbounded, Unbounded).is_err());
    }
}

#[cfg(test)]
mod miss_cost {
    use super::*;
    use std::time::Instant;

    /// Splits the cost of loading one committed node: file read with checksum and header checks,
    /// then slotted-area validation, then node record validation. Timing only; run with
    /// `cargo test --release -p pincore --lib miss_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing harness, not a correctness test"]
    fn miss_cost_breakdown() {
        use crate::file_pages::tests::TempFile;
        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 4096).unwrap();
        for index in 0..60_000u32 {
            let key = format!(
                "u{index:08}@x.test-{:08}",
                index.wrapping_mul(2_654_435_761)
            );
            tree.insert(&mut pager, key.as_bytes(), &index.to_be_bytes())
                .unwrap();
        }
        let root = read_node(&pager, tree.root).unwrap();
        assert!(!root.is_leaf());
        let mut pages = vec![root.leftmost().unwrap()];
        for slot in 0..root.area.len() {
            pages.push(child_ref(root.record(slot)).unwrap());
        }
        let payloads: Vec<Vec<u8>> = pages
            .iter()
            .map(|&page| pager.read_with(page, |p| Ok(p.to_vec())).unwrap())
            .collect();
        let records: usize = payloads
            .iter()
            .map(|p| Node::decode(p).unwrap().area.len())
            .sum();
        let rounds = 200;
        let n = (pages.len() * rounds) as f64;
        let time = |f: &mut dyn FnMut()| {
            let t = Instant::now();
            for _ in 0..rounds {
                f();
            }
            t.elapsed().as_nanos() as f64 / n
        };
        let read = time(&mut || {
            for &page in &pages {
                std::hint::black_box(pager.read_with(page, |p| Ok(p.len())).unwrap());
            }
        });
        let slotted = time(&mut || {
            for p in &payloads {
                std::hint::black_box(SlottedPage::decode(&p[NODE_HEADER_SIZE..]).unwrap());
            }
        });
        let node = time(&mut || {
            for p in &payloads {
                std::hint::black_box(Node::decode(p).unwrap());
            }
        });
        let full = time(&mut || {
            for &page in &pages {
                std::hint::black_box(read_node(&pager, page).unwrap());
            }
        });
        let image = [0u8; crate::format::PAGE_SIZE];
        let crc = time(&mut || {
            for _ in 0..pages.len() {
                std::hint::black_box(crate::format::crc32c(std::hint::black_box(&image)));
            }
        });
        eprintln!(
            "pages={} records_per_page={:.0} ns/page: read+crc+header={read:.0} crc_only={crc:.0} \
             slotted_decode={slotted:.0} node_decode(incl slotted)={node:.0} read_node={full:.0}",
            pages.len(),
            records as f64 / pages.len() as f64
        );
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;
    use std::collections::BTreeMap as Model;

    /// Keys in a few namespaces with shared leading bytes, so leaves get prefixes of many
    /// lengths and inserts often land outside a leaf's prefix.
    fn key(space: u8, number: u64) -> Vec<u8> {
        let mut key = vec![0x21, space, 3];
        key.extend_from_slice(&number.to_be_bytes()[3..]);
        key
    }

    #[test]
    fn compact_trees_match_a_model_through_splits_merges_and_prefix_changes() {
        let mut state = 0x00c0_ffee_u64;
        let mut next = move |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound
        };
        let mut pager = MemoryPager::new(4_096).unwrap();
        let tree = BTree::create_with_leaves(&mut pager, true).unwrap();
        let mut model = Model::new();
        for step in 0..30_000u64 {
            let space = next(4) as u8;
            let bits = 8 + next(24);
            let key = key(space, next(1 << bits));
            let value = vec![step as u8; [0, 0, 1, 7, 40, 300][next(6) as usize]];
            if next(3) == 0 {
                assert_eq!(tree.delete(&mut pager, &key).unwrap(), model.remove(&key));
            } else {
                assert_eq!(
                    tree.insert(&mut pager, &key, &value).unwrap(),
                    model.insert(key, value)
                );
            }
            if step % 3_000 == 0 {
                let stats = tree.validate(&pager).unwrap();
                assert_eq!(stats.entries, model.len());
            }
        }
        let stats = tree.validate(&pager).unwrap();
        assert_eq!(stats.entries, model.len());
        let scanned: Vec<(Vec<u8>, Vec<u8>)> = tree
            .range(&pager, Bound::Unbounded, Bound::Unbounded)
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(
            scanned.iter().eq(model
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
                .iter())
        );
        for (key, value) in model.iter().step_by(97) {
            assert_eq!(tree.get(&pager, key).unwrap().as_ref(), Some(value));
        }
        // Every leaf is compact, and the tree spans many of them.
        assert!(stats.leaf_pages > 50);
        let mut cursor = tree
            .scan_from(&pager, None, Bound::Unbounded, Bound::Unbounded)
            .unwrap();
        assert!(cursor.leaf.area.is_compact());
        assert!(cursor.next_entry().unwrap().is_some());
        // Deleting everything leaves an empty compact root.
        for key in model.keys() {
            tree.delete(&mut pager, key).unwrap();
        }
        assert_eq!(tree.validate(&pager).unwrap().entries, 0);
        let root = read_node(&pager, tree.root()).unwrap();
        assert!(root.is_leaf() && root.area.is_compact());
    }

    #[test]
    fn compact_leaves_pack_more_entries_than_layout_0() {
        let mut leaves = Vec::new();
        for compact in [false, true] {
            let mut pager = MemoryPager::new(4_096).unwrap();
            let tree = BTree::create_with_leaves(&mut pager, compact).unwrap();
            for number in 0..20_000u64 {
                tree.insert(&mut pager, &key(1, number * 7_919 % 20_000), b"")
                    .unwrap();
            }
            leaves.push(tree.validate(&pager).unwrap().leaf_pages);
        }
        // Each entry drops a 2-byte slot half, a 2-byte key length and the shared bytes.
        assert!(leaves[1] * 10 < leaves[0] * 7, "{leaves:?}");
    }

    #[test]
    fn a_key_against_a_split_key_orders_like_the_whole_key() {
        let keys: [&[u8]; 7] = [b"", b"a", b"ab", b"abc", b"abd", b"b", b"abcz"];
        for prefix_len in 0..=3 {
            for whole in keys {
                if whole.len() < prefix_len {
                    continue;
                }
                let split = Key {
                    prefix: &whole[..prefix_len],
                    rest: &whole[prefix_len..],
                };
                for other in keys {
                    assert_eq!(
                        split.cmp_full(other),
                        whole.cmp(other),
                        "{whole:?} {other:?}"
                    );
                    let other_split = Key {
                        prefix: &[],
                        rest: other,
                    };
                    assert_eq!(split.cmp_key(other_split), whole.cmp(other));
                }
            }
        }
    }
}

#[cfg(test)]
mod layout_probe {
    use super::*;
    use std::time::Instant;

    fn entry_key(grp: u32, score: u32, id: u32) -> Vec<u8> {
        let mut key = vec![0x21, 1, 3, 0x82];
        key.extend_from_slice(&grp.to_be_bytes()[2..]);
        key.push(0x83);
        key.extend_from_slice(&score.to_be_bytes()[1..]);
        key.push(0x83);
        key.extend_from_slice(&id.to_be_bytes()[1..]);
        key
    }

    #[test]
    #[ignore]
    fn layout_cost() {
        let n = 100_000u32;
        for compact in [false, true] {
            let mut pager = MemoryPager::new(20_000).unwrap();
            let tree = BTree::create_with_leaves(&mut pager, compact).unwrap();
            let keys: Vec<Vec<u8>> = (0..n)
                .map(|id| entry_key(id % (n / 16), id * 7919 % n, id))
                .collect();
            let start = Instant::now();
            for id in 0..n {
                tree.insert(&mut pager, &keys[id as usize], b"").unwrap();
            }
            let insert = start.elapsed().as_nanos() as f64 / f64::from(n);
            let stats = tree.validate(&pager).unwrap();
            let cache = NodeCache::with_config(
                tree.root(),
                BufferPoolConfig {
                    memory_budget_bytes: 256 << 20,
                    ..BufferPoolConfig::default()
                },
            )
            .unwrap();
            let probe: Vec<&Vec<u8>> = (0..200_000u32)
                .map(|i| &keys[(i * 7_777 % n) as usize])
                .collect();
            for key in &probe[..20_000] {
                tree.with_value_from(&pager, Some(&cache), key, |v| v.len())
                    .unwrap();
            }
            let start = Instant::now();
            let mut found = 0;
            for key in &probe {
                found += tree
                    .with_value_from(&pager, Some(&cache), key, |v| v.len())
                    .unwrap()
                    .map_or(0, |_| 1);
            }
            let get = start.elapsed().as_nanos() as f64 / probe.len() as f64;
            let mut sorted = keys.clone();
            sorted.sort();
            let start = Instant::now();
            let mut rows = 0;
            for i in 0..2_000usize {
                let lower = &sorted[i * 37 % (sorted.len() - 2000)];
                let mut cursor = tree
                    .scan_from(
                        &pager,
                        Some(&cache),
                        Bound::Included(lower),
                        Bound::Unbounded,
                    )
                    .unwrap();
                let mut taken = 0;
                cursor
                    .visit_entries(|key, _| {
                        rows += key.len();
                        taken += 1;
                        if taken == 1024 {
                            ControlFlow::Break(())
                        } else {
                            ControlFlow::Continue(())
                        }
                    })
                    .unwrap();
            }
            let scan = start.elapsed().as_nanos() as f64 / 2_000.0 / 1024.0;
            println!(
                "compact {compact}: leaves {} insert {insert:.0} ns get {get:.0} ns scan {scan:.1} ns/row ({found} {rows})",
                stats.leaf_pages
            );
        }
    }
}
