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
use std::{cmp::Ordering, ops::Bound, sync::Arc};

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
        indexes: Vec::new(),
        constraints: Default::default(),
        layout: RowLayout::new(items_definition()),
    };
    let valid = catalog::encode_table(&table).unwrap();
    assert!(catalog::decode_table(&valid, KeyFormat::V1).is_ok());
    for format in [0_u8, 3, 255] {
        let mut bytes = valid.clone();
        bytes[0] = format;
        assert!(
            matches!(
                catalog::decode_table(&bytes, KeyFormat::V1),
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
        indexes: Vec::new(),
        constraints: Default::default(),
        layout: RowLayout::new(items_definition()),
    });
    let cache = catalog::DescriptorCache::new(KeyFormat::V1);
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
    super::database::forget_recent_tables();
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
        indexes: Vec::new(),
        constraints: Default::default(),
        layout: RowLayout::new(
            TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap(),
        ),
    };
    db.descriptor_cache()
        .insert_for_test(id, b"not the stored record", Arc::new(impostor));
    super::database::forget_recent_tables();

    let reopened = read.open_table("public", "items").unwrap();
    assert_eq!(reopened.definition().name(), "items");
    assert_eq!(column_count(&reopened), 2);
    assert!(Arc::ptr_eq(reopened.descriptor(), real.descriptor()));
}

#[test]
fn a_recent_table_is_never_used_across_a_catalog_change() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let old = db.begin_read().unwrap();
    assert_eq!(column_count(&old.open_table("public", "items").unwrap()), 2);
    let mut ddl = db.begin_write().unwrap();
    ddl.add_column(
        "public",
        "items",
        Column::new("extra", DataType::Int16).with_default(Value::Int16(7)),
    )
    .unwrap();
    ddl.commit().unwrap();
    let new = db.begin_read().unwrap();
    assert_eq!(column_count(&new.open_table("public", "items").unwrap()), 3);
    // The same thread, back on the snapshot from before the change, and forward again.
    assert_eq!(column_count(&old.open_table("public", "items").unwrap()), 2);
    assert_eq!(column_count(&new.open_table("public", "items").unwrap()), 3);
    // A commit that touches no catalog key keeps the remembered descriptor usable.
    let mut write = db.begin_write().unwrap();
    write
        .open_table("public", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(99), ValueRef::Text("x"), ValueRef::Int16(7)])
        .unwrap();
    write.commit().unwrap();
    let later = db.begin_read().unwrap();
    let first = later.open_table("public", "items").unwrap();
    let again = db.begin_read().unwrap();
    let second = again.open_table("public", "items").unwrap();
    assert!(Arc::ptr_eq(first.descriptor(), second.descriptor()));
    // A renamed table is not found under its old name.
    let mut rename = db.begin_write().unwrap();
    rename.rename_table("public", "items", "renamed").unwrap();
    rename.commit().unwrap();
    assert!(
        db.begin_read()
            .unwrap()
            .open_table("public", "items")
            .is_err()
    );
}

#[test]
fn a_write_never_reuses_a_recent_table_across_a_catalog_change() {
    fn columns(tx: &mut crate::relational::RelationalWrite<'_>) -> usize {
        let table = tx.open_table("public", "items").unwrap();
        table.definition().layout().definition().columns().len()
    }
    let extra = |name: &str| Column::new(name, DataType::Int16).with_default(Value::Int16(7));
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let mut first = db.begin_write().unwrap();
    assert_eq!(columns(&mut first), 2);
    first.commit().unwrap();
    // A write that began before the change keeps its snapshot's descriptor.
    let mut old = db.begin_write().unwrap();
    let mut ddl = db.begin_write().unwrap();
    ddl.add_column("public", "items", extra("a")).unwrap();
    ddl.commit().unwrap();
    let mut new = db.begin_write().unwrap();
    assert_eq!(columns(&mut new), 3);
    assert_eq!(columns(&mut old), 2);
    drop(old);
    new.commit().unwrap();
    // Two writes with no catalog commit between them share the descriptor.
    let mut a = db.begin_write().unwrap();
    let shared = Arc::clone(a.open_table("public", "items").unwrap().descriptor());
    a.commit().unwrap();
    let mut b = db.begin_write().unwrap();
    assert!(Arc::ptr_eq(
        b.open_table("public", "items").unwrap().descriptor(),
        &shared
    ));
    // Its own catalog write is seen at once.
    b.add_column("public", "items", extra("b")).unwrap();
    assert_eq!(columns(&mut b), 4);
    b.commit().unwrap();
    let mut c = db.begin_write().unwrap();
    assert_eq!(columns(&mut c), 4);
    c.rename_table("public", "items", "renamed").unwrap();
    c.commit().unwrap();
    assert!(
        db.begin_write()
            .unwrap()
            .open_table("public", "items")
            .is_err()
    );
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

fn int(value: i64) -> Value {
    Value::Int64(value)
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn int32(value: i32) -> Value {
    Value::Int32(value)
}

/// Primary key (id INT64, label TEXT) with a payload column.
fn pairs_definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("a", DataType::Int64),
            Column::new("b", DataType::Text),
            Column::new("note", DataType::Int32),
        ],
        vec![0, 1],
    )
    .unwrap()
}

/// Primary key (a TEXT, b INT32, c INT64) with a payload column.
fn triples_definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("a", DataType::Text),
            Column::new("b", DataType::Int32),
            Column::new("c", DataType::Int64),
            Column::new("note", DataType::Int32),
        ],
        vec![0, 1, 2],
    )
    .unwrap()
}

fn pairs_rows() -> Vec<Vec<Value>> {
    let a_values = [i64::MAX, 3, 2, 1, -1, i64::MIN];
    let b_values = ["n\0", "m", "b", "abc", "ab\0", "ab", "a", ""];
    let mut rows = Vec::new();
    for (i, a) in a_values.into_iter().enumerate() {
        for (j, b) in b_values.into_iter().enumerate() {
            // Leave gaps so adjacent groups interleave with missing keys.
            if (i + j) % 4 == 3 {
                continue;
            }
            let note = i32::try_from(i * 10 + j).unwrap();
            rows.push(vec![int(a), text(b), int32(note)]);
        }
    }
    rows
}

fn triples_rows() -> Vec<Vec<Value>> {
    let a_values = ["b", "ab\0", "ab", "abc", "a\0", "a", ""];
    let b_values = [i32::MAX, 0, i32::MIN, 1];
    let c_values = [i64::MIN, i64::MAX, -1, 0];
    let mut rows = Vec::new();
    for (i, a) in a_values.into_iter().enumerate() {
        for (j, b) in b_values.into_iter().enumerate() {
            for (k, c) in c_values.into_iter().enumerate() {
                if (i + j + k) % 2 == 1 {
                    continue;
                }
                let note = i32::try_from(i * 100 + j * 10 + k).unwrap();
                rows.push(vec![text(a), int32(b), int(c), int32(note)]);
            }
        }
    }
    rows
}

fn create_with_rows(
    db: &RelationalDatabase,
    name: &str,
    definition: TableDefinition,
    rows: &[Vec<Value>],
) {
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", name, definition).unwrap();
    {
        let mut table = tx.open_table("public", name).unwrap();
        // Insert out of key order so the scan order comes from the key, not insertion.
        for row in rows.iter().rev() {
            let refs: Vec<ValueRef<'_>> = row.iter().map(Value::as_ref).collect();
            table.insert(&refs).unwrap();
        }
    }
    tx.commit().unwrap();
}

fn refs(bound: &Bound<Vec<Value>>) -> Bound<Vec<ValueRef<'_>>> {
    bound
        .as_ref()
        .map(|values| values.iter().map(Value::as_ref).collect())
}

fn slice<'a, 'b>(bound: &'b Bound<Vec<ValueRef<'a>>>) -> Bound<&'b [ValueRef<'a>]> {
    bound.as_ref().map(Vec::as_slice)
}

fn scan_rows(
    table: &ReadTable<'_>,
    lower: &Bound<Vec<Value>>,
    upper: &Bound<Vec<Value>>,
) -> Vec<Vec<Value>> {
    let (lower, upper) = (refs(lower), refs(upper));
    let mut cursor = table.scan(slice(&lower), slice(&upper)).unwrap();
    let mut rows = Vec::new();
    while let Some(row) = cursor.next_row().unwrap() {
        rows.push(row.to_owned().unwrap());
    }
    rows
}

fn range_rows(
    table: &WriteTable<'_>,
    lower: &Bound<Vec<Value>>,
    upper: &Bound<Vec<Value>>,
    limit: usize,
) -> Vec<Vec<Value>> {
    let (lower, upper) = (refs(lower), refs(upper));
    table.range(slice(&lower), slice(&upper), limit).unwrap()
}

fn cmp_values(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::Int32(a), Value::Int32(b)) => a.cmp(b),
        (Value::Int64(a), Value::Int64(b)) => a.cmp(b),
        (Value::Text(a), Value::Text(b)) => a.as_bytes().cmp(b.as_bytes()),
        _ => panic!("unexpected key component pair {left:?} {right:?}"),
    }
}

/// Compares a row with a bound tuple over the bound's length only.
fn cmp_prefix(row: &[Value], bound: &[Value]) -> Ordering {
    row.iter()
        .zip(bound)
        .map(|(a, b)| cmp_values(a, b))
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// Brute-force oracle: every row whose key lies inside the bounds, in key order.
fn oracle(
    rows: &[Vec<Value>],
    lower: &Bound<Vec<Value>>,
    upper: &Bound<Vec<Value>>,
) -> Vec<Vec<Value>> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| cmp_prefix(a, b));
    sorted.retain(|row| {
        let above = match lower {
            Bound::Unbounded => true,
            Bound::Included(bound) | Bound::Excluded(bound) if bound.is_empty() => true,
            Bound::Included(bound) => cmp_prefix(row, bound) != Ordering::Less,
            Bound::Excluded(bound) => cmp_prefix(row, bound) == Ordering::Greater,
        };
        let below = match upper {
            Bound::Unbounded => true,
            Bound::Included(bound) | Bound::Excluded(bound) if bound.is_empty() => true,
            Bound::Included(bound) => cmp_prefix(row, bound) != Ordering::Greater,
            Bound::Excluded(bound) => cmp_prefix(row, bound) == Ordering::Less,
        };
        above && below
    });
    sorted
}

fn assert_scan(
    table: &ReadTable<'_>,
    rows: &[Vec<Value>],
    lower: Bound<Vec<Value>>,
    upper: Bound<Vec<Value>>,
) {
    let expected = oracle(rows, &lower, &upper);
    let actual = scan_rows(table, &lower, &upper);
    assert_eq!(actual, expected, "lower {lower:?} upper {upper:?}");
}

fn scan_error(table: &ReadTable<'_>, lower: &[ValueRef<'_>], upper: &[ValueRef<'_>]) -> Error {
    match table.scan(Bound::Included(lower), Bound::Included(upper)) {
        Err(error) => error,
        Ok(_) => panic!("scan accepted invalid bounds"),
    }
}

#[test]
fn successor_handles_trailing_ff_and_the_namespace_floor() {
    let id = TableId(7);
    let with = |tail: &[u8]| {
        let mut bytes = key::prefix(KeyFormat::V1, id);
        bytes.extend_from_slice(tail);
        bytes
    };
    assert_eq!(
        key::successor(
            with(&[0x61, 0x00, 0x00]),
            crate::relational::key::NAMESPACE_LEN
        ),
        Some(with(&[0x61, 0x00, 0x01]))
    );
    assert_eq!(
        key::successor(
            with(&[0x80, 0xff, 0xff]),
            crate::relational::key::NAMESPACE_LEN
        ),
        Some(with(&[0x81]))
    );
    assert_eq!(
        key::successor(with(&[0xff, 0xff]), crate::relational::key::NAMESPACE_LEN),
        None
    );
    assert_eq!(
        key::successor(with(&[0xff]), crate::relational::key::NAMESPACE_LEN),
        None
    );
    assert_eq!(
        key::successor(
            key::prefix(KeyFormat::V1, id),
            crate::relational::key::NAMESPACE_LEN
        ),
        None
    );
    assert_eq!(
        key::fence(KeyFormat::V1, id),
        key::prefix(KeyFormat::V1, TableId(8))
    );
}

#[test]
fn prefix_scans_match_brute_force_on_int_text_keys() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    let rows = pairs_rows();
    create_with_rows(&db, "pairs", pairs_definition(), &rows);
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "pairs").unwrap();

    use Bound::{Excluded as Exc, Included as Inc, Unbounded as Unb};
    let cases = [
        // Prefix equality on the leading column.
        (Inc(vec![int(2)]), Inc(vec![int(2)])),
        (Inc(vec![int(-1)]), Inc(vec![int(-1)])),
        // Exclusive lower prefix skips the whole group.
        (Exc(vec![int(2)]), Unb),
        (Exc(vec![int(2)]), Exc(vec![int(3)])),
        // Inclusive upper prefix includes the whole group.
        (Unb, Inc(vec![int(3)])),
        (Unb, Exc(vec![int(3)])),
        (Exc(vec![int(1)]), Inc(vec![int(2)])),
        // Mixed-length bounds.
        (Inc(vec![int(2)]), Inc(vec![int(3), text("m")])),
        (Inc(vec![int(2)]), Exc(vec![int(3), text("m")])),
        (Exc(vec![int(2)]), Exc(vec![int(3), text("m")])),
        (Exc(vec![int(2), text("ab")]), Inc(vec![int(2)])),
        // Full-key bounds keep their exact semantics.
        (Inc(vec![int(2), text("ab")]), Inc(vec![int(2), text("ab")])),
        (
            Exc(vec![int(2), text("ab")]),
            Inc(vec![int(2), text("ab\0")]),
        ),
        (
            Inc(vec![int(2), text("ab")]),
            Exc(vec![int(2), text("ab\0")]),
        ),
        (Inc(vec![int(1), text("a")]), Exc(vec![int(2), text("ab")])),
        // Text prefixes that share bytes with each other do not leak into one another.
        (Inc(vec![int(1), text("")]), Inc(vec![int(1), text("")])),
        // Empty tuples are unbounded on their side.
        (Inc(vec![]), Inc(vec![])),
        (Exc(vec![]), Exc(vec![])),
        (Exc(vec![]), Inc(vec![int(0)])),
        // i64 boundaries, where the successor of a prefix leaves the value space.
        (Inc(vec![int(i64::MIN)]), Inc(vec![int(i64::MIN)])),
        (Exc(vec![int(i64::MIN)]), Unb),
        (Unb, Exc(vec![int(i64::MIN)])),
        (Unb, Inc(vec![int(i64::MAX)])),
        (Inc(vec![int(i64::MAX)]), Inc(vec![int(i64::MAX)])),
        (Exc(vec![int(i64::MAX)]), Unb),
        (Exc(vec![int(i64::MAX)]), Inc(vec![int(i64::MAX)])),
        (Exc(vec![int(i64::MIN)]), Exc(vec![int(i64::MAX)])),
    ];
    for (lower, upper) in cases {
        assert_scan(&table, &rows, lower, upper);
    }

    let prefix = [ValueRef::Int64(2)];
    let mut cursor = table.scan_prefix(&prefix).unwrap();
    let mut scanned = Vec::new();
    while let Some(row) = cursor.next_row().unwrap() {
        scanned.push(row.to_owned().unwrap());
    }
    assert_eq!(
        scanned,
        oracle(&rows, &Inc(vec![int(2)]), &Inc(vec![int(2)]))
    );
    assert!(scanned.iter().all(|row| row[0] == int(2)));
    assert_eq!(scanned.len(), 6);
}

#[test]
fn prefix_scans_distinguish_text_values_sharing_bytes() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    let rows = triples_rows();
    create_with_rows(&db, "triples", triples_definition(), &rows);
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "triples").unwrap();

    use Bound::{Excluded as Exc, Included as Inc, Unbounded as Unb};
    let cases = [
        // "ab" must not match "ab\0" or "abc" even though their bytes share a prefix.
        (Inc(vec![text("ab")]), Inc(vec![text("ab")])),
        (Inc(vec![text("ab\0")]), Inc(vec![text("ab\0")])),
        (Inc(vec![text("a")]), Inc(vec![text("a")])),
        (Inc(vec![text("a\0")]), Inc(vec![text("a\0")])),
        (Inc(vec![text("")]), Inc(vec![text("")])),
        (Exc(vec![text("ab")]), Unb),
        (Unb, Exc(vec![text("ab")])),
        (Exc(vec![text("a")]), Exc(vec![text("abc")])),
        (Inc(vec![text("ab")]), Inc(vec![text("ab\0")])),
        // Mixed-length prefixes over the Text-Int32-Int64 key.
        (
            Inc(vec![text("ab"), int32(0)]),
            Inc(vec![text("ab"), int32(0)]),
        ),
        (
            Exc(vec![text("ab"), int32(0)]),
            Exc(vec![text("ab"), int32(0)]),
        ),
        (Inc(vec![text("ab")]), Inc(vec![text("ab"), int32(0)])),
        (
            Exc(vec![text("ab"), int32(0)]),
            Inc(vec![text("ab"), int32(1)]),
        ),
        (
            Inc(vec![text("ab"), int32(0)]),
            Exc(vec![text("ab"), int32(1)]),
        ),
        // Int32 and Int64 boundaries inside a text group.
        (
            Inc(vec![text("ab"), int32(i32::MAX)]),
            Inc(vec![text("ab"), int32(i32::MAX)]),
        ),
        (Exc(vec![text("ab"), int32(i32::MAX)]), Unb),
        (Unb, Inc(vec![text("ab"), int32(i32::MIN)])),
        (
            Inc(vec![text("ab"), int32(0), int(i64::MIN)]),
            Inc(vec![text("ab"), int32(0), int(i64::MIN)]),
        ),
        (
            Exc(vec![text("ab"), int32(0), int(i64::MAX)]),
            Inc(vec![text("ab"), int32(1)]),
        ),
        (
            Inc(vec![text("a"), int32(i32::MAX), int(i64::MAX)]),
            Exc(vec![text("ab")]),
        ),
    ];
    for (lower, upper) in cases {
        assert_scan(&table, &rows, lower, upper);
    }
}

#[test]
fn prefix_bounds_reject_invalid_tuples() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_with_rows(&db, "pairs", pairs_definition(), &pairs_rows());
    create_with_rows(&db, "triples", triples_definition(), &triples_rows());
    let read = db.begin_read().unwrap();
    let pairs = read.open_table("public", "pairs").unwrap();
    let triples = read.open_table("public", "triples").unwrap();

    let too_many = [ValueRef::Int64(1), ValueRef::Text("a"), ValueRef::Int32(3)];
    assert!(matches!(
        scan_error(&pairs, &too_many, &[]),
        Error::FieldCount
    ));
    assert!(matches!(
        scan_error(&pairs, &[], &too_many),
        Error::FieldCount
    ));
    assert!(matches!(
        pairs.scan_prefix(&too_many),
        Err(Error::FieldCount)
    ));

    assert!(matches!(
        scan_error(&pairs, &[ValueRef::Text("x")], &[]),
        Error::TypeMismatch
    ));
    assert!(matches!(
        scan_error(&pairs, &[ValueRef::Int64(1), ValueRef::Int64(2)], &[]),
        Error::TypeMismatch
    ));
    assert!(matches!(
        scan_error(&pairs, &[], &[ValueRef::Int64(1), ValueRef::Int32(2)]),
        Error::TypeMismatch
    ));
    assert!(matches!(
        triples.scan_prefix(&[ValueRef::Int32(1)]),
        Err(Error::TypeMismatch)
    ));

    // A bound longer than any stored key is a search, not a key: no row starts with it, and a
    // range up to it is still a range.
    let long = "x".repeat(1100);
    let mut cursor = triples.scan_prefix(&[ValueRef::Text(&long)]).unwrap();
    assert!(cursor.next_row().unwrap().is_none());
    drop(cursor);
    assert!(
        triples
            .scan(
                Bound::Included(&[ValueRef::Text("a")]),
                Bound::Included(&[ValueRef::Text(&long)])
            )
            .is_ok()
    );
    // A text prefix that fits leaves room for the rest of the key.
    let fits = "x".repeat(900);
    assert!(triples.scan_prefix(&[ValueRef::Text(&fits)]).is_ok());
}

#[test]
fn write_overlay_range_prefixes_see_uncommitted_changes() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    let mut model = pairs_rows();
    create_with_rows(&db, "pairs", pairs_definition(), &model);
    // Range results are capped by the transaction's key limit.
    let limit = TransactionConfig::default().max_write_keys;

    let mut tx = db.begin_write().unwrap();
    {
        let mut table = tx.open_table("public", "pairs").unwrap();
        // Delete the whole a=2 group and one row from a=3, then add rows around it.
        for row in model.clone().iter().filter(|row| row[0] == int(2)) {
            let key = [row[0].as_ref(), row[1].as_ref()];
            assert!(table.delete(&key).unwrap());
        }
        model.retain(|row| row[0] != int(2));
        assert!(
            table
                .delete(&[ValueRef::Int64(3), ValueRef::Text("m")])
                .unwrap()
        );
        model.retain(|row| row[0] != int(3) || row[1] != text("m"));
        for (a, b, note) in [
            (2, "ab\0x", 900),
            (2, "c", 901),
            (3, "m", 902),
            (1, "zz", 903),
        ] {
            let row = vec![int(a), text(b), int32(note)];
            let refs: Vec<ValueRef<'_>> = row.iter().map(Value::as_ref).collect();
            table.insert(&refs).unwrap();
            model.push(row);
        }

        use Bound::{Excluded as Exc, Included as Inc, Unbounded as Unb};
        let cases = [
            (Inc(vec![int(2)]), Inc(vec![int(2)])),
            (Exc(vec![int(1)]), Inc(vec![int(3), text("m")])),
            (Unb, Exc(vec![int(3)])),
            (Inc(vec![int(3), text("")]), Unb),
            (Exc(vec![int(2), text("ab\0x")]), Unb),
        ];
        for (lower, upper) in cases {
            assert_eq!(
                range_rows(&table, &lower, &upper, limit),
                oracle(&model, &lower, &upper),
                "lower {lower:?} upper {upper:?}"
            );
        }
        let limited = range_rows(&table, &Bound::Included(vec![int(1)]), &Bound::Unbounded, 3);
        assert_eq!(
            limited,
            oracle(&model, &Bound::Included(vec![int(1)]), &Bound::Unbounded)[..3]
        );
        let prefix = [ValueRef::Int64(2)];
        assert_eq!(
            table.range_prefix(&prefix, limit).unwrap(),
            oracle(
                &model,
                &Bound::Included(vec![int(2)]),
                &Bound::Included(vec![int(2)])
            )
        );
    }
    tx.commit().unwrap();

    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "pairs").unwrap();
    for (lower, upper) in [
        (Bound::Included(vec![int(2)]), Bound::Included(vec![int(2)])),
        (
            Bound::Excluded(vec![int(1)]),
            Bound::Included(vec![int(3), text("m")]),
        ),
    ] {
        assert_scan(&table, &model, lower, upper);
    }
}

#[test]
fn remembered_table_names_follow_rename_drop_and_older_snapshots() {
    fn id_of(read: &RelationalRead, name: &str) -> (u64, usize) {
        let table = read.open_table("public", name).unwrap();
        (table.definition().id().get(), column_count(&table))
    }
    let one_column =
        || TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap();
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    create_items(&db);
    let first = db.begin_read().unwrap();
    let (original, columns) = id_of(&first, "items");
    assert_eq!(columns, 2);
    assert!(db.descriptor_cache().resolutions() >= 1);

    let mut tx = db.begin_write().unwrap();
    tx.rename_table("public", "items", "old_items").unwrap();
    tx.create_table("public", "items", one_column()).unwrap();
    // The write transaction sees its own DDL, not the remembered id.
    let replacement = tx.open_table("public", "items").unwrap().descriptor().id.0;
    assert_ne!(replacement, original);
    tx.commit().unwrap();

    let second = db.begin_read().unwrap();
    assert_eq!(id_of(&second, "items"), (replacement, 1));
    assert_eq!(id_of(&second, "old_items"), (original, 2));
    // The older snapshot still resolves the name to the table it could see, and the newer one
    // is not confused when the hint flips back.
    assert_eq!(id_of(&first, "items"), (original, 2));
    assert_eq!(id_of(&second, "items"), (replacement, 1));
    assert!(first.open_table("public", "old_items").is_err());

    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "items").unwrap();
    assert!(tx.open_table("public", "items").is_err());
    tx.create_table("public", "items", items_definition())
        .unwrap();
    tx.commit().unwrap();
    let third = db.begin_read().unwrap();
    let (recreated, columns) = id_of(&third, "items");
    assert!(recreated != original && recreated != replacement);
    assert_eq!(columns, 2);
    assert_eq!(id_of(&second, "items"), (replacement, 1));
    assert_eq!(id_of(&first, "items"), (original, 2));
}

/// Rows of `table`, read through `RowCursor::visit_rows`, or the first error.
fn visit_all(table: &ReadTable<'_>) -> Result<Vec<Vec<Value>>> {
    let mut cursor = table.scan(Bound::Unbounded, Bound::Unbounded)?;
    let mut rows = Vec::new();
    let mut fault = None;
    cursor.visit_rows(|row| match row.to_owned() {
        Ok(values) => {
            rows.push(values);
            std::ops::ControlFlow::<()>::Continue(())
        }
        Err(error) => {
            fault = Some(error);
            std::ops::ControlFlow::Break(())
        }
    })?;
    match fault {
        Some(error) => Err(error),
        None => Ok(rows),
    }
}

#[test]
fn scans_check_a_leaf_once_and_still_refuse_a_damaged_row() {
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    let rows: Vec<Vec<Value>> = (0..3_000)
        .map(|id| vec![int(id), text(&format!("item-{id:05}"))])
        .collect();
    create_with_rows(&db, "items", items_definition(), &rows);

    // Repeated scans of one snapshot read marked leaves the second time and see the same rows.
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "items").unwrap();
    assert_eq!(visit_all(&table).unwrap(), rows);
    assert_eq!(visit_all(&table).unwrap(), rows);
    let mut cursor = table.scan(Bound::Unbounded, Bound::Unbounded).unwrap();
    let mut victim = None;
    let mut seen = 0;
    cursor
        .visit_rows(|row| {
            seen += 1;
            if seen == 1_500 {
                victim = Some((row.key_for_test().to_vec(), row.to_owned().unwrap()));
                return std::ops::ControlFlow::Break(());
            }
            std::ops::ControlFlow::Continue(())
        })
        .unwrap();
    let (key, values) = victim.unwrap();
    drop(cursor);
    drop(table);

    // Damage one stored row: its last byte is gone, so its TEXT offset runs past the payload.
    let mut tx = db.begin_write().unwrap();
    let mut bytes = {
        let table = tx.open_table("public", "items").unwrap();
        let refs: Vec<ValueRef<'_>> = values.iter().map(Value::as_ref).collect();
        table.definition().layout().encode(&refs).unwrap()
    };
    bytes.pop();
    tx.put_raw_for_test(&key, &bytes);
    tx.commit().unwrap();

    // The old snapshot keeps its checked leaves and its rows.
    let old = read.open_table("public", "items").unwrap();
    assert_eq!(visit_all(&old).unwrap(), rows);
    // A new snapshot refuses the damaged row on every scan, the first and the later ones, and
    // still reads the rows before it.
    let fresh = db.begin_read().unwrap();
    let table = fresh.open_table("public", "items").unwrap();
    for _ in 0..3 {
        assert!(matches!(visit_all(&table), Err(Error::Corrupt(_))));
    }
    let mut cursor = table.scan(Bound::Unbounded, Bound::Unbounded).unwrap();
    let mut before = 0;
    let _ = cursor.visit_rows(|row| {
        if row.key_for_test() == key.as_slice() {
            return std::ops::ControlFlow::Break(());
        }
        before += 1;
        std::ops::ControlFlow::Continue(())
    });
    assert_eq!(before, 1_499);
}

#[test]
fn every_row_layout_has_its_own_check_mark() {
    let first = RowLayout::new(items_definition());
    let second = RowLayout::new(items_definition());
    assert_ne!(first.mark(), 0);
    assert_ne!(first.mark(), second.mark());
    assert_eq!(first.clone().mark(), first.mark());
}

/// A leaf of a crafted file that holds another table's row among this table's rows makes a
/// scan report damage on every visit, the first and the later ones.
#[test]
fn scans_refuse_a_foreign_row_in_a_leaf_of_their_table() {
    use crate::format::{PAGE_SIZE, decode_slot, encode_page};
    use std::io::{Read, Seek, SeekFrom, Write};
    let (tree, wal, start) = catalog_files();
    let db = catalog_database(&tree, &wal, start);
    let rows: Vec<Vec<Value>> = (0..3_000)
        .map(|id| vec![int(id), text(&format!("item-{id:05}"))])
        .collect();
    create_with_rows(&db, "items", items_definition(), &rows);
    let (table, format, damaged) = {
        let read = db.begin_read().unwrap();
        let items = read.open_table("public", "items").unwrap();
        let definition = items.definition();
        let refs: Vec<ValueRef<'_>> = rows[0].iter().map(Value::as_ref).collect();
        let mut bytes = definition.layout().encode(&refs).unwrap();
        // Its TEXT offset now runs past the payload.
        bytes.pop();
        (definition.id().get(), definition.key_format(), bytes)
    };
    db.checkpoint().unwrap();
    db.shutdown().unwrap();

    // Replace the middle row of a leaf that holds only rows of `items` with a damaged row
    // under another namespace's key.
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&tree.path)
        .unwrap();
    let pages = file.metadata().unwrap().len() / PAGE_SIZE as u64;
    let mut crafted = false;
    for index in 0..pages {
        let mut image = vec![0; PAGE_SIZE];
        file.seek(SeekFrom::Start(index * PAGE_SIZE as u64))
            .unwrap();
        file.read_exact(&mut image).unwrap();
        let id = pindb_types::PageId::new(index + 1).unwrap();
        let Ok(slot) = decode_slot(&image, id) else {
            continue;
        };
        let Some(payload) = slot.payload else {
            continue;
        };
        let Some(mut entries) = crate::btree::leaf_entries_for_test(payload) else {
            continue;
        };
        if entries.len() < 3
            || !entries
                .iter()
                .all(|(key, _)| key::in_namespace(format, key::ROW_TAG, table, key))
        {
            continue;
        }
        let middle = entries.len() / 2;
        let mut foreign = entries[middle].0.clone();
        foreign[0] = key::ROW_TAG + 1;
        entries[middle] = (foreign, damaged.clone());
        let payload = crate::btree::crafted_leaf_for_test(payload, &entries);
        let image = encode_page(id, slot.generation, &payload).unwrap();
        file.seek(SeekFrom::Start(index * PAGE_SIZE as u64))
            .unwrap();
        file.write_all(&image).unwrap();
        crafted = true;
        break;
    }
    assert!(crafted);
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
    let items = read.open_table("public", "items").unwrap();
    for _ in 0..3 {
        assert!(matches!(visit_all(&items), Err(Error::Corrupt(_))));
    }
}
