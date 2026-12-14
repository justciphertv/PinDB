// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;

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
