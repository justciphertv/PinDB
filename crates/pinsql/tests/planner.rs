// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statistics and the cost-based planner (Phase 14E to 14H): `ANALYZE`, plan choices that
//! follow the statistics, plan independence (every plan returns the same rows), and the
//! `EXPLAIN` output.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-planner-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [8; 16],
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
            16_384,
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
    session
        .execute(sql, &[])
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn rows(session: &mut Session<'_>, sql: &str) -> Vec<Vec<Value>> {
    match run(session, sql) {
        QueryResult::Select { rows, .. } => rows.into_vecs(),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

fn explain(session: &mut Session<'_>, sql: &str) -> String {
    rows(session, &format!("EXPLAIN {sql}"))
        .into_iter()
        .map(|row| match &row[0] {
            Value::Text(line) => line.clone(),
            other => panic!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Inserts `count` rows produced by `row` in transactions of 500.
fn fill(session: &mut Session<'_>, table: &str, count: i64, row: impl Fn(i64) -> String) {
    let mut id = 0;
    while id < count {
        run(session, "BEGIN");
        let end = (id + 500).min(count);
        for n in id..end {
            run(session, &format!("INSERT INTO {table} VALUES ({})", row(n)));
        }
        run(session, "COMMIT");
        id = end;
    }
}

#[test]
fn analyze_parses_runs_and_is_refused_inside_begin() {
    let scratch = Scratch::new("analyze");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, kind BIGINT NOT NULL, note TEXT)",
    );
    run(&mut session, "CREATE INDEX t_kind ON t (kind)");
    fill(&mut session, "t", 2_000, |n| {
        format!("{n}, {}, NULL", n % 4)
    });
    assert_eq!(run(&mut session, "ANALYZE t"), QueryResult::Ddl);
    assert_eq!(run(&mut session, "ANALYZE public.t;"), QueryResult::Ddl);
    assert_eq!(run(&mut session, "ANALYZE"), QueryResult::Ddl);

    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "t").unwrap();
    let stats = read.statistics(table.definition()).unwrap();
    assert_eq!(stats.rows(), 2_000);
    assert_eq!(stats.column(1).unwrap().distinct(), 4);
    assert_eq!(stats.column(2).unwrap().nulls(), 2_000);
    drop(table);
    drop(read);

    let error = session.execute("ANALYZE missing", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnknownTable);
    run(&mut session, "BEGIN");
    let error = session.execute("ANALYZE t", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Transaction);
    run(&mut session, "ROLLBACK");
    assert!(
        explain(&mut session, "SELECT id FROM t WHERE id = 1")
            .lines()
            .count()
            > 0
    );
}

#[test]
fn analyze_stops_when_cancelled() {
    let scratch = Scratch::new("cancel");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, v BIGINT)",
    );
    fill(&mut session, "t", 5_000, |n| format!("{n}, {n}"));
    let token = pinsql::CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    token.cancel();
    let error = session.execute("ANALYZE t", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
}
