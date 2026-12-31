// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row Format 3: round trips, equivalence with the current format, strict rejection of
//! malformed rows, version identification and database-level behaviour.

use super::catalog::{self, StorageFormat};
use super::*;
use crate::{
    database::TransactionConfig,
    file_pages::tests::TempFile,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};

fn v3(columns: Vec<Column>, primary: Vec<usize>, offsets: bool) -> RowLayout {
    v3_versions(columns, primary, None, offsets)
}

fn v3_versions(
    columns: Vec<Column>,
    primary: Vec<usize>,
    versions: Option<Vec<usize>>,
    offsets: bool,
) -> RowLayout {
    let definition = TableDefinition::new(columns, primary)
        .unwrap()
        .with_key_format(KeyFormat::V2)
        .with_row_format(RowFormat::V3);
    let layout = match versions {
        Some(versions) => RowLayout::with_versions(definition, versions),
        None => RowLayout::new(definition),
    };
    layout.with_offset_table(offsets)
}

fn key_of(layout: &RowLayout, values: &[ValueRef<'_>]) -> PrimaryKey {
    let definition = layout.definition();
    key::encode(
        TableId(7),
        [9; 16],
        definition,
        definition.primary_key().iter().map(|&p| Ok(values[p])),
    )
    .unwrap()
}

fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

fn same(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|pair| match pair {
            (Value::Float32(x), Value::Float32(y)) => x.to_bits() == y.to_bits(),
            (Value::Float64(x), Value::Float64(y)) => x.to_bits() == y.to_bits(),
            (x, y) => x == y,
        })
}

fn round_trip(layout: &RowLayout, values: &[Value]) -> Vec<u8> {
    let bytes = layout.encode(&refs(values)).unwrap();
    let key = key_of(layout, &refs(values));
    let row = layout.decode(key.as_bytes(), &bytes).unwrap();
    assert!(same(&row.to_owned().unwrap(), values), "{values:?}");
    for (index, value) in values.iter().enumerate() {
        let got = row.get(index).unwrap().to_owned();
        assert!(same(&[got], std::slice::from_ref(value)));
    }
    assert_eq!(
        row.project([values.len() - 1, 0]).unwrap().len(),
        2,
        "projection"
    );
    bytes
}

/// Every type, nullable and NOT NULL, with the key in the middle of the column list.
fn every_type(offsets: bool) -> RowLayout {
    v3(
        vec![
            Column::new("b", DataType::Boolean),
            Column::new("id", DataType::Int64),
            Column::new("i8", DataType::Int8),
            Column::new("i16", DataType::Int16),
            Column::new("i32", DataType::Int32),
            Column::new("i64", DataType::Int64),
            Column::new("u64", DataType::UInt64),
            Column::new("f32", DataType::Float32),
            Column::new("f64", DataType::Float64),
            Column::new("t", DataType::Text),
            Column::new("bl", DataType::Blob),
            Column::new("nb", DataType::Boolean).nullable(),
            Column::new("n8", DataType::Int8).nullable(),
            Column::new("n16", DataType::Int16).nullable(),
            Column::new("n32", DataType::Int32).nullable(),
            Column::new("n64", DataType::Int64).nullable(),
            Column::new("nu", DataType::UInt64).nullable(),
            Column::new("nf32", DataType::Float32).nullable(),
            Column::new("nf64", DataType::Float64).nullable(),
            Column::new("nt", DataType::Text).nullable(),
            Column::new("nbl", DataType::Blob).nullable(),
        ],
        vec![1],
        offsets,
    )
}

fn sample() -> Vec<Value> {
    vec![
        Value::Boolean(true),
        Value::Int64(-5),
        Value::Int8(-128),
        Value::Int16(i16::MIN),
        Value::Int32(i32::MAX),
        Value::Int64(i64::MIN),
        Value::UInt64(u64::MAX),
        Value::Float32(f32::NAN),
        Value::Float64(-0.0),
        Value::Text("héllo\0wörld".into()),
        Value::Blob(vec![0, 255, 0]),
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
    ]
}

#[test]
fn every_type_round_trips_with_and_without_the_offset_table() {
    for offsets in [false, true] {
        let layout = every_type(offsets);
        let mut all_null = sample();
        round_trip(&layout, &all_null);
        // Every nullable column present.
        all_null[11] = Value::Boolean(false);
        all_null[12] = Value::Int8(127);
        all_null[13] = Value::Int16(i16::MAX);
        all_null[14] = Value::Int32(i32::MIN);
        all_null[15] = Value::Int64(i64::MAX);
        all_null[16] = Value::UInt64(0);
        all_null[17] = Value::Float32(f32::NEG_INFINITY);
        all_null[18] = Value::Float64(f64::MIN_POSITIVE);
        all_null[19] = Value::Text(String::new());
        all_null[20] = Value::Blob(Vec::new());
        let bytes = round_trip(&layout, &all_null);
        let flagged = bytes[0] & 0x80 != 0;
        assert_eq!(flagged, offsets && bytes.len() < 256 + 8);
    }
}

#[test]
fn integer_boundaries_round_trip() {
    let layout = v3(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("a", DataType::Int16),
            Column::new("b", DataType::Int32),
            Column::new("c", DataType::Int64),
            Column::new("d", DataType::UInt64),
        ],
        vec![0],
        false,
    );
    let int16 = [i16::MIN, -64, -1, 0, 1, 63, 64, i16::MAX];
    let int32 = [i32::MIN, -8192, -1, 0, 8191, 8192, i32::MAX];
    let int64 = [i64::MIN, -1, 0, 1, 63, 64, i64::MAX];
    let unsigned = [0, 127, 128, 16_383, 16_384, 1 << 63, u64::MAX];
    for &a in &int16 {
        for &b in &int32 {
            for &c in &int64 {
                for &d in &unsigned {
                    round_trip(
                        &layout,
                        &[
                            Value::Int64(c),
                            Value::Int16(a),
                            Value::Int32(b),
                            Value::Int64(c),
                            Value::UInt64(d),
                        ],
                    );
                }
            }
        }
    }
}

#[test]
fn maximum_sizes_and_empty_variable_values() {
    let layout = v3(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("t", DataType::Text),
            Column::new("b", DataType::Blob).nullable(),
        ],
        vec![0],
        true,
    );
    round_trip(
        &layout,
        &[
            Value::Int64(1),
            Value::Text(String::new()),
            Value::Blob(vec![]),
        ],
    );
    // The largest blob that fits: header, bitmap, empty text, 2-byte length prefix.
    let room = crate::btree::MAX_VALUE_SIZE - (1 + 1 + 1 + 2);
    let bytes = round_trip(
        &layout,
        &[
            Value::Int64(1),
            Value::Text(String::new()),
            Value::Blob(vec![7; room]),
        ],
    );
    assert_eq!(bytes.len(), crate::btree::MAX_VALUE_SIZE);
    assert_eq!(bytes[0] & 0x80, 0, "no offset table on a long body");
    let too_big = layout.encode(&[
        ValueRef::Int64(1),
        ValueRef::Text(""),
        ValueRef::Blob(&vec![7; room + 1]),
    ]);
    assert!(matches!(too_big, Err(Error::RowTooLarge)));
    // A failed encode leaves the reusable buffer alone.
    let mut buffer = vec![1, 2, 3];
    assert!(
        layout
            .encode_into(
                &[ValueRef::Int64(1), ValueRef::Null, ValueRef::Null],
                &mut buffer
            )
            .is_err()
    );
    assert_eq!(buffer, [1, 2, 3]);
}

#[test]
fn text_and_blob_key_columns_are_stored_and_fixed_ones_are_not() {
    let layout = v3(
        vec![
            Column::new("a", DataType::Int32),
            Column::new("name", DataType::Text),
            Column::new("n", DataType::UInt64),
            Column::new("v", DataType::Int64),
        ],
        vec![0, 1, 2],
        false,
    );
    let values = [
        Value::Int32(-70_000),
        Value::Text("k\0ey".into()),
        Value::UInt64(1 << 40),
        Value::Int64(3),
    ];
    let bytes = round_trip(&layout, &values);
    // header + (1 + 4) text + 1 value byte; the two fixed key columns are absent.
    assert_eq!(bytes.len(), 1 + 1 + 4 + 1);
}

#[test]
fn not_null_columns_have_no_bitmap() {
    let layout = v3(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("v", DataType::Int64),
        ],
        vec![0],
        false,
    );
    let bytes = round_trip(&layout, &[Value::Int64(1), Value::Int64(0)]);
    assert_eq!(bytes, [1, 0]);
    let nullable = v3(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("v", DataType::Int64).nullable(),
        ],
        vec![0],
        false,
    );
    assert_eq!(
        round_trip(&nullable, &[Value::Int64(1), Value::Null]),
        [1, 1]
    );
}

#[test]
fn old_rows_read_defaults_for_columns_added_later() {
    let columns = vec![
        Column::new("id", DataType::Int16),
        Column::new("a", DataType::Text),
        Column::new("b", DataType::Int8).with_default(Value::Int8(7)),
        Column::new("c", DataType::Blob).nullable(),
    ];
    let old = v3(columns[..2].to_vec(), vec![0], false);
    let new = v3_versions(columns, vec![0], Some(vec![2, 4]), false);
    let values = [Value::Int16(4), Value::Text("x".into())];
    let bytes = old.encode(&refs(&values)).unwrap();
    assert_eq!(bytes[0], 1);
    let key = key_of(&new, &[ValueRef::Int16(4)]);
    let row = new.decode(key.as_bytes(), &bytes).unwrap();
    assert_eq!(row.stored_schema_version(), 1);
    assert_eq!(
        row.to_owned().unwrap(),
        [
            Value::Int16(4),
            Value::Text("x".into()),
            Value::Int8(7),
            Value::Null
        ]
    );
    // A version the descriptor does not know is corrupt.
    let mut bad = bytes.clone();
    bad[0] = 3;
    assert!(matches!(
        new.decode(key.as_bytes(), &bad),
        Err(Error::Corrupt(_))
    ));
    bad[0] = 0;
    assert!(matches!(
        new.decode(key.as_bytes(), &bad),
        Err(Error::Corrupt(_))
    ));
}

/// xorshift64*, enough for a deterministic property test.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn random_value(rng: &mut Rng, kind: DataType) -> Value {
    // Mix small, boundary and full-range magnitudes.
    let wide = rng.next();
    let shift = rng.below(64) as u32;
    let int = (wide >> shift).cast_signed() * if rng.below(2) == 0 { 1 } else { -1 };
    match kind {
        DataType::Boolean => Value::Boolean(rng.below(2) == 1),
        DataType::Int8 => Value::Int8(int as i8),
        DataType::Int16 => Value::Int16(int as i16),
        DataType::Int32 => Value::Int32(int as i32),
        DataType::Int64 => Value::Int64(int),
        DataType::UInt64 => Value::UInt64(wide >> shift),
        DataType::Float32 => Value::Float32(f32::from_bits(wide as u32)),
        DataType::Float64 => Value::Float64(f64::from_bits(wide)),
        DataType::Text => Value::Text(
            (0..rng.below(40))
                .map(|_| char::from_u32(rng.below(0x250) as u32).unwrap_or('?'))
                .collect(),
        ),
        DataType::Blob => Value::Blob((0..rng.below(40)).map(|_| rng.next() as u8).collect()),
    }
}

#[test]
fn format_3_rows_decode_to_the_same_values_as_the_current_format() {
    let kinds = [
        DataType::Boolean,
        DataType::Int8,
        DataType::Int16,
        DataType::Int32,
        DataType::Int64,
        DataType::UInt64,
        DataType::Float32,
        DataType::Float64,
        DataType::Text,
        DataType::Blob,
    ];
    let mut rng = Rng(0x5eed_f0f3);
    for round in 0..3_000 {
        let count = 2 + rng.below(10);
        let mut columns = Vec::new();
        for n in 0..count {
            let kind = if n == 0 {
                [DataType::Int64, DataType::UInt64, DataType::Int16][rng.below(3)]
            } else {
                kinds[rng.below(kinds.len())]
            };
            let mut column = Column::new(format!("c{n}"), kind);
            if n > 0 && rng.below(2) == 0 {
                column = column.nullable();
            }
            columns.push(column);
        }
        let definition = TableDefinition::new(columns, vec![0]).unwrap();
        let current = RowLayout::new(definition.clone().with_key_format(KeyFormat::V2));
        let compact = RowLayout::new(
            definition
                .with_key_format(KeyFormat::V2)
                .with_row_format(RowFormat::V3),
        )
        .with_offset_table(round % 2 == 0);
        let values: Vec<Value> = current
            .definition()
            .columns()
            .iter()
            .map(|column| {
                if column.is_nullable() && rng.below(3) == 0 {
                    Value::Null
                } else {
                    random_value(&mut rng, column.data_type())
                }
            })
            .collect();
        let key = key_of(&current, &refs(&values));
        let old_bytes = current.encode(&refs(&values)).unwrap();
        let new_bytes = compact.encode(&refs(&values)).unwrap();
        let old = current.decode(key.as_bytes(), &old_bytes).unwrap();
        let new = compact.decode(key.as_bytes(), &new_bytes).unwrap();
        let (a, b) = (old.to_owned().unwrap(), new.to_owned().unwrap());
        assert!(same(&a, &b), "{a:?} != {b:?}");
        assert!(same(&b, &values));
        // Re-encoding is byte-identical.
        assert_eq!(compact.encode(&refs(&b)).unwrap(), new_bytes);
    }
}

#[test]
fn malformed_rows_are_rejected_never_panic() {
    let layout = every_type(true);
    let values = sample();
    let key = key_of(&layout, &refs(&values));
    let good = layout.encode(&refs(&values)).unwrap();
    assert!(good[0] & 0x80 != 0);
    layout.decode(key.as_bytes(), &good).unwrap();
    // Every truncation.
    for cut in 0..good.len() {
        assert!(
            layout.decode(key.as_bytes(), &good[..cut]).is_err(),
            "cut {cut}"
        );
    }
    // Every single-byte substitution and appended byte is either rejected or reads without
    // panicking.
    for at in 0..good.len() {
        for byte in [0x00, 0x01, 0x7f, 0x80, 0xff] {
            let mut bad = good.clone();
            bad[at] = byte;
            if let Ok(row) = layout.decode(key.as_bytes(), &bad) {
                let _ = row.to_owned();
            }
        }
    }
    let mut longer = good.clone();
    longer.push(0);
    assert!(layout.decode(key.as_bytes(), &longer).is_err());
    assert!(layout.decode(key.as_bytes(), &[]).is_err());
    assert!(layout.decode(key.as_bytes(), &vec![1; 3_000]).is_err());
}

fn small() -> (RowLayout, RowLayout) {
    let columns = vec![
        Column::new("id", DataType::Int64),
        Column::new("flag", DataType::Boolean),
        Column::new("n", DataType::Int16),
        Column::new("m", DataType::Int32).nullable(),
        Column::new("t", DataType::Text),
    ];
    (
        v3(columns.clone(), vec![0], false),
        v3(columns, vec![0], true),
    )
}

#[test]
fn each_malformation_is_a_corruption_error() {
    let (plain, offsets) = small();
    let key = key_of(&plain, &[ValueRef::Int64(1)]);
    let k = key.as_bytes();
    let corrupt = |layout: &RowLayout, bytes: &[u8]| {
        assert!(
            matches!(layout.decode(k, bytes), Err(Error::Corrupt(_))),
            "{bytes:?}"
        );
    };
    // [header, nullbits, flag, n, (m), len, text]
    corrupt(&plain, &[1, 0, 2, 0, 0]); // boolean 2
    corrupt(&plain, &[1, 0, 1, 0x80, 0x00, 0]); // non-canonical varint
    corrupt(&plain, &[1, 0, 1, 0xff, 0xff, 0x7f, 0]); // Int16 out of range
    corrupt(&plain, &[1, 0, 1, 0, 0xff, 0xff, 0xff, 0xff, 0x1f, 0]); // Int32 out of range
    corrupt(&plain, &[1, 0, 1, 0, 0, 5, b'a']); // text longer than the row
    corrupt(&plain, &[1, 0, 1, 0, 0, 0, 9]); // trailing byte
    corrupt(&plain, &[1, 0b10, 1, 0, 0]); // reserved null bit
    corrupt(&plain, &[&[1, 0, 1, 0][..], &[0xff; 11]].concat()); // overlong varint
    corrupt(
        &plain,
        &[
            1, 0, 1, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
        ],
    ); // length overflow
    corrupt(&plain, &[0x81, 0, 1, 0, 0]); // offset flag on a layout row without a table
    // Valid row with the table: [flag|1, nulls, o1, o2, o3, body...]
    let values = [
        ValueRef::Int64(1),
        ValueRef::Boolean(true),
        ValueRef::Int16(1),
        ValueRef::Int32(1),
        ValueRef::Text("ab"),
    ];
    let good = offsets.encode(&values).unwrap();
    assert_eq!(good, [0x81, 0, 1, 2, 3, 1, 2, 2, 2, b'a', b'b']);
    offsets.decode(k, &good).unwrap();
    let mut bad = good.clone();
    bad[3] = 1; // offset disagrees with the body
    corrupt(&offsets, &bad);
    // Offset table on a body over 255 bytes.
    let mut long = vec![0x81, 0, 1, 2, 3, 1, 2, 2, 0xff, 0x01];
    long.extend(vec![b'a'; 255]);
    corrupt(&offsets, &long);
    // Offset flag with a single stored column.
    let single = v3(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("v", DataType::Int64),
        ],
        vec![0],
        false,
    );
    corrupt(&single, &[0x81, 0]);
}

#[test]
fn bad_keys_are_corruption_on_access_not_panics() {
    let (layout, _) = small();
    let values = [
        ValueRef::Int64(300),
        ValueRef::Boolean(true),
        ValueRef::Int16(1),
        ValueRef::Null,
        ValueRef::Text(""),
    ];
    let bytes = layout.encode(&values).unwrap();
    for key in [
        &[][..],
        &[0x20],
        &[0x21, 0, 0],
        &[0x20, 9],
        &[0x20, 1, 1, 0x7f],
    ] {
        let row = layout.decode(key, &bytes).unwrap();
        assert!(matches!(row.get(0), Err(Error::Corrupt(_))));
        assert!(row.get(1).is_ok());
        assert!(row.get(99).is_err());
    }
}

#[test]
fn meta_version_three_is_rejected_by_the_current_decoder() {
    let identity = [4; 16];
    let v3_meta = catalog::meta(
        StorageFormat::new(KeyFormat::V2, RowFormat::V3).unwrap(),
        identity,
        2,
    );
    // Version bytes follow the magic.
    assert_eq!(u16::from_le_bytes([v3_meta[4], v3_meta[5]]), 3);
    // `KeyFormat::from_version` is the decoder every build before row format 3 uses for
    // META: it knows only versions 1 and 2 and fails before any row is read.
    assert!(matches!(
        KeyFormat::from_version(3),
        Err(Error::UnsupportedFormat(3))
    ));
    assert_eq!(
        catalog::meta_format(&v3_meta).unwrap(),
        StorageFormat::new(KeyFormat::V2, RowFormat::V3).unwrap()
    );
    // Versions 1 and 2 keep their meaning; unknown ones are refused.
    for version in [1u16, 2] {
        let mut bytes = v3_meta.clone();
        bytes[4..6].copy_from_slice(&version.to_le_bytes());
        assert_eq!(
            catalog::meta_format(&bytes).unwrap().row,
            RowFormat::Current
        );
    }
    // Version 4 is row format 3 with compact leaves.
    let mut bytes = v3_meta.clone();
    bytes[4..6].copy_from_slice(&4u16.to_le_bytes());
    assert_eq!(
        catalog::meta_format(&bytes).unwrap(),
        StorageFormat::with_leaves(KeyFormat::V2, RowFormat::V3, catalog::LeafFormat::V2).unwrap()
    );
    for version in [0u16, 5, 255] {
        let mut bytes = v3_meta.clone();
        bytes[4..6].copy_from_slice(&version.to_le_bytes());
        assert!(matches!(
            catalog::meta_format(&bytes),
            Err(Error::UnsupportedFormat(v)) if v == version
        ));
    }
    // A meta of one format is not accepted as another's.
    let v2_meta = catalog::meta(KeyFormat::V2, identity, 2);
    assert!(
        catalog::next_id(
            &v2_meta,
            identity,
            StorageFormat::new(KeyFormat::V2, RowFormat::V3).unwrap()
        )
        .is_err()
    );
    assert!(catalog::next_id(&v3_meta, identity, KeyFormat::V2).is_err());
    assert_eq!(
        catalog::next_id(
            &v3_meta,
            identity,
            StorageFormat::new(KeyFormat::V2, RowFormat::V3).unwrap()
        )
        .unwrap(),
        2
    );
    // Row format 3 needs key format 2.
    assert!(StorageFormat::new(KeyFormat::V1, RowFormat::V3).is_err());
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

fn paths() -> (TempFile, TempFile) {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    (tree, wal)
}

fn open(tree: &TempFile, wal: &TempFile) -> RelationalDatabase {
    RelationalDatabase::open(
        &tree.path,
        &wal.path,
        4096,
        start(5),
        TransactionConfig::default(),
    )
    .unwrap()
}

#[test]
fn a_row_format_3_database_persists_reopens_and_evolves() {
    let (tree, wal) = paths();
    let db = RelationalDatabase::create_with_formats(
        &tree.path,
        &wal.path,
        4096,
        start(5),
        TransactionConfig::default(),
        KeyFormat::V2,
        RowFormat::V3,
    )
    .unwrap();
    assert_eq!(db.row_format(), RowFormat::V3);
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
            Column::new("score", DataType::Int32).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "t", definition).unwrap();
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "t").unwrap();
    for id in 0..200i64 {
        let name = Value::Text(format!("n{id}"));
        let score = if id % 3 == 0 {
            Value::Null
        } else {
            Value::Int32(id as i32)
        };
        table
            .insert(&refs(&[Value::Int64(id), name, score]))
            .unwrap();
    }
    drop(table);
    tx.add_column(
        "public",
        "t",
        Column::new("extra", DataType::Int64).with_default(Value::Int64(-1)),
    )
    .unwrap();
    tx.commit().unwrap();
    db.shutdown().unwrap();

    let db = open(&tree, &wal);
    assert_eq!(db.key_format(), KeyFormat::V2);
    assert_eq!(db.row_format(), RowFormat::V3);
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "t").unwrap();
    let row = table.get(&[ValueRef::Int64(9)]).unwrap().unwrap();
    assert_eq!(
        row,
        [
            Value::Int64(9),
            Value::Text("n9".into()),
            Value::Null,
            Value::Int64(-1)
        ]
    );
    drop(table);
    drop(read);
    // New rows use the newest version; old rows keep reading.
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "t").unwrap();
    table
        .insert(&refs(&[
            Value::Int64(500),
            Value::Text("x".into()),
            Value::Null,
            Value::Int64(5),
        ]))
        .unwrap();
    drop(table);
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn the_127_version_limit_cannot_be_reached_by_a_table() {
    // A version is one appended column and tables have at most 32 columns, so the 7-bit
    // header field never runs out; `add_column` and `decode_table` still enforce the limit.
    const { assert!(super::types::MAX_COLUMNS < super::row3::MAX_VERSIONS) };
    assert_eq!(super::row3::MAX_VERSIONS, 127);
}

#[test]
fn row_format_3_requires_key_format_2() {
    let (tree, wal) = paths();
    let result = RelationalDatabase::create_with_formats(
        &tree.path,
        &wal.path,
        4096,
        start(5),
        TransactionConfig::default(),
        KeyFormat::V1,
        RowFormat::V3,
    );
    assert!(matches!(result, Err(Error::InvalidDefinition(_))));
}
