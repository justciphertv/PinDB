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
    sync::Barrier,
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::{BTree, Entry},
    pager::MemoryPager,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_queue::{WalCommitQueue, WalCommitQueueError, WalOwnedMutation},
    wal_tree::{MAX_GROUP_COMMITS, WalCommitSyncTimings, WalMutation, WalTree, WalTreeError},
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
    batch_size: usize,
    trials: usize,
}

const BASELINE: Config = Config {
    rows: 16_384,
    lookups: 20_000,
    scans: 2_000,
    updates: 100,
    batch_size: 10,
    trials: 7,
};

const SMOKE: Config = Config {
    rows: 128,
    lookups: 64,
    scans: 16,
    updates: 4,
    batch_size: 2,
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
    slowest_index: usize,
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
    Ok(finish_trial(trial_start.elapsed().as_nanos(), latencies))
}

fn finish_trial(elapsed_ns: u128, mut latencies: Vec<u128>) -> Trial {
    let (slowest_index, _) = latencies
        .iter()
        .enumerate()
        .max_by_key(|(_, latency)| *latency)
        .expect("nonempty workload");
    latencies.sort_unstable();
    Trial {
        elapsed_ns,
        slowest_index,
        latencies,
    }
}

fn percentile(sorted: &[u128], percent: usize) -> u128 {
    let rank = (sorted.len() * percent).div_ceil(100);
    sorted[rank - 1]
}

struct WriteSample {
    keys: usize,
    keys_per_commit: usize,
    sync_total_ns: [u128; 3],
    slowest_sync_ns: [u128; 3],
}

fn sync_nanos(sample: &WalCommitSyncTimings) -> [u128; 3] {
    [
        sample.wal.expect("WAL sync").as_nanos(),
        sample.journal.expect("journal sync").as_nanos(),
        sample.tree.unwrap_or_default().as_nanos(),
    ]
}

fn print_trial(
    backend: &str,
    name: &str,
    trial: usize,
    rows: u32,
    sample: &Trial,
    writes: Option<WriteSample>,
) {
    let latencies = &sample.latencies;
    print!(
        "{backend},{name},{trial},{SEED},{rows},{VALUE_BYTES},{},{},{},{},{},{}",
        latencies.len(),
        sample.elapsed_ns,
        percentile(latencies, 50),
        percentile(latencies, 95),
        percentile(latencies, 99),
        latencies[latencies.len() - 1],
    );
    if let Some(writes) = writes {
        let [wal, journal, tree] = writes.sync_total_ns;
        let [slow_wal, slow_journal, slow_tree] = writes.slowest_sync_ns;
        println!(
            ",{},{},{wal},{journal},{tree},{slow_wal},{slow_journal},{slow_tree}",
            writes.keys, writes.keys_per_commit,
        );
    } else {
        println!(",,,,,,,,");
    }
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
        print_trial(backend, "point_mixed", trial, config.rows, &points, None);
        let ranges = time_trial(&queries.scans, &mut scan)?;
        print_trial(backend, "range_32", trial, config.rows, &ranges, None);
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

fn seed_wal(
    files: &ScratchDatabase,
    rows: u32,
) -> std::result::Result<(WalTree, u64), WalTreeError> {
    let capacity = rows as usize;
    let mut tree = WalTree::create(&files.tree, &files.wal, capacity, files.start)?;
    let mut next_id = 1;
    // Seed in bounded batches to avoid timing setup syncs and limit each
    // batch's page images. Rotate once so no setup records remain active.
    for first in (0..rows).step_by(256) {
        let rows: Vec<_> = (first..(first + 256).min(rows))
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
    verify_fixture(rows, tree.range(Unbounded, Unbounded)?)?;
    tree.rotate_wal()?.expect("seed commits");
    Ok((tree, next_id))
}

fn run_wal(config: Config, queries: &Workload) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let (tree, next_id) = seed_wal(&files, config.rows)?;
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

    run_writes(&files, tree, next_id, config, 1)?;

    let batched_files = ScratchDatabase::new()?;
    let (tree, next_id) = seed_wal(&batched_files, config.rows)?;
    run_writes(&batched_files, tree, next_id, config, config.batch_size)?;
    Ok(())
}

fn run_writes(
    files: &ScratchDatabase,
    mut tree: WalTree,
    mut next_id: u64,
    config: Config,
    batch_size: usize,
) -> std::result::Result<(), WalTreeError> {
    let workload = if batch_size == 1 {
        "update_sync"
    } else {
        "update_batch"
    };
    let keys = update_keys(config);
    for trial in 1..=config.trials {
        let updates: Vec<_> = keys
            .iter()
            .map(|&key| (key, update_value(trial, key)))
            .collect();
        let mutations: Vec<_> = updates
            .iter()
            .map(|(key, value)| WalMutation::Insert { key, value })
            .collect();
        let batches: Vec<_> = mutations.chunks(batch_size).collect();
        let mut syncs = Vec::with_capacity(batches.len());
        let expected_sequence = next_id + batches.len() as u64 - 1;
        let results = time_trial(&batches, |batch| -> std::result::Result<(), WalTreeError> {
            let mut timings = WalCommitSyncTimings::default();
            black_box(tree.write_batch_profiled(next_id, black_box(batch), &mut timings)?);
            syncs.push(timings);
            next_id += 1;
            Ok(())
        })?;

        // Reopen before checkpointing to validate the recovered values and
        // check that each timed operation produced one real WAL commit.
        drop(tree);
        tree = WalTree::open(&files.tree, &files.wal, config.rows as usize, files.start)?;
        for (key, value) in &updates {
            assert_eq!(tree.get(key)?.as_deref(), Some(value.as_slice()));
        }
        let checkpoint = tree.checkpoint()?.expect("timed commits");
        assert_eq!(checkpoint.commit_sequence, expected_sequence);
        tree.rotate_wal()?.expect("timed commits");

        // Keep the three durations from the same slowest commit together.
        // Per-phase percentiles would not necessarily describe that commit.
        let mut sync_total_ns = [0; 3];
        for sync in &syncs {
            for (total, nanos) in sync_total_ns.iter_mut().zip(sync_nanos(sync)) {
                *total += nanos;
            }
        }
        print_trial(
            "wal",
            workload,
            trial,
            config.rows,
            &results,
            Some(WriteSample {
                keys: updates.len(),
                keys_per_commit: batch_size,
                sync_total_ns,
                slowest_sync_ns: sync_nanos(&syncs[results.slowest_index]),
            }),
        );
    }
    Ok(())
}

fn time_concurrent_requests(
    queue: &WalCommitQueue,
    writers: usize,
    requests: Vec<(u64, WalOwnedMutation)>,
) -> std::result::Result<Trial, WalCommitQueueError> {
    let operations = requests.len();
    let per_writer = operations / writers;
    let ready = Barrier::new(writers + 1);
    let mut requests = requests.into_iter();

    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(writers);
        for _ in 0..writers {
            let work: Vec<_> = requests
                .by_ref()
                .take(per_writer)
                .map(|(id, mutation)| (id, vec![mutation]))
                .collect();
            let ready = &ready;
            handles.push(scope.spawn(move || {
                let mut latencies = Vec::with_capacity(work.len());
                ready.wait();
                for (id, mutations) in work {
                    let start = Instant::now();
                    black_box(queue.write_batch(id, mutations)?);
                    latencies.push(start.elapsed().as_nanos());
                }
                Ok::<_, WalCommitQueueError>(latencies)
            }));
        }
        let trial_start = Instant::now();
        ready.wait();
        let mut latencies = Vec::with_capacity(operations);
        for handle in handles {
            latencies.extend(handle.join().expect("benchmark producer")?);
        }
        Ok(finish_trial(trial_start.elapsed().as_nanos(), latencies))
    })
}

fn run_queue(mut config: Config) -> std::result::Result<(), Box<dyn Error>> {
    // Give each producer the same number of requests at every width.
    config.updates = config.updates.next_multiple_of(8);
    let keys = update_keys(config);

    let files = ScratchDatabase::new()?;
    let (mut tree, mut next_id) = seed_wal(&files, config.rows)?;
    let widths = [1, 2, 8];
    for trial in 1..=config.trials {
        // Rotate the execution order so short-lived host stalls do not
        // consistently affect the same producer count.
        for offset in 0..widths.len() {
            let writers = widths[(trial - 1 + offset) % widths.len()];
            let workload = format!("writers_{writers}");
            let marker = (trial - 1) * widths.len() + offset + 1;
            let requests = keys
                .iter()
                .enumerate()
                .map(|(index, &key)| {
                    (
                        next_id + index as u64,
                        WalOwnedMutation::Insert {
                            key: key.to_vec(),
                            value: update_value(marker, key).to_vec(),
                        },
                    )
                })
                .collect();
            let (queue, worker) = WalCommitQueue::start(tree, MAX_GROUP_COMMITS)?;
            let results = time_concurrent_requests(&queue, writers, requests);
            drop(worker.shutdown()?);
            let results = results?;
            next_id += keys.len() as u64;

            tree = WalTree::open(&files.tree, &files.wal, config.rows as usize, files.start)?;
            for &key in &keys {
                let expected = update_value(marker, key);
                assert_eq!(tree.get(&key)?.as_deref(), Some(expected.as_slice()));
            }
            assert_eq!(
                tree.checkpoint()?.expect("queued commits").commit_sequence,
                next_id - 1
            );
            tree.rotate_wal()?.expect("queued commits");
            print_trial("wal_queue", &workload, trial, config.rows, &results, None);
        }
    }
    Ok(())
}

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let mut smoke = false;
    enum Mode {
        Wal,
        Queue,
    }

    let mut mode = None;
    for flag in env::args_os().skip(1) {
        match flag.to_str() {
            Some("--smoke") if !smoke => smoke = true,
            Some("--wal") if mode.is_none() => mode = Some(Mode::Wal),
            Some("--queue") if mode.is_none() => mode = Some(Mode::Queue),
            _ => return Err("usage: pinbench [--smoke] [--wal|--queue]".into()),
        }
    }
    let config = if smoke { SMOKE } else { BASELINE };
    let queries = workload(config);
    println!(concat!(
        "backend,workload,trial,seed,rows,value_bytes,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,max_ns,",
        "key_updates,keys_per_commit,wal_sync_total_ns,journal_sync_total_ns,tree_sync_total_ns,",
        "slowest_wal_sync_ns,slowest_journal_sync_ns,slowest_tree_sync_ns"
    ));
    match mode {
        Some(Mode::Wal) => run_wal(config, &queries)?,
        Some(Mode::Queue) => run_queue(config)?,
        None => run_memory(config, &queries)?,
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
