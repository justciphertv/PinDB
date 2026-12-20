// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The owned SQL point-read fast path honors `Limits::max_result_bytes` exactly like the
//! generic executor.

use std::mem::size_of;
use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-budget-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn database(scratch: &Scratch) -> RelationalDatabase {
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
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        512,
        start,
        TransactionConfig::default(),
    )
    .unwrap()
}

fn setup(db: &RelationalDatabase) {
    let mut session = Session::new(db);
    for sql in [
        "CREATE TABLE t (id BIGINT PRIMARY KEY, name TEXT, data BLOB)",
        "INSERT INTO t (id, name, data) VALUES (1, 'abcd', x'01020304050607')",
        "INSERT INTO t (id, name, data) VALUES (2, NULL, NULL)",
    ] {
        session.execute(sql, &[]).unwrap();
    }
}

fn limited(db: &RelationalDatabase, max_result_bytes: usize) -> Session<'_> {
    Session::with_limits(
        db,
        Limits {
            max_result_bytes,
            ..Limits::DEFAULT
        },
    )
}

/// Vector header plus one slot per column.
fn base(columns: usize) -> usize {
    size_of::<Vec<Value>>() + columns * size_of::<Value>()
}

fn len(result: &QueryResult) -> usize {
    match result {
        QueryResult::Select { rows, .. } => rows.len(),
        other => panic!("expected rows, got {other:?}"),
    }
}

fn limit_exceeded<T: std::fmt::Debug>(result: pinsql::Result<T>) {
    match result {
        Err(error) => assert_eq!(error.kind(), ErrorKind::LimitExceeded),
        Ok(value) => panic!("expected LimitExceeded, got {value:?}"),
    }
}

/// Checks that `sql` fits in exactly `cost` bytes and not in `cost - 1`, through `execute`, a
/// warmed prepared statement and an explicit transaction.
fn assert_exact(db: &RelationalDatabase, sql: &str, cost: usize) {
    let mut warm = Session::new(db);
    let mut stmt = warm.prepare(sql).unwrap();
    warm.execute_prepared(&mut stmt, &[]).unwrap();
    warm.execute_prepared(&mut stmt, &[]).unwrap();

    let mut fit = limited(db, cost);
    assert_eq!(len(&fit.execute(sql, &[]).unwrap()), 1, "{sql}");
    assert_eq!(len(&fit.execute_prepared(&mut stmt, &[]).unwrap()), 1);
    fit.execute("BEGIN", &[]).unwrap();
    assert_eq!(len(&fit.execute(sql, &[]).unwrap()), 1);
    fit.execute("COMMIT", &[]).unwrap();

    let mut over = limited(db, cost - 1);
    limit_exceeded(over.execute(sql, &[]));
    limit_exceeded(over.execute_prepared(&mut stmt, &[]));
    over.execute("BEGIN", &[]).unwrap();
    limit_exceeded(over.execute(sql, &[]));
    over.execute("ROLLBACK", &[]).unwrap();
}

#[test]
fn point_read_over_budget_fails_for_execute_and_prepared() {
    let scratch = Scratch::new("basic");
    let db = database(&scratch);
    setup(&db);
    let sql = "SELECT name FROM t WHERE id = 1";

    let mut warm = Session::new(&db);
    let mut stmt = warm.prepare(sql).unwrap();
    warm.execute_prepared(&mut stmt, &[]).unwrap();

    let mut session = limited(&db, 1);
    limit_exceeded(session.execute(sql, &[]));
    limit_exceeded(session.execute_prepared(&mut stmt, &[]));
    // A missing key holds no row, so nothing is charged.
    let missing = "SELECT name FROM t WHERE id = 99";
    assert_eq!(len(&session.execute(missing, &[]).unwrap()), 0);
    let mut missing_stmt = session.prepare(missing).unwrap();
    assert_eq!(
        len(&session.execute_prepared(&mut missing_stmt, &[]).unwrap()),
        0
    );
}

#[test]
fn point_read_charges_text_blob_repeats_and_null_exactly() {
    let scratch = Scratch::new("exact");
    let db = database(&scratch);
    setup(&db);
    assert_exact(&db, "SELECT name FROM t WHERE id = 1", base(1) + 4);
    assert_exact(&db, "SELECT data FROM t WHERE id = 1", base(1) + 7);
    assert_exact(&db, "SELECT name, name FROM t WHERE id = 1", base(2) + 8);
    assert_exact(
        &db,
        "SELECT id, name, data FROM t WHERE id = 1",
        base(3) + 4 + 7,
    );
    assert_exact(&db, "SELECT name, data FROM t WHERE id = 2", base(2));
}

#[test]
fn point_read_matches_the_generic_path() {
    let scratch = Scratch::new("parity");
    let db = database(&scratch);
    setup(&db);
    let point = "SELECT name, data FROM t WHERE id = 1";
    let generic = "SELECT name, data FROM t WHERE id >= 1 AND id <= 1 LIMIT 1";
    for budget in [
        1,
        base(2),
        base(2) + 10,
        base(2) + 11,
        base(2) + 12,
        1 << 20,
    ] {
        let mut session = limited(&db, budget);
        let a = session.execute(point, &[]);
        let b = session.execute(generic, &[]);
        assert_eq!(a.is_ok(), b.is_ok(), "budget {budget}");
        if let (Ok(a), Ok(b)) = (a, b) {
            assert_eq!(a, b);
        }
    }
}
