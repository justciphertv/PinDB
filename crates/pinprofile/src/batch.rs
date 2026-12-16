// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Durable commit cost by batch size and key layout (Phase 13). One writer commits batches of
//! `K` new keys into a tree preloaded with `PINPROFILE_ROWS` (default 100000) keys of 80 bytes.
//! `sequential` batches append after the largest key; `scattered` batches spread their keys over
//! the whole key space, as secondary-index entries do. Each row: mean commit time, the
//! persistence phases from the profiling channel, and WAL bytes per commit.
//!
//! `PINPROFILE_BATCHES` (comma list, default `1,16,128,512,2000`) and `PINPROFILE_COMMITS`
//! (commits per configuration, default 20) shape the run.

use std::{env, sync::mpsc, time::Instant};

use pincore::{
    database::{CommitGroupSample, Database},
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
    println!(
        "layout,keys,commits,commit_us,staging_us,wal_append_us,wal_sync_us,journal_us,publication_us,wal_bytes_per_commit"
    );
    for layout in ["sequential", "scattered"] {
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
            for _ in 0..commits {
                let mut tx = db.begin_write()?;
                for _ in 0..k {
                    let id = if layout == "sequential" {
                        next += 1;
                        next
                    } else {
                        stride_seed = stride_seed
                            .wrapping_mul(6364136223846793005)
                            .wrapping_add(1442695040888963407);
                        ((stride_seed >> 33) % rows) * 2 + 1
                    };
                    tx.put(&key(id), &[9; 80])?;
                }
                let t0 = Instant::now();
                tx.commit()?;
                total += t0.elapsed().as_secs_f64();
            }
            let groups: Vec<CommitGroupSample> = receive.try_iter().collect();
            let mean = |f: &dyn Fn(&CommitGroupSample) -> Option<std::time::Duration>| {
                let v: Vec<f64> = groups
                    .iter()
                    .filter_map(f)
                    .map(|d| d.as_secs_f64())
                    .collect();
                v.iter().sum::<f64>() / v.len().max(1) as f64 * 1e6
            };
            println!(
                "{layout},{k},{commits},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0}",
                total / commits as f64 * 1e6,
                mean(&|g| Some(g.persistence.staging)),
                mean(&|g| g.persistence.wal_append),
                mean(&|g| g.persistence.wal_sync),
                mean(&|g| g.persistence.journal),
                mean(&|g| g.persistence.publication),
                wal_bytes(&wal_path).saturating_sub(wal_before) as f64 / commits as f64,
            );
            db.shutdown()?;
        }
    }
    Ok(())
}
