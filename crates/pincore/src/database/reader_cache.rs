// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A small private node cache for each reading thread, in front of the shared [`NodeCache`].
//!
//! A hit in the shared cache writes to memory every reader shares: the history lock, the
//! cache shard's lock and counters, and the node's reference count. With several reader
//! threads those cache lines move between cores on every page, so reads stop scaling. A hit
//! here reads one shared atomic and touches nothing else outside this thread.
//!
//! Each thread keeps its own decoded copy of the nodes it read, valid only while no commit
//! has been published since they were copied (the database's publication epoch, see
//! `ReadState::epoch`) and only for snapshots of exactly that committed state. A publication
//! bumps the epoch before it writes any page, so a reader that sees the old epoch belongs to a
//! snapshot that began before the commit and must see the old pages anyway. Copies are taken
//! only from the shared cache or a checked load, under the history read lock, by a snapshot
//! that is current.
//!
//! The cache is direct-mapped by page id with `capacity` slots per database per thread, and
//! keeps entries for a few databases at once. A slot keeps the copy it holds unless the node
//! that misses there is higher in the tree, or both are leaves and the new one missed twice.
//! A dropped database's entries are freed the next time that thread misses.
//!
//! [`NodeCache`]: crate::btree::NodeCache

use std::sync::{Arc, Weak};

use crate::{btree::Node, pager::PageRef};

/// Databases one thread keeps copies for at once; the least recently filled is dropped.
const DATABASES: usize = 4;

/// The state a copy was taken from: the publication epoch and the committed sequence.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Version {
    pub(super) epoch: u64,
    pub(super) sequence: u64,
}

struct Slot {
    page: PageRef,
    /// The copy's height in the tree, 0 for a leaf.
    level: u16,
    node: Arc<Node>,
}

struct Local<T> {
    owner: Weak<T>,
    version: Version,
    slots: Box<[Option<Slot>]>,
    /// Per slot, the last page that missed there without being copied.
    seen: Box<[Option<PageRef>]>,
}

impl<T> Local<T> {
    fn index(&self, page: PageRef) -> usize {
        page.id().get() as usize & (self.slots.len() - 1)
    }
}

/// One thread's copies, for every database it read recently. Generic so the tests can use a
/// stand-in owner; the database uses `ReadState`.
pub(super) struct ReaderCache<T> {
    locals: Vec<Local<T>>,
}

impl<T> Default for ReaderCache<T> {
    fn default() -> Self {
        Self { locals: Vec::new() }
    }
}

impl<T> ReaderCache<T> {
    fn position(&self, owner: &Arc<T>) -> Option<usize> {
        self.locals
            .iter()
            .position(|local| std::ptr::eq(local.owner.as_ptr(), Arc::as_ptr(owner)))
    }

    /// The copy of `page` taken at `version`, if this thread has one.
    pub(super) fn get(&self, owner: &Arc<T>, version: Version, page: PageRef) -> Option<Arc<Node>> {
        let local = &self.locals[self.position(owner)?];
        if local.version != version {
            return None;
        }
        match &local.slots[local.index(page)] {
            Some(slot) if slot.page == page => Some(Arc::clone(&slot.node)),
            _ => None,
        }
    }

    /// Keeps a private copy of `node`, which is `page` as committed at `version`. A different
    /// version replaces every copy this thread had for the database. `capacity` is rounded
    /// down to a power of two; zero keeps nothing.
    pub(super) fn insert(
        &mut self,
        owner: &Arc<T>,
        version: Version,
        capacity: usize,
        page: PageRef,
        node: &Node,
        second_touch: bool,
    ) {
        let slots = match capacity {
            0 => return,
            n => 1 << n.ilog2(),
        };
        // Free copies of databases that are gone, so they do not outlive them for long.
        self.locals.retain(|local| local.owner.strong_count() > 0);
        let index = match self.position(owner) {
            Some(index) => index,
            None => {
                if self.locals.len() == DATABASES {
                    self.locals.remove(0);
                }
                self.locals.push(Local {
                    owner: Arc::downgrade(owner),
                    version,
                    slots: (0..slots).map(|_| None).collect(),
                    seen: vec![None; slots].into_boxed_slice(),
                });
                self.locals.len() - 1
            }
        };
        let local = &mut self.locals[index];
        if local.version != version || local.slots.len() != slots {
            local.version = version;
            local.slots = (0..slots).map(|_| None).collect();
            local.seen = vec![None; slots].into_boxed_slice();
        }
        let slot = local.index(page);
        let level = node.level();
        let held = local.slots[slot]
            .as_ref()
            .map(|held| (held.page, held.level));
        if held.is_some_and(|(held, _)| held == page) {
            return;
        }
        // A large tree has more interior nodes than there are slots, and copying each one as
        // it passes cost a page copy on most lookups for few hits. So a copy is displaced only
        // by a node higher in the tree (the root by nothing), and a leaf, copied on its second
        // miss in a row at the slot, displaces only another leaf. Copies of interior nodes
        // stay until the next commit replaces them all.
        if let Some((_, held)) = held
            && (held > level || (held == level && level > 0))
        {
            return;
        }
        if second_touch && local.seen[slot] != Some(page) {
            local.seen[slot] = Some(page);
            return;
        }
        local.slots[slot] = Some(Slot {
            page,
            level,
            // A copy of its own, so this thread's hits never touch the shared node's count.
            node: Arc::new(node.clone()),
        });
    }

    /// Copies held for `owner` by this thread.
    #[cfg(test)]
    pub(super) fn len(&self, owner: &Arc<T>) -> usize {
        self.position(owner)
            .map_or(0, |index| self.locals[index].slots.iter().flatten().count())
    }

    #[cfg(test)]
    pub(super) fn databases(&self) -> usize {
        self.locals.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{btree::BTree, pager::MemoryPager};
    use pindb_types::{PageGeneration, PageId};

    fn node() -> Node {
        let mut pager = MemoryPager::new(8).unwrap();
        let tree = BTree::create(&mut pager).unwrap();
        crate::btree::read_node(&pager, tree.root()).unwrap()
    }

    fn page(id: u64, generation: u64) -> PageRef {
        PageRef::from_parts(
            PageId::new(id).unwrap(),
            PageGeneration::new(generation).unwrap(),
        )
    }

    const V1: Version = Version {
        epoch: 1,
        sequence: 10,
    };
    const V2: Version = Version {
        epoch: 2,
        sequence: 11,
    };

    #[test]
    fn copies_are_per_version_page_and_generation() {
        let owner = Arc::new(());
        let mut cache = ReaderCache::default();
        assert!(cache.get(&owner, V1, page(3, 1)).is_none());
        cache.insert(&owner, V1, 16, page(3, 1), &node(), false);
        assert!(cache.get(&owner, V1, page(3, 1)).is_some());
        // Another generation of the slot, or another version of the database, is a miss.
        assert!(cache.get(&owner, V1, page(3, 2)).is_none());
        assert!(cache.get(&owner, V2, page(3, 1)).is_none());
        // A new version drops every older copy.
        cache.insert(&owner, V2, 16, page(4, 1), &node(), false);
        assert!(cache.get(&owner, V2, page(3, 1)).is_none());
        assert_eq!(cache.len(&owner), 1);
        // A copy is private: holding it does not share the inserted node's count.
        let held = cache.get(&owner, V2, page(4, 1)).unwrap();
        assert_eq!(Arc::strong_count(&held), 2);
    }

    #[test]
    fn a_second_touch_page_is_copied_on_its_second_miss() {
        let owner = Arc::new(());
        let mut cache = ReaderCache::default();
        cache.insert(&owner, V1, 16, page(5, 1), &node(), true);
        assert!(cache.get(&owner, V1, page(5, 1)).is_none());
        // Another page missing in the same slot in between resets the count.
        cache.insert(&owner, V1, 16, page(21, 1), &node(), true);
        cache.insert(&owner, V1, 16, page(5, 1), &node(), true);
        assert!(cache.get(&owner, V1, page(5, 1)).is_none());
        cache.insert(&owner, V1, 16, page(5, 1), &node(), true);
        assert!(cache.get(&owner, V1, page(5, 1)).is_some());
    }

    /// A node of the given height.
    fn node_at(level: u16) -> Node {
        let mut node = node();
        node.set_level_for_tests(level);
        node
    }

    #[test]
    fn a_slot_keeps_its_copy_unless_a_higher_node_misses_there() {
        let owner = Arc::new(());
        let mut cache = ReaderCache::default();
        // 16 slots: pages 2, 18, 34 and 50 share a slot.
        cache.insert(&owner, V1, 16, page(2, 1), &node_at(1), false);
        // Another interior node of the same height does not displace it, however often it
        // misses, and neither does a leaf.
        for _ in 0..3 {
            cache.insert(&owner, V1, 16, page(18, 1), &node_at(1), false);
            cache.insert(&owner, V1, 16, page(34, 1), &node_at(0), true);
        }
        assert!(cache.get(&owner, V1, page(2, 1)).is_some());
        assert!(cache.get(&owner, V1, page(18, 1)).is_none());
        assert!(cache.get(&owner, V1, page(34, 1)).is_none());
        // A higher node does, at once.
        cache.insert(&owner, V1, 16, page(50, 1), &node_at(2), false);
        assert!(cache.get(&owner, V1, page(50, 1)).is_some());
        assert!(cache.get(&owner, V1, page(2, 1)).is_none());
        // A new version starts over with empty slots.
        cache.insert(&owner, V2, 16, page(18, 1), &node_at(1), false);
        assert!(cache.get(&owner, V2, page(18, 1)).is_some());
    }

    #[test]
    fn a_leaf_displaces_a_leaf_on_its_second_miss() {
        let owner = Arc::new(());
        let mut cache = ReaderCache::default();
        cache.insert(&owner, V1, 16, page(3, 1), &node_at(0), true);
        cache.insert(&owner, V1, 16, page(3, 1), &node_at(0), true);
        assert!(cache.get(&owner, V1, page(3, 1)).is_some());
        cache.insert(&owner, V1, 16, page(19, 1), &node_at(0), true);
        assert!(cache.get(&owner, V1, page(3, 1)).is_some());
        cache.insert(&owner, V1, 16, page(19, 1), &node_at(0), true);
        assert!(cache.get(&owner, V1, page(19, 1)).is_some());
        assert!(cache.get(&owner, V1, page(3, 1)).is_none());
    }

    #[test]
    fn capacity_bounds_copies_and_zero_disables() {
        let owner = Arc::new(());
        let mut cache = ReaderCache::default();
        for id in 1..=100 {
            cache.insert(&owner, V1, 20, page(id, 1), &node(), false);
        }
        // Rounded down to 16 direct-mapped slots.
        assert_eq!(cache.len(&owner), 16);
        let other = Arc::new(());
        cache.insert(&other, V1, 0, page(1, 1), &node(), false);
        assert_eq!(cache.len(&other), 0);
        assert!(cache.get(&other, V1, page(1, 1)).is_none());
    }

    #[test]
    fn dropped_databases_are_freed_and_few_are_kept() {
        let mut cache = ReaderCache::default();
        let owners: Vec<_> = (0..6).map(|_| Arc::new(())).collect();
        for owner in &owners {
            cache.insert(owner, V1, 4, page(1, 1), &node(), false);
        }
        assert_eq!(cache.databases(), DATABASES);
        assert!(cache.get(&owners[0], V1, page(1, 1)).is_none());
        assert!(cache.get(&owners[5], V1, page(1, 1)).is_some());
        drop(owners);
        let fresh = Arc::new(());
        cache.insert(&fresh, V1, 4, page(1, 1), &node(), false);
        assert_eq!(cache.databases(), 1);
    }
}
