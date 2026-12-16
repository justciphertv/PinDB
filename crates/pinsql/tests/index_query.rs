// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prepared-statement invalidation by index DDL, and index-backed query execution, against a
//! real `RelationalDatabase`.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{IndexDefinition, RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{Limits, QueryResult, Revalidation, Session, prepare};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-index-query-{name}-{}", std::process::id()));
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

fn run(session: &mut Session<'_>, sql: &str) -> QueryResult {
    session
        .execute(sql, &[])
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn accounts(db: &RelationalDatabase) {
    let mut s = Session::new(db);
    run(
        &mut s,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, email TEXT, balance BIGINT NOT NULL)",
    );
    run(
        &mut s,
        "INSERT INTO accounts VALUES (1, 'a@x', 10), (2, 'b@x', 20), (3, NULL, 30)",
    );
}

fn index_section(stmt: &pinsql::PreparedStatement) -> Vec<u8> {
    stmt.dependencies()[0]
        .index_fingerprint()
        .expect("SELECT stamps record indexes")
        .to_vec()
}

#[test]
fn select_is_replanned_after_every_index_change() {
    let scratch = Scratch::new("replan");
    let db = database(&scratch);
    accounts(&db);
    let sql = "SELECT id FROM accounts WHERE email = ?";
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut db.begin_read().unwrap()).unwrap();
    let none = index_section(&stmt);
    let mut s = Session::new(&db);

    run(&mut s, "CREATE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
    let first = index_section(&stmt);
    assert_ne!(first, none);

    run(&mut s, "DROP INDEX by_email");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), none);

    // Same name, same column, new object: the plan must not mistake it for the dropped one.
    run(&mut s, "CREATE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    let second = index_section(&stmt);
    assert_ne!(second, first, "a recreated index has a new identity");

    // Uniqueness is part of the identity the plan depends on.
    run(&mut s, "DROP INDEX by_email");
    run(&mut s, "CREATE UNIQUE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_ne!(index_section(&stmt), second);
}

#[test]
fn insert_is_not_invalidated_by_index_ddl() {
    let scratch = Scratch::new("insert");
    let db = database(&scratch);
    accounts(&db);
    let mut stmt = prepare(
        "INSERT INTO accounts VALUES (?, ?, ?)",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE UNIQUE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
    // The index is still maintained and enforced through the unchanged statement.
    s.execute_prepared(
        &mut stmt,
        &[Value::Int64(4), Value::Text("a@x".into()), Value::Int64(1)],
    )
    .expect_err("duplicate email");
    s.execute_prepared(
        &mut stmt,
        &[Value::Int64(4), Value::Text("d@x".into()), Value::Int64(1)],
    )
    .unwrap();
}

#[test]
fn unrelated_table_index_does_not_invalidate() {
    let scratch = Scratch::new("unrelated");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE other (id BIGINT PRIMARY KEY, v INT)");
    let mut stmt = prepare(
        "SELECT id FROM accounts WHERE balance > 5",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    run(&mut s, "CREATE INDEX by_v ON other (v)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
}

#[test]
fn historical_snapshots_and_rolled_back_ddl_rebind_to_their_own_indexes() {
    let scratch = Scratch::new("history");
    let db = database(&scratch);
    accounts(&db);
    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare(
        "SELECT id FROM accounts WHERE email = 'a@x'",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    let none = index_section(&stmt);
    run(
        &mut Session::new(&db),
        "CREATE INDEX by_email ON accounts (email)",
    );

    let mut new = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut new).unwrap(), Revalidation::Rebound);
    let with = index_section(&stmt);
    // The snapshot taken before CREATE INDEX does not have the index.
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), none);
    drop(old);

    // Index DDL inside a write transaction is visible to that transaction only, and rollback
    // leaves no trace.
    let mut write = db.begin_write().unwrap();
    write.drop_index("public", "by_email").unwrap();
    write
        .create_index(
            "public",
            "accounts",
            "by_balance",
            IndexDefinition::new(vec![2]),
        )
        .unwrap();
    assert_eq!(stmt.revalidate(&mut new).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), with);
    assert_eq!(stmt.revalidate(&mut write).unwrap(), Revalidation::Rebound);
    let in_tx = index_section(&stmt);
    assert_ne!(in_tx, with);
    assert_ne!(in_tx, none);
    write.rollback();
    let mut after = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut after).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), with);

    // The same through SQL: DDL rolled back inside BEGIN.
    let mut s = Session::new(&db);
    run(&mut s, "BEGIN");
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");
    let in_tx = s
        .prepare("SELECT id FROM accounts WHERE email = 'a@x'")
        .unwrap();
    assert_ne!(index_section(&in_tx), with);
    run(&mut s, "ROLLBACK");
    let mut in_tx = in_tx;
    let mut read = db.begin_read().unwrap();
    assert_eq!(in_tx.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&in_tx), with);
}

#[test]
fn concurrent_index_ddl_replans_a_prepared_statement_between_executions() {
    let scratch = Scratch::new("concurrent");
    let db = database(&scratch);
    accounts(&db);
    let mut reader = Session::new(&db);
    let mut stmt = reader
        .prepare("SELECT id, balance FROM accounts WHERE email = ?")
        .unwrap();
    let args = [Value::Text("b@x".into())];
    let expect = vec![vec![Value::Int64(2), Value::Int64(20)]];
    let rows = |result: QueryResult| match result {
        QueryResult::Select { rows, .. } => rows.into_vecs(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
    let writer = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut writer = Session::new(&db);
                run(
                    &mut writer,
                    "CREATE UNIQUE INDEX by_email ON accounts (email)",
                );
            })
            .join()
    });
    writer.unwrap();
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
    run(&mut Session::new(&db), "DROP INDEX by_email");
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
}
