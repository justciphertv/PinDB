// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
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
    let bytes = layout
        .encode(&[ValueRef::Int64(i64::MIN), ValueRef::Text("a\0é")])
        .unwrap();
    let view = layout.decode(&bytes).unwrap();
    assert_eq!(view.get(1).unwrap(), ValueRef::Text("a\0é"));
    assert_eq!(view.get(0).unwrap(), ValueRef::Int64(i64::MIN));
    assert!(layout.decode(&bytes[..bytes.len() - 1]).is_err());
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
    let row = layout.decode(&bytes).unwrap();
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
    let Float64(value) = layout.decode(&nan).unwrap().get(7).unwrap() else {
        panic!()
    };
    assert_eq!(value.to_bits(), 0x7ff8_0000_0000_0010);
    assert!(Int64(-1).cast_integer(DataType::UInt64).is_err());
    let mut corrupt = bytes.clone();
    *corrupt.last_mut().unwrap() = 0xff;
    assert!(matches!(
        layout.decode(&corrupt).unwrap().get(8),
        Err(Error::Corrupt(_))
    ));
    corrupt[1] = 0;
    assert!(matches!(layout.decode(&corrupt), Err(Error::Corrupt(_))));
    corrupt[0] = 2;
    assert!(matches!(
        layout.decode(&corrupt),
        Err(Error::UnsupportedFormat(2))
    ));
    more[9] = Blob(&[0; 2048]);
    assert!(matches!(layout.encode(&more), Err(Error::RowTooLarge)));
    for len in 0..bytes.len() {
        assert!(layout.decode(&bytes[..len]).is_err());
    }
    for pos in 0..bytes.len() {
        for bit in 0..8 {
            let mut corrupt = bytes.clone();
            corrupt[pos] ^= 1 << bit;
            if let Ok(row) = layout.decode(&corrupt) {
                let _ = row.to_owned();
            }
        }
    }
}
