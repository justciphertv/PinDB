// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Binds SQL against a real `RelationalDatabase`, exercising the `RelationalRead` and
//! `RelationalWrite` catalog adapters. Setup uses pincore's public storage modules; the
//! pinsql library itself still depends only on `pincore::relational`.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{Column, DataType, RelationalDatabase, TableDefinition},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, bind, binder::SchemaStamp, parse};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-binder-{name}-{}", std::process::id()));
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
            database_id: [42; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let db = RelationalDatabase::create(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text).nullable(),
            Column::new("score", DataType::Int32),
        ],
        vec![0],
    )
    .unwrap();
    tx.create_table("public", "accounts", definition).unwrap();
    tx.commit().unwrap();
    db
}

fn stamp_of(bound: &pinsql::binder::BoundStatement) -> SchemaStamp {
    assert_eq!(bound.dependencies.len(), 1);
    bound.dependencies[0].clone()
}

#[test]
fn binds_against_read_and_write_snapshots() {
    let scratch = Scratch::new("snapshots");
    let db = database(&scratch);
    let select = parse(
        "SELECT name, score FROM accounts WHERE id = ?",
        &Limits::DEFAULT,
    )
    .unwrap();

    let mut read = db.begin_read().unwrap();
    let bound = bind(&select, &mut read).unwrap();
    assert_eq!(bound.parameters.len(), 1);
    let before = stamp_of(&bound);

    // Unknown tables and columns are reported against real storage too.
    let missing = parse("SELECT id FROM nowhere", &Limits::DEFAULT).unwrap();
    assert_eq!(
        bind(&missing, &mut read).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    let bad_column = parse("SELECT nope FROM accounts", &Limits::DEFAULT).unwrap();
    assert_eq!(
        bind(&bad_column, &mut read).unwrap_err().kind(),
        ErrorKind::UnknownColumn
    );

    // The write adapter sees the same committed schema.
    let mut write = db.begin_write().unwrap();
    assert_eq!(stamp_of(&bind(&select, &mut write).unwrap()), before);

    // Uncommitted DDL is visible to the writer's own binds and changes the stamp.
    write
        .add_column(
            "public",
            "accounts",
            Column::new("note", DataType::Text).nullable(),
        )
        .unwrap();
    let after = stamp_of(&bind(&select, &mut write).unwrap());
    assert_eq!(after.table_id(), before.table_id());
    assert_ne!(after, before);
    let uses_note = parse("SELECT note FROM accounts", &Limits::DEFAULT).unwrap();
    bind(&uses_note, &mut write).unwrap();

    // The older read snapshot still binds against the old schema.
    assert_eq!(stamp_of(&bind(&select, &mut read).unwrap()), before);
    assert!(bind(&uses_note, &mut read).is_err());
    write.commit().unwrap();

    // A new snapshot sees the committed change.
    let mut fresh = db.begin_read().unwrap();
    assert_eq!(stamp_of(&bind(&select, &mut fresh).unwrap()), after);
    bind(&uses_note, &mut fresh).unwrap();
}

#[test]
fn drop_and_recreate_changes_the_stamp() {
    let scratch = Scratch::new("recreate");
    let db = database(&scratch);
    let select = parse("SELECT id FROM accounts", &Limits::DEFAULT).unwrap();
    let before = stamp_of(&bind(&select, &mut db.begin_read().unwrap()).unwrap());

    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "accounts").unwrap();
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text).nullable(),
            Column::new("score", DataType::Int32),
        ],
        vec![0],
    )
    .unwrap();
    tx.create_table("public", "accounts", definition).unwrap();
    tx.commit().unwrap();

    let after = stamp_of(&bind(&select, &mut db.begin_read().unwrap()).unwrap());
    assert_ne!(after.table_id(), before.table_id());
    assert_ne!(after, before);
}
