// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Durable commit qualification (Phase 12H). `N` writer threads each update their own 64 keys
//! (no conflicts) with 64-byte values, one durable transaction per update, through the shared
//! `Database` coordinator. The journal mode is a build choice: the default build uses a buffered
//! journal flush, a `--features pincore/windows-direct-journal` build a write-through journal
//! slot, so run this mode from both binaries with identical settings.
//!
//! `PINPROFILE_WRITERS` (comma list, default `1,2,4,8,16,32`) and `PINPROFILE_OPS` (total
//! commits per writer count, default 2000) shape the run. `PINPROFILE_COALESCE_US` sets the
//! optional commit-coalescing window (default 0, immediate drain). Each writer count uses a fresh
//! database. Output CSV, one row per writer count:
//!
//! * `tx_per_s`: committed transactions per wall-clock second.
//! * `p50_us` … `max_us`: client latency of `begin_write` + `put` + `commit`.
//! * `groups`, `mean_group`: commit groups observed by the profiling channel and their mean size.
//! * `wal_sync_p50_us`, `journal_p50_us`, `journal_p99_us`: per-group persistence phases.
//! * `wal_bytes_per_tx`: WAL file growth per commit (both generations).
//! * `checkpoint_ms`, `reopen_ms`: a checkpoint after the run, then shutdown and a timed reopen.

use std::{
    env, fs,
    path::Path,
    sync::{Arc, Barrier, mpsc},
    thread,
    time::{Duration, Instant},
};

use pincore::{
    database::{CommitGroupSample, Database},
    wal_tree::WalTree,
};

use crate::fixture::{BenchResult, config, files};

const KEYS_PER_WRITER: u64 = 64;

fn key(writer: u64, slot: u64) -> [u8; 8] {
    (writer * 1_000_000 + slot).to_be_bytes()
}

pub(crate) fn wal_bytes(wal: &Path) -> u64 {
    let alternate = {
        let mut name = wal.as_os_str().to_owned();
        name.push(".alternate");
        name
    };
    [wal.to_path_buf(), alternate.into()]
        .iter()
        .filter_map(|p| fs::metadata(p).ok())
        .map(|m| m.len())
        .sum()
}

fn pct(sorted: &[Duration], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q) as usize].as_secs_f64() * 1e6
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let writers: Vec<u64> = match env::var("PINPROFILE_WRITERS") {
        Ok(list) => list.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => vec![1, 2, 4, 8, 16, 32],
    };
    let total: u64 = env::var("PINPROFILE_OPS").map_or(Ok(2000), |v| v.parse())?;
    let window =
        Duration::from_micros(env::var("PINPROFILE_COALESCE_US").map_or(Ok(0), |v| v.parse())?);
    println!(
        "writers,ops,elapsed_s,tx_per_s,p50_us,p95_us,p99_us,max_us,groups,mean_group,wal_sync_p50_us,journal_p50_us,journal_p99_us,wal_bytes_per_tx,checkpoint_ms,reopen_ms"
    );
    for (run, &count) in writers.iter().enumerate() {
        let (tree_path, wal_path, start) = files(scratch, &format!("commit-{run}-{count}"))?;
        let tree = WalTree::create(&tree_path, &wal_path, 4096, start)?;
        let (send, receive) = mpsc::sync_channel::<CommitGroupSample>(1 << 20);
        let db = Database::from_tree_coalesced(tree, config(16), window, Some(send))?;
        {
            let mut seed = db.begin_write()?;
            for writer in 0..count {
                for slot in 0..KEYS_PER_WRITER {
                    seed.put(&key(writer, slot), &[0; 64])?;
                }
            }
            seed.commit()?;
        }
        db.checkpoint()?;
        let _ = receive.try_iter().count();
        let wal_before = wal_bytes(&wal_path);

        let per_writer = (total / count).max(1);
        let ready = Arc::new(Barrier::new(count as usize + 1));
        let mut handles = Vec::new();
        for writer in 0..count {
            let db = db.clone();
            let ready = Arc::clone(&ready);
            handles.push(thread::spawn(move || -> Result<Vec<Duration>, String> {
                let mut samples = Vec::with_capacity(per_writer as usize);
                let mut value = [0u8; 64];
                ready.wait();
                for op in 0..per_writer {
                    value[..8].copy_from_slice(&op.to_le_bytes());
                    let t0 = Instant::now();
                    let mut tx = db.begin_write().map_err(|e| e.to_string())?;
                    tx.put(&key(writer, op % KEYS_PER_WRITER), &value)
                        .map_err(|e| e.to_string())?;
                    tx.commit().map_err(|e| e.to_string())?;
                    samples.push(t0.elapsed());
                }
                Ok(samples)
            }));
        }
        ready.wait();
        let began = Instant::now();
        let mut latencies = Vec::new();
        for handle in handles {
            latencies.extend(handle.join().map_err(|_| "writer panicked")??);
        }
        let elapsed = began.elapsed();
        let ops = latencies.len() as u64;
        latencies.sort();

        let groups: Vec<CommitGroupSample> = receive.try_iter().collect();
        let requests: usize = groups.iter().map(|g| g.requests).sum();
        if requests as u64 != ops {
            return Err(
                format!("{count} writers: {requests} grouped requests, {ops} commits").into(),
            );
        }
        let mut wal_sync: Vec<Duration> = groups
            .iter()
            .filter_map(|g| g.persistence.wal_sync)
            .collect();
        let mut journal: Vec<Duration> = groups
            .iter()
            .filter_map(|g| g.persistence.journal)
            .collect();
        wal_sync.sort();
        journal.sort();
        let wal_growth = wal_bytes(&wal_path).saturating_sub(wal_before);

        let t0 = Instant::now();
        db.checkpoint()?;
        let checkpoint = t0.elapsed();
        db.shutdown()?;
        let t0 = Instant::now();
        let reopened = WalTree::open(&tree_path, &wal_path, 4096, start)?;
        let reopen = t0.elapsed();
        // Every writer's last value must have survived the reopen.
        for writer in 0..count {
            let last = per_writer - 1;
            let got = reopened
                .get(&key(writer, last % KEYS_PER_WRITER))?
                .ok_or("missing key after reopen")?;
            if got[..8] != last.to_le_bytes() {
                return Err("stale value after reopen".into());
            }
        }
        drop(reopened);
        let _ = fs::remove_dir_all(tree_path.parent().unwrap_or(scratch));

        println!(
            "{count},{ops},{:.3},{:.0},{:.1},{:.1},{:.1},{:.1},{},{:.2},{:.1},{:.1},{:.1},{:.0},{:.2},{:.2}",
            elapsed.as_secs_f64(),
            ops as f64 / elapsed.as_secs_f64(),
            pct(&latencies, 0.50),
            pct(&latencies, 0.95),
            pct(&latencies, 0.99),
            pct(&latencies, 1.0),
            groups.len(),
            requests as f64 / groups.len().max(1) as f64,
            pct(&wal_sync, 0.50),
            pct(&journal, 0.50),
            pct(&journal, 0.99),
            wal_growth as f64 / ops as f64,
            checkpoint.as_secs_f64() * 1e3,
            reopen.as_secs_f64() * 1e3,
        );
    }
    Ok(())
}
