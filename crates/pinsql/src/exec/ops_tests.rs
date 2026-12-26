// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Operator-tree tests against a real database: every SELECT gives the same rows through the
//! fused pipeline and through the operator tree, and cancellation stops both.

use std::ops::ControlFlow;
use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};

use super::stream::FORCE_OPERATORS;
use crate::{CancelToken, ErrorKind, Limits, QueryResult, Session};

pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pinsql-ops-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub(super) fn database(&self) -> RelationalDatabase {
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

pub(super) fn exec(session: &mut Session<'_>, sql: &str) -> QueryResult {
    session
        .execute(sql, &[])
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

pub(super) fn rows_with(
    session: &mut Session<'_>,
    sql: &str,
    params: &[Value],
) -> crate::Result<Vec<Vec<Value>>> {
    match session.execute(sql, params)? {
        QueryResult::Select { rows, .. } => Ok(rows.into_vecs()),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

/// Runs `body` with every SELECT forced through the operator tree.
pub(super) fn with_operators<T>(body: impl FnOnce() -> T) -> T {
    FORCE_OPERATORS.with(|force| force.set(true));
    let result = body();
    FORCE_OPERATORS.with(|force| force.set(false));
    result
}

fn fixture(session: &mut Session<'_>) {
    exec(
        session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, grp INT NOT NULL, name TEXT, score DOUBLE)",
    );
    exec(session, "CREATE INDEX t_grp ON t (grp)");
    exec(session, "CREATE INDEX t_name ON t (name)");
    let mut values = Vec::new();
    for id in 0..300_i64 {
        let name = if id % 7 == 0 {
            "NULL".to_owned()
        } else {
            format!("'n{:03}'", (id * 37) % 101)
        };
        let score = if id % 11 == 0 {
            "NULL".to_owned()
        } else {
            format!("{}.5", (id * 13) % 50)
        };
        values.push(format!("({id}, {}, {name}, {score})", id % 9));
    }
    exec(
        session,
        &format!("INSERT INTO t VALUES {}", values.join(", ")),
    );
}

const QUERIES: &[&str] = &[
    "SELECT * FROM t",
    "SELECT id, name FROM t WHERE id = 17",
    "SELECT id FROM t WHERE id = 1000",
    "SELECT id, grp FROM t WHERE id >= 40 AND id < 72",
    "SELECT id, score FROM t WHERE id > 250",
    "SELECT * FROM t WHERE grp = 3",
    "SELECT id, grp FROM t WHERE grp = 4 AND id < 100",
    "SELECT grp, id FROM t WHERE grp >= 7",
    "SELECT name FROM t WHERE name >= 'n050' AND name < 'n060'",
    "SELECT id, name || '!' AS shout, score * 2.0 FROM t WHERE score > 20.0",
    "SELECT id FROM t WHERE name IS NULL",
    "SELECT id FROM t WHERE NOT (grp = 1 OR grp = 2) AND score IS NOT NULL",
    "SELECT id, grp + 1 FROM t LIMIT 10",
    "SELECT id FROM t LIMIT 5 OFFSET 290",
    "SELECT id FROM t WHERE grp = 2 LIMIT 3 OFFSET 2",
    "SELECT id FROM t LIMIT 0",
    "SELECT id FROM t WHERE id >= 10 LIMIT 4 OFFSET 1000",
];

#[test]
fn operator_tree_returns_what_the_fused_pipeline_returns() {
    let scratch = Scratch::new("same-rows");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    for sql in QUERIES {
        let fused = rows_with(&mut session, sql, &[]).unwrap();
        let tree = with_operators(|| rows_with(&mut session, sql, &[]).unwrap());
        assert_eq!(fused, tree, "{sql}");
    }
    // Prepared, with parameters, inside and outside a transaction.
    let sql = "SELECT id, name FROM t WHERE grp = ? AND id >= ? LIMIT ?";
    let params = [Value::Int32(5), Value::Int64(50), Value::UInt64(7)];
    let fused = rows_with(&mut session, sql, &params).unwrap();
    let tree = with_operators(|| rows_with(&mut session, sql, &params).unwrap());
    assert_eq!(fused, tree);
    exec(&mut session, "BEGIN");
    exec(&mut session, "UPDATE t SET grp = 5 WHERE id < 20");
    let fused = rows_with(&mut session, sql, &params).unwrap();
    let tree = with_operators(|| rows_with(&mut session, sql, &params).unwrap());
    assert_eq!(fused, tree);
    exec(&mut session, "ROLLBACK");
}

fn first_six(
    session: &mut Session<'_>,
    statement: &mut crate::PreparedStatement,
) -> Vec<Vec<Value>> {
    let mut seen = Vec::new();
    session
        .visit_prepared_ref(statement, &[], 4096, |_, row| {
            seen.push(
                row.iter()
                    .copied()
                    .map(ValueRef::to_owned)
                    .collect::<Vec<_>>(),
            );
            if seen.len() == 6 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
    seen
}

#[test]
fn row_visits_match_through_the_operator_tree() {
    let scratch = Scratch::new("visits");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let mut statement = session
        .prepare("SELECT id, name FROM t WHERE grp = 1")
        .unwrap();
    let fused = first_six(&mut session, &mut statement);
    let tree = with_operators(|| first_six(&mut session, &mut statement));
    assert_eq!(fused.len(), 6);
    assert_eq!(fused, tree);
}

#[test]
fn the_operator_tree_charges_the_statement_budget() {
    let scratch = Scratch::new("budget");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    fixture(&mut setup);
    let limits = Limits {
        max_result_bytes: 4096,
        ..Limits::DEFAULT
    };
    let mut session = Session::with_limits(&db, limits);
    for force in [false, true] {
        let error = if force {
            with_operators(|| rows_with(&mut session, "SELECT * FROM t", &[]).unwrap_err())
        } else {
            rows_with(&mut session, "SELECT * FROM t", &[]).unwrap_err()
        };
        assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
        let small = if force {
            with_operators(|| rows_with(&mut session, "SELECT id FROM t LIMIT 3", &[]))
        } else {
            rows_with(&mut session, "SELECT id FROM t LIMIT 3", &[])
        };
        assert_eq!(small.unwrap().len(), 3);
    }
}

#[test]
fn a_cancelled_token_stops_reads_and_writes_until_reset() {
    let scratch = Scratch::new("cancel");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let token = CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    token.cancel();
    for force in [false, true] {
        let error = if force {
            with_operators(|| rows_with(&mut session, "SELECT * FROM t", &[]).unwrap_err())
        } else {
            rows_with(&mut session, "SELECT * FROM t", &[]).unwrap_err()
        };
        assert_eq!(error.kind(), ErrorKind::Cancelled);
    }
    let error = session
        .execute("UPDATE t SET grp = 0 WHERE grp = 1", &[])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
    token.reset();
    // The cancelled UPDATE wrote nothing.
    let zero = rows_with(&mut session, "SELECT id FROM t WHERE grp = 0", &[]).unwrap();
    let one = rows_with(&mut session, "SELECT id FROM t WHERE grp = 1", &[]).unwrap();
    assert_eq!((zero.len(), one.len()), (34, 34));
    session.set_cancel_token(None);
    assert!(session.cancel_token().is_none());
}

#[test]
fn a_cancelled_token_stops_every_statement_but_commit_and_rollback() {
    let scratch = Scratch::new("cancel-every");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let mut point = session.prepare("SELECT name FROM t WHERE id = 5").unwrap();
    let token = CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    token.cancel();
    for sql in [
        "INSERT INTO t VALUES (1000, 1, 'x', 1.0)",
        "CREATE INDEX t_both ON t (grp, name)",
        "SELECT name FROM t WHERE id = 5",
        "BEGIN",
    ] {
        let error = session.execute(sql, &[]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Cancelled, "{sql}");
    }
    let error = session.execute_prepared(&mut point, &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
    let error = session
        .visit_prepared(&mut point, &[], 4096, |_, _| ControlFlow::Continue(()))
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
    token.reset();
    let found = rows_with(&mut session, "SELECT id FROM t WHERE id = 1000", &[]).unwrap();
    assert!(found.is_empty(), "the cancelled INSERT wrote nothing");
    let read = db.begin_read().unwrap();
    let indexes = read
        .open_table("public", "t")
        .unwrap()
        .definition()
        .indexes()
        .len();
    assert_eq!(indexes, 2, "the cancelled CREATE INDEX made nothing");
    drop(read);

    // Inside BEGIN, a cancelled session can still end its transaction either way.
    for end in ["COMMIT", "ROLLBACK"] {
        exec(&mut session, "BEGIN");
        exec(&mut session, "UPDATE t SET grp = 7 WHERE id = 1");
        token.cancel();
        let error = session.execute("SELECT id FROM t", &[]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Cancelled);
        assert!(matches!(
            session.execute(end, &[]).unwrap(),
            QueryResult::Transaction
        ));
        assert!(!session.in_transaction());
        token.reset();
    }
}

/// Visits `statement`, cancelling `token` from another thread at the 3,000th row.
fn cancel_after(
    session: &mut Session<'_>,
    statement: &mut crate::PreparedStatement,
    token: &CancelToken,
    seen: &mut u64,
) -> crate::Result<u64> {
    session.visit_prepared_ref(statement, &[], 4096, |_, _| {
        *seen += 1;
        if *seen == 3000 {
            let token = token.clone();
            std::thread::spawn(move || token.cancel()).join().unwrap();
        }
        ControlFlow::Continue(())
    })
}

#[test]
fn cancelling_from_another_thread_stops_a_running_scan() {
    let scratch = Scratch::new("cancel-thread");
    let db = scratch.database();
    let mut session = Session::new(&db);
    exec(
        &mut session,
        "CREATE TABLE big (id BIGINT PRIMARY KEY, v BIGINT NOT NULL)",
    );
    for chunk in 0..40 {
        let values: Vec<String> = (0..1000)
            .map(|i| format!("({}, {})", chunk * 1000 + i, i))
            .collect();
        exec(
            &mut session,
            &format!("INSERT INTO big VALUES {}", values.join(", ")),
        );
    }
    let token = CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    // The visit callback cancels after a few thousand rows; the scan stops within one check
    // interval of that.
    let mut statement = session.prepare("SELECT id FROM big WHERE v >= 0").unwrap();
    for force in [false, true] {
        token.reset();
        let mut seen = 0u64;
        let outcome = if force {
            with_operators(|| cancel_after(&mut session, &mut statement, &token, &mut seen))
        } else {
            cancel_after(&mut session, &mut statement, &token, &mut seen)
        };
        assert_eq!(outcome.unwrap_err().kind(), ErrorKind::Cancelled);
        assert!(
            seen < 3000 + u64::from(super::CANCEL_CHECK_ROWS) + 1,
            "{seen} rows after cancel"
        );
    }
}
