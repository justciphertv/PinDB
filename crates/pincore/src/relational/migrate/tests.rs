// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Verified key-format migration: content, constraints and indexes survive in both
//! directions; failures leave the source untouched and the destination marked incomplete.

use std::ops::Bound::{Included, Unbounded};

use super::*;
use crate::{
    file_pages::tests::TempFile,
    relational::{
        CheckExpr, CheckOp, Column, DataType, ReferentialAction, RowFormat, TableDefinition,
    },
    wal::WalIdentity,
    wal_file::WalPosition,
};

struct Files {
    tree: TempFile,
    wal: TempFile,
}

fn files() -> Files {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    Files { tree, wal }
}

/// A destination: fresh paths that do not exist yet, cleaned up with the source's files.
fn destination() -> Files {
    let files = files();
    let _ = std::fs::remove_file(&files.tree.path);
    let _ = std::fs::remove_file(&files.wal.path);
    let mut tree = files.tree;
    tree.track_extra(marker_path(&tree.path));
    Files {
        tree,
        wal: files.wal,
    }
}

fn start(id: u8) -> WalStart {
    WalStart {
        identity: WalIdentity {
            database_id: [id; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    }
}

fn options(format: KeyFormat) -> MigrationOptions {
    MigrationOptions {
        key_format: format,
        row_format: RowFormat::Current,
        leaf_format: LeafFormat::V1,
        max_pages: 8192,
        start: start(77),
        config: TransactionConfig::default(),
        batch_rows: 0,
    }
}

fn create(files: &Files, format: KeyFormat) -> RelationalDatabase {
    RelationalDatabase::create_with_key_format(
        &files.tree.path,
        &files.wal.path,
        8192,
        start(31),
        TransactionConfig::default(),
        format,
    )
    .unwrap()
}

fn open(files: &Files, id: u8) -> RelationalDatabase {
    RelationalDatabase::open(
        &files.tree.path,
        &files.wal.path,
        8192,
        start(id),
        TransactionConfig::default(),
    )
    .unwrap()
}

fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

/// Two schemas; a parent, a child with a foreign key, a UNIQUE and a CHECK constraint, a
/// self-referencing tree whose children sort before their parents, secondary indexes, a
/// composite primary key, NULLs, zero bytes, floats and a column added after rows exist.
fn populate(db: &RelationalDatabase, rows: i64) {
    let mut tx = db.begin_write().unwrap();
    tx.create_schema("sales").unwrap();
    tx.create_table(
        "public",
        "owners",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("name", DataType::Text),
            ],
            vec![0],
        )
        .unwrap(),
    )
    .unwrap();
    tx.create_table_with(
        "sales",
        "orders",
        TableDefinition::new(
            vec![
                Column::new("region", DataType::Int16),
                Column::new("id", DataType::Int64),
                Column::new("owner", DataType::Int64).nullable(),
                Column::new("code", DataType::Text),
                Column::new("blob", DataType::Blob).nullable(),
                Column::new("price", DataType::Float64).nullable(),
                Column::new("qty", DataType::Int32),
            ],
            vec![0, 1],
        )
        .unwrap(),
        TableConstraints::new()
            .unique("orders_code", vec![3])
            .check(
                "qty_nonnegative",
                CheckExpr::Binary(
                    CheckOp::GtEq,
                    Box::new(CheckExpr::Column(6)),
                    Box::new(CheckExpr::Literal(Value::Int32(0))),
                ),
            )
            .foreign_key(ForeignKeyDefinition {
                name: "orders_owner".into(),
                columns: vec![2],
                parent_schema: "public".into(),
                parent_table: "owners".into(),
                on_delete: ReferentialAction::Restrict,
                on_update: ReferentialAction::NoAction,
            }),
    )
    .unwrap();
    tx.create_table_with(
        "public",
        "nodes",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("parent", DataType::Int64).nullable(),
            ],
            vec![0],
        )
        .unwrap(),
        TableConstraints::new().foreign_key(ForeignKeyDefinition {
            name: "nodes_parent".into(),
            columns: vec![1],
            parent_schema: "public".into(),
            parent_table: "nodes".into(),
            on_delete: ReferentialAction::NoAction,
            on_update: ReferentialAction::NoAction,
        }),
    )
    .unwrap();
    tx.commit().unwrap();

    let mut tx = db.begin_write().unwrap();
    for id in 0..8 {
        tx.open_table("public", "owners")
            .unwrap()
            .insert(&[ValueRef::Int64(id), ValueRef::Text(&format!("o\0{id}"))])
            .unwrap();
    }
    // A chain whose root has the largest id: in key order every child precedes its parent.
    for id in (0..40).rev() {
        let parent = if id == 39 {
            Value::Null
        } else {
            Value::Int64(id + 1)
        };
        tx.open_table("public", "nodes")
            .unwrap()
            .insert(&refs(&[Value::Int64(id), parent]))
            .unwrap();
    }
    tx.commit().unwrap();

    let mut written = 0;
    while written < rows {
        let mut tx = db.begin_write().unwrap();
        for id in written..(written + 200).min(rows) {
            let row = [
                Value::Int16((id % 5 - 2) as i16),
                Value::Int64(id * 7919 - 1_000_000),
                if id % 6 == 0 {
                    Value::Null
                } else {
                    Value::Int64(id % 8)
                },
                Value::Text(format!("c{id}\0x")),
                if id % 4 == 0 {
                    Value::Null
                } else {
                    Value::Blob(vec![0, id as u8, 0])
                },
                match id % 3 {
                    0 => Value::Null,
                    1 => Value::Float64(f64::from_bits(0x7ff8_0000_0000_0123)),
                    _ => Value::Float64(-0.0),
                },
                Value::Int32(id as i32),
            ];
            tx.open_table("sales", "orders")
                .unwrap()
                .insert(&refs(&row))
                .unwrap();
        }
        tx.commit().unwrap();
        written = (written + 200).min(rows);
    }
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "sales",
        "orders",
        Column::new("note", DataType::Text).with_default(Value::Text("none".into())),
    )
    .unwrap();
    tx.commit().unwrap();
    db.create_index(
        "sales",
        "orders",
        "by_owner_qty",
        IndexDefinition::new(vec![2, 6]),
    )
    .unwrap();
    db.create_index(
        "sales",
        "orders",
        "by_blob",
        IndexDefinition::new(vec![4, 1]).unique(),
    )
    .unwrap();
}

#[test]
fn migration_preserves_content_and_constraints_in_both_directions() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    populate(&source, 1_500);
    let before = source.begin_read().unwrap().commit_sequence();

    let up = destination();
    let small = MigrationOptions {
        batch_rows: 97,
        ..options(KeyFormat::V2)
    };
    let report = copy_database(&source, &up.tree.path, &up.wal.path, small).unwrap();
    assert_eq!(report.schemas, 2);
    assert_eq!(report.tables, 3);
    assert_eq!(report.rows, 8 + 40 + 1_500);
    assert!(report.batches > 1_500 / 97, "{report:?}");
    assert!(
        report.extra_passes > 0,
        "self-referencing rows need passes: {report:?}"
    );
    assert!(!is_incomplete(&up.tree.path));
    // The source was only read.
    assert_eq!(source.begin_read().unwrap().commit_sequence(), before);

    let v2 = open(&up, 77);
    assert_eq!(v2.key_format(), KeyFormat::V2);
    assert_eq!(verify_copy(&source, &v2).unwrap().rows, report.rows);
    // Constraints are enforced in the copy.
    let mut tx = v2.begin_write().unwrap();
    let mut orders = tx.open_table("sales", "orders").unwrap();
    let duplicate_code = [
        Value::Int16(0),
        Value::Int64(5),
        Value::Null,
        Value::Text("c3\0x".into()),
        Value::Null,
        Value::Null,
        Value::Int32(1),
        Value::Text("n".into()),
    ];
    assert!(matches!(
        orders.insert(&refs(&duplicate_code)),
        Err(Error::UniqueViolation(name)) if name == "orders_code"
    ));
    let mut bad = duplicate_code.clone();
    bad[3] = Value::Text("fresh".into());
    bad[6] = Value::Int32(-1);
    assert!(matches!(
        orders.insert(&refs(&bad)),
        Err(Error::CheckViolation(_))
    ));
    bad[6] = Value::Int32(1);
    bad[2] = Value::Int64(99);
    assert!(matches!(
        orders.insert(&refs(&bad)),
        Err(Error::ForeignKeyViolation(_))
    ));
    drop(orders);
    tx.rollback();
    // Index scans answer the same in both formats.
    let scan = |db: &RelationalDatabase| {
        let read = db.begin_read().unwrap();
        let table = read.open_table("sales", "orders").unwrap();
        let id = table.definition().index("by_owner_qty").unwrap().id();
        let mut cursor = table
            .scan_index(
                id,
                &[ValueRef::Int64(3)],
                Included(ValueRef::Int32(100)),
                Unbounded,
            )
            .unwrap()
            .unwrap();
        let mut rows = Vec::new();
        while let Some(row) = cursor.next_row(|_, row| row.to_owned()).unwrap() {
            rows.push(row);
        }
        rows
    };
    let expected = scan(&source);
    assert!(!expected.is_empty());
    assert!(expected.iter().zip(scan(&v2)).all(|(a, b)| same_row(a, &b)));

    // And back to format 1.
    let down = destination();
    let back = copy_database(&v2, &down.tree.path, &down.wal.path, options(KeyFormat::V1)).unwrap();
    assert_eq!(back.rows, report.rows);
    let v1 = open(&down, 77);
    assert_eq!(v1.key_format(), KeyFormat::V1);
    verify_copy(&source, &v1).unwrap();
    v1.shutdown().unwrap();
    v2.shutdown().unwrap();
    source.shutdown().unwrap();
}

#[test]
fn empty_database_migrates() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    let dest = destination();
    let report = copy_database(
        &source,
        &dest.tree.path,
        &dest.wal.path,
        options(KeyFormat::V2),
    )
    .unwrap();
    assert_eq!(
        report,
        MigrationReport {
            schemas: 1,
            ..MigrationReport::default()
        }
    );
    let copy = open(&dest, 77);
    assert_eq!(copy.key_format(), KeyFormat::V2);
    verify_copy(&source, &copy).unwrap();
}

#[test]
fn failures_leave_the_source_untouched_and_the_destination_marked() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    populate(&source, 3_000);
    let before = source.begin_read().unwrap().commit_sequence();

    // Storage exhaustion part way through the row copy.
    let full = destination();
    let tiny = MigrationOptions {
        max_pages: 24,
        ..options(KeyFormat::V2)
    };
    let error = copy_database(&source, &full.tree.path, &full.wal.path, tiny).unwrap_err();
    assert!(!matches!(error, Error::Migration(_)), "{error:?}");
    assert!(is_incomplete(&full.tree.path));
    // A second attempt into the same destination is refused rather than mixed in.
    assert!(matches!(
        copy_database(
            &source,
            &full.tree.path,
            &full.wal.path,
            options(KeyFormat::V2)
        ),
        Err(Error::Migration("destination already exists"))
    ));

    // An existing database is never a destination.
    assert!(matches!(
        copy_database(
            &source,
            &source_files.tree.path,
            &source_files.wal.path,
            options(KeyFormat::V2)
        ),
        Err(Error::Migration("destination already exists"))
    ));

    // A source index still being built is rejected before anything is written.
    let mut tx = source.begin_write().unwrap();
    tx.register_index(
        "public",
        "owners",
        "by_name",
        IndexDefinition::new(vec![1]),
        false,
        IndexState::Building,
    )
    .unwrap();
    tx.commit().unwrap();
    let building = destination();
    assert!(matches!(
        copy_database(
            &source,
            &building.tree.path,
            &building.wal.path,
            options(KeyFormat::V2)
        ),
        Err(Error::Migration("source index is still being built"))
    ));
    assert!(!building.tree.path.exists() && !is_incomplete(&building.tree.path));

    // The source still holds everything it held, and verifies against itself.
    let read = source.begin_read().unwrap();
    assert_eq!(read.commit_sequence(), before + 1);
    let orders = read.open_table("sales", "orders").unwrap();
    assert!(orders.verify_indexes().unwrap().is_consistent());
    assert_eq!(orders.verify_indexes().unwrap().rows, 3_000);
}

#[test]
fn verification_detects_a_changed_copy() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    populate(&source, 300);
    let dest = destination();
    copy_database(
        &source,
        &dest.tree.path,
        &dest.wal.path,
        options(KeyFormat::V2),
    )
    .unwrap();
    let copy = open(&dest, 77);
    verify_copy(&source, &copy).unwrap();
    let mut tx = copy.begin_write().unwrap();
    tx.open_table("public", "owners")
        .unwrap()
        .insert(&[ValueRef::Int64(100), ValueRef::Text("extra")])
        .unwrap();
    tx.commit().unwrap();
    assert!(matches!(
        verify_copy(&source, &copy),
        Err(Error::Migration("rows differ"))
    ));
}

fn v3_options() -> MigrationOptions {
    MigrationOptions {
        row_format: RowFormat::V3,
        leaf_format: LeafFormat::V1,
        ..options(KeyFormat::V2)
    }
}

#[test]
fn migration_into_and_out_of_row_format_3_is_verified() {
    let source_files = files();
    let source = RelationalDatabase::create_with_formats(
        &source_files.tree.path,
        &source_files.wal.path,
        8192,
        start(31),
        TransactionConfig::default(),
        KeyFormat::V1,
        RowFormat::Current,
    )
    .unwrap();
    populate(&source, 800);

    let up = destination();
    let report = copy_database(&source, &up.tree.path, &up.wal.path, v3_options()).unwrap();
    assert!(report.rows >= 800);
    assert!(!is_incomplete(&up.tree.path));
    let v3 = open(&up, 77);
    assert_eq!(v3.key_format(), KeyFormat::V2);
    assert_eq!(v3.row_format(), RowFormat::V3);
    assert_eq!(verify_copy(&source, &v3).unwrap().rows, report.rows);
    {
        let read = v3.begin_read().unwrap();
        let table = read.open_table("sales", "orders").unwrap();
        assert_eq!(
            table.definition().layout().definition().row_format(),
            RowFormat::V3
        );
    }

    // Row format 3 and back to the current formats, then to key format 1.
    let mid = destination();
    let back = copy_database(&v3, &mid.tree.path, &mid.wal.path, options(KeyFormat::V2)).unwrap();
    assert_eq!(back.rows, report.rows);
    let current = open(&mid, 77);
    assert_eq!(current.row_format(), RowFormat::Current);
    verify_copy(&source, &current).unwrap();
    let down = destination();
    copy_database(
        &current,
        &down.tree.path,
        &down.wal.path,
        options(KeyFormat::V1),
    )
    .unwrap();
    let v1 = open(&down, 77);
    assert_eq!(v1.key_format(), KeyFormat::V1);
    verify_copy(&v3, &v1).unwrap();

    // A verification of a changed row 3 copy fails.
    let mut tx = v3.begin_write().unwrap();
    let mut owners = tx.open_table("public", "owners").unwrap();
    owners
        .insert(&refs(&[Value::Int64(9_999), Value::Text("late".into())]))
        .unwrap();
    drop(owners);
    tx.commit().unwrap();
    assert!(matches!(
        verify_copy(&source, &v3),
        Err(Error::Migration(_))
    ));
    // Row format 3 needs key format 2.
    let bad = destination();
    let invalid = MigrationOptions {
        key_format: KeyFormat::V1,
        row_format: RowFormat::V3,
        leaf_format: LeafFormat::V1,
        ..options(KeyFormat::V1)
    };
    assert!(copy_database(&source, &bad.tree.path, &bad.wal.path, invalid).is_err());
    v1.shutdown().unwrap();
    current.shutdown().unwrap();
    v3.shutdown().unwrap();
    source.shutdown().unwrap();
}

#[test]
fn rows_that_refer_to_themselves_or_each_other_migrate() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    let mut tx = source.begin_write().unwrap();
    tx.create_table_with(
        "public",
        "nodes",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("parent", DataType::Int64).nullable(),
            ],
            vec![0],
        )
        .unwrap(),
        TableConstraints::new().foreign_key(ForeignKeyDefinition {
            name: "nodes_parent".into(),
            columns: vec![1],
            parent_schema: "public".into(),
            parent_table: "nodes".into(),
            on_delete: ReferentialAction::NoAction,
            on_update: ReferentialAction::NoAction,
        }),
    )
    .unwrap();
    // 1 refers to itself; 2 and 3 refer to each other; 4 hangs off that cycle; 5 has none.
    let rows = [
        [Value::Int64(1), Value::Int64(1)],
        [Value::Int64(2), Value::Int64(3)],
        [Value::Int64(3), Value::Int64(2)],
        [Value::Int64(4), Value::Int64(2)],
        [Value::Int64(5), Value::Null],
    ];
    let refs: Vec<Vec<ValueRef<'_>>> = rows.iter().map(|row| refs(row)).collect();
    tx.open_table("public", "nodes")
        .unwrap()
        .insert_batch(refs.iter().map(Vec::as_slice))
        .unwrap();
    tx.commit().unwrap();

    for batch_rows in [0, 1] {
        let dest = destination();
        copy_database(
            &source,
            &dest.tree.path,
            &dest.wal.path,
            MigrationOptions {
                batch_rows,
                ..options(KeyFormat::V2)
            },
        )
        .unwrap();
        let copy = open(&dest, 77);
        verify_copy(&source, &copy).unwrap();
        let read = copy.begin_read().unwrap();
        let table = read.open_table("public", "nodes").unwrap();
        let mut cursor = table.scan(Unbounded, Unbounded).unwrap();
        let mut count = 0;
        while cursor.next_row().unwrap().is_some() {
            count += 1;
        }
        assert_eq!(count, rows.len(), "batch_rows {batch_rows}");
    }
}

#[test]
fn a_nan_column_default_migrates() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    let mut tx = source.begin_write().unwrap();
    tx.create_table(
        "public",
        "readings",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("value", DataType::Float64).with_default(Value::Float64(f64::NAN)),
            ],
            vec![0],
        )
        .unwrap(),
    )
    .unwrap();
    tx.open_table("public", "readings")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Float64(f64::NAN)])
        .unwrap();
    tx.commit().unwrap();
    let dest = destination();
    copy_database(
        &source,
        &dest.tree.path,
        &dest.wal.path,
        options(KeyFormat::V2),
    )
    .unwrap();
    verify_copy(&source, &open(&dest, 77)).unwrap();
}

#[test]
fn rows_near_the_size_limits_migrate() {
    // Keys and rows close to the storage limits: a batch sized by row count alone would not
    // fit the destination's write limit.
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    let mut tx = source.begin_write().unwrap();
    tx.create_table(
        "public",
        "wide",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Text),
                Column::new("body", DataType::Text),
            ],
            vec![0],
        )
        .unwrap(),
    )
    .unwrap();
    tx.commit().unwrap();
    let rows = 600;
    for chunk in (0..rows).collect::<Vec<_>>().chunks(100) {
        let mut tx = source.begin_write().unwrap();
        let mut table = tx.open_table("public", "wide").unwrap();
        for &n in chunk {
            let id = format!("{n:05}{}", "k".repeat(990));
            let body = format!("{n:05}{}", "b".repeat(1000));
            table
                .insert(&[ValueRef::Text(&id), ValueRef::Text(&body)])
                .unwrap();
        }
        drop(table);
        tx.commit().unwrap();
    }
    let dest = destination();
    copy_database(
        &source,
        &dest.tree.path,
        &dest.wal.path,
        options(KeyFormat::V2),
    )
    .unwrap();
    verify_copy(&source, &open(&dest, 77)).unwrap();
}

#[test]
fn a_row_that_does_not_fit_the_new_format_is_named() {
    // In format 2 a small BIGINT key part takes one byte; in format 1 it takes 8, so a key
    // that just fits format 2 can be too long for format 1.
    let mut named = false;
    for len in 990..1024 {
        let source_files = files();
        let source = create(&source_files, KeyFormat::V2);
        let mut tx = source.begin_write().unwrap();
        tx.create_table(
            "public",
            "pairs",
            TableDefinition::new(
                vec![
                    Column::new("name", DataType::Text),
                    Column::new("n", DataType::Int64),
                ],
                vec![0, 1],
            )
            .unwrap(),
        )
        .unwrap();
        let name = "p".repeat(len);
        let inserted = tx
            .open_table("public", "pairs")
            .unwrap()
            .insert(&[ValueRef::Text(&name), ValueRef::Int64(0)]);
        if inserted.is_err() {
            continue;
        }
        tx.commit().unwrap();
        let dest = destination();
        match copy_database(
            &source,
            &dest.tree.path,
            &dest.wal.path,
            options(KeyFormat::V1),
        ) {
            Ok(_) => {}
            Err(Error::MigrationRow { table, key, error }) => {
                assert_eq!(table, "public.pairs");
                assert_eq!(key[1], Value::Int64(0));
                assert!(matches!(*error, Error::KeyTooLarge), "{error:?}");
                named = true;
            }
            Err(other) => panic!("length {len}: {other:?}"),
        }
    }
    assert!(named, "no length fits format 2 but not format 1");
}

#[test]
fn a_row_whose_index_entry_does_not_fit_the_new_format_is_named() {
    // The index entry holds the text, the number and the primary key: in format 1 the two
    // numbers take 8 bytes each instead of 1.
    let mut named = false;
    for len in 960..1024 {
        let source_files = files();
        let source = create(&source_files, KeyFormat::V2);
        let mut tx = source.begin_write().unwrap();
        tx.create_table(
            "public",
            "tagged",
            TableDefinition::new(
                vec![
                    Column::new("id", DataType::Int64),
                    Column::new("name", DataType::Text),
                    Column::new("n", DataType::Int64),
                ],
                vec![0],
            )
            .unwrap(),
        )
        .unwrap();
        tx.commit().unwrap();
        source
            .create_index(
                "public",
                "tagged",
                "by_name",
                IndexDefinition::new(vec![1, 2]),
            )
            .unwrap();
        let name = "p".repeat(len);
        let mut tx = source.begin_write().unwrap();
        let inserted = tx.open_table("public", "tagged").unwrap().insert(&[
            ValueRef::Int64(5),
            ValueRef::Text(&name),
            ValueRef::Int64(0),
        ]);
        if inserted.is_err() {
            continue;
        }
        tx.commit().unwrap();
        let dest = destination();
        match copy_database(
            &source,
            &dest.tree.path,
            &dest.wal.path,
            options(KeyFormat::V1),
        ) {
            Ok(_) => {}
            Err(Error::MigrationRow { table, key, error }) => {
                assert_eq!(table, "public.tagged");
                assert_eq!(key, vec![Value::Int64(5)]);
                assert!(matches!(*error, Error::KeyTooLarge), "{error:?}");
                named = true;
            }
            Err(other) => panic!("length {len}: {other:?}"),
        }
    }
    assert!(named, "no length fits format 2 but not format 1");
}

#[test]
fn a_check_with_a_nan_literal_migrates() {
    let source_files = files();
    let source = create(&source_files, KeyFormat::V1);
    let mut tx = source.begin_write().unwrap();
    tx.create_table_with(
        "public",
        "readings",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("value", DataType::Float64),
            ],
            vec![0],
        )
        .unwrap(),
        TableConstraints::new().check(
            "not_nan_marker",
            CheckExpr::Binary(
                CheckOp::NotEq,
                Box::new(CheckExpr::Column(1)),
                Box::new(CheckExpr::Literal(Value::Float64(f64::NAN))),
            ),
        ),
    )
    .unwrap();
    tx.commit().unwrap();
    let dest = destination();
    copy_database(
        &source,
        &dest.tree.path,
        &dest.wal.path,
        options(KeyFormat::V2),
    )
    .unwrap();
    verify_copy(&source, &open(&dest, 77)).unwrap();
}
