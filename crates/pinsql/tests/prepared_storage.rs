// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prepared statements against a real `RelationalDatabase`: revalidation through the
//! `RelationalRead` and `RelationalWrite` catalog adapters, and the snapshot rule. Setup mirrors
//! `binder_storage.rs`.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{Column, DataType, RelationalDatabase, TableDefinition, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, PreparedStatement, Revalidation, prepare};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-prepared-{name}-{}", std::process::id()));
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

fn accounts_definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text).nullable(),
            Column::new("score", DataType::Int32),
        ],
        vec![0],
    )
    .unwrap()
}

fn database(scratch: &Scratch) -> RelationalDatabase {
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
    let db = RelationalDatabase::create(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "accounts", accounts_definition())
        .unwrap();
    tx.commit().unwrap();
    db
}

fn stamp_table_id(stmt: &PreparedStatement) -> u64 {
    stmt.dependencies()[0].table_id().get()
}

/// Prepares `sql` against a read snapshot and returns the stamp the snapshot sees, for comparison.
fn stamp_seen_by(sql: &str, read: &mut pincore::relational::RelationalRead) -> Vec<u8> {
    let fresh = prepare(sql, &Limits::DEFAULT, read).unwrap();
    fresh.dependencies()[0].fingerprint().to_vec()
}

#[test]
fn snapshot_rule_old_snapshot_keeps_working_after_a_committed_change() {
    let scratch = Scratch::new("snapshot-rule");
    let db = database(&scratch);
    let sql = "SELECT id, name FROM accounts WHERE id = ?";

    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut old).unwrap();
    let old_fingerprint = stamp_seen_by(sql, &mut old);
    assert_eq!(
        stmt.dependencies()[0].fingerprint(),
        old_fingerprint.as_slice()
    );

    // Commit ADD COLUMN after the old snapshot was taken.
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();

    // A new snapshot sees the new schema. The plan is rebound: same shape, new stamp.
    let mut fresh = db.begin_read().unwrap();
    let new_fingerprint = stamp_seen_by(sql, &mut fresh);
    assert_ne!(new_fingerprint, old_fingerprint);
    assert_eq!(stmt.revalidate(&mut fresh).unwrap(), Revalidation::Rebound);
    assert_eq!(
        stmt.dependencies()[0].fingerprint(),
        new_fingerprint.as_slice()
    );
    assert_eq!(
        stmt.revalidate(&mut fresh).unwrap(),
        Revalidation::Unchanged
    );

    // The old snapshot still sees the old schema. Revalidating against it must rebind back to
    // the old stamp. It must never run the new plan against the old schema.
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Rebound);
    assert_eq!(
        stmt.dependencies()[0].fingerprint(),
        old_fingerprint.as_slice()
    );
    let plan = stmt.validated_plan(&mut old).unwrap();
    assert_eq!(
        plan.dependencies[0].fingerprint(),
        old_fingerprint.as_slice()
    );
    assert_eq!(stmt.result_columns().len(), 2);

    // And back again, for the new snapshot.
    assert_eq!(stmt.revalidate(&mut fresh).unwrap(), Revalidation::Rebound);
    assert_eq!(
        stmt.dependencies()[0].fingerprint(),
        new_fingerprint.as_slice()
    );
}

#[test]
fn select_star_shape_change_fails_only_in_the_snapshot_that_sees_it() {
    let scratch = Scratch::new("star");
    let db = database(&scratch);
    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare("SELECT * FROM accounts", &Limits::DEFAULT, &mut old).unwrap();

    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();

    let mut fresh = db.begin_read().unwrap();
    assert_eq!(
        stmt.revalidate(&mut fresh).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
    // The old snapshot still has the three-column shape, so nothing changes for it.
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Unchanged);
    assert_eq!(stmt.result_columns().len(), 3);
}

#[test]
fn statement_naming_a_new_column_fails_in_the_old_snapshot() {
    let scratch = Scratch::new("new-column");
    let db = database(&scratch);
    // Opened before the ADD COLUMN commits, so it genuinely predates `note`.
    let mut old = db.begin_read().unwrap();

    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();

    let mut fresh = db.begin_read().unwrap();
    let mut stmt = prepare(
        "SELECT id, note FROM accounts",
        &Limits::DEFAULT,
        &mut fresh,
    )
    .unwrap();
    // The old snapshot has no `note`, so the plan must not be used there. Rebinding fails cleanly.
    assert_eq!(
        stmt.revalidate(&mut old).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
    assert_eq!(
        stmt.revalidate(&mut fresh).unwrap(),
        Revalidation::Unchanged
    );
}

#[test]
fn dropped_table_is_unknown_in_new_snapshot_and_still_valid_in_old() {
    let scratch = Scratch::new("drop");
    let db = database(&scratch);
    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare(
        "SELECT id FROM accounts WHERE id = ?",
        &Limits::DEFAULT,
        &mut old,
    )
    .unwrap();

    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "accounts").unwrap();
    tx.commit().unwrap();

    let mut fresh = db.begin_read().unwrap();
    assert_eq!(
        stmt.validated_plan(&mut fresh).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Unchanged);
}

#[test]
fn drop_and_recreate_is_detected_by_table_id() {
    let scratch = Scratch::new("recreate");
    let db = database(&scratch);
    let sql = "SELECT id, name FROM accounts WHERE id = ?";
    let mut read = db.begin_read().unwrap();
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut read).unwrap();
    let before = stamp_table_id(&stmt);

    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "accounts").unwrap();
    tx.create_table("public", "accounts", accounts_definition())
        .unwrap();
    tx.commit().unwrap();

    let mut fresh = db.begin_read().unwrap();
    assert_eq!(
        stmt.revalidate(&mut fresh).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
    assert_eq!(stamp_table_id(&stmt), before);
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
}

#[test]
fn rename_is_unknown_under_the_old_name() {
    let scratch = Scratch::new("rename");
    let db = database(&scratch);
    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare("SELECT id FROM accounts", &Limits::DEFAULT, &mut old).unwrap();

    let mut tx = db.begin_write().unwrap();
    tx.rename_table("public", "accounts", "ledger").unwrap();
    tx.commit().unwrap();

    let mut fresh = db.begin_read().unwrap();
    assert_eq!(
        stmt.revalidate(&mut fresh).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Unchanged);
}

#[test]
fn writer_sees_its_own_ddl_and_rollback_restores_the_committed_plan() {
    let scratch = Scratch::new("writer");
    let db = database(&scratch);
    let sql = "SELECT id, name FROM accounts WHERE id = ?";
    let mut read = db.begin_read().unwrap();
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut read).unwrap();
    let committed = stmt.dependencies()[0].fingerprint().to_vec();

    let mut write = db.begin_write().unwrap();
    write
        .add_column(
            "public",
            "accounts",
            Column::new("note", DataType::Text).nullable(),
        )
        .unwrap();
    assert_eq!(stmt.revalidate(&mut write).unwrap(), Revalidation::Rebound);
    let uncommitted = stmt.dependencies()[0].fingerprint().to_vec();
    assert_ne!(uncommitted, committed);
    write.rollback();

    // The rollback removes the column. A fresh snapshot rebinds back to the committed stamp.
    let mut after = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut after).unwrap(), Revalidation::Rebound);
    assert_eq!(stmt.dependencies()[0].fingerprint(), committed.as_slice());
}

#[test]
fn read_and_write_adapters_agree_on_stamps() {
    let scratch = Scratch::new("adapters");
    let db = database(&scratch);
    let sql = "SELECT id, name FROM accounts WHERE id = ?";
    let mut write = db.begin_write().unwrap();
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut write).unwrap();
    write.commit().unwrap();

    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
}

#[test]
fn parameters_are_checked_against_the_revalidated_slots() {
    let scratch = Scratch::new("params");
    let db = database(&scratch);
    let mut read = db.begin_read().unwrap();
    let mut stmt = prepare(
        "INSERT INTO accounts (id, name, score) VALUES (?, ?, ?)",
        &Limits::DEFAULT,
        &mut read,
    )
    .unwrap();
    assert_eq!(stmt.parameter_nullability(), &[false, true, false]);
    stmt.check_parameters(&[
        Value::Int64(i64::MIN),
        Value::Text(String::new()),
        Value::Int32(i32::MAX),
    ])
    .unwrap();
    stmt.check_parameters(&[Value::Int64(1), Value::Null, Value::Int32(0)])
        .unwrap();
    assert_eq!(
        stmt.check_parameters(&[Value::Int64(1), Value::Null, Value::Null])
            .unwrap_err()
            .kind(),
        ErrorKind::Parameter
    );

    // Revalidation after a committed change keeps working with the same slots.
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();
    let mut fresh = db.begin_read().unwrap();
    // The insert lists its columns, so the new nullable column is simply omitted.
    assert_eq!(stmt.revalidate(&mut fresh).unwrap(), Revalidation::Rebound);
    stmt.check_parameters(&[Value::Int64(2), Value::Null, Value::Int32(0)])
        .unwrap();
}
