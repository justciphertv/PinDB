// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Compares the B+ tree with `std::collections::BTreeMap` over deterministic
//! randomized operation sequences.

use std::{
    collections::BTreeMap,
    ops::Bound::{self, Excluded, Included, Unbounded},
};

use pincore::{
    btree::{BTree, Entry, MAX_KEY_SIZE, MAX_VALUE_SIZE},
    pager::MemoryPager,
};

/// SplitMix64: a tiny deterministic generator so the tests need no crates.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap();
        usize::try_from(self.next_u64() % bound).unwrap()
    }
}

type Model = BTreeMap<Vec<u8>, Vec<u8>>;

const KEY_SPACE: usize = 700;
const VALIDATE_EVERY: usize = 10;

/// Keys are a function of their index so that operations revisit them. Lengths
/// vary widely, including the empty key and maximum-size keys.
fn key_for(index: usize) -> Vec<u8> {
    if index == 0 {
        return Vec::new();
    }
    let mut key = format!("{:03x}", index * 37 % 4096).into_bytes();
    let extra = match index % 11 {
        0 => MAX_KEY_SIZE - key.len(),
        1 | 2 => 100 + index % 300,
        _ => index % 24,
    };
    key.extend((0..extra).map(|offset| b'a' + u8::try_from((index + offset) % 26).unwrap()));
    key
}

fn value_for(rng: &mut Rng, step: usize) -> Vec<u8> {
    let length = match rng.below(20) {
        0 => MAX_VALUE_SIZE,
        1..=3 => rng.below(MAX_VALUE_SIZE + 1),
        _ => rng.below(200),
    };
    let fill = u8::try_from(step % 256).unwrap();
    vec![fill; length]
}

fn random_bound<'key>(rng: &mut Rng, key: &'key [u8]) -> Bound<&'key [u8]> {
    match rng.below(5) {
        0 => Unbounded,
        1 | 2 => Included(key),
        _ => Excluded(key),
    }
}

fn expected_range(model: &Model, lower: Bound<&[u8]>, upper: Bound<&[u8]>) -> Vec<Entry> {
    // `BTreeMap::range` panics on inverted bounds; the tree yields nothing.
    let empty = match (lower, upper) {
        (Included(low), Included(high)) => low > high,
        (Included(low) | Excluded(low), Included(high) | Excluded(high)) => low >= high,
        _ => false,
    };
    if empty {
        return Vec::new();
    }
    model
        .range::<[u8], _>((lower, upper))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn scan(tree: BTree, pager: &MemoryPager, lower: Bound<&[u8]>, upper: Bound<&[u8]>) -> Vec<Entry> {
    tree.range(pager, lower, upper)
        .unwrap()
        .collect::<pindb_types::Result<_>>()
        .unwrap()
}

/// Runs the structural validator and returns the tree height.
fn check_structure(tree: BTree, pager: &MemoryPager, model: &Model, context: &str) -> usize {
    let stats = tree
        .validate(pager)
        .unwrap_or_else(|error| panic!("{context}: {error}"));
    assert_eq!(stats.entries, model.len(), "{context}");
    assert_eq!(
        stats.leaf_pages + stats.interior_pages,
        pager.allocated_pages(),
        "{context}: all live pages must be reachable"
    );
    stats.height
}

fn run_model(seed: u64, steps: usize) {
    let mut rng = Rng(seed);
    let mut pager = MemoryPager::new(4096).unwrap();
    let tree = BTree::create(&mut pager).unwrap();
    let mut model = Model::new();
    let mut max_height = 0;

    for step in 0..steps {
        let context = format!("seed {seed:#x} step {step}");
        let pages_before = pager.allocated_pages();
        let key = key_for(rng.below(KEY_SPACE));
        match rng.below(100) {
            0..=44 => {
                let value = value_for(&mut rng, step);
                let previous = tree.insert(&mut pager, &key, &value).unwrap();
                assert_eq!(previous, model.insert(key, value), "{context}");
            }
            45..=69 => {
                let previous = tree.delete(&mut pager, &key).unwrap();
                assert_eq!(previous, model.remove(&key), "{context}");
            }
            70..=84 => {
                assert_eq!(
                    tree.get(&pager, &key).unwrap().as_ref(),
                    model.get(&key),
                    "{context}"
                );
            }
            _ => {
                let other = key_for(rng.below(KEY_SPACE));
                let lower = random_bound(&mut rng, &key);
                let upper = random_bound(&mut rng, &other);
                assert_eq!(
                    scan(tree, &pager, lower, upper),
                    expected_range(&model, lower, upper),
                    "{context}"
                );
            }
        }
        // Validate after every page count change, and periodically otherwise; validating
        // after every operation is equivalent but slow in debug builds.
        if pager.allocated_pages() != pages_before || step % VALIDATE_EVERY == 0 {
            max_height = max_height.max(check_structure(tree, &pager, &model, &context));
        }
        if step % 250 == 0 {
            assert_eq!(
                scan(tree, &pager, Unbounded, Unbounded),
                expected_range(&model, Unbounded, Unbounded)
            );
        }
    }
    assert_eq!(
        scan(tree, &pager, Unbounded, Unbounded),
        expected_range(&model, Unbounded, Unbounded)
    );
    assert!(
        max_height >= 2,
        "seed {seed:#x} only reached height {max_height}"
    );
}

#[test]
fn random_operations_match_btreemap_seed_1() {
    run_model(1, 3000);
}

#[test]
fn random_operations_match_btreemap_seed_2() {
    run_model(0xdead_beef, 3000);
}

#[test]
fn random_operations_match_btreemap_seed_3() {
    run_model(0x5eed_cafe, 3000);
}

#[test]
fn ascending_and_descending_loads_then_full_deletion() {
    let mut pager = MemoryPager::new(1024).unwrap();
    let tree = BTree::create(&mut pager).unwrap();
    let mut model = Model::new();
    let value = vec![b'v'; 120];
    let key = |index: usize| format!("{index:08}").into_bytes();
    for index in (0..2000).chain((2000..4000).rev()) {
        tree.insert(&mut pager, &key(index), &value).unwrap();
        model.insert(key(index), value.clone());
    }
    check_structure(tree, &pager, &model, "after load");
    assert_eq!(
        scan(tree, &pager, Unbounded, Unbounded),
        expected_range(&model, Unbounded, Unbounded)
    );
    for index in (0..4000)
        .step_by(3)
        .chain((0..4000).filter(|index| index % 3 != 0))
    {
        assert_eq!(
            tree.delete(&mut pager, &key(index)).unwrap(),
            model.remove(&key(index))
        );
    }
    check_structure(tree, &pager, &model, "after deletion");
    assert!(scan(tree, &pager, Unbounded, Unbounded).is_empty());
    assert_eq!(tree.get(&pager, &key(17)).unwrap(), None);
}

#[test]
fn repeated_deep_deletion_reclaims_pages_under_a_fixed_budget() {
    let capacity = 160;
    let mut pager = MemoryPager::new(capacity).unwrap();
    let tree = BTree::create(&mut pager).unwrap();
    let root = tree.root();
    let mut model = Model::new();
    let value = vec![7; MAX_VALUE_SIZE];
    let key = |index: u16| {
        let mut key = vec![
            0;
            if index.is_multiple_of(8) {
                20
            } else {
                MAX_KEY_SIZE
            }
        ];
        key[..2].copy_from_slice(&index.to_be_bytes());
        key
    };

    for cycle in 0..3 {
        for index in 0..120 {
            let index = (index * 47 + cycle * 23) % 120;
            let key = key(index);
            assert_eq!(
                tree.insert(&mut pager, &key, &value).unwrap(),
                model.insert(key, value.clone())
            );
        }
        assert!(check_structure(tree, &pager, &model, "after refill") >= 3);
        assert_eq!(
            scan(tree, &pager, Unbounded, Unbounded),
            expected_range(&model, Unbounded, Unbounded)
        );
        let full_pages = pager.allocated_pages();
        assert!(full_pages * 3 > capacity);

        for index in 0..120 {
            let index = (index * 73 + cycle * 17) % 120;
            let key = key(index);
            let pages_before = pager.allocated_pages();
            assert_eq!(tree.delete(&mut pager, &key).unwrap(), model.remove(&key));
            if pager.allocated_pages() != pages_before || index.is_multiple_of(11) {
                check_structure(tree, &pager, &model, "during deletion");
            }
            if model.len() == 30 {
                assert!(pager.allocated_pages() < full_pages);
                assert_eq!(
                    scan(tree, &pager, Included(&key), Unbounded),
                    expected_range(&model, Included(&key), Unbounded)
                );
            }
        }

        assert_eq!(tree.root(), root);
        assert_eq!(check_structure(tree, &pager, &model, "after drain"), 1);
        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(pager.free_pages(), capacity - 1);
        assert!(scan(tree, &pager, Unbounded, Unbounded).is_empty());
    }
}
