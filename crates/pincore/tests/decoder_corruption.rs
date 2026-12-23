// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Regression smoke for the decoders: every valid seed must be accepted, and a
//! fixed-seed set of mutations must never panic or break a round trip.
//!
//! Run with `cargo test -p pincore --features fuzzing --test decoder_corruption`.

#![cfg(feature = "fuzzing")]

use pincore::fuzzing::{self, Rng, TARGETS};

const MUTATIONS: usize = 2_000;
const MAX_LEN: usize = 16 * 1024;
const SEED: u64 = 0x5eed_c0de_0001;

fn exercise(name: &str, target: fn(&[u8])) {
    let seeds = fuzzing::seeds(name);
    assert!(!seeds.is_empty(), "{name} has no seeds");
    for seed in &seeds {
        assert_eq!(
            fuzzing::accepts(name, seed),
            Some(true),
            "{name}: a {}-byte seed is rejected by its decoder",
            seed.len()
        );
        target(seed);
    }
    let mut rng = Rng::new(SEED);
    for _ in 0..MUTATIONS {
        let mut input = seeds[rng.below(seeds.len())].clone();
        fuzzing::mutate(&mut rng, &mut input, &seeds, MAX_LEN);
        target(&input);
    }
}

macro_rules! corruption_tests {
    ($($test:ident),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                exercise(stringify!($test), fuzzing::$test);
            }
        )*
    };
}

corruption_tests!(
    page,
    slotted,
    btree_node,
    row,
    value,
    primary_key,
    compact_key,
    row_v3,
    catalog_table,
    wal_batch,
    wal_compact,
    wal_v2,
    wal_file,
    wal_reuse,
    clean_close,
);

#[test]
fn target_table_is_complete_and_named_uniquely() {
    let mut names: Vec<&str> = TARGETS.iter().map(|(name, _)| *name).collect();
    assert_eq!(names.len(), 15);
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 15, "duplicate target names");
    for (name, _) in TARGETS {
        assert!(
            fuzzing::accepts(name, &[]).is_some(),
            "{name} is not dispatchable"
        );
    }
    assert_eq!(fuzzing::accepts("no_such_target", &[]), None);
}
