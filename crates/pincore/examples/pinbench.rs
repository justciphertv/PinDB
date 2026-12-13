// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! PinBench storage read baseline. The timed paths use the normal B+ tree API.

use std::{
    env,
    error::Error,
    ffi::OsStr,
    hint::black_box,
    ops::Bound::{Excluded, Included, Unbounded},
    time::Instant,
};

use pincore::{btree::BTree, pager::MemoryPager};
use pindb_types::Result;

const SEED: u64 = 91_731;
const VALUE_BYTES: usize = 64;
const SCAN_ROWS: u32 = 32;

#[derive(Clone, Copy)]
struct Config {
    rows: u32,
    lookups: usize,
    scans: usize,
    trials: usize,
}

const BASELINE: Config = Config {
    rows: 16_384,
    lookups: 20_000,
    scans: 2_000,
    trials: 7,
};

const SMOKE: Config = Config {
    rows: 128,
    lookups: 64,
    scans: 16,
    trials: 1,
};

type Key = [u8; 4];

struct Workload {
    lookups: Vec<Key>,
    scans: Vec<(Key, Key)>,
}

fn workload(config: Config) -> Workload {
    let mut seed = SEED;
    // Use a fixed generator so the sequence is independent of Rust's stdlib.
    let mut draw = |limit: u32| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((seed >> 32) as u32) % limit
    };

    // Even keys exist. An adjacent odd key is a guaranteed miss.
    let lookups = (0..config.lookups)
        .map(|index| (draw(config.rows) * 2 + (index % 2) as u32).to_be_bytes())
        .collect();
    let scans = (0..config.scans)
        .map(|_| {
            let start = draw(config.rows - SCAN_ROWS + 1);
            (
                (start * 2).to_be_bytes(),
                ((start + SCAN_ROWS) * 2).to_be_bytes(),
            )
        })
        .collect();
    Workload { lookups, scans }
}

fn value_for(key: Key) -> [u8; VALUE_BYTES] {
    let mut value = [0x5a; VALUE_BYTES];
    value[..key.len()].copy_from_slice(&key);
    value
}

fn build_tree(rows: u32) -> Result<(BTree, MemoryPager)> {
    let mut pager = MemoryPager::new(rows as usize)?;
    let tree = BTree::create(&mut pager)?;
    for row in 0..rows {
        let key = (row * 2).to_be_bytes();
        tree.insert(&mut pager, &key, &value_for(key))?;
    }

    // Verify the complete fixture outside the timed runs.
    assert_eq!(tree.validate(&pager)?.entries, rows as usize);
    let mut entries = tree.range(&pager, Unbounded, Unbounded)?;
    for row in 0..rows {
        let key = (row * 2).to_be_bytes();
        let (found_key, value) = entries.next().expect("fixture entry")?;
        assert_eq!(found_key, key);
        assert_eq!(value, value_for(key));
    }
    assert!(entries.next().is_none());
    Ok((tree, pager))
}

struct Trial {
    elapsed_ns: u128,
    latencies: Vec<u128>,
}

fn time_trial<Q>(queries: &[Q], mut operation: impl FnMut(&Q) -> Result<()>) -> Result<Trial> {
    let mut latencies = Vec::with_capacity(queries.len());
    let trial_start = Instant::now();
    for query in queries {
        let start = Instant::now();
        operation(query)?;
        latencies.push(start.elapsed().as_nanos());
    }
    let elapsed_ns = trial_start.elapsed().as_nanos();
    latencies.sort_unstable();
    Ok(Trial {
        elapsed_ns,
        latencies,
    })
}

fn percentile(sorted: &[u128], percent: usize) -> u128 {
    let rank = (sorted.len() * percent).div_ceil(100);
    sorted[rank - 1]
}

fn print_trial(name: &str, trial: usize, rows: u32, sample: &Trial) {
    let latencies = &sample.latencies;
    println!(
        "memory,{name},{trial},{SEED},{rows},{VALUE_BYTES},{},{},{},{},{},{}",
        latencies.len(),
        sample.elapsed_ns,
        percentile(latencies, 50),
        percentile(latencies, 95),
        percentile(latencies, 99),
        latencies[latencies.len() - 1],
    );
}

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let config = match (args.next().as_deref(), args.next()) {
        (None, None) => BASELINE,
        (Some(flag), None) if flag == OsStr::new("--smoke") => SMOKE,
        _ => return Err("usage: pinbench [--smoke]".into()),
    };

    let (tree, pager) = build_tree(config.rows)?;
    let queries = workload(config);
    let lookup = |key: &Key| -> Result<()> {
        black_box(tree.get(&pager, black_box(key))?);
        Ok(())
    };
    let scan = |(start, end): &(Key, Key)| -> Result<()> {
        for entry in tree.range(&pager, Included(black_box(start)), Excluded(black_box(end)))? {
            black_box(entry?);
        }
        Ok(())
    };

    // Warm both read paths and the fixture before recording the first trial.
    for key in &queries.lookups {
        lookup(key)?;
    }
    for bounds in &queries.scans {
        scan(bounds)?;
    }
    println!(
        "backend,workload,trial,seed,rows,value_bytes,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,max_ns"
    );
    for trial in 1..=config.trials {
        let points = time_trial(&queries.lookups, lookup)?;
        print_trial("point_mixed", trial, config.rows, &points);
        let ranges = time_trial(&queries.scans, scan)?;
        print_trial("range_32", trial, config.rows, &ranges);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_workload_has_half_misses_and_fixed_width_scans() {
        let queries = workload(SMOKE);
        let same_seed = workload(SMOKE);
        assert_eq!(queries.lookups, same_seed.lookups);
        assert_eq!(queries.scans, same_seed.scans);
        assert_eq!(queries.lookups.len(), SMOKE.lookups);
        assert_eq!(queries.scans.len(), SMOKE.scans);
        for (index, key) in queries
            .lookups
            .into_iter()
            .map(u32::from_be_bytes)
            .enumerate()
        {
            assert_eq!(key % 2, (index % 2) as u32);
            assert!(key / 2 < SMOKE.rows);
        }
        for (start, end) in queries.scans {
            let start = u32::from_be_bytes(start);
            let end = u32::from_be_bytes(end);
            assert_eq!(start % 2, 0);
            assert_eq!(end - start, SCAN_ROWS * 2);
            assert!(end <= SMOKE.rows * 2);
        }
    }

    #[test]
    fn percentile_uses_nearest_rank() {
        let samples: Vec<_> = (1..=100).collect();
        assert_eq!(percentile(&samples, 50), 50);
        assert_eq!(percentile(&samples, 95), 95);
        assert_eq!(percentile(&samples, 99), 99);
        assert_eq!(percentile(&[7], 99), 7);
    }
}
