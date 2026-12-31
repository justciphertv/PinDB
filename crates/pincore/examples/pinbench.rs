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
    sync::{
        Arc, Barrier, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::{BTree, BufferPoolConfig, BufferPoolPolicy, Entry},
    database::{CommitGroupSample, Database, DatabaseError, TransactionConfig},
    pager::MemoryPager,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_queue::{WalCommitQueue, WalCommitQueueError, WalOwnedMutation, WalQueueGroupSample},
    wal_tree::{MAX_GROUP_COMMITS, WalCommitSyncTimings, WalMutation, WalTree, WalTreeError},
};
use pindb_types::Result;

#[path = "support/relational.rs"]
mod relational;
#[path = "support/relational_fixtures.rs"]
mod relational_fixtures;

const SEED: u64 = 91_731;
const VALUE_BYTES: usize = 64;
const SCAN_ROWS: u32 = 32;
const MAX_FIXTURE_ROWS: u32 = 100_000_000;

#[derive(Clone, Copy)]
enum PointPattern {
    Mixed,
    Hits,
    Misses,
    Sequential,
    HotCold,
}

impl PointPattern {
    fn label(self) -> &'static str {
        match self {
            Self::Mixed => "point_mixed",
            Self::Hits => "point_hits",
            Self::Misses => "point_misses",
            Self::Sequential => "point_sequential",
            Self::HotCold => "point_hot_cold",
        }
    }
}

#[derive(Clone, Copy)]
struct Config {
    rows: u32,
    lookups: usize,
    scans: usize,
    updates: usize,
    batch_size: usize,
    seed_batch_rows: u32,
    trials: usize,
    scan_rows: u32,
    point_pattern: PointPattern,
    random_inserts: bool,
    readers: usize,
    warmup: bool,
    buffer_pool: Option<BufferPoolConfig>,
    queue_profile_limit: Option<usize>,
}

const BASELINE: Config = Config {
    rows: 16_384,
    lookups: 20_000,
    scans: 2_000,
    updates: 100,
    batch_size: 10,
    seed_batch_rows: 256,
    trials: 7,
    scan_rows: SCAN_ROWS,
    point_pattern: PointPattern::Mixed,
    random_inserts: false,
    readers: 1,
    warmup: true,
    buffer_pool: None,
    queue_profile_limit: None,
};

const SMOKE: Config = Config {
    rows: 128,
    lookups: 64,
    scans: 16,
    updates: 4,
    batch_size: 2,
    trials: 1,
    ..BASELINE
};

type Key = [u8; 4];

struct Workload {
    lookups: Vec<Key>,
    scans: Vec<(Key, Key)>,
}

fn workload(config: Config) -> Workload {
    let mut seed = SEED;
    // Use a fixed generator so the sequence is independent of Rust's stdlib.
    let mut draw = |limit: u32| next_random(&mut seed, limit);

    // Even keys exist. An adjacent odd key is a guaranteed miss.
    let lookups = (0..config.lookups)
        .map(|index| {
            let key = match config.point_pattern {
                PointPattern::Mixed => draw(config.rows) * 2 + (index % 2) as u32,
                PointPattern::Hits => draw(config.rows) * 2,
                PointPattern::Misses => draw(config.rows) * 2 + 1,
                PointPattern::Sequential => (index as u32 % config.rows) * 2,
                PointPattern::HotCold => {
                    let limit = if index % 10 == 0 {
                        config.rows
                    } else {
                        (config.rows / 100).max(1)
                    };
                    draw(limit) * 2
                }
            };
            key.to_be_bytes()
        })
        .collect();
    let scans = (0..config.scans)
        .map(|_| {
            let start = draw(config.rows - config.scan_rows + 1);
            (
                (start * 2).to_be_bytes(),
                ((start + config.scan_rows) * 2).to_be_bytes(),
            )
        })
        .collect();
    Workload { lookups, scans }
}

fn next_random(seed: &mut u64, limit: u32) -> u32 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    ((*seed >> 32) as u32) % limit
}

fn value_for(key: Key) -> [u8; VALUE_BYTES] {
    let mut value = [0x5a; VALUE_BYTES];
    value[..key.len()].copy_from_slice(&key);
    value
}

fn build_tree(rows: u32) -> Result<(BTree, MemoryPager)> {
    let mut pager = MemoryPager::new(rows.div_ceil(32) as usize + 8)?;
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
    percentile_per_mille(sorted, percent * 10)
}

fn percentile_per_mille(sorted: &[u128], per_mille: usize) -> u128 {
    let rank = (sorted.len() * per_mille).div_ceil(1000);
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
    print_trial_with_value_size(backend, name, trial, rows, VALUE_BYTES, sample, writes);
}

fn print_trial_with_value_size(
    backend: &str,
    name: &str,
    trial: usize,
    rows: u32,
    value_bytes: usize,
    sample: &Trial,
    writes: Option<WriteSample>,
) {
    let latencies = &sample.latencies;
    print!(
        "{backend},{name},{trial},{SEED},{rows},{value_bytes},{},{},{},{},{},{}",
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
        print!(
            ",{},{},{wal},{journal},{tree},{slow_wal},{slow_journal},{slow_tree}",
            writes.keys, writes.keys_per_commit,
        );
    } else {
        print!(",,,,,,,,");
    }
    println!(",{}", percentile_per_mille(latencies, 999));
}

fn run_reads<E: Send>(
    backend: &str,
    config: Config,
    queries: &Workload,
    lookup: impl Fn(&Key) -> std::result::Result<(), E> + Sync,
    scan: impl Fn(&(Key, Key)) -> std::result::Result<(), E> + Sync,
) -> std::result::Result<(), E> {
    // Warm both read paths and the fixture before recording the first trial.
    if config.warmup {
        for key in &queries.lookups {
            lookup(key)?;
        }
        for bounds in &queries.scans {
            scan(bounds)?;
        }
    }
    let scan_label = format!("range_{}", config.scan_rows);
    for trial in 1..=config.trials {
        let points = time_read_trial(&queries.lookups, config.readers, &lookup)?;
        print_trial(
            backend,
            config.point_pattern.label(),
            trial,
            config.rows,
            &points,
            None,
        );
        let ranges = time_read_trial(&queries.scans, config.readers, &scan)?;
        print_trial(backend, &scan_label, trial, config.rows, &ranges, None);
    }
    Ok(())
}

fn time_read_trial<Q: Sync, E: Send>(
    queries: &[Q],
    readers: usize,
    operation: &(impl Fn(&Q) -> std::result::Result<(), E> + Sync),
) -> std::result::Result<Trial, E> {
    if readers == 1 {
        return time_trial(queries, operation);
    }
    let slices = queries.chunks(queries.len().div_ceil(readers));
    let ready = Barrier::new(slices.len() + 1);
    thread::scope(|workers| {
        let ready = &ready;
        let jobs: Vec<_> = slices
            .map(|slice| {
                workers.spawn(move || {
                    let mut latencies = Vec::with_capacity(slice.len());
                    ready.wait();
                    for query in slice {
                        let start = Instant::now();
                        operation(query)?;
                        latencies.push(start.elapsed().as_nanos());
                    }
                    Ok(latencies)
                })
            })
            .collect();
        let start = Instant::now();
        ready.wait();
        let mut latencies = Vec::with_capacity(queries.len());
        for job in jobs {
            latencies.extend(job.join().expect("PinBench reader panicked")?);
        }
        Ok(finish_trial(start.elapsed().as_nanos(), latencies))
    })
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
        let base = env::var_os("PINBENCH_WORK_DIR").map_or_else(env::temp_dir, PathBuf::from);
        let directory = base.join(format!("pinbench-{pid}-{nonce}"));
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

fn seed_rows(tree: &mut WalTree, config: Config) -> std::result::Result<u64, WalTreeError> {
    let order = config.random_inserts.then(|| {
        let mut order: Vec<_> = (0..config.rows).collect();
        let mut seed = SEED;
        for index in (1..order.len()).rev() {
            let other = next_random(&mut seed, index as u32 + 1) as usize;
            order.swap(index, other);
        }
        order
    });
    let mut next_id = 1;
    for first in (0..config.rows).step_by(config.seed_batch_rows as usize) {
        let end = (first + config.seed_batch_rows).min(config.rows);
        let rows: Vec<_> = (first..end)
            .map(|index| order.as_ref().map_or(index, |items| items[index as usize]))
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
    Ok(next_id)
}

fn seed_wal(
    files: &ScratchDatabase,
    config: Config,
) -> std::result::Result<(WalTree, u64), WalTreeError> {
    let mut tree = WalTree::create(&files.tree, &files.wal, config.rows as usize, files.start)?;
    let next_id = seed_rows(&mut tree, config)?;
    assert_eq!(tree.validate()?.entries, config.rows as usize);
    verify_fixture(config.rows, tree.range(Unbounded, Unbounded)?)?;
    tree.rotate_wal()?.expect("seed commits");
    Ok((tree, next_id))
}

fn run_scan_admission(config: Config) -> std::result::Result<(), Box<dyn Error>> {
    const WAVES: u32 = 24;
    const POINTS_PER_WAVE: usize = 512;
    let cold_start = config.rows / 2;
    let scan_rows = config.scan_rows;
    if scan_rows > config.rows - cold_start {
        return Err("--scan-admission requires a scan no longer than the cold half".into());
    }
    let hot = (config.rows / 100).max(1);
    let mut seed = SEED;
    let points: Vec<_> = (0..WAVES as usize * POINTS_PER_WAVE)
        .map(|_| (next_random(&mut seed, hot) * 2).to_be_bytes())
        .collect();
    let files = ScratchDatabase::new()?;
    let (mut tree, _) = seed_wal(&files, config)?;
    let pool = config.buffer_pool.unwrap_or_default();
    println!(
        "workload,admission,trial,rows,scan_rows,capacity_pages,point_ops,point_ns,point_p99_ns,scan_ops,scan_ns,scan_p99_ns,point_hits,point_misses,evictions"
    );
    for trial in 1..=config.trials {
        for repeated in [false, true] {
            // Alternate policy order in otherwise identical runs.
            for keep in [trial.is_multiple_of(2), !trial.is_multiple_of(2)] {
                tree.configure_buffer_pool(pool)?;
                let lookup = |key: &Key| -> std::result::Result<(), WalTreeError> {
                    assert!(
                        tree.with_value(key, |bytes| black_box(bytes.len()))?
                            .is_some()
                    );
                    Ok(())
                };
                for key in &points[..POINTS_PER_WAVE] {
                    lookup(key)?;
                }
                let before = tree.buffer_pool_stats();
                let mut point_hits = 0;
                let mut point_misses = 0;
                let mut point_ns = 0;
                let mut scan_ns = 0;
                let mut point_latencies = Vec::with_capacity(points.len());
                let mut scan_latencies = Vec::with_capacity(WAVES as usize);
                for wave in 0..WAVES {
                    let offset = if repeated {
                        0
                    } else {
                        wave * (config.rows - cold_start - scan_rows) / (WAVES - 1)
                    };
                    let low = ((cold_start + offset) * 2).to_be_bytes();
                    let high = ((cold_start + offset + scan_rows) * 2).to_be_bytes();
                    let started = Instant::now();
                    let mut cursor = tree.scan(Included(&low), Excluded(&high))?;
                    if !keep {
                        cursor = cursor.without_sibling_admission();
                    }
                    let mut rows = 0;
                    while let Some((key, value)) = cursor.next_entry()? {
                        black_box((key, value));
                        rows += 1;
                    }
                    assert_eq!(rows, scan_rows);
                    let elapsed = started.elapsed().as_nanos();
                    scan_latencies.push(elapsed);
                    scan_ns += elapsed;

                    let point_before = tree.read_cache_stats();
                    let started = Instant::now();
                    let first = wave as usize * POINTS_PER_WAVE;
                    for key in &points[first..first + POINTS_PER_WAVE] {
                        let start = Instant::now();
                        lookup(key)?;
                        point_latencies.push(start.elapsed().as_nanos());
                    }
                    point_ns += started.elapsed().as_nanos();
                    let point_after = tree.read_cache_stats();
                    point_hits += point_after.hits - point_before.hits;
                    point_misses += point_after.misses - point_before.misses;
                }
                let point = finish_trial(point_ns, point_latencies);
                let scan = finish_trial(scan_ns, scan_latencies);
                let after = tree.buffer_pool_stats();
                let workload = if repeated { "repeated" } else { "sweep" };
                let admission = if keep { "normal" } else { "bypass" };
                println!(
                    "{workload},{admission},{trial},{},{scan_rows},{},{},{point_ns},{},{WAVES},{scan_ns},{},{point_hits},{point_misses},{}",
                    config.rows,
                    before.capacity_pages,
                    points.len(),
                    percentile(&point.latencies, 99),
                    percentile(&scan.latencies, 99),
                    after.evictions - before.evictions,
                );
            }
        }
    }
    Ok(())
}

fn run_transactions(
    config: Config,
    queries: &Workload,
    mixed: Option<usize>,
    pressure: bool,
    scenarios: bool,
    profile: bool,
    coalescing: std::time::Duration,
) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let (tree, _) = seed_wal(&files, config)?;
    let transaction_config = TransactionConfig {
        buffer_pool: config.buffer_pool.unwrap_or_default(),
        max_history_bytes: if pressure {
            4 * 1024 * 1024
        } else {
            128 * 1024 * 1024
        },
        ..TransactionConfig::default()
    };
    let (db, samples) = if profile {
        // One drain emits at most one row, and there are at most
        // lookups.len() drains before the trial's rotation barrier.
        let (send, receive) = std::sync::mpsc::sync_channel(queries.lookups.len());
        eprintln!(
            "trial,requests,first_id,retried,queue_ns,service_ns,staging_ns,reservation_ns,capture_ns,wal_append_ns,wal_sync_ns,journal_ns,gate_wait_ns,tree_publish_ns,visibility_ns,pin_release_ns,formation_ns"
        );
        (
            Database::from_tree_coalesced(tree, transaction_config, coalescing, Some(send))?,
            Some(receive),
        )
    } else {
        (
            Database::from_tree_coalesced(tree, transaction_config, coalescing, None)?,
            None,
        )
    };
    if pressure {
        return run_version_pressure(db, &files, config);
    }
    if scenarios {
        return run_transaction_scenarios(&db, config);
    }
    if let Some(percent) = mixed {
        for trial in 1..=config.trials {
            // Disjoint write keys in each trial isolate commit overlap from
            // conflicts. Reads use the same deterministic PinBench query seed.
            let work: Vec<_> = queries
                .lookups
                .iter()
                .copied()
                .take(config.rows as usize)
                .enumerate()
                .collect();
            let conflicts = AtomicUsize::new(0);
            let read_ops = AtomicUsize::new(0);
            let writes = AtomicUsize::new(0);
            let timed = time_read_trial(
                &work,
                config.readers,
                &|(index, lookup)| -> std::result::Result<(), DatabaseError> {
                    let write = (index * 37) % 100 < percent;
                    if write {
                        let key = (*index as u32 * 2).to_be_bytes();
                        let mut tx = db.begin_write()?;
                        tx.put(&key, &update_value(trial, key))?;
                        match tx.commit() {
                            Ok(receipt) => {
                                black_box(receipt);
                                writes.fetch_add(1, Ordering::Relaxed);
                            }
                            Err(DatabaseError::Conflict) => {
                                conflicts.fetch_add(1, Ordering::Relaxed);
                            }
                            Err(error) => return Err(error),
                        }
                    } else {
                        black_box(db.begin_read()?.with_value(lookup, consume_bytes)?);
                        read_ops.fetch_add(1, Ordering::Relaxed);
                    }
                    Ok(())
                },
            )?;
            print_trial(
                "transactional",
                &format!("mixed_{percent}_pct_writes"),
                trial,
                config.rows,
                &timed,
                None,
            );
            if let Some(samples) = &samples {
                db.rotate_wal()?;
                let mut reported = 0;
                for sample in samples.try_iter() {
                    reported += sample.requests;
                    print_commit_sample(trial, sample);
                }
                assert_eq!(reported, writes.into_inner() + conflicts.into_inner());
                continue;
            }
            let stats = db.stats()?;
            eprintln!(
                "{trial},{percent},{},{},{},{},{},{},{}",
                read_ops.into_inner(),
                writes.into_inner(),
                conflicts.into_inner(),
                stats.retained_pages,
                stats.accounted_history_bytes,
                stats.buffer_pool.reads.hits,
                stats.buffer_pool.reads.misses
            );
            db.rotate_wal()?;
        }
        return Ok(());
    }
    let snapshot = db.begin_read()?;
    run_reads::<DatabaseError>(
        "snapshot",
        config,
        queries,
        |key| {
            black_box(snapshot.with_value(black_box(key), consume_bytes)?);
            Ok(())
        },
        |(start, end)| {
            let mut cursor = snapshot.scan(Included(start), Excluded(end))?;
            while let Some((key, value)) = cursor.next_entry()? {
                consume_bytes(key);
                consume_bytes(value);
            }
            Ok(())
        },
    )?;
    drop(snapshot);
    for trial in 1..=config.trials {
        let admission = time_read_trial(
            &queries.lookups,
            config.readers,
            &|_| -> std::result::Result<(), DatabaseError> {
                black_box(db.begin_read()?.commit_sequence());
                Ok(())
            },
        )?;
        print_trial(
            "transactional",
            "snapshot_acquire_release",
            trial,
            config.rows,
            &admission,
            None,
        );
        let hot_key = queries.lookups[0];
        let with_point = time_read_trial(
            &queries.lookups,
            config.readers,
            &|_| -> std::result::Result<(), DatabaseError> {
                black_box(db.begin_read()?.with_value(&hot_key, consume_bytes)?);
                Ok(())
            },
        )?;
        print_trial(
            "transactional",
            "snapshot_acquire_touch_release",
            trial,
            config.rows,
            &with_point,
            None,
        );
    }
    let stats = db.stats()?;
    eprintln!("snapshot_cache_hits,snapshot_cache_misses,resident_pages,historical_page_reads");
    eprintln!(
        "{},{},{},{}",
        stats.buffer_pool.reads.hits,
        stats.buffer_pool.reads.misses,
        stats.buffer_pool.reads.resident_pages,
        stats.historical_page_reads
    );
    Ok(())
}

fn print_commit_sample(trial: usize, sample: CommitGroupSample) {
    let phases = sample.persistence;
    eprintln!(
        "{trial},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        sample.requests,
        sample.first_transaction_id,
        sample.retried,
        sample.max_queue_wait.as_nanos(),
        sample.service.as_nanos(),
        phases.staging.as_nanos(),
        sample.history_reservation.as_nanos(),
        sample.history_capture.as_nanos(),
        csv_duration(phases.wal_append),
        csv_duration(phases.wal_sync),
        csv_duration(phases.journal),
        sample.publication_gate_wait.as_nanos(),
        csv_duration(phases.publication),
        sample.visibility.as_nanos(),
        sample.pin_release.as_nanos(),
        sample.formation.as_nanos(),
    );
}

fn run_transaction_scenarios(
    db: &Database,
    config: Config,
) -> std::result::Result<(), Box<dyn Error>> {
    let operations: Vec<_> = (0..config.updates.min((config.rows / 2) as usize)).collect();
    assert!(!operations.is_empty());
    for trial in 1..=config.trials {
        for workload in [
            "insert_pair",
            "delete_pair",
            "savepoint_rollback",
            "conflicting_update",
        ] {
            let timed = time_trial(
                &operations,
                |&index| -> std::result::Result<(), DatabaseError> {
                    // Odd keys do not exist in the seeded fixture.
                    let a = ((index as u32 * 4) + 1).to_be_bytes();
                    let b = ((index as u32 * 4) + 3).to_be_bytes();
                    let mut tx = db.begin_write()?;
                    match workload {
                        "insert_pair" => {
                            tx.put(&a, &update_value(trial, a))?;
                            tx.put(&b, &update_value(trial, b))?;
                        }
                        "delete_pair" => {
                            tx.delete(&a)?;
                            tx.delete(&b)?;
                        }
                        "savepoint_rollback" => {
                            let mut save = tx.savepoint();
                            save.put(&a, b"private")?;
                            save.delete(&b)?;
                            save.rollback();
                            assert!(tx.get(&a)?.is_none());
                        }
                        _ => {
                            let existing = (index as u32 * 2).to_be_bytes();
                            tx.put(&existing, b"conflict")?;
                            let mut wins = db.begin_write()?;
                            wins.put(&existing, &update_value(trial, existing))?;
                            assert!(wins.commit()?.commit_sequence.is_some());
                            assert!(matches!(tx.commit(), Err(DatabaseError::Conflict)));
                            return Ok(());
                        }
                    }
                    black_box(tx.commit()?);
                    Ok(())
                },
            )?;
            print_trial("transactional", workload, trial, config.rows, &timed, None);
        }
        db.rotate_wal()?;
    }
    Ok(())
}

fn run_version_pressure(
    db: Database,
    files: &ScratchDatabase,
    config: Config,
) -> std::result::Result<(), Box<dyn Error>> {
    let old = db.begin_read()?;
    let key = 0u32.to_be_bytes();
    let mut updates = Vec::with_capacity(1024);
    let mut checkpoint_ns = 0;
    let start = Instant::now();
    let mut refused = false;
    for index in 0..1024 {
        let mut tx = db.begin_write()?;
        tx.put(&key, &update_value(index + 1, key))?;
        let commit = Instant::now();
        match tx.commit() {
            Ok(_) => updates.push(commit.elapsed().as_nanos()),
            Err(DatabaseError::HistoryFull) => {
                refused = true;
                break;
            }
            Err(error) => return Err(error.into()),
        }
        if index == 255 {
            let checkpoint = Instant::now();
            db.rotate_wal()?;
            checkpoint_ns = checkpoint.elapsed().as_nanos();
        }
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(old.get(&key)?.as_deref(), Some(value_for(key).as_slice()));
    let reads = time_trial(
        &[key; 2_000],
        |key| -> std::result::Result<(), DatabaseError> {
            black_box(old.with_value(key, consume_bytes)?);
            Ok(())
        },
    )?;
    print_trial(
        "transactional",
        "historical_point",
        1,
        config.rows,
        &reads,
        None,
    );
    let stats = db.stats()?;
    let gc_start = Instant::now();
    drop(old);
    let incremental = db.stats()?.retained_pages;
    let reclaimed = db.reclaim_versions(usize::MAX)?;
    let reclaim_ns = gc_start.elapsed().as_nanos();
    let after = db.stats()?;
    let wal_bytes = files.file_sizes()?.wal;
    db.shutdown()?;
    let reopening = Instant::now();
    let reopened = Database::open(
        &files.tree,
        &files.wal,
        config.rows as usize,
        files.start,
        TransactionConfig::default(),
    )?;
    let reopen_ns = reopening.elapsed().as_nanos();
    assert_eq!(reopened.stats()?.commit_sequence, stats.commit_sequence);
    let duration = finish_trial(elapsed, updates);
    print_trial(
        "transactional",
        "pinned_writer",
        1,
        config.rows,
        &duration,
        None,
    );
    eprintln!(
        "retained_pages,accounted_history_bytes,history_full,checkpoint_ns,historical_page_reads,retained_after_drop,explicit_gc_entries,reclaim_ns,bytes_after_gc,wal_bytes,reopen_ns"
    );
    eprintln!(
        "{},{},{},{checkpoint_ns},{},{incremental},{reclaimed},{reclaim_ns},{},{wal_bytes},{reopen_ns}",
        stats.retained_pages,
        stats.accounted_history_bytes,
        refused,
        stats.historical_page_reads,
        after.accounted_history_bytes
    );
    Ok(())
}

fn run_wal(
    config: Config,
    queries: &Workload,
    borrowed: bool,
    reads_only: bool,
) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let (mut tree, next_id) = seed_wal(&files, config)?;
    if !config.warmup {
        drop(tree);
        tree = WalTree::open(&files.tree, &files.wal, config.rows as usize, files.start)?;
    }
    if let Some(pool) = config.buffer_pool {
        tree.configure_buffer_pool(pool)?;
    }
    let before = tree.buffer_pool_stats();
    run_reads::<WalTreeError>(
        if borrowed { "wal_borrowed" } else { "wal" },
        config,
        queries,
        |key| {
            if borrowed {
                black_box(tree.with_value(black_box(key), consume_bytes)?);
            } else {
                black_box(tree.get(black_box(key))?);
            }
            Ok(())
        },
        |(start, end)| {
            let lower = Included(black_box(start.as_slice()));
            let upper = Excluded(black_box(end.as_slice()));
            if borrowed {
                let mut cursor = tree.scan(lower, upper)?;
                while let Some((key, value)) = cursor.next_entry()? {
                    consume_bytes(key);
                    consume_bytes(value);
                }
            } else {
                for entry in tree.range(lower, upper)? {
                    black_box(entry?);
                }
            }
            Ok(())
        },
    )?;
    let after = tree.buffer_pool_stats();
    eprintln!(
        "hits,misses,resident_pages,capacity_pages,accounted_capacity_bytes,collisions,evictions,coalesced_loads,pinned_bypasses,internal_loads,leaf_loads"
    );
    eprintln!(
        "{},{},{},{},{},{},{},{},{},{},{}",
        after.reads.hits - before.reads.hits,
        after.reads.misses - before.reads.misses,
        after.reads.resident_pages,
        after.capacity_pages,
        after.accounted_capacity_bytes,
        after.collisions - before.collisions,
        after.evictions - before.evictions,
        after.coalesced_loads - before.coalesced_loads,
        after.pinned_bypasses - before.pinned_bypasses,
        after.internal_loads - before.internal_loads,
        after.leaf_loads - before.leaf_loads,
    );
    if reads_only {
        return Ok(());
    }

    run_writes(&files, tree, next_id, config, 1)?;

    let batched_files = ScratchDatabase::new()?;
    let (tree, next_id) = seed_wal(&batched_files, config)?;
    run_writes(&batched_files, tree, next_id, config, config.batch_size)?;
    Ok(())
}

fn run_mixed(config: Config, queries: &Workload) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let (mut tree, mut next_id) = seed_wal(&files, config)?;
    let keys = update_keys(config);
    let mut expected = vec![[0; VALUE_BYTES]; keys.len()];
    let mut samples = Vec::with_capacity(keys.len());
    let mut commits = 0usize;
    for trial in 1..=config.trials {
        let start = Instant::now();
        // Each cycle commits a replacement, checks it, and scans 32 rows
        // (or the configured width). Checkpoints are included in the timing.
        for (index, key) in keys.iter().enumerate() {
            let one = Instant::now();
            let mut value = value_for(*key);
            value[VALUE_BYTES - 1] = trial as u8;
            tree.insert(next_id, key, &value)?;
            next_id += 1;
            commits += 1;
            assert_eq!(tree.with_value(key, |stored| stored == value)?, Some(true));
            let (low, high) = &queries.scans[index % queries.scans.len()];
            {
                let mut cursor = tree.scan(Included(low), Excluded(high))?;
                while let Some((key, bytes)) = cursor.next_entry()? {
                    consume_bytes(key);
                    consume_bytes(bytes);
                }
            }
            if commits.is_multiple_of(50) {
                tree.rotate_wal()?.expect("mixed workload commits");
            }
            samples.push(one.elapsed().as_nanos());
            expected[index] = value;
        }
        let timed = finish_trial(start.elapsed().as_nanos(), std::mem::take(&mut samples));
        print_trial(
            "wal_mixed",
            "update_lookup_scan_checkpoint",
            trial,
            config.rows,
            &timed,
            None,
        );
        samples = timed.latencies;
        samples.clear();
    }
    drop(tree);
    let tree = WalTree::open(&files.tree, &files.wal, config.rows as usize, files.start)?;
    for (key, value) in keys.iter().zip(expected) {
        assert_eq!(tree.with_value(key, |stored| stored == value)?, Some(true));
    }
    Ok(())
}

fn consume_bytes(bytes: &[u8]) {
    black_box((bytes.len(), bytes.first().copied(), bytes.last().copied()));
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

fn csv_duration(duration: Option<std::time::Duration>) -> String {
    duration
        .map(|value| value.as_nanos().to_string())
        .unwrap_or_default()
}

fn run_queue(mut config: Config) -> std::result::Result<(), Box<dyn Error>> {
    // Give each producer the same number of requests at every width.
    config.updates = config.updates.next_multiple_of(8);
    let keys = update_keys(config);

    let files = ScratchDatabase::new()?;
    let (mut tree, mut next_id) = seed_wal(&files, config)?;
    let widths = [1, 2, 8];
    if config.queue_profile_limit.is_some() {
        eprintln!(
            "trial,writers,requests,admission_max_ns,queue_max_ns,formation_ns,service_ns,first_transaction_id,oldest_request_ns,staging_ns,wal_append_ns,wal_sync_ns,journal_ns,publication_ns"
        );
    }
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
            let samples = Arc::new(Mutex::new(Vec::<WalQueueGroupSample>::with_capacity(
                config.updates,
            )));
            let (queue, worker) = if let Some(limit) = config.queue_profile_limit {
                let destination = Arc::clone(&samples);
                WalCommitQueue::start_profiled(tree, MAX_GROUP_COMMITS, limit, move |sample| {
                    destination.lock().expect("profile samples").push(sample);
                })?
            } else {
                WalCommitQueue::start(tree, MAX_GROUP_COMMITS)?
            };
            let results = time_concurrent_requests(&queue, writers, requests);
            drop(worker.shutdown()?);
            for sample in samples.lock().expect("profile samples").iter() {
                eprintln!(
                    "{trial},{writers},{},{},{},{},{},{},{},{}",
                    sample.requests,
                    sample.admission.as_nanos(),
                    sample.queued.as_nanos(),
                    sample.formation.as_nanos(),
                    sample.service.as_nanos(),
                    sample.first_transaction_id,
                    sample.oldest_request.as_nanos(),
                    sample
                        .commit
                        .map(|commit| format!(
                            "{},{},{},{},{}",
                            commit.staging.as_nanos(),
                            csv_duration(commit.wal_append),
                            csv_duration(commit.wal_sync),
                            csv_duration(commit.journal),
                            csv_duration(commit.publication),
                        ))
                        .unwrap_or_else(|| ",,,,".to_owned()),
                );
            }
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

#[derive(Clone, Copy)]
struct FileSizes {
    tree: u64,
    wal: u64,
    journal: u64,
}

impl ScratchDatabase {
    fn file_sizes(&self) -> io::Result<FileSizes> {
        Ok(FileSizes {
            tree: fs::metadata(&self.tree)?.len(),
            wal: fs::metadata(&self.wal)?.len()
                + fs::metadata(self.directory.join("wal.alternate"))?.len(),
            journal: fs::metadata(self.directory.join("wal.boundary"))?.len(),
        })
    }
}

fn run_delta_cycle(config: Config, compact: bool) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let (mut tree, mut next_id) = seed_wal(&files, config)?;
    let key = 0u32.to_be_bytes();
    let updates: Vec<_> = (0..config.updates).collect();
    println!(
        "encoding,trial,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,logical_value_bytes,wal_bytes,tree_image_bytes,journal_slot_bytes,reopen_ns,checkpoint_rotate_ns"
    );
    for trial in 1..=config.trials {
        if compact {
            tree.enable_wal_deltas()?;
        }
        let before = files.file_sizes()?;
        let timed = time_trial(
            &updates,
            |&index| -> std::result::Result<(), WalTreeError> {
                let value = update_value(index + trial, key);
                black_box(tree.insert(next_id, &key, &value)?);
                next_id += 1;
                Ok(())
            },
        )?;
        let wal_bytes = files.file_sizes()?.wal - before.wal;
        drop(tree);
        let reopen = Instant::now();
        tree = WalTree::open(&files.tree, &files.wal, config.rows as usize, files.start)?;
        let reopen_ns = reopen.elapsed().as_nanos();
        assert_eq!(
            tree.get(&key)?.as_deref(),
            Some(update_value(config.updates - 1 + trial, key).as_slice())
        );
        let checkpoint = Instant::now();
        tree.rotate_wal()?.expect("timed commits");
        let checkpoint_ns = checkpoint.elapsed().as_nanos();
        let mode = if compact { "compact" } else { "full" };
        println!(
            "{mode},{trial},{},{},{},{},{},{},{wal_bytes},{},{},{reopen_ns},{checkpoint_ns}",
            updates.len(),
            timed.elapsed_ns,
            percentile(&timed.latencies, 50),
            percentile(&timed.latencies, 95),
            percentile(&timed.latencies, 99),
            updates.len() * VALUE_BYTES,
            updates.len() * pincore::format::PAGE_SIZE,
            updates.len() * pincore::format::PAGE_SIZE,
        );
    }
    Ok(())
}

fn print_storage_phase(
    phase: &str,
    rows: u32,
    operations: usize,
    batches: usize,
    elapsed_ns: u128,
    sizes: FileSizes,
    growth: u64,
) {
    // Prototype batch layout. Checkpoints and rotations do not use this
    // frame accounting. Each of these workloads has a known batch count. `growth` is how far the
    // log's end moved, not the file's length: on Linux the file is extended with zeros ahead of
    // the log (ADR 0032).
    let batch_headers = batches as u64 * 72;
    let frame_size = pincore::format::PAGE_SIZE as u64 + 8;
    assert!(growth >= batch_headers && (growth - batch_headers).is_multiple_of(frame_size));
    let frames = (growth - batch_headers) / frame_size;
    let tree_bytes_written = frames * pincore::format::PAGE_SIZE as u64;
    println!(
        "{phase},{rows},{operations},{batches},{elapsed_ns},{},{},{},{growth},{frames},{tree_bytes_written}",
        sizes.tree, sizes.wal, sizes.journal,
    );
}

fn capture_tree(source: &std::path::Path, destination: &std::path::Path) -> io::Result<()> {
    let mut input = fs::File::open(source)?;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    io::copy(&mut input, &mut output)?;
    Ok(())
}

fn run_storage(
    config: Config,
    capture: Option<PathBuf>,
) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let capacity = config.rows as usize;
    let mut tree = WalTree::create(&files.tree, &files.wal, capacity, files.start)?;
    let initial = tree.wal_bytes();
    println!(
        "phase,rows,operations,batches,elapsed_ns,tree_bytes,wal_bytes,journal_bytes,wal_growth_bytes,wal_frames,tree_bytes_written"
    );
    let start = Instant::now();
    let mut next_id = seed_rows(&mut tree, config)?;
    let elapsed = start.elapsed().as_nanos();
    print_storage_phase(
        if config.random_inserts {
            "seed_random"
        } else {
            "seed_ordered"
        },
        config.rows,
        capacity,
        next_id as usize - 1,
        elapsed,
        files.file_sizes()?,
        tree.wal_bytes() - initial,
    );
    let start = Instant::now();
    let checkpoint = tree.checkpoint()?.expect("seed commits");
    let elapsed = start.elapsed().as_nanos();
    let sizes = files.file_sizes()?;
    assert_eq!(
        checkpoint.page_count * pincore::format::PAGE_SIZE as u64,
        sizes.tree
    );
    println!(
        "checkpoint,{capacity},1,0,{elapsed},{},{},{},,,",
        sizes.tree, sizes.wal, sizes.journal
    );
    tree.rotate_wal()?.expect("seed commits");
    assert_eq!(tree.validate()?.entries, capacity);
    if let Some(capture) = capture {
        drop(tree);
        capture_tree(&files.tree, &capture)?;
        tree = WalTree::open(&files.tree, &files.wal, capacity, files.start)?;
    }

    let keys = update_keys(config);
    let values: Vec<_> = keys.iter().map(|&key| update_value(1, key)).collect();
    for phase in ["update", "same_value", "delete"] {
        let before = tree.wal_bytes();
        let start = Instant::now();
        for (key, value) in keys.iter().zip(&values) {
            if phase == "delete" {
                assert!(tree.delete(next_id, key)?.is_some());
            } else {
                assert!(tree.insert(next_id, key, value)?.is_some());
            }
            next_id += 1;
        }
        let elapsed = start.elapsed().as_nanos();
        let growth = tree.wal_bytes() - before;
        let batches = if growth == 0 { 0 } else { keys.len() };
        print_storage_phase(
            phase,
            config.rows,
            keys.len(),
            batches,
            elapsed,
            files.file_sizes()?,
            growth,
        );
    }
    tree.checkpoint()?;
    assert_eq!(tree.validate()?.entries, capacity - keys.len());
    Ok(())
}

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let mut smoke = false;
    let mut rows = None;
    let mut trials = None;
    let mut seed_batch_rows = BASELINE.seed_batch_rows;
    let mut scan_rows = SCAN_ROWS;
    let mut point_pattern = PointPattern::Mixed;
    let mut readers = 1;
    let mut warmup = true;
    let mut random_inserts = false;
    let mut borrowed = false;
    let mut reads_only = false;
    let mut capture = None;
    let mut compact_wal = false;
    let mut cache_mib = None;
    let mut transaction_mix = None;
    let mut version_pressure = false;
    let mut transaction_profile = false;
    let mut coalescing = std::time::Duration::ZERO;
    let mut transaction_scenarios = false;
    let mut queue_profile_limit = None;
    let mut cache_policy = BufferPoolPolicy::Direct;
    enum Mode {
        Wal,
        Queue,
        Storage,
        Mixed,
        Checksum,
        DeltaCycle,
        ScanAdmission,
        Transactions,
        Relational,
        RelationalCacheCompare,
        RelationalFixtures,
    }

    let mut mode = None;
    let mut args = env::args_os().skip(1);
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--smoke") if !smoke => smoke = true,
            Some("--wal") if mode.is_none() => mode = Some(Mode::Wal),
            Some("--queue") if mode.is_none() => mode = Some(Mode::Queue),
            Some("--transactions") if mode.is_none() => mode = Some(Mode::Transactions),
            Some("--transaction-mix") => {
                transaction_mix = Some(numeric_argument(&mut args)? as usize)
            }
            Some("--version-pressure") => version_pressure = true,
            Some("--transaction-scenarios") => transaction_scenarios = true,
            Some("--transaction-profile") => transaction_profile = true,
            Some("--transaction-coalesce-us") if coalescing.is_zero() => {
                coalescing =
                    std::time::Duration::from_micros(u64::from(numeric_argument(&mut args)?));
            }
            Some("--relational-fixtures") if mode.is_none() => {
                mode = Some(Mode::RelationalFixtures)
            }
            Some("--relational-cache-compare") if mode.is_none() => {
                mode = Some(Mode::RelationalCacheCompare)
            }
            Some("--relational") if mode.is_none() => mode = Some(Mode::Relational),
            Some("--mixed") if mode.is_none() => mode = Some(Mode::Mixed),
            Some("--storage") if mode.is_none() => mode = Some(Mode::Storage),
            Some("--checksum") if mode.is_none() => mode = Some(Mode::Checksum),
            Some("--delta-cycle") if mode.is_none() => mode = Some(Mode::DeltaCycle),
            Some("--scan-admission") if mode.is_none() => mode = Some(Mode::ScanAdmission),
            Some("--compact-wal") => compact_wal = true,
            Some("--borrowed") => borrowed = true,
            Some("--reads-only") => reads_only = true,
            Some("--random-inserts") => random_inserts = true,
            Some("--cold-engine-cache") => warmup = false,
            Some("--capture-tree") => {
                capture = Some(PathBuf::from(
                    args.next().ok_or("--capture-tree needs a path")?,
                ))
            }
            Some("--rows") => rows = Some(numeric_argument(&mut args)?),
            Some("--trials") => trials = Some(numeric_argument(&mut args)? as usize),
            Some("--seed-batch-rows") => seed_batch_rows = numeric_argument(&mut args)?,
            Some("--scan-rows") => scan_rows = numeric_argument(&mut args)?,
            Some("--readers") => readers = numeric_argument(&mut args)? as usize,
            Some("--cache-mib") => cache_mib = Some(numeric_argument(&mut args)? as usize),
            Some("--queue-profile") => {
                queue_profile_limit = Some(numeric_argument(&mut args)? as usize)
            }
            Some("--cache-associative") => cache_policy = BufferPoolPolicy::Associative,
            Some("--point-pattern") => {
                point_pattern = match args.next().as_deref().and_then(|arg| arg.to_str()) {
                    Some("mixed") => PointPattern::Mixed,
                    Some("hits") => PointPattern::Hits,
                    Some("misses") => PointPattern::Misses,
                    Some("sequential") => PointPattern::Sequential,
                    Some("hot-cold") => PointPattern::HotCold,
                    _ => {
                        return Err(
                            "--point-pattern needs mixed, hits, misses, sequential, or hot-cold"
                                .into(),
                        );
                    }
                };
            }
            _ => return Err(format!("invalid PinBench argument: {flag:?}").into()),
        }
    }
    let mut config = if smoke { SMOKE } else { BASELINE };
    config.rows = rows.unwrap_or(config.rows);
    config.trials = trials.unwrap_or(if warmup { config.trials } else { 1 });
    config.readers = readers;
    config.scan_rows = scan_rows;
    config.seed_batch_rows = seed_batch_rows;
    config.point_pattern = point_pattern;
    config.warmup = warmup;
    config.random_inserts = random_inserts;
    if queue_profile_limit.is_some() && !matches!(mode, Some(Mode::Queue)) {
        return Err("--queue-profile requires --queue".into());
    }
    config.queue_profile_limit = queue_profile_limit;
    if matches!(mode, Some(Mode::RelationalCacheCompare))
        && cache_policy != BufferPoolPolicy::Direct
    {
        return Err("--relational-cache-compare measures both cache policies".into());
    }
    if matches!(mode, Some(Mode::RelationalCacheCompare)) && config.trials % 2 != 0 {
        return Err(
            "--relational-cache-compare needs an even --trials count to balance policy order"
                .into(),
        );
    }
    if cache_mib.is_some() || cache_policy != BufferPoolPolicy::Direct {
        if !matches!(
            mode,
            Some(
                Mode::Wal
                    | Mode::ScanAdmission
                    | Mode::Transactions
                    | Mode::Relational
                    | Mode::RelationalFixtures
                    | Mode::RelationalCacheCompare
            )
        ) {
            return Err(
                "cache settings require --wal, --scan-admission, --transactions, --relational, --relational-fixtures, or --relational-cache-compare"
                    .into(),
            );
        }
        let mut pool = BufferPoolConfig {
            policy: cache_policy,
            ..BufferPoolConfig::default()
        };
        if let Some(mib) = cache_mib {
            pool.memory_budget_bytes = mib
                .checked_mul(1024 * 1024)
                .ok_or("cache budget overflow")?;
        }
        config.buffer_pool = Some(pool);
    }
    if !(1..=MAX_FIXTURE_ROWS).contains(&config.rows)
        || !(1..=config.rows).contains(&scan_rows)
        || config.trials == 0
        || !(1..=64).contains(&readers)
        || !(1..=32_768).contains(&seed_batch_rows)
        || (random_inserts && seed_batch_rows > BASELINE.seed_batch_rows)
    {
        return Err("invalid rows, scan length, trial count, or reader count".into());
    }
    if !warmup && (!matches!(mode, Some(Mode::Wal)) || config.trials != 1 || !reads_only) {
        return Err("--cold-engine-cache requires --wal --reads-only and one trial".into());
    }
    if (borrowed && !matches!(mode, Some(Mode::Wal)))
        || (reads_only && !matches!(mode, Some(Mode::Wal | Mode::Relational)))
        || (readers != 1
            && !matches!(
                mode,
                Some(Mode::Wal | Mode::Transactions | Mode::Relational)
            ))
    {
        return Err("invalid read options for the selected mode".into());
    }
    let transaction_variants = usize::from(transaction_mix.is_some())
        + usize::from(version_pressure)
        + usize::from(transaction_scenarios);
    if (transaction_variants > 0 && !matches!(mode, Some(Mode::Transactions)))
        || transaction_variants > 1
        || transaction_mix.is_some_and(|percent| percent > 100)
        || (transaction_scenarios && config.rows < 2)
        || ((transaction_profile || !coalescing.is_zero()) && transaction_mix.is_none())
    {
        return Err("invalid transaction benchmark options".into());
    }
    if random_inserts && !matches!(mode, Some(Mode::Wal | Mode::Storage)) {
        return Err("--random-inserts requires --wal or --storage".into());
    }
    if matches!(mode, Some(Mode::DeltaCycle)) {
        return run_delta_cycle(config, compact_wal);
    }
    if compact_wal {
        return Err("--compact-wal requires --delta-cycle".into());
    }
    if matches!(mode, Some(Mode::Storage)) {
        if config.rows < config.updates as u32 {
            return Err("storage row count must cover the update fixture".into());
        }
        return run_storage(config, capture);
    }
    if capture.is_some() && !matches!(mode, Some(Mode::Relational)) {
        return Err("--capture-tree requires --storage or --relational".into());
    }
    if (!reads_only
        && matches!(mode, Some(Mode::Wal | Mode::Mixed))
        && config.rows < config.updates as u32)
        || (matches!(mode, Some(Mode::Queue)) && config.rows < 104)
    {
        return Err("row count must cover the update fixture".into());
    }
    if matches!(mode, Some(Mode::ScanAdmission)) {
        return run_scan_admission(config);
    }
    let queries = workload(config);
    println!(concat!(
        "backend,workload,trial,seed,rows,value_bytes,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,max_ns,",
        "key_updates,keys_per_commit,wal_sync_total_ns,journal_sync_total_ns,tree_sync_total_ns,",
        "slowest_wal_sync_ns,slowest_journal_sync_ns,slowest_tree_sync_ns,p999_ns"
    ));
    match mode {
        Some(Mode::Relational) => relational::run(config, &queries, capture, reads_only)?,
        Some(Mode::RelationalCacheCompare) => relational::compare_caches(config, &queries)?,
        Some(Mode::RelationalFixtures) => relational_fixtures::run(config, &queries)?,
        Some(Mode::Wal) => run_wal(config, &queries, borrowed, reads_only)?,
        Some(Mode::Queue) => run_queue(config)?,
        Some(Mode::Transactions) => {
            if let Some(percent) = transaction_mix {
                if !transaction_profile {
                    eprintln!(
                        "trial,write_percent,reads,writes,conflicts,retained_pages,history_bytes,cache_hits,cache_misses"
                    );
                }
                if percent == 100 {
                    config.lookups = config.updates.next_multiple_of(config.readers);
                }
            }
            let queries = if transaction_mix == Some(100) {
                workload(config)
            } else {
                queries
            };
            run_transactions(
                config,
                &queries,
                transaction_mix,
                version_pressure,
                transaction_scenarios,
                transaction_profile,
                coalescing,
            )?;
        }
        Some(Mode::Mixed) => run_mixed(config, &queries)?,
        Some(Mode::Checksum) => {
            let bytes: [u8; 8193] = std::array::from_fn(|i| ((i * 73) ^ (i >> 4)) as u8);
            for trial in 1..=config.trials {
                let result = time_trial(&queries.lookups, |_| -> Result<()> {
                    black_box(pincore::format::crc32c(black_box(&bytes[1..])));
                    Ok(())
                })?;
                print_trial(
                    "codec",
                    "crc32c_8192_bytes",
                    trial,
                    config.rows,
                    &result,
                    None,
                );
            }
        }
        Some(Mode::Storage | Mode::DeltaCycle | Mode::ScanAdmission) => {
            unreachable!("standalone mode already handled")
        }
        None => run_memory(config, &queries)?,
    }
    Ok(())
}

fn numeric_argument(
    args: &mut impl Iterator<Item = std::ffi::OsString>,
) -> std::result::Result<u32, Box<dyn Error>> {
    let value = args.next().ok_or("missing numeric argument")?;
    Ok(value.to_str().ok_or("invalid numeric argument")?.parse()?)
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
