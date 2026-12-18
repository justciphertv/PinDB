// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Automatic checkpointing against `CheckpointPolicy::MANUAL` (Phase 13.6A).
//!
//! Each cell loads a raw database of `PINPROFILE_ROWS` hashed keys (default 100,000) with
//! 100-byte values under the manual policy, checkpoints, shuts down, and reopens it under the
//! policy being measured. `W` writers then commit one random update per durable transaction
//! and `PINPROFILE_READERS` readers (default 2) read random keys, each through a fresh
//! snapshot, for `PINPROFILE_SECONDS` (default 10). Policies (`PINPROFILE_POLICIES`, default
//! `manual,16,32,64,128,256`) are WAL-byte thresholds in MiB; `PINPROFILE_WRITERS` defaults to
//! `1,4,8,16,32,64`. `PINPROFILE_CACHE_MIB` sets the buffer pool (default 16).
//!
//! The measured policies never checkpoint on shutdown, so the reopen after the cell replays the
//! WAL written since the last checkpoint: `recovery_ms` is the cost of opening after a crash at
//! the end of the run. The shutdown checkpoint itself is measured by the lifecycle tests.
//!
//! Columns: durable `tx_per_s`; commit latency p50/p95/p99/p99.9/max (µs); `conflicts` (first
//! committer wins on a shared key; not retried); automatic checkpoints, their total and longest
//! duration (ms); mean commit group size and the p99/max queue wait of a group's first request
//! (µs, the writer blocking behind the worker, including checkpoints); reads per second and read
//! p50/p99/p99.9 (µs, every 16th read); peak WAL file bytes (both generations, sampled every 20 ms) and WAL bytes
//! appended per commit; `recovery_ms`; peak live heap (sampled every 20 ms, MiB); and on Linux
//! `io_write_mib`, bytes the process wrote to storage during the cell from `/proc/self/io`
//! (`-1` elsewhere), and `write_amp`, that figure over the logical bytes committed (key + value
//! per update).

use std::{
    env, fs,
    path::Path,
    sync::{
        Arc, Barrier,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use pincore::{
    database::{CheckpointPolicy, CommitGroupSample, Database, DatabaseError},
    wal_tree::WalTree,
};

use crate::{
    alloc,
    fixture::{BenchResult, config, files, max_pages},
};

const VALUE: usize = 100;
const LOAD_BATCH: u64 = 100;

fn key(id: u64) -> [u8; 8] {
    id.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_be_bytes()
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

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn dir_wal_bytes(dir: &Path) -> u64 {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().starts_with("wal"))
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum()
    })
}

/// Bytes this process has caused to be written to storage, where the OS reports it.
fn io_write_bytes() -> Option<u64> {
    let text = fs::read_to_string("/proc/self/io").ok()?;
    text.lines()
        .find_map(|line| line.strip_prefix("write_bytes:"))
        .and_then(|v| v.trim().parse().ok())
}

fn policy(name: &str) -> BenchResult<CheckpointPolicy> {
    if name == "manual" {
        return Ok(CheckpointPolicy::MANUAL);
    }
    let mib: u64 = name.parse()?;
    Ok(CheckpointPolicy {
        wal_bytes: Some(mib << 20),
        commits: None,
        on_shutdown: false,
    })
}

/// A writer's commit latencies (µs), conflict count and last acknowledged `(slot, value)`.
type WriterOutcome = (Vec<f64>, u64, Option<(u64, u64)>);

pub fn run(scratch: &Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let seconds: f64 = env::var("PINPROFILE_SECONDS").map_or(Ok(10.0), |v| v.parse())?;
    let readers: usize = env::var("PINPROFILE_READERS").map_or(Ok(2), |v| v.parse())?;
    let cache: usize = env::var("PINPROFILE_CACHE_MIB").map_or(Ok(16), |v| v.parse())?;
    let writers: Vec<usize> = match env::var("PINPROFILE_WRITERS") {
        Ok(list) => list.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => vec![1, 4, 8, 16, 32, 64],
    };
    let policies: Vec<String> = match env::var("PINPROFILE_POLICIES") {
        Ok(list) => list.split(',').map(str::to_owned).collect(),
        Err(_) => ["manual", "16", "32", "64", "128", "256"]
            .map(str::to_owned)
            .to_vec(),
    };
    alloc::set_counting(false);
    println!(
        "policy,writers,readers,tx_per_s,commit_p50_us,commit_p95_us,commit_p99_us,commit_p999_us,commit_max_us,conflicts,checkpoints,checkpoint_total_ms,checkpoint_max_ms,mean_group,queue_wait_p99_us,queue_wait_max_us,reads_per_s,read_p50_us,read_p99_us,read_p999_us,wal_peak_mib,wal_bytes_per_tx,recovery_ms,peak_heap_mib,io_write_mib,write_amp"
    );
    for (cell, name) in policies
        .iter()
        .flat_map(|p| writers.iter().map(move |&w| (p, w)))
        .enumerate()
    {
        let (policy_name, writer_count) = name;
        let measured = policy(policy_name)?;
        let (tree_path, wal_path, start) = files(scratch, &format!("ckpt-{cell}"))?;
        let dir = tree_path.parent().ok_or("no parent")?.to_path_buf();
        let tree = WalTree::create(&tree_path, &wal_path, max_pages(rows * 6), start)?;
        let mut load_config = config(cache);
        load_config.checkpoint = CheckpointPolicy::MANUAL;
        let db = Database::from_tree(tree, load_config)?;
        let mut id = 0;
        while id < rows {
            let mut tx = db.begin_write()?;
            for r in id..(id + LOAD_BATCH).min(rows) {
                tx.put(&key(r), &[7; VALUE])?;
            }
            tx.commit()?;
            id += LOAD_BATCH;
        }
        // Rotation (not a plain checkpoint) leaves an empty active WAL, so the measured cell
        // starts without the load's WAL bytes on disk.
        db.rotate_wal()?;
        db.shutdown()?;

        let tree = WalTree::open(&tree_path, &wal_path, max_pages(rows * 6), start)?;
        let mut run_config = config(cache);
        run_config.checkpoint = measured;
        let (send, receive) = mpsc::sync_channel::<CommitGroupSample>(1 << 17);
        let db = Database::from_tree_coalesced(tree, run_config, Duration::ZERO, Some(send))?;
        let base_live = alloc::reset_peak();
        let io_before = io_write_bytes();

        let stop = Arc::new(AtomicBool::new(false));
        let ready = Arc::new(Barrier::new(writer_count + readers + 2));
        let wal_peak = Arc::new(AtomicU64::new(0));
        let heap_peak = Arc::new(AtomicU64::new(0));
        let monitor = {
            let (stop, ready, wal_peak, heap_peak, dir) = (
                Arc::clone(&stop),
                Arc::clone(&ready),
                Arc::clone(&wal_peak),
                Arc::clone(&heap_peak),
                dir.clone(),
            );
            thread::spawn(move || {
                ready.wait();
                while !stop.load(Ordering::Relaxed) {
                    wal_peak.fetch_max(dir_wal_bytes(&dir), Ordering::Relaxed);
                    heap_peak.fetch_max(alloc::live() as u64, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(20));
                }
            })
        };
        let mut writer_handles = Vec::new();
        for w in 0..writer_count {
            let (db, stop, ready) = (db.clone(), Arc::clone(&stop), Arc::clone(&ready));
            writer_handles.push(thread::spawn(move || -> Result<WriterOutcome, String> {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d ^ ((w as u64 + 1) << 20));
                let (mut samples, mut conflicts, mut last) = (Vec::new(), 0, None);
                let mut value = [0u8; VALUE];
                let mut op = 0u64;
                ready.wait();
                while !stop.load(Ordering::Relaxed) {
                    let r = rng.below(rows);
                    op += 1;
                    value[..8].copy_from_slice(&((w as u64) << 40 | op).to_le_bytes());
                    let t0 = Instant::now();
                    let mut tx = db.begin_write().map_err(|e| e.to_string())?;
                    tx.put(&key(r), &value).map_err(|e| e.to_string())?;
                    match tx.commit() {
                        Ok(_) => {
                            samples.push(t0.elapsed().as_secs_f64() * 1e6);
                            last = Some((r, (w as u64) << 40 | op));
                        }
                        Err(DatabaseError::Conflict) => conflicts += 1,
                        Err(e) => return Err(e.to_string()),
                    }
                }
                Ok((samples, conflicts, last))
            }));
        }
        let mut reader_handles = Vec::new();
        for r in 0..readers {
            let (db, stop, ready) = (db.clone(), Arc::clone(&stop), Arc::clone(&ready));
            reader_handles.push(thread::spawn(move || -> Result<(Vec<f64>, u64), String> {
                let mut rng = Rng(0x9e37_79b9 ^ ((r as u64 + 7) << 24));
                let (mut samples, mut count) = (Vec::new(), 0u64);
                ready.wait();
                while !stop.load(Ordering::Relaxed) {
                    count += 1;
                    let t0 = Instant::now();
                    let snapshot = db.begin_read().map_err(|e| e.to_string())?;
                    snapshot
                        .get(&key(rng.below(rows)))
                        .map_err(|e| e.to_string())?
                        .ok_or("missing key")?;
                    drop(snapshot);
                    // Every 16th latency, so sample storage does not dominate the heap peak.
                    if count % 16 == 0 {
                        samples.push(t0.elapsed().as_secs_f64() * 1e6);
                    }
                }
                Ok((samples, count))
            }));
        }
        ready.wait();
        let began = Instant::now();
        thread::sleep(Duration::from_secs_f64(seconds));
        stop.store(true, Ordering::Relaxed);
        let (mut commits, mut conflicts, mut lasts) = (Vec::new(), 0, Vec::new());
        for handle in writer_handles {
            let (samples, c, last) = handle.join().map_err(|_| "writer panicked")??;
            commits.extend(samples);
            conflicts += c;
            lasts.extend(last);
        }
        let (mut reads, mut read_count) = (Vec::new(), 0u64);
        for handle in reader_handles {
            let (samples, count) = handle.join().map_err(|_| "reader panicked")??;
            reads.extend(samples);
            read_count += count;
        }
        let elapsed = began.elapsed().as_secs_f64();
        monitor.join().map_err(|_| "monitor panicked")?;
        let stats = db.stats()?.checkpoint;
        let io_after = io_write_bytes();
        let groups: Vec<CommitGroupSample> = receive.try_iter().collect();
        let mut waits: Vec<f64> = groups
            .iter()
            .map(|g| g.max_queue_wait.as_secs_f64() * 1e6)
            .collect();
        let grouped: usize = groups.iter().map(|g| g.requests).sum();
        commits.sort_by(f64::total_cmp);
        reads.sort_by(f64::total_cmp);
        waits.sort_by(f64::total_cmp);
        db.shutdown()?;

        let t0 = Instant::now();
        let reopened = WalTree::open(&tree_path, &wal_path, max_pages(rows * 6), start)?;
        let recovery = t0.elapsed();
        // Every writer's last acknowledged key is present and holds a value some writer
        // committed. (Another writer may have replaced it later, so exact values are checked
        // by the recovery tests, not here.)
        for (r, _) in &lasts {
            let got = reopened.get(&key(*r))?.ok_or("missing key after reopen")?;
            let stored = u64::from_le_bytes(got[..8].try_into()?);
            if stored >> 40 >= writer_count as u64 || stored & ((1 << 40) - 1) == 0 {
                return Err(format!("key {r}: unexpected stored tag {stored:#x}").into());
            }
        }
        drop(reopened);
        let _ = fs::remove_dir_all(&dir);

        let ops = commits.len() as f64;
        let io = match (io_before, io_after) {
            (Some(a), Some(b)) => Some(b.saturating_sub(a)),
            _ => None,
        };
        let logical = ops * (8 + VALUE) as f64;
        println!(
            "{policy_name},{writer_count},{readers},{:.0},{:.1},{:.1},{:.1},{:.1},{:.1},{conflicts},{},{:.1},{:.1},{:.2},{:.1},{:.1},{:.0},{:.1},{:.1},{:.1},{:.1},{:.0},{:.1},{:.1},{},{}",
            ops / elapsed,
            pct(&commits, 0.50),
            pct(&commits, 0.95),
            pct(&commits, 0.99),
            pct(&commits, 0.999),
            commits.last().copied().unwrap_or(0.0),
            stats.automatic,
            stats.automatic_micros as f64 / 1e3,
            stats.max_micros as f64 / 1e3,
            grouped as f64 / groups.len().max(1) as f64,
            pct(&waits, 0.99),
            waits.last().copied().unwrap_or(0.0),
            read_count as f64 / elapsed,
            pct(&reads, 0.50),
            pct(&reads, 0.99),
            pct(&reads, 0.999),
            wal_peak.load(Ordering::Relaxed) as f64 / (1 << 20) as f64,
            stats.wal_bytes_appended as f64 / ops.max(1.0),
            recovery.as_secs_f64() * 1e3,
            heap_peak.load(Ordering::Relaxed).max(base_live as u64) as f64 / (1 << 20) as f64,
            io.map_or("-1".to_owned(), |b| format!(
                "{:.1}",
                b as f64 / (1 << 20) as f64
            )),
            io.map_or("-1".to_owned(), |b| format!(
                "{:.2}",
                b as f64 / logical.max(1.0)
            )),
        );
    }
    Ok(())
}
