// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! B+ tree leaf occupancy by insert workload (Phase 13.6D, stage B). Each workload commits
//! batches of keys through the real staging path, then validates the tree and reports leaf
//! and interior fill. Keys are 12 to 24 bytes, the sizes key format 2 produces for rows and
//! index entries; values are small, as index entries' are.
//!
//! - `sequential`: one namespace, ascending ids.
//! - `random`: one namespace, uniformly random ids.
//! - `clustered`: runs of 16 adjacent ids at random points.
//! - `interleaved`: three namespaces appended in step, as a table and two secondary indexes
//!   over ascending values share one tree (each namespace has others after it).
//! - `varlen`: random ids with values of 0 to 200 bytes.
//! - `churn`: random inserts, then random deletes of half the keys and as many new inserts,
//!   repeated.
//!
//! `PINPROFILE_ROWS` (default 200000), `PINPROFILE_BATCH` (default 500) and
//! `PINPROFILE_WORKLOADS` (comma list) shape the run.

use std::env;

use std::time::Instant;

use pincore::{btree::balance_stats, database::Database, wal_tree::WalTree};

use crate::fixture::{BenchResult, config, files};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn key(namespace: u8, id: u64) -> Vec<u8> {
    let mut key = vec![namespace, 0x01, namespace];
    key.extend_from_slice(&id.to_be_bytes()[2..]);
    key
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(200_000), |v| v.parse())?;
    let batch: u64 = env::var("PINPROFILE_BATCH").map_or(Ok(500), |v| v.parse())?;
    let workloads: Vec<String> = match env::var("PINPROFILE_WORKLOADS") {
        Ok(list) => list.split(',').map(str::to_owned).collect(),
        Err(_) => [
            "sequential",
            "random",
            "clustered",
            "interleaved",
            "varlen",
            "churn",
        ]
        .map(str::to_owned)
        .to_vec(),
    };
    println!(
        "workload,rows,batch,entries,height,leaf_pages,interior_pages,leaf_fill,interior_fill,\
         nonroot_interior_fill,inserts,deletes,splits_per_1k_inserts,three_way_per_1k_inserts,\
         redistributions_per_1k_inserts,moved_records,merges_per_1k_deletes,\
         wal_bytes,wal_bytes_per_insert,commit_ms"
    );
    for workload in workloads.iter().map(String::as_str) {
        let (tree_path, wal_path, start) = files(scratch, &format!("fill-{workload}"))?;
        let pages = (rows / 8) as usize + 4096;
        let tree = WalTree::create(&tree_path, &wal_path, pages, start)?;
        let db = Database::from_tree(tree, config(64))?;
        let mut rng = Rng(0xf111);
        let mut live: Vec<Vec<u8>> = Vec::new();
        let mut done = 0;
        let mut next = 0u64;
        let mut deletes = 0u64;
        let before = balance_stats();
        let mut commit_time = std::time::Duration::ZERO;
        while done < rows {
            let mut tx = db.begin_write()?;
            let n = batch.min(rows - done);
            let mut run_start = 0;
            for i in 0..n {
                let (key, value) = match workload {
                    "sequential" => {
                        next += 1;
                        (key(0x21, next), vec![1; 8])
                    }
                    "random" => (key(0x21, rng.next() >> 16), vec![1; 8]),
                    "clustered" => {
                        if i % 16 == 0 {
                            run_start = rng.next() >> 20;
                        }
                        (key(0x21, run_start + i % 16), vec![1; 8])
                    }
                    "interleaved" => {
                        let namespace = 0x20 + (i % 3) as u8;
                        if i % 3 == 0 {
                            next += 1;
                        }
                        let value = if namespace == 0x20 {
                            vec![2; 60]
                        } else {
                            vec![1; 8]
                        };
                        (key(namespace, next), value)
                    }
                    "varlen" => {
                        let len = (rng.next() % 201) as usize;
                        (key(0x21, rng.next() >> 16), vec![3; len])
                    }
                    "churn" => (key(0x21, rng.next() >> 16), vec![1; 8]),
                    other => return Err(format!("unknown workload {other}").into()),
                };
                if workload == "churn" {
                    live.push(key.clone());
                }
                tx.put(&key, &value)?;
            }
            let started = Instant::now();
            tx.commit()?;
            commit_time += started.elapsed();
            done += n;
            // Churn: after each quarter of the rows, delete half the live keys at random.
            if workload == "churn" && done % (rows / 4).max(1) < batch {
                let mut doomed = Vec::new();
                live.retain(|key| {
                    let keep = rng.next().is_multiple_of(2);
                    if !keep {
                        doomed.push(key.clone());
                    }
                    keep
                });
                for chunk in doomed.chunks(batch as usize) {
                    let mut tx = db.begin_write()?;
                    for key in chunk {
                        tx.delete(key)?;
                    }
                    deletes += chunk.len() as u64;
                    let started = Instant::now();
                    tx.commit()?;
                    commit_time += started.elapsed();
                }
            }
        }
        let after = balance_stats();
        // Checkpoint counters can trail the last commit reply by one group (documented in
        // CheckpointStats), so this may miss the final batch's bytes.
        let wal_bytes = db.stats()?.checkpoint.wal_bytes_appended;
        db.shutdown()?;
        let tree = WalTree::open(&tree_path, &wal_path, pages, start)?;
        let stats = tree.validate()?;
        let per_k = |count: u64, of: u64| count as f64 * 1000.0 / of.max(1) as f64;
        println!(
            "{workload},{rows},{batch},{},{},{},{},{:.3},{:.3},{},{rows},{deletes},{:.2},{:.2},{:.2},{},{:.2},{wal_bytes},{:.1},{:.1}",
            stats.entries,
            stats.height,
            stats.leaf_pages,
            stats.interior_pages,
            stats.leaf_fill(),
            stats.interior_fill(),
            stats
                .nonroot_interior_fill()
                .map_or_else(|| "na".to_owned(), |fill| format!("{fill:.3}")),
            per_k(after.splits - before.splits, rows),
            per_k(after.three_way - before.three_way, rows),
            per_k(after.redistributions - before.redistributions, rows),
            after.moved_records - before.moved_records,
            per_k(after.merges - before.merges, deletes),
            wal_bytes as f64 / rows as f64,
            commit_time.as_secs_f64() * 1000.0,
        );
        drop(tree);
        std::fs::remove_dir_all(tree_path.parent().ok_or("scratch")?)?;
    }
    Ok(())
}
