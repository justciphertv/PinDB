// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A paged B+ tree over byte-string keys and values.
//!
//! Each node occupies one page. Leaves hold `(key, value)` records in key
//! order and link to their right sibling. Interior nodes hold a leftmost child
//! and `(separator, child)` records; a child holds keys greater than or equal
//! to its separator and less than the next separator. The root page never
//! moves: when it splits, its contents move into two new pages. Deletion does
//! not merge or redistribute nodes, so leaves may become empty; separators and
//! sibling links stay valid. The node layout is specified in
//! `specs/btree-node.md`.

use std::{cmp::Ordering, collections::HashSet, ops::Bound};

use pindb_types::{Error, PageGeneration, PageId, Result};

use crate::{
    format::MAX_PAYLOAD_SIZE,
    pager::{MemoryPager, PageRef},
    slotted::{self, SLOT_SIZE, SlottedPage},
};

/// Largest accepted key, in bytes.
pub const MAX_KEY_SIZE: usize = 1024;
/// Largest accepted value, in bytes.
pub const MAX_VALUE_SIZE: usize = 2048;

/// A key and its value, as returned by range scans.
pub type Entry = (Vec<u8>, Vec<u8>);

const NODE_HEADER_SIZE: usize = 24;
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

/// Shape of a tree reported by [`BTree::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeStats {
    pub height: usize,
    pub leaf_pages: usize,
    pub interior_pages: usize,
    pub entries: usize,
}

/// A handle to a tree whose root page never moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BTree {
    root: PageRef,
}

impl BTree {
    /// Allocates an empty root leaf.
    pub fn create(pager: &mut MemoryPager) -> Result<Self> {
        let root = pager.allocate(&Node::new(0, None)?.encode())?;
        Ok(Self { root })
    }

    /// Opens a tree previously created in the same pager.
    pub fn open(root: PageRef) -> Self {
        Self { root }
    }

    pub fn root(self) -> PageRef {
        self.root
    }

    pub fn get(self, pager: &MemoryPager, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let leaf = self.descend(pager, Some(key))?.pop().map(|(_, node)| node);
        let leaf = leaf.ok_or(Error::Corruption("empty tree path"))?;
        Ok(match leaf.search(key) {
            Ok(slot) => Some(leaf_value(leaf.record(slot)).to_vec()),
            Err(_) => None,
        })
    }

    /// Inserts or replaces a value and returns the previous value. Fails with
    /// [`Error::LimitExceeded`] for oversized keys or values, or when the pager
    /// cannot supply the pages a split could need; the tree is then unchanged.
    pub fn insert(
        self,
        pager: &mut MemoryPager,
        key: &[u8],
        value: &[u8],
    ) -> Result<Option<Vec<u8>>> {
        if key.len() > MAX_KEY_SIZE || value.len() > MAX_VALUE_SIZE {
            return Err(Error::LimitExceeded);
        }
        let mut path = self.descend(pager, Some(key))?;
        let (page, mut leaf) = path.pop().ok_or(Error::Corruption("empty tree path"))?;
        let record = leaf_record(key, value);
        let (slot, previous) = match leaf.search(key) {
            Ok(slot) => (slot, Some(leaf_value(leaf.record(slot)).to_vec())),
            Err(slot) => (slot, None),
        };
        let stored = if previous.is_some() {
            leaf.area.update(slot, &record)
        } else {
            leaf.area.insert(slot, &record)
        };
        match stored {
            Ok(()) => {
                pager.write(page, &leaf.encode())?;
                return Ok(previous);
            }
            Err(Error::PageFull) => {}
            Err(error) => return Err(error),
        }

        // Every level may split, and splitting the root takes two pages.
        if pager.free_pages() < path.len() + 2 {
            return Err(Error::LimitExceeded);
        }
        let mut records = leaf.records();
        if previous.is_some() {
            records[slot] = record;
        } else {
            records.insert(slot, record);
        }
        let mut split = self.split(pager, page, &leaf, records)?;
        while let Some((separator, right)) = split {
            let (page, mut parent) = path.pop().ok_or(Error::Corruption("empty tree path"))?;
            let slot = parent
                .search(&separator)
                .err()
                .ok_or(Error::Corruption("duplicate separator"))?;
            let record = interior_record(&separator, right);
            match parent.area.insert(slot, &record) {
                Ok(()) => {
                    pager.write(page, &parent.encode())?;
                    split = None;
                }
                Err(Error::PageFull) => {
                    let mut records = parent.records();
                    records.insert(slot, record);
                    split = self.split(pager, page, &parent, records)?;
                }
                Err(error) => return Err(error),
            }
        }
        Ok(previous)
    }

    /// Removes a key and returns its value. Nodes are never merged.
    pub fn delete(self, pager: &mut MemoryPager, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let (page, mut leaf) = self
            .descend(pager, Some(key))?
            .pop()
            .ok_or(Error::Corruption("empty tree path"))?;
        let Ok(slot) = leaf.search(key) else {
            return Ok(None);
        };
        let previous = leaf_value(leaf.record(slot)).to_vec();
        leaf.area.delete(slot)?;
        pager.write(page, &leaf.encode())?;
        Ok(Some(previous))
    }

    /// Scans entries in key order between two bounds. Inverted or empty bounds
    /// yield nothing.
    pub fn range<'pager>(
        self,
        pager: &'pager MemoryPager,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Range<'pager>> {
        let mut range = Range {
            pager,
            buffered: Vec::new().into_iter(),
            next_leaf: None,
            upper: upper.map(<[u8]>::to_vec),
            last_key: None,
            leaves_left: pager.allocated_pages(),
        };
        let empty = match (lower, upper) {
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
        let (_, leaf) = self
            .descend(pager, start_key)?
            .pop()
            .ok_or(Error::Corruption("empty tree path"))?;
        if empty {
            return Ok(range);
        }
        let start = match lower {
            Bound::Included(key) => leaf.search(key).unwrap_or_else(|slot| slot),
            Bound::Excluded(key) => leaf.search(key).map_or_else(|slot| slot, |slot| slot + 1),
            Bound::Unbounded => 0,
        };
        range.fill(&leaf, start);
        Ok(range)
    }

    /// Checks every reachable page: each decodes, keys ascend within nodes and
    /// lie within their parent's separator bounds, every leaf sits at the same
    /// depth, no page is reachable twice, and the sibling chain links the
    /// leaves in key order.
    pub fn validate(self, pager: &MemoryPager) -> Result<TreeStats> {
        let root = read_node(pager, self.root)?;
        if usize::from(root.level) >= pager.allocated_pages() {
            return Err(Error::Corruption("tree height exceeds page count"));
        }
        if root.is_leaf() && root.link.is_some() {
            return Err(Error::Corruption("root leaf has a sibling"));
        }
        let mut validation = Validation {
            pager,
            visited: HashSet::new(),
            leaves: Vec::new(),
            stats: TreeStats {
                height: usize::from(root.level) + 1,
                leaf_pages: 0,
                interior_pages: 0,
                entries: 0,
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
            return Err(Error::Corruption("leaf sibling chain out of order"));
        }
        Ok(validation.stats)
    }

    /// Reads the nodes from the root to the leaf that would hold `key`, or to
    /// the leftmost leaf when `key` is `None`.
    fn descend(self, pager: &MemoryPager, key: Option<&[u8]>) -> Result<Vec<(PageRef, Node)>> {
        let mut page = self.root;
        let mut node = read_node(pager, page)?;
        let mut path = Vec::new();
        while !node.is_leaf() {
            let child = match key {
                Some(key) => node.child_for(key)?,
                None => node.leftmost()?,
            };
            let child_node = read_node(pager, child)?;
            if child_node.level.checked_add(1) != Some(node.level) {
                return Err(Error::Corruption("child level mismatch"));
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
    fn split(
        self,
        pager: &mut MemoryPager,
        page: PageRef,
        node: &Node,
        mut records: Vec<Vec<u8>>,
    ) -> Result<Option<(Vec<u8>, PageRef)>> {
        let middle = split_point(&records, !node.is_leaf())?;
        let mut right_records = records.split_off(middle);
        let left_records = records;
        let (separator, right_link) = if node.is_leaf() {
            (record_key(&right_records[0]).to_vec(), node.link)
        } else {
            let promoted = right_records.remove(0);
            (record_key(&promoted).to_vec(), Some(child_ref(&promoted)?))
        };
        let right = pager
            .allocate(&Node::with_records(node.level, right_link, &right_records)?.encode())?;
        let left_link = if node.is_leaf() {
            Some(right)
        } else {
            node.link
        };
        let left = Node::with_records(node.level, left_link, &left_records)?.encode();
        if page != self.root {
            pager.write(page, &left)?;
            return Ok(Some((separator, right)));
        }
        let left = pager.allocate(&left)?;
        let level = node.level.checked_add(1).ok_or(Error::LimitExceeded)?;
        let root = Node::with_records(level, Some(left), &[interior_record(&separator, right)])?;
        pager.write(page, &root.encode())?;
        Ok(None)
    }
}

/// An ordered scan over a key range. Each step yields an entry or the error
/// that stopped the scan.
pub struct Range<'pager> {
    pager: &'pager MemoryPager,
    buffered: std::vec::IntoIter<Entry>,
    next_leaf: Option<PageRef>,
    upper: Bound<Vec<u8>>,
    last_key: Option<Vec<u8>>,
    leaves_left: usize,
}

impl Range<'_> {
    /// Buffers a leaf's entries from `start` up to the upper bound, and decides
    /// whether the scan continues with the next sibling.
    fn fill(&mut self, leaf: &Node, start: usize) {
        let mut entries = Vec::new();
        self.next_leaf = leaf.link;
        for record in leaf.area.iter().skip(start) {
            let key = record_key(record);
            let in_range = match &self.upper {
                Bound::Included(upper) => key <= upper.as_slice(),
                Bound::Excluded(upper) => key < upper.as_slice(),
                Bound::Unbounded => true,
            };
            if !in_range {
                self.next_leaf = None;
                break;
            }
            entries.push((key.to_vec(), leaf_value(record).to_vec()));
        }
        if let Some((key, _)) = entries.last() {
            self.last_key = Some(key.clone());
        }
        self.buffered = entries.into_iter();
    }

    fn load_next(&mut self, page: PageRef) -> Result<()> {
        self.leaves_left = self
            .leaves_left
            .checked_sub(1)
            .ok_or(Error::Corruption("leaf sibling cycle"))?;
        let leaf = read_node(self.pager, page)?;
        if !leaf.is_leaf() {
            return Err(Error::Corruption("sibling link to an interior node"));
        }
        if let (Some(last), Some(first)) = (&self.last_key, leaf.area.iter().next())
            && record_key(first) <= last.as_slice()
        {
            return Err(Error::Corruption("leaf siblings out of order"));
        }
        self.fill(&leaf, 0);
        Ok(())
    }
}

impl Iterator for Range<'_> {
    type Item = Result<Entry>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(entry) = self.buffered.next() {
                return Some(Ok(entry));
            }
            let page = self.next_leaf.take()?;
            if let Err(error) = self.load_next(page) {
                return Some(Err(error));
            }
        }
    }
}

struct Validation<'pager> {
    pager: &'pager MemoryPager,
    visited: HashSet<PageId>,
    leaves: Vec<(PageRef, Option<PageRef>)>,
    stats: TreeStats,
}

impl Validation<'_> {
    /// Checks a subtree whose keys must satisfy `lower <= key < upper`.
    fn subtree(
        &mut self,
        page: PageRef,
        node: &Node,
        lower: Option<&[u8]>,
        upper: Option<&[u8]>,
    ) -> Result<()> {
        if !self.visited.insert(page.id()) {
            return Err(Error::Corruption("page reachable twice"));
        }
        for record in node.area.iter() {
            let key = record_key(record);
            if lower.is_some_and(|lower| key < lower) || upper.is_some_and(|upper| key >= upper) {
                return Err(Error::Corruption("key outside separator bounds"));
            }
        }
        if node.is_leaf() {
            self.stats.leaf_pages += 1;
            self.stats.entries += node.area.len();
            self.leaves.push((page, node.link));
            return Ok(());
        }
        self.stats.interior_pages += 1;
        let mut child = node.leftmost()?;
        let mut child_lower = lower;
        for slot in 0..=node.area.len() {
            let child_upper = if slot < node.area.len() {
                Some(record_key(node.record(slot)))
            } else {
                upper
            };
            let child_node = read_node(self.pager, child)?;
            if child_node.level.checked_add(1) != Some(node.level) {
                return Err(Error::Corruption("child level mismatch"));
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
struct Node {
    level: u16,
    /// The right sibling of a leaf, or the leftmost child of an interior node.
    link: Option<PageRef>,
    area: SlottedPage,
}

impl Node {
    fn new(level: u16, link: Option<PageRef>) -> Result<Self> {
        Ok(Self {
            level,
            link,
            area: SlottedPage::new(AREA_SIZE)?,
        })
    }

    fn with_records(level: u16, link: Option<PageRef>, records: &[Vec<u8>]) -> Result<Self> {
        let mut node = Self::new(level, link)?;
        for record in records {
            node.area.push(record)?;
        }
        Ok(node)
    }

    fn decode(payload: &[u8]) -> Result<Self> {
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
        if header[1] != 0 || header[4..8] != [0; 4] {
            return Err(Error::Corruption("nonzero node reserved bytes"));
        }
        if leaf != (level == 0) {
            return Err(Error::Corruption("node kind does not match level"));
        }
        let link = decode_ref(&header[8..])?;
        if !leaf && link.is_none() {
            return Err(Error::Corruption("interior node without leftmost child"));
        }
        let node = Self {
            level,
            link,
            area: SlottedPage::decode(&payload[NODE_HEADER_SIZE..])?,
        };
        if !leaf && node.area.is_empty() {
            return Err(Error::Corruption("interior node without separators"));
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
            if previous.is_some_and(|previous| previous >= key) {
                return Err(Error::Corruption("node keys out of order"));
            }
            previous = Some(key);
        }
        Ok(node)
    }

    fn encode(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(MAX_PAYLOAD_SIZE);
        payload.push(if self.is_leaf() { LEAF } else { INTERIOR });
        payload.push(0);
        payload.extend_from_slice(&self.level.to_le_bytes());
        payload.extend_from_slice(&[0; 4]);
        payload.extend_from_slice(&encode_ref(self.link));
        payload.extend_from_slice(self.area.as_bytes());
        payload
    }

    fn is_leaf(&self) -> bool {
        self.level == 0
    }

    fn record(&self, slot: usize) -> &[u8] {
        self.area.get(slot).unwrap_or_default()
    }

    fn records(&self) -> Vec<Vec<u8>> {
        self.area.iter().map(<[u8]>::to_vec).collect()
    }

    /// Binary search over keys: `Ok(slot)` on a match, otherwise the slot at
    /// which the key would be inserted.
    fn search(&self, key: &[u8]) -> std::result::Result<usize, usize> {
        let (mut low, mut high) = (0, self.area.len());
        while low < high {
            let middle = low + (high - low) / 2;
            let record = self.area.get(middle).unwrap_or_default();
            match record_key(record).cmp(key) {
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
        match self.search(key) {
            Ok(slot) => child_ref(self.record(slot)),
            Err(0) => self.leftmost(),
            Err(slot) => child_ref(self.record(slot - 1)),
        }
    }
}

fn read_node(pager: &MemoryPager, page: PageRef) -> Result<Node> {
    Node::decode(pager.read(page)?)
}

/// Picks where to split an overflowing record list so that both halves fit,
/// minimizing the larger half. For interior nodes the record at the returned
/// index is promoted to the parent and belongs to neither half.
fn split_point(records: &[Vec<u8>], interior: bool) -> Result<usize> {
    let cost = |record: &Vec<u8>| record.len() + SLOT_SIZE;
    let total: usize = records.iter().map(cost).sum();
    let mut left = 0;
    let mut best: Option<(usize, usize)> = None;
    for (middle, record) in records.iter().enumerate() {
        let promoted = if interior { cost(record) } else { 0 };
        let right = total - left - promoted;
        let feasible = middle > 0
            && left <= NODE_CAPACITY
            && right <= NODE_CAPACITY
            && (!interior || middle + 1 < records.len());
        if feasible && best.is_none_or(|(_, larger)| left.max(right) < larger) {
            best = Some((middle, left.max(right)));
        }
        left += cost(record);
    }
    best.map(|(middle, _)| middle).ok_or(Error::PageFull)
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
    u16::try_from(key.len()).unwrap_or(u16::MAX).to_le_bytes()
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

fn record_key(record: &[u8]) -> &[u8] {
    split_record(record).map_or(&[], |(key, _)| key)
}

fn leaf_value(record: &[u8]) -> &[u8] {
    split_record(record).map_or(&[], |(_, value)| value)
}

fn child_ref(record: &[u8]) -> Result<PageRef> {
    let (_, child) = split_record(record)?;
    decode_ref(child)?.ok_or(Error::Corruption("missing child reference"))
}

fn encode_ref(page: Option<PageRef>) -> [u8; CHILD_SIZE] {
    let mut bytes = [0; CHILD_SIZE];
    if let Some(page) = page {
        bytes[..8].copy_from_slice(&page.id().get().to_le_bytes());
        bytes[8..].copy_from_slice(&page.generation().get().to_le_bytes());
    }
    bytes
}

/// Decodes a reference where all-zero bytes mean "none".
fn decode_ref(bytes: &[u8]) -> Result<Option<PageRef>> {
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
                entries: 0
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
