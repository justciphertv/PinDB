// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A first PinDB program: open a database, create a table and an index, write rows in one
//! transaction, query them with a prepared statement, checkpoint, shut down, reopen and read
//! the rows again. CI runs it on Linux, macOS and Windows.
//!
//! ```sh
//! cargo run -p pinsql --example quickstart --locked --offline
//! ```

use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{QueryResult, Session};

/// Pages the database may keep in memory at once (8 KiB each).
const MAX_PAGES: usize = 1024;

fn main() -> Result<(), Box<dyn Error>> {
    // A new directory of our own, removed at the end.
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let directory =
        std::env::temp_dir().join(format!("pindb-quickstart-{}-{nonce}", std::process::id()));
    std::fs::create_dir_all(&directory)?;
    let result = run(&directory);
    std::fs::remove_dir_all(&directory)?;
    result
}

fn run(directory: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let tree = directory.join("app.pin");
    let wal = directory.join("app.wal");
    // Every database gets its own identity; a real program stores a random id with its files.
    let start = WalStart {
        identity: WalIdentity {
            database_id: *b"pindb-quickstart",
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };

    // Create the database. With no formats named, it uses the current defaults (ADR 0034).
    let db =
        RelationalDatabase::create(&tree, &wal, MAX_PAGES, start, TransactionConfig::default())?;
    {
        let mut sql = Session::new(&db);
        sql.execute(
            "CREATE TABLE accounts (id BIGINT PRIMARY KEY, owner TEXT NOT NULL, balance BIGINT NOT NULL)",
            &[],
        )?;
        sql.execute("CREATE INDEX accounts_by_owner ON accounts (owner)", &[])?;

        // One transaction: either all three rows are stored or none are.
        sql.execute("BEGIN", &[])?;
        let mut insert = sql.prepare("INSERT INTO accounts VALUES (?, ?, ?)")?;
        for (id, owner, balance) in [(1, "ada", 120), (2, "grace", 75), (3, "ada", 30)] {
            sql.execute_prepared(
                &mut insert,
                &[
                    Value::Int64(id),
                    Value::Text(owner.into()),
                    Value::Int64(balance),
                ],
            )?;
        }
        sql.execute("COMMIT", &[])?;

        // A prepared query keeps its plan; run it again with new values.
        let mut by_owner = sql.prepare("SELECT id, balance FROM accounts WHERE owner = ?")?;
        let ada = rows(sql.execute_prepared(&mut by_owner, &[Value::Text("ada".into())])?)?;
        assert_eq!(
            ada,
            [
                [Value::Int64(1), Value::Int64(120)],
                [Value::Int64(3), Value::Int64(30)]
            ]
        );
        println!("ada's accounts: {ada:?}");

        // A failed statement reports an error and leaves the data as it was.
        let duplicate = sql.execute("INSERT INTO accounts VALUES (1, 'eve', 0)", &[]);
        assert!(duplicate.is_err(), "a duplicate primary key is refused");
    }
    // Write the logged pages into the main file, then close cleanly.
    db.checkpoint()?;
    db.shutdown()?;

    // Reopen: committed rows are still there.
    let db = RelationalDatabase::open(&tree, &wal, MAX_PAGES, start, TransactionConfig::default())?;
    {
        let mut sql = Session::new(&db);
        let total = rows(sql.execute("SELECT SUM(balance) FROM accounts", &[])?)?;
        assert_eq!(total, [[Value::Int64(225)]]);
        println!("total balance after reopen: {total:?}");
    }
    db.shutdown()?;
    Ok(())
}

/// The rows of a `SELECT`.
fn rows(result: QueryResult) -> Result<Vec<Vec<Value>>, Box<dyn Error>> {
    match result {
        QueryResult::Select { rows, .. } => Ok(rows.into_vecs()),
        other => Err(format!("expected rows, got {other:?}").into()),
    }
}
