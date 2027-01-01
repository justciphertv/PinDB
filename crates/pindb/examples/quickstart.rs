// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A first PinDB program: open a database from one path, create a table and an index, write
//! rows in one transaction, query them with a prepared statement, close, reopen and read the
//! rows again. CI runs it on Linux, macOS and Windows.
//!
//! ```sh
//! cargo run -p pindb --example quickstart --locked --offline
//! ```

use pindb::{Database, ErrorKind, params};

fn main() -> pindb::Result<()> {
    // A new directory of our own, removed at the end.
    let directory = std::env::temp_dir().join(format!("pindb-quickstart-{}", std::process::id()));
    std::fs::create_dir_all(&directory)?;
    let result = run(&directory.join("app.pindb"));
    std::fs::remove_dir_all(&directory)?;
    result
}

fn run(path: &std::path::Path) -> pindb::Result<()> {
    // Creates the database, since nothing is there yet.
    let db = Database::open(path)?;
    let conn = db.connect()?;
    conn.execute_batch(
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, owner TEXT NOT NULL, balance BIGINT NOT NULL);
         CREATE INDEX accounts_by_owner ON accounts (owner);",
    )?;

    // One transaction: either all three rows are stored or none are.
    let tx = conn.transaction()?;
    let mut insert = tx.prepare("INSERT INTO accounts VALUES (?, ?, ?)")?;
    for (id, owner, balance) in [(1, "ada", 120), (2, "grace", 75), (3, "ada", 30)] {
        insert.execute(params![id, owner, balance])?;
    }
    drop(insert);
    tx.commit()?;

    // A prepared query keeps its plan; run it again with new values.
    let mut by_owner = conn.prepare("SELECT id, balance FROM accounts WHERE owner = ?")?;
    for row in by_owner.query(params!["ada"])?.iter() {
        let id: i64 = row.get("id")?;
        let balance: i64 = row.get("balance")?;
        println!("ada's account {id}: {balance}");
    }
    drop(by_owner);

    // A failed statement reports what went wrong and leaves the data as it was.
    let duplicate = conn
        .execute("INSERT INTO accounts VALUES (1, 'eve', 0)", params![])
        .unwrap_err();
    assert_eq!(duplicate.kind(), ErrorKind::Constraint);
    println!("refused: {duplicate}");

    // Close cleanly, then reopen from the same path: committed rows are still there.
    drop(conn);
    db.close()?;
    let db = Database::open(path)?;
    let total: i64 = db
        .connect()?
        .query_one("SELECT SUM(balance) FROM accounts", params![])?;
    assert_eq!(total, 225);
    println!("total balance after reopen: {total}");
    db.close()
}
