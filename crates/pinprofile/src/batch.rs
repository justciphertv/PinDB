// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Durable commit cost by batch size and key layout (Phase 13). One writer commits batches of
//! `K` new keys into a tree preloaded with `PINPROFILE_ROWS` (default 100000) keys of 80 bytes.
//! `sequential` batches append after the largest key; `scattered` batches spread their keys over
//! the whole key space, as secondary-index entries do; `clustered` batches write runs of 16
//! adjacent keys at random points; `mixed` batches alternate sequential and scattered keys.
//! Each row: mean commit time, the persistence phases from the profiling channel, WAL bytes
//! per commit, and per-commit staging page counters (committed-page reads, re-reads made only
//! to check a reference before rewriting it, checks the stage could skip, staged reads, and
//! staged images rewritten in place).
//!
//! With `--features pincore/staging-profile`, the staging phases per commit (µs) follow:
//! B+ tree staging (`stage_us`) split into committed-page reads and decodes, node encodes
//! with checksums, page allocations and the remaining tree logic (`tree_us`); then stage
//! forks, WAL frame collection and serialization, and stage preparation. Without the feature
//! these columns are zero.
//!
//! `PINPROFILE_LAYOUTS` (comma list, default all four) selects layouts.
//!
//! `PINPROFILE_BATCHES` (comma list, default `1,16,128,512,2000`) and `PINPROFILE_COMMITS`
//! (commits per configuration, default 20) shape the run.

use std::{env, sync::mpsc, time::Instant};

use pincore::{
    StagingCounters,
    database::{CommitGroupSample, Database},
    staging_counters,
    wal_tree::WalTree,
};

use crate::commit::wal_bytes;
use crate::fixture::{BenchResult, config, files, max_pages};

fn key(id: u64) -> [u8; 8] {
    id.to_be_bytes()
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let commits: u64 = env::var("PINPROFILE_COMMITS").map_or(Ok(20), |v| v.parse())?;
    let batches: Vec<u64> = match env::var("PINPROFILE_BATCHES") {
        Ok(list) => list.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => vec![1, 16, 128, 512, 2000],
    };
    let layouts: Vec<String> = match env::var("PINPROFILE_LAYOUTS") {
        Ok(list) => list.split(',').map(str::to_owned).collect(),
        Err(_) => ["sequential", "scattered", "clustered", "mixed"]
            .map(str::to_owned)
            .to_vec(),
    };
    println!(
        "layout,keys,commits,commit_us,staging_us,wal_append_us,wal_sync_us,journal_us,publication_us,wal_bytes_per_commit,base_reads,check_reads,checks_skipped,staged_reads,in_place,node_copies,node_moves,stage_us,read_us,flush_us,alloc_us,tree_us,fork_us,frames_us,prepare_us,allocations"
    );
    for layout in layouts.iter().map(String::as_str) {
        for &k in &batches {
            let (tree_path, wal_path, start) = files(scratch, &format!("batch-{layout}-{k}"))?;
            let pages = max_pages(rows * 4);
            let tree = WalTree::create(&tree_path, &wal_path, pages, start)?;
            let (send, receive) = mpsc::sync_channel::<CommitGroupSample>(1 << 16);
            let db = Database::from_tree_profiled(tree, config(16), send)?;
            // Even ids are preloaded; scattered batches fill odd ids across the range.
            let mut id = 0;
            while id < rows {
                let mut tx = db.begin_write()?;
                for r in id..(id + 1000).min(rows) {
                    tx.put(&key(r * 2), &[7; 80])?;
                }
                tx.commit()?;
                id += 1000;
            }
            db.checkpoint()?;
            let _ = receive.try_iter().count();
            let wal_before = wal_bytes(&wal_path);
            let mut next = rows * 2;
            let mut stride_seed = 1u64;
            let mut total = 0.0;
            let counters_before = staging_counters();
            let mut random = || {
                stride_seed = stride_seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                stride_seed >> 33
            };
            for _ in 0..commits {
                let mut tx = db.begin_write()?;
                let mut run_start = 0;
                for i in 0..k {
                    let id = match layout {
                        "sequential" => {
                            next += 1;
                            next
                        }
                        "scattered" => (random() % rows) * 2 + 1,
                        "clustered" => {
                            if i % 16 == 0 {
                                run_start = random() % rows.saturating_sub(16).max(1);
                            }
                            (run_start + i % 16) * 2 + 1
                        }
                        "mixed" if i % 2 == 0 => {
                            next += 1;
                            next
                        }
                        "mixed" => (random() % rows) * 2 + 1,
                        other => return Err(format!("unknown layout {other}").into()),
                    };
                    tx.put(&key(id), &[9; 80])?;
                }
                let t0 = Instant::now();
                tx.commit()?;
                total += t0.elapsed().as_secs_f64();
            }
            let counters = delta(counters_before, staging_counters());
            let groups: Vec<CommitGroupSample> = receive.try_iter().collect();
            let mean = |f: &dyn Fn(&CommitGroupSample) -> Option<std::time::Duration>| {
                let v: Vec<f64> = groups
                    .iter()
                    .filter_map(f)
                    .map(|d| d.as_secs_f64())
                    .collect();
                v.iter().sum::<f64>() / v.len().max(1) as f64 * 1e6
            };
            let per = |n: u64| n as f64 / commits as f64;
            let us = |nanos: u64| nanos as f64 / commits as f64 / 1e3;
            println!(
                "{layout},{k},{commits},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.1}",
                total / commits as f64 * 1e6,
                mean(&|g| Some(g.persistence.staging)),
                mean(&|g| g.persistence.wal_append),
                mean(&|g| g.persistence.wal_sync),
                mean(&|g| g.persistence.journal),
                mean(&|g| g.persistence.publication),
                wal_bytes(&wal_path).saturating_sub(wal_before) as f64 / commits as f64,
                per(counters.base_reads),
                per(counters.check_reads),
                per(counters.checks_skipped),
                per(counters.staged_reads),
                per(counters.encoded_in_place),
                per(counters.node_copies),
                per(counters.node_moves),
                us(counters.stage_ns),
                us(counters.read_ns),
                us(counters.flush_ns),
                us(counters.alloc_ns),
                us(counters
                    .stage_ns
                    .saturating_sub(counters.read_ns + counters.flush_ns + counters.alloc_ns)),
                us(counters.fork_ns),
                us(counters.frames_ns),
                us(counters.prepare_ns),
                per(counters.allocations),
            );
            db.shutdown()?;
        }
    }
    Ok(())
}

fn delta(before: StagingCounters, after: StagingCounters) -> StagingCounters {
    StagingCounters {
        base_reads: after.base_reads - before.base_reads,
        staged_reads: after.staged_reads - before.staged_reads,
        check_reads: after.check_reads - before.check_reads,
        checks_skipped: after.checks_skipped - before.checks_skipped,
        encoded_in_place: after.encoded_in_place - before.encoded_in_place,
        node_copies: after.node_copies - before.node_copies,
        node_moves: after.node_moves - before.node_moves,
        stage_ns: after.stage_ns - before.stage_ns,
        read_ns: after.read_ns - before.read_ns,
        flush_ns: after.flush_ns - before.flush_ns,
        alloc_ns: after.alloc_ns - before.alloc_ns,
        fork_ns: after.fork_ns - before.fork_ns,
        frames_ns: after.frames_ns - before.frames_ns,
        prepare_ns: after.prepare_ns - before.prepare_ns,
        allocations: after.allocations - before.allocations,
    }
}
