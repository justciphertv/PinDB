// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use crate::{
    database::{Database, DatabaseError, TransactionConfig},
    file_pages::tests::TempFile,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use std::ops::Bound::{Excluded, Included, Unbounded};

fn files() -> (TempFile, TempFile, WalStart) {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    (
        tree,
        wal,
        WalStart {
            identity: WalIdentity {
                database_id: [17; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        },
    )
}

fn definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
        ],
        vec![0],
    )
    .unwrap()
}

fn database(tree: &TempFile, wal: &TempFile, start: WalStart) -> RelationalDatabase {
    RelationalDatabase::create(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap()
}

/// A database created with no formats named gets the formats the release gate measures
/// (ADR 0034): key format 2, row format 3, compact leaves and WAL v2, and keeps them on reopen.
#[cfg(not(feature = "test-legacy-formats"))]
#[test]
fn default_create_uses_the_benchmarked_formats() {
    let (tree, wal, start) = files();
    assert_eq!(
        TransactionConfig::default().wal_format,
        crate::wal_v2::WalFormat::V2_DEFAULT
    );
    let db = database(&tree, &wal, start);
    assert_eq!(db.key_format(), KeyFormat::V2);
    assert_eq!(db.row_format(), RowFormat::V3);
    assert_eq!(db.leaf_format(), LeafFormat::V2);
    setup(&db);
    db.shutdown().unwrap();
    let db = RelationalDatabase::open(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    assert_eq!(
        (db.key_format(), db.row_format(), db.leaf_format()),
        (KeyFormat::V2, RowFormat::V3, LeafFormat::V2)
    );
    db.shutdown().unwrap();
}

fn setup(db: &RelationalDatabase) {
    let mut tx = db.begin_write().unwrap();
    tx.create_schema("app").unwrap();
    tx.create_table("app", "items", definition()).unwrap();
    tx.create_table("public", "items", definition()).unwrap();
    tx.open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Text("old")])
        .unwrap();
    tx.open_table("public", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Text("other")])
        .unwrap();
    tx.commit().unwrap();
}

#[test]
fn catalog_bootstrap_reopens_and_does_not_reinitialize_raw_storage() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let raw = Database::create(&tree.path, &wal.path, 256, start, config).unwrap();
    raw.shutdown().unwrap();
    assert!(matches!(
        RelationalDatabase::open(&tree.path, &wal.path, 256, start, config),
        Err(Error::RawDatabase)
    ));
    assert!(RelationalDatabase::create(&tree.path, &wal.path, 256, start, config).is_err());

    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    db.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = db.begin_read().unwrap();
    let mut schemas = Vec::new();
    read.visit_schemas(|name, id| {
        schemas.push((name.to_owned(), id.get()));
        Ok(())
    })
    .unwrap();
    assert_eq!(schemas, vec![("app".into(), 2), ("public".into(), 1)]);
    let mut tables = Vec::new();
    read.visit_tables("app", |name, id| {
        tables.push((name.to_owned(), id.get()));
        Ok(())
    })
    .unwrap();
    assert_eq!(tables, vec![("items".into(), 3)]);
    assert_eq!(
        read.open_table("app", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .unwrap()[1],
        Value::Text("old".into())
    );
}

#[test]
fn concurrent_ddl_and_dml_preserve_historical_schema() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let old = db.begin_read().unwrap();
    let table = old.open_table("app", "items").unwrap();
    let id = table.definition().id();
    let mut stale = db.begin_write().unwrap();
    stale
        .open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(2), ValueRef::Text("stale")])
        .unwrap();
    let mut ddl = db.begin_write().unwrap();
    ddl.add_column(
        "app",
        "items",
        Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    ddl.rename_table("app", "items", "renamed").unwrap();
    ddl.commit().unwrap();
    assert!(matches!(
        stale.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
    db.checkpoint().unwrap();

    let now = db.begin_read().unwrap();
    assert!(matches!(
        now.open_table("app", "items"),
        Err(Error::NotFound)
    ));
    let renamed = now.open_table("app", "renamed").unwrap();
    assert_eq!(renamed.definition().id(), id);
    assert_eq!(renamed.definition().layout().schema_version(), 2);
    let fields = renamed.get(&[ValueRef::Int64(1)]).unwrap().unwrap();
    assert_eq!(
        fields,
        vec![Value::Int64(1), Value::Text("old".into()), Value::Int16(7)]
    );
    assert_eq!(table.get(&[ValueRef::Int64(1)]).unwrap().unwrap().len(), 2);

    let mut dropper = db.begin_write().unwrap();
    assert_eq!(dropper.drop_table("app", "renamed").unwrap(), id);
    dropper
        .create_table("app", "renamed", definition())
        .unwrap();
    dropper.commit().unwrap();
    let mut cleanup = db.begin_write().unwrap();
    assert_eq!(cleanup.dropped_tables(None, 8).unwrap(), vec![id]);
    assert_eq!(cleanup.purge_dropped(id, 8).unwrap(), 1);
    assert_eq!(cleanup.purge_dropped(id, 8).unwrap(), 0);
    cleanup.commit().unwrap();
    db.checkpoint().unwrap();
    assert_eq!(
        renamed.get(&[ValueRef::Int64(1)]).unwrap().unwrap()[2],
        Value::Int16(7)
    );
    let live = db.begin_read().unwrap();
    let recreated = live.open_table("app", "renamed").unwrap();
    assert_ne!(recreated.definition().id(), id);
    assert!(recreated.get(&[ValueRef::Int64(1)]).unwrap().is_none());
    assert!(matches!(
        recreated.with_key(
            &renamed.prepare_key(&[ValueRef::Int64(1)]).unwrap(),
            |_| Ok(())
        ),
        Err(Error::InvalidDefinition(_))
    ));
    let unaffected = live.open_table("public", "items").unwrap();
    let mut scan = unaffected.scan(Unbounded, Unbounded).unwrap();
    assert_eq!(
        scan.next_row().unwrap().unwrap().get(1).unwrap(),
        ValueRef::Text("other")
    );
    assert!(scan.next_row().unwrap().is_none());
}

#[test]
fn row_conflicts_are_granular_and_catalog_conflicts_are_atomic() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    let mut c = db.begin_write().unwrap();
    a.open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(2), ValueRef::Text("a")])
        .unwrap();
    b.open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(3), ValueRef::Text("b")])
        .unwrap();
    c.open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(2), ValueRef::Text("c")])
        .unwrap();
    let before = db.begin_read().unwrap();
    assert!(
        before
            .open_table("app", "items")
            .unwrap()
            .get(&[ValueRef::Int64(2)])
            .unwrap()
            .is_none()
    );
    a.commit().unwrap();
    b.commit().unwrap();
    assert!(matches!(
        c.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    a.create_table("app", "unique_name", definition()).unwrap();
    b.create_table("app", "unique_name", definition()).unwrap();
    a.commit().unwrap();
    assert!(matches!(
        b.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
}

#[test]
fn savepoints_and_failed_batches_leave_no_partial_changes() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    let result: Result<()> = tx.with_savepoint(|tx| {
        tx.create_table("public", "rolled_back", definition())?;
        tx.open_table("public", "items")?
            .delete(&[ValueRef::Int64(1)])?;
        Err(Error::NotFound)
    });
    assert!(matches!(result, Err(Error::NotFound)));
    assert!(matches!(
        tx.open_table("public", "rolled_back"),
        Err(Error::NotFound)
    ));
    let mut table = tx.open_table("public", "items").unwrap();
    let new = [ValueRef::Int64(-1), ValueRef::Text("new")];
    let duplicate = [ValueRef::Int64(1), ValueRef::Text("duplicate")];
    assert!(matches!(
        table.insert_batch([new.as_slice(), duplicate.as_slice()]),
        Err(Error::DuplicateKey)
    ));
    assert!(table.get(&new[..1]).unwrap().is_none());
    table.update(&[ValueRef::Int64(1)], &new).unwrap();
    assert_eq!(
        table
            .range(
                Included(&[ValueRef::Int64(-1)]),
                Excluded(&[ValueRef::Int64(1)]),
                8
            )
            .unwrap()
            .len(),
        1
    );
    assert!(table.get(&[ValueRef::Int64(1)]).unwrap().is_none());
    tx.rollback();
    let read = db.begin_read().unwrap();
    assert!(
        read.open_table("public", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .is_some()
    );
}

#[test]
fn retained_wal_recovers_torn_tree_with_catalog_and_cross_table_writes() {
    use std::io::{Seek, SeekFrom, Write};

    let (tree, wal, start) = files();
    // The torn tree is repaired from the WAL, so shutdown must not checkpoint it away.
    let db = RelationalDatabase::create(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig {
            checkpoint: crate::database::CheckpointPolicy::MANUAL,
            ..TransactionConfig::default()
        },
    )
    .unwrap();
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.rename_table("app", "items", "renamed").unwrap();
    tx.open_table("app", "renamed")
        .unwrap()
        .insert(&[ValueRef::Int64(38), ValueRef::Text("A")])
        .unwrap();
    tx.open_table("public", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(38), ValueRef::Text("B")])
        .unwrap();
    tx.commit().unwrap();
    db.shutdown().unwrap();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .open(&tree.path)
        .unwrap();
    file.seek(SeekFrom::Start(crate::format::PAGE_SIZE as u64 + 127))
        .unwrap();
    file.write_all(&[0xba; 512]).unwrap();
    file.sync_all().unwrap();
    drop(file);
    let db = RelationalDatabase::open(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let read = db.begin_read().unwrap();
    assert!(matches!(
        read.open_table("app", "items"),
        Err(Error::NotFound)
    ));
    for (schema, table, label) in [("app", "renamed", "A"), ("public", "items", "B")] {
        assert_eq!(
            read.open_table(schema, table)
                .unwrap()
                .get(&[ValueRef::Int64(38)])
                .unwrap()
                .unwrap()[1],
            Value::Text(label.into())
        );
    }
}

#[test]
fn raw_api_cannot_overwrite_catalog_records() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    db.shutdown().unwrap();
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let table_key = catalog::object_key(catalog::TABLE_TAG, 3);
    let mut tx = raw.begin_write().unwrap();
    assert!(matches!(
        tx.put(&table_key, &[1, 2]),
        Err(DatabaseError::ReservedKey)
    ));
    assert!(matches!(
        tx.delete(&table_key),
        Err(DatabaseError::ReservedKey)
    ));
    assert!(matches!(
        tx.put(catalog::META, &[0; 4]),
        Err(DatabaseError::ReservedKey)
    ));
    assert!(matches!(
        tx.delete(catalog::META),
        Err(DatabaseError::ReservedKey)
    ));
    // Raw reads of catalog keys remain allowed.
    assert!(tx.get(catalog::META).unwrap().is_some());
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = db.begin_read().unwrap();
    assert_eq!(
        read.open_table("app", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .unwrap()[1],
        Value::Text("old".into())
    );
    drop(read);
    db.shutdown().unwrap();
}

#[test]
fn damaged_catalog_records_are_reported_on_open() {
    // Out-of-band damage bypasses the raw guard through the relational-only writer.
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    db.shutdown().unwrap();
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    tx.put_reserved(&catalog::object_key(catalog::TABLE_TAG, 3), &[1, 2])
        .unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    assert!(matches!(
        db.begin_read().unwrap().open_table("app", "items"),
        Err(Error::Corrupt(_))
    ));
    db.shutdown().unwrap();
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    let mut marker = catalog::meta(
        crate::relational::KeyFormat::V1,
        start.identity.database_id,
        5,
    );
    marker[4] = 5;
    tx.put_reserved(catalog::META, &marker).unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    assert!(matches!(
        RelationalDatabase::open(&tree.path, &wal.path, 256, start, config),
        Err(Error::UnsupportedFormat(5))
    ));
}

#[test]
fn composite_keys_preserve_tuple_order_and_namespace_boundaries() {
    use super::{TableId, key};
    let def = TableDefinition::new(
        vec![
            Column::new("a", DataType::Int64),
            Column::new("b", DataType::Blob),
            Column::new("c", DataType::Text),
        ],
        vec![0, 1, 2],
    )
    .unwrap();
    let mut state = 1234_u64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state >> 32
    };
    let mut tuples = vec![(i64::MIN, vec![], ""), (i64::MAX, vec![0, 255], "é")];
    for _ in 0..4000 {
        let number = (draw() % 7) as i64 - 3;
        let data = (0..draw() % 4)
            .map(|_| [0, 1, 255][(draw() % 3) as usize])
            .collect();
        let text = ["", "\0", "a", "a\0", "aé"][(draw() % 5) as usize];
        tuples.push((number, data, text));
    }
    tuples.sort();
    let keys: Vec<_> = tuples
        .iter()
        .map(|(number, bytes, text)| {
            key::encode(
                TableId(2),
                [0; 16],
                &def,
                [
                    ValueRef::Int64(*number),
                    ValueRef::Blob(bytes),
                    ValueRef::Text(text),
                ]
                .into_iter()
                .map(Ok),
            )
            .unwrap()
        })
        .collect();
    for (values, keys) in tuples.windows(2).zip(keys.windows(2)) {
        assert_eq!(
            values[0].cmp(&values[1]),
            keys[0].as_bytes().cmp(keys[1].as_bytes())
        );
    }
    assert!(
        keys.last().unwrap().as_bytes()
            < key::fence(crate::relational::KeyFormat::V1, TableId(2)).as_slice()
    );
    assert_eq!(
        key::fence(crate::relational::KeyFormat::V1, TableId(2)),
        key::prefix(crate::relational::KeyFormat::V1, TableId(3))
    );
}

#[test]
fn randomized_relational_transactions_match_ordered_reference_model() {
    use std::collections::BTreeMap;
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "model", definition()).unwrap();
    tx.commit().unwrap();
    let mut model = BTreeMap::new();
    let mut state = 123_555_u64;
    for step in 0..24 {
        let mut tx = db.begin_write().unwrap();
        let mut staged = model.clone();
        let previous = db.begin_read().unwrap();
        {
            let mut table = tx.open_table("public", "model").unwrap();
            for _ in 0..45 {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let id = ((state >> 32) % 130) as i64 - 65;
                let text = if state & 8 == 0 { "hello" } else { "κ" };
                if state & 3 == 0 {
                    assert_eq!(
                        table.delete(&[ValueRef::Int64(id)]).unwrap(),
                        staged.remove(&id).is_some()
                    );
                } else {
                    table
                        .upsert(&[ValueRef::Int64(id), ValueRef::Text(text)])
                        .unwrap();
                    staged.insert(id, text);
                }
            }
        }
        if step % 7 == 0 {
            tx.rollback();
        } else {
            tx.commit().unwrap();
        }
        let old = previous.open_table("public", "model").unwrap();
        let mut cursor = old.scan(Unbounded, Unbounded).unwrap();
        for (id, text) in &model {
            let row = cursor.next_row().unwrap().unwrap();
            assert_eq!(row.get(0).unwrap(), ValueRef::Int64(*id));
            assert_eq!(row.get(1).unwrap(), ValueRef::Text(text));
        }
        assert!(cursor.next_row().unwrap().is_none());
        if step % 7 != 0 {
            model = staged;
        }
        if step % 5 == 0 {
            db.checkpoint().unwrap();
        }
    }
}

#[test]
fn inline_i64_lookup_matches_prepared_keys_at_signed_boundaries() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    let mut edit = db.begin_write().unwrap();
    let definition = TableDefinition::new(
        vec![
            Column::new("label", DataType::Text),
            Column::new("id", DataType::Int64),
        ],
        vec![1],
    )
    .unwrap();
    edit.create_table("public", "items", definition).unwrap();
    for id in [i64::MIN, -1, 0, i64::MAX] {
        edit.open_table("public", "items")
            .unwrap()
            .insert(&[ValueRef::Text("value"), ValueRef::Int64(id)])
            .unwrap();
    }
    edit.commit().unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "items").unwrap();
    for id in [i64::MIN, -1, 0, 1, i64::MAX] {
        let typed = [ValueRef::Int64(id)];
        let prepared = table.prepare_key(&typed).unwrap();
        assert_eq!(
            prepared.as_bytes(),
            &*key::single_i64(table.definition().key_format(), table.definition().id(), id)
        );
        let first = table
            .with_row(&typed, |row| row.get(1).map(ValueRef::to_owned))
            .unwrap();
        let second = table
            .with_key(&prepared, |row| row.get(1).map(ValueRef::to_owned))
            .unwrap();
        assert_eq!(first, (id != 1).then_some(Value::Int64(id)));
        assert_eq!(first, second);
    }
    assert!(matches!(
        table.with_row(&[ValueRef::UInt64(0)], |_| Ok(())),
        Err(Error::TypeMismatch)
    ));
}

fn items_with_rows(db: &RelationalDatabase) {
    let mut tx = db.begin_write().unwrap();
    tx.create_schema("app").unwrap();
    tx.create_table("app", "items", definition()).unwrap();
    {
        let mut table = tx.open_table("app", "items").unwrap();
        table
            .insert(&[ValueRef::Int64(1), ValueRef::Text("one")])
            .unwrap();
        table
            .insert(&[ValueRef::Int64(2), ValueRef::Text("two")])
            .unwrap();
    }
    tx.commit().unwrap();
}

fn rows_by_id(db: &RelationalDatabase) -> Vec<Option<Vec<Value>>> {
    let read = db.begin_read().unwrap();
    let table = read.open_table("app", "items").unwrap();
    [1, 2, 3]
        .into_iter()
        .map(|id| table.get(&[ValueRef::Int64(id)]).unwrap())
        .collect()
}

#[test]
fn ddl_and_dml_on_one_table_share_the_exact_write_key_limit() {
    let (tree, wal, start) = files();
    let config = TransactionConfig {
        max_write_keys: 4,
        ..TransactionConfig::default()
    };
    let db = RelationalDatabase::create(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "items", definition()).unwrap();
    tx.commit().unwrap();

    // The descriptor key is written once by DDL and checked by each row write: four keys total.
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "items",
        Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    {
        let mut table = tx.open_table("public", "items").unwrap();
        for id in 1..=3 {
            table
                .insert(&[
                    ValueRef::Int64(id),
                    ValueRef::Text("row"),
                    ValueRef::Int16(id as i16),
                ])
                .unwrap();
        }
        assert!(matches!(
            table.insert(&[
                ValueRef::Int64(4),
                ValueRef::Text("over"),
                ValueRef::Int16(4)
            ]),
            Err(Error::Storage(DatabaseError::WriteLimit))
        ));
    }
    tx.commit().unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "items").unwrap();
    assert_eq!(
        table.get(&[ValueRef::Int64(3)]).unwrap().unwrap(),
        vec![Value::Int64(3), Value::Text("row".into()), Value::Int16(3)]
    );
    assert!(table.get(&[ValueRef::Int64(4)]).unwrap().is_none());
}

#[test]
fn update_moving_onto_an_occupied_key_is_rejected_and_changes_nothing() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    items_with_rows(&db);
    let before = rows_by_id(&db);
    let mut tx = db.begin_write().unwrap();
    {
        let mut table = tx.open_table("app", "items").unwrap();
        assert!(matches!(
            table.update(
                &[ValueRef::Int64(1)],
                &[ValueRef::Int64(2), ValueRef::Text("moved")]
            ),
            Err(Error::DuplicateKey)
        ));
        assert_eq!(
            table.get(&[ValueRef::Int64(1)]).unwrap().unwrap(),
            vec![Value::Int64(1), Value::Text("one".into())]
        );
        assert_eq!(
            table.get(&[ValueRef::Int64(2)]).unwrap().unwrap(),
            vec![Value::Int64(2), Value::Text("two".into())]
        );
    }
    tx.commit().unwrap();
    assert_eq!(rows_by_id(&db), before);
}

#[test]
fn update_of_a_missing_row_is_not_found_and_inserts_nothing() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    items_with_rows(&db);
    let before = rows_by_id(&db);
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("app", "items").unwrap();
    assert!(matches!(
        table.update(
            &[ValueRef::Int64(3)],
            &[ValueRef::Int64(3), ValueRef::Text("late")]
        ),
        Err(Error::NotFound)
    ));
    assert!(table.get(&[ValueRef::Int64(3)]).unwrap().is_none());
    drop(table);
    tx.commit().unwrap();
    assert_eq!(rows_by_id(&db), before);
}

#[test]
fn single_row_insert_of_an_existing_key_is_duplicate_and_keeps_the_row() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    items_with_rows(&db);
    let before = rows_by_id(&db);
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("app", "items").unwrap();
    assert!(matches!(
        table.insert(&[ValueRef::Int64(1), ValueRef::Text("duplicate")]),
        Err(Error::DuplicateKey)
    ));
    drop(table);
    tx.commit().unwrap();
    assert_eq!(rows_by_id(&db), before);
}

#[test]
fn concurrent_ddl_on_one_table_first_committer_wins() {
    type Stage = fn(&mut RelationalWrite<'static>);
    let cases: [(&str, Stage, Stage); 2] = [
        (
            "add_column then rename",
            |tx| {
                tx.add_column(
                    "app",
                    "items",
                    Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
                )
                .unwrap()
            },
            |tx| tx.rename_table("app", "items", "renamed").unwrap(),
        ),
        (
            "drop then add_column",
            |tx| {
                tx.drop_table("app", "items").unwrap();
            },
            |tx| {
                tx.add_column(
                    "app",
                    "items",
                    Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
                )
                .unwrap()
            },
        ),
    ];
    for (label, first, second) in cases {
        let (tree, wal, start) = files();
        let db = database(&tree, &wal, start);
        setup(&db);
        let mut a = db.begin_write().unwrap();
        let mut b = db.begin_write().unwrap();
        first(&mut a);
        second(&mut b);
        a.commit().unwrap();
        assert!(
            matches!(b.commit(), Err(Error::Storage(DatabaseError::Conflict))),
            "{label}"
        );
        // Only the first committer's schema is visible.
        let now = db.begin_read().unwrap();
        if label.starts_with("add_column") {
            let table = now.open_table("app", "items").unwrap();
            assert_eq!(table.definition().layout().schema_version(), 2, "{label}");
            assert_eq!(column_names(&table), vec!["id", "name", "size"], "{label}");
            assert!(matches!(
                now.open_table("app", "renamed"),
                Err(Error::NotFound)
            ));
        } else {
            assert!(matches!(
                now.open_table("app", "items"),
                Err(Error::NotFound)
            ));
        }
    }
}

fn column_names(table: &ReadTable<'_>) -> Vec<String> {
    table
        .definition()
        .layout()
        .definition()
        .columns()
        .iter()
        .map(|column| column.name().to_owned())
        .collect()
}

#[test]
fn dml_committed_ahead_of_ddl_is_allowed_by_the_documented_order() {
    // docs/SCHEMA_MANAGEMENT.md: "DML ahead of DDL can commit in that order."
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let mut ddl = db.begin_write().unwrap();
    let mut dml = db.begin_write().unwrap();
    dml.open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(2), ValueRef::Text("dml")])
        .unwrap();
    dml.commit().unwrap();
    ddl.add_column(
        "app",
        "items",
        Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    ddl.commit().unwrap();

    let now = db.begin_read().unwrap();
    let table = now.open_table("app", "items").unwrap();
    assert_eq!(table.definition().layout().schema_version(), 2);
    assert_eq!(
        table.get(&[ValueRef::Int64(2)]).unwrap().unwrap(),
        vec![Value::Int64(2), Value::Text("dml".into()), Value::Int16(7)]
    );
}

#[test]
fn stale_upsert_update_and_delete_conflict_with_concurrent_ddl() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let mut upsert = db.begin_write().unwrap();
    let mut update = db.begin_write().unwrap();
    let mut delete = db.begin_write().unwrap();
    upsert
        .open_table("app", "items")
        .unwrap()
        .upsert(&[ValueRef::Int64(1), ValueRef::Text("upserted")])
        .unwrap();
    update
        .open_table("app", "items")
        .unwrap()
        .update(
            &[ValueRef::Int64(1)],
            &[ValueRef::Int64(1), ValueRef::Text("updated")],
        )
        .unwrap();
    assert!(
        delete
            .open_table("app", "items")
            .unwrap()
            .delete(&[ValueRef::Int64(1)])
            .unwrap()
    );
    let mut ddl = db.begin_write().unwrap();
    ddl.add_column(
        "app",
        "items",
        Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    ddl.commit().unwrap();
    for (label, tx) in [("upsert", upsert), ("update", update), ("delete", delete)] {
        assert!(
            matches!(tx.commit(), Err(Error::Storage(DatabaseError::Conflict))),
            "{label}"
        );
    }
    let now = db.begin_read().unwrap();
    assert_eq!(
        now.open_table("app", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .unwrap(),
        vec![Value::Int64(1), Value::Text("old".into()), Value::Int16(7)]
    );
}

#[test]
fn unknown_stored_row_format_is_unsupported_on_read() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    let row_key = {
        let read = db.begin_read().unwrap();
        let table = read.open_table("app", "items").unwrap();
        table
            .prepare_key(&[ValueRef::Int64(1)])
            .unwrap()
            .as_bytes()
            .to_vec()
    };
    db.shutdown().unwrap();
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    tx.put_reserved(&row_key, &[3, 1, 0]).unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("app", "items").unwrap();
    // Row format 3 rows have no format byte: byte 3 is a schema version the table lacks.
    match db.row_format() {
        crate::relational::RowFormat::Current => assert!(matches!(
            table.get(&[ValueRef::Int64(1)]),
            Err(Error::UnsupportedFormat(3))
        )),
        crate::relational::RowFormat::V3 => assert!(matches!(
            table.get(&[ValueRef::Int64(1)]),
            Err(Error::Corrupt(_))
        )),
    }
}

#[test]
fn unknown_table_descriptor_format_is_unsupported_on_open() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    let id = db
        .begin_read()
        .unwrap()
        .open_table("app", "items")
        .unwrap()
        .definition()
        .id()
        .get();
    db.shutdown().unwrap();
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    tx.put_reserved(&catalog::object_key(catalog::TABLE_TAG, id), &[3, 0])
        .unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    assert!(matches!(
        db.begin_read().unwrap().open_table("app", "items"),
        Err(Error::UnsupportedFormat(3))
    ));
}

#[test]
fn wal_identity_mismatch_is_rejected_by_storage_before_the_catalog() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    db.shutdown().unwrap();
    let mut other = start;
    other.identity.database_id = [18; 16];
    // Pinned as observed: the tree and WAL binding check fires before catalog identity.
    let Err(error) = RelationalDatabase::open(&tree.path, &wal.path, 256, other, config) else {
        panic!("mismatched WAL identity opened");
    };
    assert!(matches!(error, Error::Storage(_)));
    assert!(format!("{error:?}").contains("tree and WAL binding mismatch"));
}

#[test]
fn catalog_identity_disagreeing_with_the_wal_reports_corrupt_identity() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let db = database(&tree, &wal, start);
    setup(&db);
    db.shutdown().unwrap();
    // Storage binds to `start`, so only the catalog marker carries the foreign identity.
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    tx.put_reserved(
        catalog::META,
        &catalog::meta(crate::relational::KeyFormat::V1, [18; 16], 5),
    )
    .unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    assert!(matches!(
        RelationalDatabase::open(&tree.path, &wal.path, 256, start, config),
        Err(Error::Corrupt("catalog database identity"))
    ));
}

#[test]
fn open_completing_bootstrap_refuses_a_non_empty_raw_database_and_writes_nothing() {
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    let raw = Database::create(&tree.path, &wal.path, 256, start, config).unwrap();
    let mut tx = raw.begin_write().unwrap();
    tx.put(&[0x10], b"raw value").unwrap();
    tx.commit().unwrap();
    raw.shutdown().unwrap();
    let before = std::fs::read(&tree.path).unwrap();
    let before_wal = std::fs::read(&wal.path).unwrap();

    assert!(matches!(
        RelationalDatabase::open_completing_bootstrap(&tree.path, &wal.path, 256, start, config),
        Err(Error::RawDatabase)
    ));
    assert!(matches!(
        RelationalDatabase::open(&tree.path, &wal.path, 256, start, config),
        Err(Error::RawDatabase)
    ));
    let raw = Database::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = raw.begin_read().unwrap();
    assert_eq!(read.get(&[0x10]).unwrap(), Some(b"raw value".to_vec()));
    drop(read);
    raw.shutdown().unwrap();
    assert_eq!(std::fs::read(&tree.path).unwrap(), before);
    assert_eq!(std::fs::read(&wal.path).unwrap(), before_wal);
}

#[test]
fn open_completing_bootstrap_completes_an_empty_raw_database_as_an_interrupted_create() {
    // An empty raw database is exactly what an interrupted `create` leaves behind, so
    // completing it is intended. Plain `open` still reports it as raw until then.
    let (tree, wal, start) = files();
    let config = TransactionConfig::default();
    Database::create(&tree.path, &wal.path, 256, start, config)
        .unwrap()
        .shutdown()
        .unwrap();
    assert!(matches!(
        RelationalDatabase::open(&tree.path, &wal.path, 256, start, config),
        Err(Error::RawDatabase)
    ));

    let db =
        RelationalDatabase::open_completing_bootstrap(&tree.path, &wal.path, 256, start, config)
            .unwrap();
    assert_eq!(db.begin_read().unwrap().schema("public").unwrap().get(), 1);
    db.shutdown().unwrap();

    // Completing again, with a shutdown in between, is idempotent.
    let db =
        RelationalDatabase::open_completing_bootstrap(&tree.path, &wal.path, 256, start, config)
            .unwrap();
    db.shutdown().unwrap();
    let db = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = db.begin_read().unwrap();
    let mut schemas = Vec::new();
    read.visit_schemas(|name, id| {
        schemas.push((name.to_owned(), id.get()));
        Ok(())
    })
    .unwrap();
    assert_eq!(schemas, vec![("public".into(), 1)]);
    drop(read);
    db.shutdown().unwrap();
}

#[cfg(windows)]
#[test]
fn tls_database_is_destroyed_during_process_exit() {
    use std::{
        cell::RefCell,
        env,
        process::{self, Command},
        thread,
        time::{Duration, Instant},
    };

    const TREE: &str = "PINDB_TEST_TEARDOWN_TREE";
    const WAL: &str = "PINDB_TEST_TEARDOWN_WAL";
    thread_local! {
        static DATABASE: RefCell<Option<RelationalDatabase>> = const { RefCell::new(None) };
    }

    let start = WalStart {
        identity: WalIdentity {
            database_id: [17; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let config = TransactionConfig::default();
    if let (Some(tree), Some(wal)) = (env::var_os(TREE), env::var_os(WAL)) {
        let db = RelationalDatabase::create(tree, wal, 256, start, config).unwrap();
        setup(&db);
        DATABASE.with(|slot| *slot.borrow_mut() = Some(db));
        process::exit(0);
    }

    let (tree, wal, _) = files();
    let mut child = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "relational::integration::tls_database_is_destroyed_during_process_exit",
            "--nocapture",
        ])
        .env(TREE, &tree.path)
        .env(WAL, &wal.path)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("database TLS destructor blocked during process exit");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert!(
        status.success(),
        "database TLS destructor exited with {status}"
    );

    let reopened = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
    let read = reopened.begin_read().unwrap();
    let table = read.open_table("app", "items").unwrap();
    assert_eq!(
        table.get(&[ValueRef::Int64(1)]).unwrap(),
        Some(vec![Value::Int64(1), Value::Text("old".into())])
    );
    drop(read);
    reopened.shutdown().unwrap();
}

#[test]
fn cloned_handles_and_transactions_release_the_database_in_varied_orders() {
    use std::{
        thread,
        time::{Duration, Instant},
    };

    use crate::{file_pages::FilePageError, wal_tree::WalTreeError};

    let config = TransactionConfig::default();
    let mut random = 0x48b2_fcd7_u32;
    for _ in 0..24 {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;

        let (tree, wal, start) = files();
        let db = database(&tree, &wal, start);
        setup(&db);
        let clone = db.clone();
        let old = db.begin_read().unwrap();
        let mut winner = clone.begin_write().unwrap();
        let mut loser = db.begin_write().unwrap();

        winner
            .open_table("app", "items")
            .unwrap()
            .update(
                &[ValueRef::Int64(1)],
                &[ValueRef::Int64(1), ValueRef::Text("durable")],
            )
            .unwrap();
        loser
            .open_table("app", "items")
            .unwrap()
            .update(
                &[ValueRef::Int64(1)],
                &[ValueRef::Int64(1), ValueRef::Text("conflict")],
            )
            .unwrap();
        assert!(matches!(
            db.clone().shutdown(),
            Err(Error::Storage(DatabaseError::InUse))
        ));

        if random & 1 == 0 {
            drop(clone);
            drop(db);
        } else {
            thread::scope(|scope| {
                let checkpoint = scope.spawn(move || clone.checkpoint().unwrap());
                drop(db);
                checkpoint.join().unwrap();
            });
        }

        // Transactions own the database even after every public handle is gone.
        winner.commit().unwrap();
        assert!(matches!(
            loser.commit(),
            Err(Error::Storage(DatabaseError::Conflict))
        ));
        let table = old.open_table("app", "items").unwrap();
        let mut scan = table.scan(Unbounded, Unbounded).unwrap();
        assert_eq!(
            scan.next_row().unwrap().unwrap().get(1).unwrap(),
            ValueRef::Text("old")
        );
        assert!(scan.next_row().unwrap().is_none());
        drop(scan);
        drop(old);

        // Ordinary Drop signals shutdown. Reopen may race the final file release.
        let deadline = Instant::now() + Duration::from_secs(5);
        let reopened = loop {
            match RelationalDatabase::open(&tree.path, &wal.path, 256, start, config) {
                Ok(reopened) => break reopened,
                Err(Error::Storage(DatabaseError::Storage(error)))
                    if matches!(error.as_ref(), WalTreeError::Page(FilePageError::Busy))
                        && Instant::now() < deadline =>
                {
                    thread::yield_now();
                }
                Err(error) => panic!("reopen after drop: {error:?}"),
            }
        };
        if random & 2 != 0 {
            reopened.rotate_wal().unwrap();
        }
        reopened.shutdown().unwrap();

        let reopened = RelationalDatabase::open(&tree.path, &wal.path, 256, start, config).unwrap();
        let read = reopened.begin_read().unwrap();
        assert_eq!(
            read.open_table("app", "items")
                .unwrap()
                .get(&[ValueRef::Int64(1)])
                .unwrap(),
            Some(vec![Value::Int64(1), Value::Text("durable".into())]),
        );
        drop(read);
        reopened.shutdown().unwrap();
    }
}

/// Opens each name through the transaction and through an uncached catalog lookup on the same
/// view. Both must find the same descriptor or both must find nothing.
fn assert_opens_match(tx: &mut RelationalWrite<'_>, names: &[(&str, &str)]) {
    for _ in 0..2 {
        for &(schema, name) in names {
            let format = tx.storage_format_for_test();
            let fresh = super::catalog::table_cached(
                tx.storage(),
                &super::catalog::DescriptorCache::new(format),
                schema,
                name,
            );
            match (tx.open_table(schema, name), fresh) {
                (Ok(open), Ok(fresh)) => {
                    assert_eq!(format!("{:?}", open.definition()), format!("{fresh:?}"));
                }
                (Err(Error::NotFound), Err(Error::NotFound)) => {}
                (open, fresh) => panic!(
                    "{schema}.{name}: opened {:?}, catalog has {:?}",
                    open.map(|table| table.definition().clone()),
                    fresh
                ),
            }
        }
    }
}

#[test]
fn tables_kept_resolved_follow_catalog_changes_and_rollbacks() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    // More names than the transaction keeps, two of them equal in different schemas.
    let names = [
        ("app", "items"),
        ("public", "items"),
        ("app", "moved"),
        ("app", "extra"),
        ("public", "extra"),
        ("public", "missing"),
    ];
    let mut tx = db.begin_write().unwrap();
    assert_opens_match(&mut tx, &names);

    type Change = fn(&mut RelationalWrite<'_>) -> Result<()>;
    let changes: [Change; 6] = [
        |tx| tx.create_table("app", "extra", definition()).map(|_| ()),
        |tx| {
            tx.add_column(
                "app",
                "items",
                Column::new("note", DataType::Text).nullable(),
            )
        },
        |tx| tx.rename_table("app", "items", "moved"),
        // The old name now belongs to a new table.
        |tx| tx.create_table("app", "items", definition()).map(|_| ()),
        |tx| tx.drop_table("public", "items").map(|_| ()),
        |tx| tx.create_table("public", "items", definition()).map(|_| ()),
    ];
    for change in changes {
        // Rolled back, with the changed catalog already resolved inside the savepoint.
        let undone: Result<()> = tx.with_savepoint(|outer| {
            assert_opens_match(outer, &names);
            outer.with_savepoint(|inner| {
                change(inner)?;
                assert_opens_match(inner, &names);
                Ok(())
            })?;
            assert_opens_match(outer, &names);
            Err(Error::LimitExceeded)
        });
        assert!(matches!(undone, Err(Error::LimitExceeded)));
        assert_opens_match(&mut tx, &names);
        // Then kept.
        tx.with_savepoint(change).unwrap();
        assert_opens_match(&mut tx, &names);
    }
    tx.commit().unwrap();
    assert_opens_match(&mut db.begin_write().unwrap(), &names);
}

#[test]
fn a_resolved_table_still_conflicts_with_a_concurrent_schema_change() {
    let (tree, wal, start) = files();
    let db = database(&tree, &wal, start);
    setup(&db);
    let mut writer = db.begin_write().unwrap();
    writer.open_table("app", "items").unwrap();
    let mut ddl = db.begin_write().unwrap();
    ddl.drop_table("app", "items").unwrap();
    ddl.commit().unwrap();
    writer
        .open_table("app", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(2), ValueRef::Text("late")])
        .unwrap();
    assert!(matches!(
        writer.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
}
