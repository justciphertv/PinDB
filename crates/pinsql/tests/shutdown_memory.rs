// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A database that loads rows on the calling thread and shuts down gives that memory back to the
//! operating system (ADR 0031). Only glibc keeps it otherwise, so only Linux with glibc checks.
//! This file holds one test, so no other test allocates in the process while it measures.

#![cfg(all(target_os = "linux", target_env = "gnu"))]

use std::fs;
use std::path::PathBuf;

use pincore::{
    btree::BufferPoolConfig,
    database::TransactionConfig,
    relational::{RelationalDatabase, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::Session;

// Enough rows that the load grows the process well past what stays resident after any
// shutdown (compact leaves need fewer pages for the same rows).
const ROWS: u64 = 100_000;
const BATCH: u64 = 800;

/// The resident set of this process, in KiB.
fn resident_kib() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
fn shutdown_returns_the_memory_of_a_load_on_the_calling_thread() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("pinsql-shutdown-memory-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let start = WalStart {
        identity: WalIdentity {
            database_id: [7; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 16 << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let before = resident_kib();
    let db = RelationalDatabase::create(dir.join("tree"), dir.join("wal"), 32_768, start, config)
        .unwrap();
    let mut session = Session::new(&db);
    session
        .execute("CREATE TABLE items (id BIGINT PRIMARY KEY, email TEXT NOT NULL, score BIGINT NOT NULL)", &[])
        .unwrap();
    session
        .execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])
        .unwrap();
    session
        .execute("CREATE INDEX by_score ON items (score)", &[])
        .unwrap();
    drop(session);
    let mut id = 0;
    while id < ROWS {
        let end = (id + BATCH).min(ROWS);
        let emails: Vec<String> = (id..end).map(|row| format!("u{row:08}@x.test")).collect();
        let rows: Vec<[ValueRef<'_>; 3]> = (id..end)
            .zip(&emails)
            .map(|(row, email)| {
                [
                    ValueRef::Int64(row as i64),
                    ValueRef::Text(email),
                    ValueRef::Int64((row.wrapping_mul(0x9E37_79B9) % ROWS) as i64),
                ]
            })
            .collect();
        let mut tx = db.begin_write().unwrap();
        tx.open_table("public", "items")
            .unwrap()
            .insert_batch(rows.iter().map(|row| row.as_slice()))
            .unwrap();
        tx.commit().unwrap();
        id = end;
    }
    let loaded = resident_kib();
    db.shutdown().unwrap();
    let after = resident_kib();
    fs::remove_dir_all(&dir).unwrap();
    // Measured on a Linux cloud VM with 60,000 rows: 16 MiB grown, 5 MiB still resident after
    // shutdown with the release and 14 MiB without it. Compact leaves grew the process only about
    // 10 MiB for those rows, too close to what stays resident, so the test now loads 100,000.
    let grown = loaded.saturating_sub(before);
    assert!(
        grown > 8 << 10,
        "the load grew the process by only {grown} KiB"
    );
    assert!(
        after.saturating_sub(before) < grown / 2,
        "{before} KiB before the load, {loaded} KiB loaded, {after} KiB after shutdown"
    );
}
