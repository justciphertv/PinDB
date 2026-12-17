// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Snapshot reads that miss the buffer pool, concurrent with commit publication (Phase 13.6).
//!
//! A raw database of `PINPROFILE_ROWS` keys (default 200,000) with 400-byte values, larger
//! than its 16 MiB buffer pool, so random point reads miss and read the tree file. For each
//! mix and worker count (`PINPROFILE_WORKERS`, default 1, 2, 4, 8, 16, 32, 64), workers run
//! for `PINPROFILE_SECONDS` (default 2):
//!
//! - `read`: every worker reads random keys through its own snapshot (renewed every 64
//!   reads); one extra writer commits 16 random updates per transaction throughout.
//! - `write`: every worker commits 16 random updates per transaction.
//! - `mixed`: half the workers read, half write.
//!
//! Columns: reads and commits per second; read p50/p99 and commit p50/p99 (µs); the writer's
//! wait for the history write lock at publication (`gate_wait`, p50/p99/max, µs, from the
//! profiling channel); and the snapshot load counters (unlocked loads, retries, locked loads).

use std::{
    env,
    sync::{
        Barrier,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use pincore::{
    database::{CommitGroupSample, Database},
    wal_tree::WalTree,
};

use crate::fixture::{BenchResult, config, files, max_pages};

const VALUE: usize = 400;
// Hashed keys scatter every load commit across the tree; 1,000 keys per commit exceed the
// 1,024-page WAL batch limit once the tree has ~1,000 leaves (LimitExceeded from 20k rows).
const LOAD_BATCH: u64 = 100;

fn key(id: u64) -> [u8; 8] {
    (id.wrapping_mul(0x9e37_79b9_7f4a_7c15)).to_be_bytes()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(200_000), |v| v.parse())?;
    let seconds: f64 = env::var("PINPROFILE_SECONDS").map_or(Ok(2.0), |v| v.parse())?;
    let workers: Vec<usize> = match env::var("PINPROFILE_WORKERS") {
        Ok(list) => list.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => vec![1, 2, 4, 8, 16, 32, 64],
    };
    let mixes: Vec<String> = match env::var("PINPROFILE_MIXES") {
        Ok(list) => list.split(',').map(str::to_owned).collect(),
        Err(_) => ["read", "write", "mixed"].map(str::to_owned).to_vec(),
    };
    let (tree_path, wal_path, start) = files(scratch, "snapio")?;
    let tree = WalTree::create(&tree_path, &wal_path, max_pages(rows * 6), start)?;
    let (send, receive) = mpsc::sync_channel::<CommitGroupSample>(1 << 20);
    let db = Database::from_tree_profiled(tree, config(16), send)?;
    let mut id = 0;
    while id < rows {
        let mut tx = db.begin_write()?;
        for r in id..(id + LOAD_BATCH).min(rows) {
            tx.put(&key(r), &[7; VALUE])?;
        }
        tx.commit()?;
        id += LOAD_BATCH;
    }
    db.checkpoint()?;
    println!(
        "mix,workers,reads_per_s,commits_per_s,read_p50_us,read_p99_us,commit_p50_us,commit_p99_us,gate_wait_p50_us,gate_wait_p99_us,gate_wait_max_us,unlocked_loads,load_retries,locked_loads,pool_misses"
    );
    for mix in &mixes {
        for &n in &workers {
            let (readers, writers) = match mix.as_str() {
                "read" => (n, 1),
                "write" => (0, n),
                "mixed" => (n.div_ceil(2), (n / 2).max(1)),
                other => return Err(format!("unknown mix {other}").into()),
            };
            let _ = receive.try_iter().count();
            let before = db.stats()?;
            let stop = AtomicBool::new(false);
            let ready = Barrier::new(readers + writers + 1);
            let (reads, commits) = thread::scope(|scope| {
                let mut handles = Vec::new();
                for worker in 0..readers + writers {
                    let (db, stop, ready) = (&db, &stop, &ready);
                    handles.push(scope.spawn(move || -> (bool, Vec<f64>) {
                        let reader = worker < readers;
                        let mut rng = Rng(0x2545_f491_4f6c_dd1d ^ ((worker as u64 + 1) * 7919));
                        let mut latencies = Vec::new();
                        ready.wait();
                        while !stop.load(Ordering::Relaxed) {
                            if reader {
                                let view = db.begin_read().expect("snapshot");
                                for _ in 0..64 {
                                    let t = Instant::now();
                                    let found = view.with_value(&key(rng.below(rows)), |v| v.len());
                                    latencies.push(t.elapsed().as_secs_f64() * 1e6);
                                    assert_eq!(found.expect("read"), Some(VALUE));
                                }
                            } else {
                                let t = Instant::now();
                                let mut tx = db.begin_write().expect("writer");
                                for _ in 0..16 {
                                    tx.put(&key(rng.below(rows)), &[9; VALUE]).expect("put");
                                }
                                // Workers update random keys, so first-committer-wins conflicts
                                // are possible; they count as attempts, not commits.
                                if tx.commit().is_ok() {
                                    latencies.push(t.elapsed().as_secs_f64() * 1e6);
                                }
                            }
                        }
                        (reader, latencies)
                    }));
                }
                ready.wait();
                thread::sleep(Duration::from_secs_f64(seconds));
                stop.store(true, Ordering::Relaxed);
                let (mut reads, mut commits) = (Vec::new(), Vec::new());
                for handle in handles {
                    let (reader, latencies) = handle.join().expect("worker");
                    if reader {
                        reads.extend(latencies);
                    } else {
                        commits.extend(latencies);
                    }
                }
                (reads, commits)
            });
            let after = db.stats()?;
            let mut reads = reads;
            let mut commits = commits;
            reads.sort_by(f64::total_cmp);
            commits.sort_by(f64::total_cmp);
            let mut gate: Vec<f64> = receive
                .try_iter()
                .map(|g| g.publication_gate_wait.as_secs_f64() * 1e6)
                .collect();
            gate.sort_by(f64::total_cmp);
            println!(
                "{mix},{n},{:.0},{:.0},{:.1},{:.1},{:.0},{:.0},{:.1},{:.1},{:.1},{},{},{},{}",
                reads.len() as f64 / seconds,
                commits.len() as f64 / seconds,
                percentile(&reads, 0.5),
                percentile(&reads, 0.99),
                percentile(&commits, 0.5),
                percentile(&commits, 0.99),
                percentile(&gate, 0.5),
                percentile(&gate, 0.99),
                gate.last().copied().unwrap_or(0.0),
                after.unlocked_page_loads - before.unlocked_page_loads,
                after.page_load_retries - before.page_load_retries,
                after.locked_page_loads - before.locked_page_loads,
                after.buffer_pool.reads.misses - before.buffer_pool.reads.misses,
            );
        }
    }
    db.shutdown()?;
    Ok(())
}
