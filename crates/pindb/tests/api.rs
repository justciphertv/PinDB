// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The public API: opening, transactions, statements, rows and errors.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use pindb::{Database, ErrorKind, OpenOptions, Value, params};

/// A new directory for one test, removed when dropped.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("pindb-api-{name}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn db(&self) -> PathBuf {
        self.0.join("app.pindb")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn accounts(db: &Database) {
    db.connect()
        .unwrap()
        .execute_batch(
            "CREATE TABLE accounts (id BIGINT PRIMARY KEY, owner TEXT NOT NULL, balance BIGINT);
             CREATE INDEX accounts_by_owner ON accounts (owner);",
        )
        .unwrap();
}

#[test]
fn create_write_close_and_reopen_from_one_path() {
    let dir = Dir::new("reopen");
    let db = Database::open(dir.db()).unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    assert_eq!(
        conn.execute(
            "INSERT INTO accounts VALUES (1, 'ada', 120), (2, 'grace', 75)",
            params![]
        )
        .unwrap(),
        2
    );
    drop(conn);
    db.checkpoint().unwrap();
    db.close().unwrap();
    for name in ["app.pindb", "app.pindb-wal", "app.pindb-wal.boundary"] {
        assert!(dir.0.join(name).exists(), "{name}");
    }

    // Reopen twice: after a clean close, and after a close that skipped nothing.
    for _ in 0..2 {
        let db = Database::open(dir.db()).unwrap();
        let conn = db.connect().unwrap();
        let total: i64 = conn
            .query_one("SELECT SUM(balance) FROM accounts", params![])
            .unwrap();
        assert_eq!(total, 195);
        conn.execute(
            "UPDATE accounts SET balance = balance WHERE id = 1",
            params![],
        )
        .unwrap();
        drop(conn);
        db.close().unwrap();
    }
}

#[test]
fn open_options_refuse_missing_or_existing_files() {
    let dir = Dir::new("options");
    let missing = Database::open_with(dir.db(), &OpenOptions::new().create(false)).unwrap_err();
    assert_eq!(missing.kind(), ErrorKind::NotFound);
    assert!(!dir.db().exists(), "nothing was created");

    Database::open(dir.db()).unwrap().close().unwrap();
    let existing = Database::open_with(dir.db(), &OpenOptions::new().create_new(true)).unwrap_err();
    assert_eq!(existing.kind(), ErrorKind::Io);
    Database::open_with(dir.db(), &OpenOptions::new().create(false))
        .unwrap()
        .close()
        .unwrap();

    let tiny = Database::open_with(dir.db(), &OpenOptions::new().max_size_bytes(1024)).unwrap_err();
    assert_eq!(tiny.kind(), ErrorKind::Misuse);
    let rows =
        Database::open_with(dir.db(), &OpenOptions::new().max_transaction_rows(0)).unwrap_err();
    assert_eq!(rows.kind(), ErrorKind::Misuse);
}

#[test]
fn a_second_open_of_the_same_files_is_busy() {
    let dir = Dir::new("busy");
    let db = Database::open(dir.db()).unwrap();
    let error = Database::open(dir.db()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Busy, "{error}");
    assert!(error.is_retryable());
    db.close().unwrap();
    Database::open(dir.db()).unwrap().close().unwrap();
}

#[test]
fn close_waits_for_connections_and_clones() {
    let db = Database::temporary().unwrap();
    let conn = db.connect().unwrap();
    let clone = db.clone();
    let error = clone.close().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Busy);
    drop(conn);
    db.close().unwrap();
}

#[test]
fn a_temporary_database_removes_its_directory() {
    let db = Database::temporary().unwrap();
    let directory = db.path().parent().unwrap().to_path_buf();
    assert!(directory.exists());
    accounts(&db);
    db.close().unwrap();
    assert!(!directory.exists());

    // Dropping the last handle removes it too.
    let db = Database::temporary().unwrap();
    let directory = db.path().parent().unwrap().to_path_buf();
    let conn = db.connect().unwrap();
    drop(db);
    assert!(directory.exists(), "the connection keeps the files open");
    drop(conn);
    assert!(!directory.exists());
}

#[test]
fn transactions_commit_together_or_not_at_all() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let count = |conn: &pindb::Connection| -> i64 {
        conn.query_one("SELECT COUNT(*) FROM accounts", params![])
            .unwrap()
    };

    let tx = conn.transaction().unwrap();
    assert!(conn.in_transaction());
    tx.execute(
        "INSERT INTO accounts VALUES (?, ?, ?)",
        params![1, "ada", 10],
    )
    .unwrap();
    let nested = conn.transaction().unwrap_err();
    assert_eq!(nested.kind(), ErrorKind::Misuse);
    tx.commit().unwrap();
    assert!(!conn.in_transaction());
    assert_eq!(count(&conn), 1);

    let tx = conn.transaction().unwrap();
    tx.execute("INSERT INTO accounts VALUES (2, 'b', 1)", params![])
        .unwrap();
    tx.rollback().unwrap();
    assert_eq!(count(&conn), 1);

    {
        let tx = conn.transaction().unwrap();
        tx.execute("INSERT INTO accounts VALUES (3, 'c', 1)", params![])
            .unwrap();
        // Dropped without commit.
    }
    assert!(!conn.in_transaction());
    assert_eq!(count(&conn), 1);

    // A failed statement leaves the transaction open; the earlier change still commits.
    let tx = conn.transaction().unwrap();
    tx.execute("INSERT INTO accounts VALUES (4, 'd', 1)", params![])
        .unwrap();
    let duplicate = tx
        .execute("INSERT INTO accounts VALUES (1, 'x', 1)", params![])
        .unwrap_err();
    assert_eq!(duplicate.kind(), ErrorKind::Constraint, "{duplicate}");
    tx.commit().unwrap();
    assert_eq!(count(&conn), 2);
}

#[test]
fn query_refuses_statements_that_return_no_rows_without_running_them() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let error = conn
        .query("INSERT INTO accounts VALUES (1, 'a', 1)", params![])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Misuse);
    let mut insert = conn
        .prepare("INSERT INTO accounts VALUES (1, 'a', 1)")
        .unwrap();
    assert_eq!(
        insert.query(params![]).unwrap_err().kind(),
        ErrorKind::Misuse
    );
    let count: i64 = conn
        .query_one("SELECT COUNT(*) FROM accounts", params![])
        .unwrap();
    assert_eq!(count, 0, "neither insert ran");

    let plan = conn
        .query("EXPLAIN SELECT id FROM accounts WHERE id = 1", params![])
        .unwrap();
    assert!(!plan.is_empty());
    assert_eq!(
        conn.execute("SELECT id FROM accounts", params![]).unwrap(),
        0,
        "execute on a SELECT counts its rows"
    );
}

#[test]
fn rows_convert_by_position_or_name() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    conn.execute(
        "INSERT INTO accounts VALUES (1, 'ada', NULL), (2, 'grace', 75)",
        params![],
    )
    .unwrap();

    let rows = conn
        .query(
            "SELECT id, owner, balance FROM accounts ORDER BY id",
            params![],
        )
        .unwrap();
    assert_eq!(rows.len(), 2);
    let names: Vec<_> = rows.columns().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["id", "owner", "balance"]);
    let first = rows.get(0).unwrap();
    assert_eq!(first.get::<i64>(0).unwrap(), 1);
    assert_eq!(first.get::<String>("OWNER").unwrap(), "ada");
    assert_eq!(first.get::<Option<i64>>("balance").unwrap(), None);
    assert_eq!(
        first.get::<i64>("balance").unwrap_err().kind(),
        ErrorKind::Type
    );
    assert_eq!(first.get::<i64>(3).unwrap_err().kind(), ErrorKind::Misuse);
    assert_eq!(
        first.get::<i64>("nope").unwrap_err().kind(),
        ErrorKind::Misuse
    );
    let balances: Vec<Option<i64>> = rows.iter().map(|r| r.get(2).unwrap()).collect();
    assert_eq!(balances, [None, Some(75)]);

    let row = conn
        .query_row("SELECT owner FROM accounts WHERE id = ?", params![2])
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<String>(0).unwrap(), "grace");
    assert!(
        conn.query_row("SELECT owner FROM accounts WHERE id = ?", params![9])
            .unwrap()
            .is_none()
    );
    let none = conn
        .query_one::<i64>("SELECT id FROM accounts WHERE id = 9", params![])
        .unwrap_err();
    assert_eq!(none.kind(), ErrorKind::NotFound);
    assert_eq!(
        rows.into_values()[1],
        [
            Value::Int64(2),
            Value::Text("grace".into()),
            Value::Int64(75)
        ]
    );
}

#[test]
fn prepared_statements_run_many_times_and_stream_rows() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let mut insert = conn
        .prepare("INSERT INTO accounts VALUES (?, ?, ?)")
        .unwrap();
    assert_eq!(insert.parameter_count(), 3);
    let tx = conn.transaction().unwrap();
    for id in 0..500i64 {
        assert_eq!(
            insert
                .execute(params![id, format!("o{}", id % 7), id])
                .unwrap(),
            1
        );
    }
    tx.commit().unwrap();

    let mut by_owner = conn
        .prepare("SELECT id, balance FROM accounts WHERE owner = ?")
        .unwrap();
    assert_eq!(by_owner.columns().len(), 2);
    assert_eq!(by_owner.query(params!["o3"]).unwrap().len(), 71);
    assert_eq!(by_owner.query(params!["o0"]).unwrap().len(), 72);

    // Streaming: stop after ten rows; the connection refuses calls from inside the visit.
    let mut seen = Vec::new();
    let mut all = conn.prepare("SELECT id, owner FROM accounts").unwrap();
    let visited = all
        .for_each(params![], |row| {
            seen.push(row.get::<i64>("id").unwrap());
            assert_eq!(
                conn.execute("DELETE FROM accounts", params![])
                    .unwrap_err()
                    .kind(),
                ErrorKind::Misuse
            );
            if seen.len() == 10 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
    assert_eq!(visited, 10);
    assert_eq!(seen, (0..10).collect::<Vec<_>>());

    // A parameter of the wrong type or count is a bind error.
    let error = by_owner.query(params![1, 2]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Bind, "{error}");
}

#[test]
fn errors_carry_a_kind_and_a_span() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let syntax = conn.execute("SELEC 1", params![]).unwrap_err();
    assert_eq!(syntax.kind(), ErrorKind::Syntax);
    assert!(syntax.span().is_some(), "{syntax}");
    let unknown = conn.query("SELECT * FROM nothing", params![]).unwrap_err();
    assert_eq!(unknown.kind(), ErrorKind::Semantic);
    let unsupported = conn.execute("SAVEPOINT s", params![]).unwrap_err();
    assert!(
        matches!(
            unsupported.kind(),
            ErrorKind::Unsupported | ErrorKind::Misuse
        ),
        "{unsupported:?}"
    );
    // A NULL literal for a NOT NULL column is refused before it runs; a NULL parameter is a
    // bind error.
    let null = conn
        .execute("INSERT INTO accounts VALUES (1, NULL, 1)", params![])
        .unwrap_err();
    assert_eq!(null.kind(), ErrorKind::Semantic, "{null:?}");
    let null = conn
        .execute(
            "INSERT INTO accounts VALUES (1, ?, 1)",
            params![None::<String>],
        )
        .unwrap_err();
    assert_eq!(null.kind(), ErrorKind::Bind, "{null:?}");
    let divide = conn.query("SELECT 1 / 0 FROM accounts", params![]);
    if let Err(error) = divide {
        assert_eq!(error.kind(), ErrorKind::Type);
    }
    // A script with a syntax error anywhere runs nothing.
    let script = conn
        .execute_batch("INSERT INTO accounts VALUES (1, 'a', 1); INSERT INTO")
        .unwrap_err();
    assert_eq!(script.kind(), ErrorKind::Syntax);
    assert_eq!(
        conn.query_one::<i64>("SELECT COUNT(*) FROM accounts", params![])
            .unwrap(),
        0
    );
    // Errors chain to the engine's error.
    assert!(std::error::Error::source(&unknown).is_some());
}

#[test]
fn a_transaction_over_the_limit_changes_nothing() {
    let db = Database::temporary_with(&OpenOptions::new().max_transaction_rows(100)).unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let tx = conn.transaction().unwrap();
    let mut insert = tx
        .prepare("INSERT INTO accounts VALUES (?, 'a', 1)")
        .unwrap();
    let error = (0..200i64)
        .find_map(|id| insert.execute(params![id]).err())
        .expect("the limit is reached");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    drop(insert);
    drop(tx);
    assert_eq!(
        conn.query_one::<i64>("SELECT COUNT(*) FROM accounts", params![])
            .unwrap(),
        0
    );
}

#[test]
fn the_default_limits_hold_tens_of_thousands_of_rows() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let tx = conn.transaction().unwrap();
    let mut insert = tx.prepare("INSERT INTO accounts VALUES (?, ?, ?)").unwrap();
    // 20,000 rows and 20,000 index entries: ten times the old default.
    for id in 0..20_000i64 {
        insert
            .execute(params![id, format!("owner-{}", id % 100), id])
            .unwrap();
    }
    drop(insert);
    tx.commit().unwrap();
    assert_eq!(
        conn.query_one::<i64>("SELECT COUNT(*) FROM accounts", params![])
            .unwrap(),
        20_000
    );
}

#[test]
fn a_cancelled_connection_refuses_statements_until_reset() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let conn = db.connect().unwrap();
    let cancel = conn.cancel_handle();
    cancel.cancel();
    let error = conn
        .execute("INSERT INTO accounts VALUES (1, 'a', 1)", params![])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
    cancel.reset();
    conn.execute("INSERT INTO accounts VALUES (1, 'a', 1)", params![])
        .unwrap();
}

#[test]
fn threads_share_a_database_with_a_connection_each() {
    let db = Database::temporary().unwrap();
    accounts(&db);
    let threads: Vec<_> = (0..4i64)
        .map(|thread| {
            let db = db.clone();
            std::thread::spawn(move || {
                let conn = db.connect().unwrap();
                for i in 0..50i64 {
                    let id = thread * 1000 + i;
                    loop {
                        match conn
                            .execute("INSERT INTO accounts VALUES (?, ?, ?)", params![id, "t", i])
                        {
                            Ok(_) => break,
                            Err(error) if error.is_retryable() => continue,
                            Err(error) => panic!("{error}"),
                        }
                    }
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let conn = db.connect().unwrap();
    assert_eq!(
        conn.query_one::<i64>("SELECT COUNT(*) FROM accounts", params![])
            .unwrap(),
        200
    );
    assert!(db.stats().unwrap().commit_sequence >= 200);
}

#[test]
fn strict_recovery_opens_a_cleanly_closed_database() {
    let dir = Dir::new("strict");
    let db = Database::open(dir.db()).unwrap();
    accounts(&db);
    db.close().unwrap();
    let db = Database::open_with(dir.db(), &OpenOptions::new().strict_recovery(true)).unwrap();
    db.connect()
        .unwrap()
        .execute("INSERT INTO accounts VALUES (1, 'a', 1)", params![])
        .unwrap();
    db.close().unwrap();
}

#[test]
fn a_file_that_is_not_a_database_is_refused() {
    let dir = Dir::new("garbage");
    std::fs::write(dir.db(), vec![7u8; 20_000]).unwrap();
    let error = Database::open(dir.db()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Corruption, "{error}");
    assert_eq!(
        std::fs::read(dir.db()).unwrap(),
        vec![7u8; 20_000],
        "left unchanged"
    );
    assert!(!Path::new(&format!("{}-wal", dir.db().display())).exists());
}

#[test]
fn handles_have_the_documented_thread_bounds() {
    fn send<T: Send>() {}
    fn sync<T: Sync>() {}
    send::<Database>();
    sync::<Database>();
    send::<pindb::Connection>();
    send::<pindb::Rows>();
    send::<pindb::Error>();
    sync::<pindb::Error>();
    send::<pindb::CancelHandle>();
    sync::<pindb::CancelHandle>();
}
