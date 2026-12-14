// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::catalog::MAX_VERSIONS_PER_TABLE;
use super::*;
use crate::{
    database::TransactionConfig,
    file_pages::tests::TempFile,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use std::sync::Arc;

fn key_of(layout: &RowLayout, values: &[ValueRef<'_>]) -> PrimaryKey {
    let definition = layout.definition();
    key::encode(
        TableId(7),
        [9; 16],
        definition,
        definition
            .primary_key()
            .iter()
            .map(|&position| Ok(values[position])),
    )
    .unwrap()
}

fn accounts_layout() -> RowLayout {
    RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("owner", DataType::Text),
                Column::new("balance_cents", DataType::Int64),
                Column::new("status", DataType::Int16),
            ],
            vec![0],
        )
        .unwrap(),
    )
}

#[test]
fn type_and_row_contract() {
    let def = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("owner", DataType::Text).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let layout = RowLayout::new(def);
    let values = [ValueRef::Int64(i64::MIN), ValueRef::Text("a\0é")];
    let bytes = layout.encode(&values).unwrap();
    let key = key_of(&layout, &values);
    let view = layout.decode(key.as_bytes(), &bytes).unwrap();
    assert_eq!(view.get(1).unwrap(), ValueRef::Text("a\0é"));
    assert_eq!(view.get(0).unwrap(), ValueRef::Int64(i64::MIN));
    assert!(
        layout
            .decode(key.as_bytes(), &bytes[..bytes.len() - 1])
            .is_err()
    );
    assert!(
        ValueRef::UInt64(u64::MAX)
            .cast_integer(DataType::Int64)
            .is_err()
    );
}

#[test]
fn malformed_rows_and_native_values() {
    use ValueRef::*;
    let kinds = [
        DataType::Int8,
        DataType::Boolean,
        DataType::Int16,
        DataType::Int32,
        DataType::Int64,
        DataType::UInt64,
        DataType::Float32,
        DataType::Float64,
        DataType::Text,
        DataType::Blob,
    ];
    let columns = kinds
        .into_iter()
        .enumerate()
        .map(|(i, kind)| Column::new(format!("c{i}"), kind))
        .collect();
    let layout = RowLayout::new(TableDefinition::new(columns, vec![0]).unwrap());
    let values = [
        Int8(i8::MIN),
        Boolean(true),
        Int16(i16::MIN),
        Int32(i32::MAX),
        Int64(i64::MAX),
        UInt64(u64::MAX),
        Float32(-0.0),
        Float64(f64::INFINITY),
        Text("hé"),
        Blob(b""),
    ];
    let bytes = layout.encode(&values).unwrap();
    let key = key_of(&layout, &values);
    let key = key.as_bytes();
    let row = layout.decode(key, &bytes).unwrap();
    for (index, expected) in values.into_iter().enumerate() {
        assert_eq!(row.get(index).unwrap(), expected);
    }
    assert_eq!(
        row.get(6).unwrap().compare(Float32(0.0)).unwrap(),
        std::cmp::Ordering::Less
    );
    assert_eq!(row.get(9).unwrap(), Blob(b""));
    let mut more = values;
    more[7] = Float64(f64::from_bits(0x7ff8_0000_0000_0010));
    let nan = layout.encode(&more).unwrap();
    let Float64(value) = layout.decode(key, &nan).unwrap().get(7).unwrap() else {
        panic!()
    };
    assert_eq!(value.to_bits(), 0x7ff8_0000_0000_0010);
    assert!(Int64(-1).cast_integer(DataType::UInt64).is_err());
    let mut corrupt = bytes.clone();
    *corrupt.last_mut().unwrap() = 0xff;
    assert!(matches!(
        layout.decode(key, &corrupt).unwrap().get(8),
        Err(Error::Corrupt(_))
    ));
    corrupt[1] = 0;
    assert!(matches!(
        layout.decode(key, &corrupt),
        Err(Error::Corrupt(_))
    ));
    corrupt[0] = 3;
    assert!(matches!(
        layout.decode(key, &corrupt),
        Err(Error::UnsupportedFormat(3))
    ));
    more[9] = Blob(&[0; 2048]);
    assert!(matches!(layout.encode(&more), Err(Error::RowTooLarge)));
    for len in 0..bytes.len() {
        assert!(layout.decode(key, &bytes[..len]).is_err());
    }
    for pos in 0..bytes.len() {
        for bit in 0..8 {
            let mut corrupt = bytes.clone();
            corrupt[pos] ^= 1 << bit;
            if let Ok(row) = layout.decode(key, &corrupt) {
                let _ = row.to_owned();
            }
        }
    }
}

#[test]
fn elided_int64_key_saves_eight_bytes_and_round_trips() {
    let layout = accounts_layout();
    for id in [i64::MIN, -1, 0, i64::MAX] {
        let values = [
            ValueRef::Int64(id),
            ValueRef::Text("account-holder-0"),
            ValueRef::Int64(10_000),
            ValueRef::Int16(1),
        ];
        let bytes = layout.encode(&values).unwrap();
        let legacy = layout.encode_legacy(&values).unwrap();
        assert_eq!(bytes[0], 2);
        assert_eq!(legacy[0], 1);
        assert_eq!(legacy.len(), 39);
        assert_eq!(bytes.len(), 31);
        assert_eq!(bytes.len() + 8, legacy.len());

        let key = key_of(&layout, &values);
        let row = layout.decode(key.as_bytes(), &bytes).unwrap();
        assert_eq!(row.get(0).unwrap(), ValueRef::Int64(id));
        assert_eq!(
            row.to_owned().unwrap(),
            values
                .into_iter()
                .map(ValueRef::to_owned)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn every_fixed_width_key_type_is_elided_and_rebuilt() {
    use ValueRef::*;
    let cases = [
        (DataType::Boolean, vec![Boolean(false), Boolean(true)]),
        (
            DataType::Int8,
            vec![Int8(i8::MIN), Int8(-1), Int8(0), Int8(i8::MAX)],
        ),
        (
            DataType::Int16,
            vec![Int16(i16::MIN), Int16(-1), Int16(0), Int16(i16::MAX)],
        ),
        (
            DataType::Int32,
            vec![Int32(i32::MIN), Int32(-1), Int32(0), Int32(i32::MAX)],
        ),
        (
            DataType::Int64,
            vec![Int64(i64::MIN), Int64(-1), Int64(0), Int64(i64::MAX)],
        ),
        (DataType::UInt64, vec![UInt64(0), UInt64(u64::MAX)]),
    ];
    for (kind, ids) in cases {
        let layout = RowLayout::new(
            TableDefinition::new(
                vec![Column::new("id", kind), Column::new("note", DataType::Text)],
                vec![0],
            )
            .unwrap(),
        );
        for id in ids {
            let values = [id, Text("n")];
            let bytes = layout.encode(&values).unwrap();
            assert_eq!(bytes[0], 2, "{kind:?}");
            let key = key_of(&layout, &values);
            let row = layout.decode(key.as_bytes(), &bytes).unwrap();
            assert_eq!(row.get(0).unwrap(), id, "{kind:?}");
            assert_eq!(row.get(1).unwrap(), Text("n"));
        }
    }
}

#[test]
fn composite_key_elides_only_the_fixed_prefix() {
    let layout = RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("a", DataType::Int32),
                Column::new("b", DataType::Text),
                Column::new("c", DataType::Int64),
                Column::new("note", DataType::Text).nullable(),
            ],
            vec![0, 1, 2],
        )
        .unwrap(),
    );
    let values = [
        ValueRef::Int32(-7),
        ValueRef::Text("key"),
        ValueRef::Int64(42),
        ValueRef::Text("kept"),
    ];
    let bytes = layout.encode(&values).unwrap();
    let legacy = layout.encode_legacy(&values).unwrap();
    assert_eq!(bytes[0], 2);
    assert_eq!(bytes.len() + 4, legacy.len());
    let key = key_of(&layout, &values);
    let row = layout.decode(key.as_bytes(), &bytes).unwrap();
    assert_eq!(
        row.to_owned().unwrap(),
        values
            .into_iter()
            .map(ValueRef::to_owned)
            .collect::<Vec<_>>()
    );
    let legacy_row = layout.decode(&[], &legacy).unwrap();
    assert_eq!(legacy_row.to_owned().unwrap(), row.to_owned().unwrap());
}

#[test]
fn layouts_without_eligible_columns_emit_legacy_bytes() {
    let layout = RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("label", DataType::Text),
                Column::new("id", DataType::Int64),
            ],
            vec![0],
        )
        .unwrap(),
    );
    let values = [ValueRef::Text("first"), ValueRef::Int64(-3)];
    let bytes = layout.encode(&values).unwrap();
    assert_eq!(bytes[0], 1);
    assert_eq!(bytes, layout.encode_legacy(&values).unwrap());
    let key = key_of(&layout, &values);
    let row = layout.decode(key.as_bytes(), &bytes).unwrap();
    assert_eq!(row.get(1).unwrap(), ValueRef::Int64(-3));
    assert_eq!(row.get(0).unwrap(), ValueRef::Text("first"));

    let text_key = RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("name", DataType::Text),
                Column::new("id", DataType::Int64),
            ],
            vec![0, 1],
        )
        .unwrap(),
    );
    let values = [ValueRef::Text("a"), ValueRef::Int64(5)];
    assert_eq!(text_key.encode(&values).unwrap()[0], 1);
}

#[test]
fn hand_built_format_one_row_decodes_with_eligible_layout() {
    let layout = accounts_layout();
    let mut bytes = vec![1, 1, 0];
    bytes.extend(5_i64.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(10_000_i64.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(b"account-holder-0");
    let values = [
        ValueRef::Int64(5),
        ValueRef::Text("account-holder-0"),
        ValueRef::Int64(10_000),
        ValueRef::Int16(1),
    ];
    let key = key_of(&layout, &values);
    let row = layout.decode(key.as_bytes(), &bytes).unwrap();
    assert_eq!(row.get(0).unwrap(), ValueRef::Int64(5));
    assert_eq!(row.get(1).unwrap(), ValueRef::Text("account-holder-0"));
    assert_eq!(row.get(2).unwrap(), ValueRef::Int64(10_000));
    assert_eq!(row.get(3).unwrap(), ValueRef::Int16(1));
    // Format 1 rows carry the key column and ignore the supplied key.
    assert!(layout.decode(&[], &bytes).is_ok());
    let legacy = layout.encode_legacy(&values).unwrap();
    assert_eq!(legacy, bytes);
}

#[test]
fn unknown_row_format_bytes_are_unsupported_for_every_layout() {
    let elided = accounts_layout();
    let plain = RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("label", DataType::Text),
                Column::new("id", DataType::Int64),
            ],
            vec![0],
        )
        .unwrap(),
    );
    let cases = [
        (
            &elided,
            vec![
                ValueRef::Int64(5),
                ValueRef::Text("account-holder-0"),
                ValueRef::Int64(10_000),
                ValueRef::Int16(1),
            ],
        ),
        (&plain, vec![ValueRef::Text("first"), ValueRef::Int64(-3)]),
    ];
    for (layout, values) in cases {
        let key = key_of(layout, &values);
        let valid = layout.encode(&values).unwrap();
        assert!(layout.decode(key.as_bytes(), &valid).is_ok());
        for format in [0_u8, 3, 255] {
            let mut bytes = valid.clone();
            bytes[0] = format;
            assert!(
                matches!(
                    layout.decode(key.as_bytes(), &bytes),
                    Err(Error::UnsupportedFormat(found)) if found == u16::from(format)
                ),
                "format {format}"
            );
        }
        assert!(matches!(
            layout.decode(key.as_bytes(), &[]),
            Err(Error::Corrupt(_))
        ));
    }
    // Format 2 (elided key) is unknown to a layout with no elidable key column.
    let mut bytes = plain
        .encode(&[ValueRef::Text("first"), ValueRef::Int64(-3)])
        .unwrap();
    bytes[0] = 2;
    let key = key_of(&plain, &[ValueRef::Text("first"), ValueRef::Int64(-3)]);
    assert!(matches!(
        plain.decode(key.as_bytes(), &bytes),
        Err(Error::UnsupportedFormat(2))
    ));
}

#[test]
fn unknown_table_descriptor_format_is_unsupported() {
    let table = Table {
        id: TableId(2),
        schema: SchemaId(1),
        name: "items".into(),
        layout: RowLayout::new(items_definition()),
    };
    let valid = catalog::encode_table(&table).unwrap();
    assert!(catalog::decode_table(&valid).is_ok());
    for format in [0_u8, 2, 255] {
        let mut bytes = valid.clone();
        bytes[0] = format;
        assert!(
            matches!(
                catalog::decode_table(&bytes),
                Err(Error::UnsupportedFormat(found)) if found == u16::from(format)
            ),
            "format {format}"
        );
    }
}

#[test]
fn packed_row_rejects_short_keys_and_null_elided_columns() {
    let layout = accounts_layout();
    let values = [
        ValueRef::Int64(-2),
        ValueRef::Text("owner"),
        ValueRef::Int64(1),
        ValueRef::Int16(0),
    ];
    let bytes = layout.encode(&values).unwrap();
    let key = key_of(&layout, &values);
    let key = key.as_bytes();
    assert!(matches!(
        layout.decode(&key[..16], &bytes),
        Err(Error::Corrupt("short row key"))
    ));
    assert!(layout.decode(&key[..17], &bytes).is_ok());
    let mut null_id = bytes.clone();
    null_id[2] |= 1;
    assert!(matches!(
        layout.decode(key, &null_id),
        Err(Error::Corrupt(_))
    ));
    for len in 0..bytes.len() {
        assert!(layout.decode(key, &bytes[..len]).is_err());
    }
    for pos in 0..bytes.len() {
        for bit in 0..8 {
            let mut corrupt = bytes.clone();
            corrupt[pos] ^= 1 << bit;
            if let Ok(row) = layout.decode(key, &corrupt) {
                let _ = row.to_owned();
            }
        }
    }
}

#[test]
fn packed_boolean_key_rejects_invalid_key_byte() {
    let layout = RowLayout::new(
        TableDefinition::new(
            vec![
                Column::new("flag", DataType::Boolean),
                Column::new("note", DataType::Text),
            ],
            vec![0],
        )
        .unwrap(),
    );
    let values = [ValueRef::Boolean(true), ValueRef::Text("x")];
    let bytes = layout.encode(&values).unwrap();
    let key = key_of(&layout, &values);
    let mut raw = key.as_bytes().to_vec();
    assert_eq!(
        layout.decode(&raw, &bytes).unwrap().get(0).unwrap(),
        ValueRef::Boolean(true)
    );
    *raw.last_mut().unwrap() = 2;
    assert!(matches!(
        layout.decode(&raw, &bytes).unwrap().get(0),
        Err(Error::Corrupt(_))
    ));
}

#[test]
fn packed_rows_follow_schema_evolution() {
    let two = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("owner", DataType::Text),
        ],
        vec![0],
    )
    .unwrap();
    let three = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("owner", DataType::Text),
            Column::new("note", DataType::Text).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let old = RowLayout::new(two);
    let values = [ValueRef::Int64(1), ValueRef::Text("a")];
    let old_bytes = old.encode(&values).unwrap();
    let evolved = RowLayout::with_versions(three, vec![2, 3]);
    let key = key_of(
        &evolved,
        &[ValueRef::Int64(1), ValueRef::Text("a"), ValueRef::Null],
    );
    let row = evolved.decode(key.as_bytes(), &old_bytes).unwrap();
    assert_eq!(row.stored_schema_version(), 1);
    assert_eq!(row.get(0).unwrap(), ValueRef::Int64(1));
    assert_eq!(row.get(1).unwrap(), ValueRef::Text("a"));
    assert_eq!(row.get(2).unwrap(), ValueRef::Null);

    let new_values = [
        ValueRef::Int64(2),
        ValueRef::Text("b"),
        ValueRef::Text("late"),
    ];
    let new_bytes = evolved.encode(&new_values).unwrap();
    let key = key_of(&evolved, &new_values);
    let row = evolved.decode(key.as_bytes(), &new_bytes).unwrap();
    assert_eq!(row.stored_schema_version(), 2);
    assert_eq!(row.get(2).unwrap(), ValueRef::Text("late"));
}

fn catalog_files() -> (TempFile, TempFile, WalStart) {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    (
        tree,
        wal,
        WalStart {
            identity: WalIdentity {
                database_id: [23; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        },
    )
}

fn catalog_database(tree: &TempFile, wal: &TempFile, start: WalStart) -> RelationalDatabase {
    RelationalDatabase::create(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap()
}

fn items_definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
        ],
        vec![0],
    )
    .unwrap()
}

fn create_items(db: &RelationalDatabase) {
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "items", items_definition())
        .unwrap();
    tx.open_table("public", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Text("old")])
        .unwrap();
    tx.commit().unwrap();
}

fn column_count(table: &ReadTable<'_>) -> usize {
    table.definition().layout().definition().columns().len()
}

#[test]
fn descriptors_are_shared_within_and_across_unchanged_snapshots() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let first = db.begin_read().unwrap();
    let a = first.open_table("public", "items").unwrap();
    let b = first.open_table("public", "items").unwrap();
    assert!(Arc::ptr_eq(a.descriptor(), b.descriptor()));
    let second = db.begin_read().unwrap();
    let c = second.open_table("public", "items").unwrap();
    assert!(Arc::ptr_eq(a.descriptor(), c.descriptor()));
}

#[test]
fn historical_snapshots_keep_their_own_descriptor() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let before = db.begin_read().unwrap();
    let old_handle = before.open_table("public", "items").unwrap();
    assert_eq!(column_count(&old_handle), 2);

    let mut ddl = db.begin_write().unwrap();
    ddl.add_column(
        "public",
        "items",
        Column::new("size", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    ddl.commit().unwrap();
    db.checkpoint().unwrap();

    let after = db.begin_read().unwrap();
    let new_handle = after.open_table("public", "items").unwrap();
    assert_eq!(column_count(&new_handle), 3);
    assert_eq!(new_handle.definition().layout().schema_version(), 2);
    assert_eq!(
        new_handle.get(&[ValueRef::Int64(1)]).unwrap().unwrap(),
        vec![Value::Int64(1), Value::Text("old".into()), Value::Int16(7)]
    );
    assert!(!Arc::ptr_eq(
        old_handle.descriptor(),
        new_handle.descriptor()
    ));

    // The pre-commit snapshot still resolves its own schema, even when opened after the commit.
    let late = before.open_table("public", "items").unwrap();
    assert_eq!(column_count(&late), 2);
    assert_eq!(late.definition().layout().schema_version(), 1);
    assert_eq!(
        late.get(&[ValueRef::Int64(1)]).unwrap().unwrap(),
        vec![Value::Int64(1), Value::Text("old".into())]
    );
    let again = before.open_table("public", "items").unwrap();
    assert_eq!(column_count(&again), 2);
    assert!(Arc::ptr_eq(old_handle.descriptor(), again.descriptor()));
    assert!(Arc::ptr_eq(late.descriptor(), again.descriptor()));
}

#[test]
fn recreated_table_gets_a_new_descriptor_and_old_snapshots_keep_theirs() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let old = db.begin_read().unwrap();
    let old_handle = old.open_table("public", "items").unwrap();
    let old_id = old_handle.definition().id();

    let mut ddl = db.begin_write().unwrap();
    ddl.drop_table("public", "items").unwrap();
    ddl.create_table("public", "items", items_definition())
        .unwrap();
    ddl.commit().unwrap();
    db.checkpoint().unwrap();

    let now = db.begin_read().unwrap();
    let new_handle = now.open_table("public", "items").unwrap();
    assert_ne!(new_handle.definition().id(), old_id);
    assert!(!Arc::ptr_eq(
        old_handle.descriptor(),
        new_handle.descriptor()
    ));
    assert!(new_handle.get(&[ValueRef::Int64(1)]).unwrap().is_none());

    let reopened = old.open_table("public", "items").unwrap();
    assert_eq!(reopened.definition().id(), old_id);
    assert!(Arc::ptr_eq(reopened.descriptor(), old_handle.descriptor()));
    assert!(old_handle.get(&[ValueRef::Int64(1)]).unwrap().is_some());
}

#[test]
fn descriptor_versions_per_table_are_bounded() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let id = {
        let read = db.begin_read().unwrap();
        read.open_table("public", "items")
            .unwrap()
            .definition()
            .id()
            .get()
    };
    let rounds = MAX_VERSIONS_PER_TABLE + 3;
    for round in 0..rounds {
        let mut ddl = db.begin_write().unwrap();
        ddl.add_column(
            "public",
            "items",
            Column::new(format!("extra{round}"), DataType::Int16)
                .with_default(Value::Int16(round as i16)),
        )
        .unwrap();
        ddl.commit().unwrap();
        db.checkpoint().unwrap();
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "items").unwrap();
        assert_eq!(column_count(&table), 3 + round);
        assert!(db.descriptor_cache().versions(id) <= MAX_VERSIONS_PER_TABLE);
    }
    assert_eq!(db.descriptor_cache().versions(id), MAX_VERSIONS_PER_TABLE);
}

#[test]
fn descriptor_cache_total_is_bounded_and_poisoning_is_a_miss() {
    let table = Arc::new(Table {
        id: TableId(2),
        schema: SchemaId(1),
        name: "items".into(),
        layout: RowLayout::new(items_definition()),
    });
    let cache = catalog::DescriptorCache::new();
    for id in 2..2 + catalog::MAX_CACHED_DESCRIPTORS as u64 {
        cache.insert_for_test(id, &id.to_le_bytes(), Arc::clone(&table));
    }
    assert_eq!(cache.len(), catalog::MAX_CACHED_DESCRIPTORS);
    cache.insert_for_test(u64::MAX, b"overflow", Arc::clone(&table));
    assert_eq!(cache.len(), 1);

    cache.poison_for_test();
    cache.insert_for_test(9, b"poisoned", Arc::clone(&table));
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.versions(9), 0);
}

#[test]
fn poisoned_database_cache_falls_back_to_decoding() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let read = db.begin_read().unwrap();
    let first = read.open_table("public", "items").unwrap();
    db.descriptor_cache().poison_for_test();
    let again = read.open_table("public", "items").unwrap();
    assert_eq!(again.definition().name(), "items");
    assert_eq!(column_count(&again), 2);
    assert!(!Arc::ptr_eq(first.descriptor(), again.descriptor()));
    assert_eq!(
        again.get(&[ValueRef::Int64(1)]).unwrap().unwrap(),
        vec![Value::Int64(1), Value::Text("old".into())]
    );
}

#[test]
fn cached_descriptor_with_different_bytes_is_never_returned() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let read = db.begin_read().unwrap();
    let real = read.open_table("public", "items").unwrap();
    let id = real.definition().id().get();
    let impostor = Table {
        id: TableId(id),
        schema: SchemaId(1),
        name: "impostor".into(),
        layout: RowLayout::new(
            TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap(),
        ),
    };
    db.descriptor_cache()
        .insert_for_test(id, b"not the stored record", Arc::new(impostor));

    let reopened = read.open_table("public", "items").unwrap();
    assert_eq!(reopened.definition().name(), "items");
    assert_eq!(column_count(&reopened), 2);
    assert!(Arc::ptr_eq(reopened.descriptor(), real.descriptor()));
}

#[test]
fn write_ddl_edits_an_owned_copy_of_a_shared_descriptor() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let read = db.begin_read().unwrap();
    let shared = read.open_table("public", "items").unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.rename_table("public", "items", "renamed").unwrap();
    tx.commit().unwrap();
    db.checkpoint().unwrap();
    assert_eq!(shared.definition().name(), "items");
    let now = db.begin_read().unwrap();
    let renamed = now.open_table("public", "renamed").unwrap();
    assert_eq!(renamed.definition().name(), "renamed");
    assert_eq!(renamed.definition().id(), shared.definition().id());
}
