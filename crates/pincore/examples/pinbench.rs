// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! PinBench storage baseline over the normal B+ tree and WAL-backed tree APIs.

use std::{
    env,
    error::Error,
    fs,
    hint::black_box,
    io,
    ops::Bound::{Excluded, Included, Unbounded},
    path::PathBuf,
    process,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::{BTree, Entry},
    pager::MemoryPager,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_tree::{WalMutation, WalTree, WalTreeError},
};
use pindb_types::Result;

const SEED: u64 = 91_731;
const VALUE_BYTES: usize = 64;
const SCAN_ROWS: u32 = 32;

#[derive(Clone, Copy)]
struct Config {
    rows: u32,
    lookups: usize,
    scans: usize,
    updates: usize,
    trials: usize,
}

const BASELINE: Config = Config {
    rows: 16_384,
    lookups: 20_000,
    scans: 2_000,
    updates: 100,
    trials: 7,
};

const SMOKE: Config = Config {
    rows: 128,
    lookups: 64,
    scans: 16,
    updates: 4,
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
    verify_fixture(rows, tree.range(&pager, Unbounded, Unbounded)?)?;
    Ok((tree, pager))
}

fn verify_fixture<E>(
    rows: u32,
    mut entries: impl Iterator<Item = std::result::Result<Entry, E>>,
) -> std::result::Result<(), E> {
    for row in 0..rows {
        let key = (row * 2).to_be_bytes();
        let (found_key, value) = entries.next().expect("fixture entry")?;
        assert_eq!(found_key, key);
        assert_eq!(value, value_for(key));
    }
    assert!(entries.next().is_none());
    Ok(())
}

struct Trial {
    elapsed_ns: u128,
    latencies: Vec<u128>,
}

fn time_trial<Q, E>(
    queries: &[Q],
    mut operation: impl FnMut(&Q) -> std::result::Result<(), E>,
) -> std::result::Result<Trial, E> {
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

fn print_trial(backend: &str, name: &str, trial: usize, rows: u32, sample: &Trial) {
    let latencies = &sample.latencies;
    println!(
        "{backend},{name},{trial},{SEED},{rows},{VALUE_BYTES},{},{},{},{},{},{}",
        latencies.len(),
        sample.elapsed_ns,
        percentile(latencies, 50),
        percentile(latencies, 95),
        percentile(latencies, 99),
        latencies[latencies.len() - 1],
    );
}

fn run_reads<E>(
    backend: &str,
    config: Config,
    queries: &Workload,
    mut lookup: impl FnMut(&Key) -> std::result::Result<(), E>,
    mut scan: impl FnMut(&(Key, Key)) -> std::result::Result<(), E>,
) -> std::result::Result<(), E> {
    // Warm both read paths and the fixture before recording the first trial.
    for key in &queries.lookups {
        lookup(key)?;
    }
    for bounds in &queries.scans {
        scan(bounds)?;
    }
    for trial in 1..=config.trials {
        let points = time_trial(&queries.lookups, &mut lookup)?;
        print_trial(backend, "point_mixed", trial, config.rows, &points);
        let ranges = time_trial(&queries.scans, &mut scan)?;
        print_trial(backend, "range_32", trial, config.rows, &ranges);
    }
    Ok(())
}

fn run_memory(config: Config, queries: &Workload) -> Result<()> {
    let (tree, pager) = build_tree(config.rows)?;
    run_reads(
        "memory",
        config,
        queries,
        |key| {
            black_box(tree.get(&pager, black_box(key))?);
            Ok(())
        },
        |(start, end)| {
            for entry in tree.range(&pager, Included(black_box(start)), Excluded(black_box(end)))? {
                black_box(entry?);
            }
            Ok(())
        },
    )
}

struct ScratchDatabase {
    directory: PathBuf,
    tree: PathBuf,
    wal: PathBuf,
    start: WalStart,
}

impl ScratchDatabase {
    fn new() -> io::Result<Self> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let pid = process::id();
        let directory = env::temp_dir().join(format!("pinbench-{pid}-{nonce}"));
        let database_id = (nonce ^ (u128::from(pid) << 96)).to_le_bytes();
        fs::create_dir(&directory)?;
        Ok(Self {
            tree: directory.join("tree"),
            wal: directory.join("wal"),
            start: WalStart {
                identity: WalIdentity {
                    database_id,
                    epoch: 1,
                },
                position: WalPosition {
                    first_lsn: 1,
                    commit_sequence: 1,
                },
            },
            directory,
        })
    }
}

impl Drop for ScratchDatabase {
    fn drop(&mut self) {
        // The directory was created exclusively for this run. Remove only
        // the known database files after the tree has released their locks.
        for file in ["tree", "wal", "wal.boundary", "wal.alternate"] {
            let _ = fs::remove_file(self.directory.join(file));
        }
        let _ = fs::remove_dir(&self.directory);
    }
}

fn update_keys(config: Config) -> Vec<Key> {
    // Spread replacements evenly across the existing rows without repeats.
    (0..config.updates)
        .map(|index| {
            let row = index * config.rows as usize / config.updates;
            (row as u32 * 2).to_be_bytes()
        })
        .collect()
}

fn update_value(trial: usize, key: Key) -> [u8; VALUE_BYTES] {
    let mut value = value_for(key);
    value[VALUE_BYTES - 1] = trial as u8;
    value
}

fn run_wal(config: Config, queries: &Workload) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let capacity = config.rows as usize;
    let mut tree = WalTree::create(&files.tree, &files.wal, capacity, files.start)?;
    let mut next_id = 1;
    // Seed in bounded batches to avoid timing setup syncs and limit each
    // batch's page images. Rotate once so no setup records remain active.
    for first in (0..config.rows).step_by(256) {
        let rows: Vec<_> = (first..(first + 256).min(config.rows))
            .map(|row| {
                let key = (row * 2).to_be_bytes();
                (key, value_for(key))
            })
            .collect();
        let mutations: Vec<_> = rows
            .iter()
            .map(|(key, value)| WalMutation::Insert { key, value })
            .collect();
        tree.write_batch(next_id, &mutations)?;
        next_id += 1;
    }
    assert_eq!(tree.validate()?.entries, capacity);
    verify_fixture(config.rows, tree.range(Unbounded, Unbounded)?)?;
    tree.rotate_wal()?.expect("seed commits");

    run_reads::<WalTreeError>(
        "wal",
        config,
        queries,
        |key| {
            black_box(tree.get(black_box(key))?);
            Ok(())
        },
        |(start, end)| {
            for entry in tree.range(Included(black_box(start)), Excluded(black_box(end)))? {
                black_box(entry?);
            }
            Ok(())
        },
    )?;

    let keys = update_keys(config);
    for trial in 1..=config.trials {
        let updates: Vec<_> = keys
            .iter()
            .map(|&key| (key, update_value(trial, key)))
            .collect();
        let results = time_trial(
            &updates,
            |(key, value)| -> std::result::Result<(), WalTreeError> {
                black_box(tree.insert(next_id, black_box(key), black_box(value))?);
                next_id += 1;
                Ok(())
            },
        )?;

        // Reopen before checkpointing to validate the recovered values and
        // check that each timed operation produced one real WAL commit.
        drop(tree);
        tree = WalTree::open(&files.tree, &files.wal, capacity, files.start)?;
        for (key, value) in &updates {
            assert_eq!(tree.get(key)?.as_deref(), Some(value.as_slice()));
        }
        let checkpoint = tree.checkpoint()?.expect("timed commits");
        assert_eq!(checkpoint.commit_sequence, next_id - 1);
        tree.rotate_wal()?.expect("timed commits");
        print_trial("wal", "update_sync", trial, config.rows, &results);
    }
    Ok(())
}

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let mut smoke = false;
    let mut wal = false;
    for flag in env::args_os().skip(1) {
        match flag.to_str() {
            Some("--smoke") if !smoke => smoke = true,
            Some("--wal") if !wal => wal = true,
            _ => return Err("usage: pinbench [--smoke] [--wal]".into()),
        }
    }
    let config = if smoke { SMOKE } else { BASELINE };
    let queries = workload(config);
    println!(
        "backend,workload,trial,seed,rows,value_bytes,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,max_ns"
    );
    if wal {
        run_wal(config, &queries)?;
    } else {
        run_memory(config, &queries)?;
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
    fn write_workload_updates_distinct_existing_keys() {
        let keys = update_keys(BASELINE);
        assert_eq!(keys.len(), BASELINE.updates);
        let keys: Vec<_> = keys.into_iter().map(u32::from_be_bytes).collect();
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            keys.iter()
                .all(|key| key % 2 == 0 && key / 2 < BASELINE.rows)
        );
        assert_ne!(
            update_value(1, 0u32.to_be_bytes()),
            update_value(2, 0u32.to_be_bytes())
        );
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
