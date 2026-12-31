// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Rows that operators hold are held to the statement's memory limit while they are built. A
//! statement's rise in peak resident memory is measured on Linux.
#![cfg(target_os = "linux")]

use std::path::PathBuf;

use pincore::relational::Value;
use pincore::{
    database::TransactionConfig,
    relational::RelationalDatabase,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, QueryResult, Session};

/// The process's peak resident memory in bytes (`VmHWM`).
fn peak_resident() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap();
    let kib: usize = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    kib << 10
}

/// How far the process's peak resident memory rose above what it held when `work` started.
/// Linux resets the peak to the current size on writing 5 to `clear_refs`.
fn peak_of<T>(work: impl FnOnce() -> T) -> (T, usize) {
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    let before = peak_resident();
    let out = work();
    (out, peak_resident().saturating_sub(before))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-rowbudget-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [9; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        };
        RelationalDatabase::create(
            self.0.join("tree.pin"),
            self.0.join("pages.pin"),
            4096,
            start,
            TransactionConfig::default(),
        )
        .unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(session: &mut Session<'_>, sql: &str) -> QueryResult {
    session.execute(sql, &[]).unwrap_or_else(|error| {
        let start: String = sql.chars().take(200).collect();
        panic!("{start}: {error}")
    })
}

const LIMIT: usize = 16 << 20;

#[test]
fn a_projected_row_is_held_to_the_limit_while_it_is_built() {
    let scratch = Scratch::new("project");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY, b BLOB)");
    for id in 1..=2 {
        s.execute(
            &format!("INSERT INTO t VALUES ({id}, ?)"),
            &[Value::Blob(vec![7; 16])],
        )
        .unwrap();
    }
    // 64 copies of a 1 MiB parameter make a 64 MiB row, four times the limit.
    let params = vec![Value::Blob(vec![1; 1 << 20]); 64];
    let items = vec!["? || b"; 64].join(", ");
    let maxes = vec!["max(? || b)"; 64].join(", ");
    for sql in [
        format!("SELECT id, {items} FROM t ORDER BY id"),
        format!("SELECT DISTINCT id, {items} FROM t"),
        format!("SELECT id, {maxes} FROM t GROUP BY id"),
        format!(
            "SELECT a.id, {} FROM t a JOIN t c ON c.id = a.id ORDER BY 1",
            items.replace(" b", " a.b")
        ),
    ] {
        let tail = &sql[sql.len() - 20..];
        let mut limited = Session::with_limits(
            &db,
            Limits {
                max_result_bytes: LIMIT,
                ..Limits::DEFAULT
            },
        );
        let (result, peak) = peak_of(|| limited.execute(&sql, &params));
        let error = result.unwrap_err();
        assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{tail}: {error}");
        assert!(peak < 2 * LIMIT, "{tail}: {} MiB", peak >> 20);
    }
}
