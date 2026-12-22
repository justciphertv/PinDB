// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Key format 2 properties: byte order equals value order, components round-trip, and
//! bounds select exactly the matching entries, including unterminated unique components.

use std::cmp::Ordering;
use std::ops::Bound;

use super::*;
use crate::relational::{Column, Value};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Columns 1..=8 nullable, 9..=16 NOT NULL of the same types.
fn table() -> TableDefinition {
    let kinds = [
        ("i8", DataType::Int8),
        ("i16", DataType::Int16),
        ("i32", DataType::Int32),
        ("u64", DataType::UInt64),
        ("flag", DataType::Boolean),
        ("name", DataType::Text),
        ("data", DataType::Blob),
        ("i64", DataType::Int64),
    ];
    let mut columns = vec![Column::new("id", DataType::Int64)];
    for (name, kind) in kinds {
        columns.push(Column::new(name, kind).nullable());
    }
    for (name, kind) in kinds {
        columns.push(Column::new(format!("{name}_nn"), kind));
    }
    TableDefinition::new(columns, vec![0])
        .unwrap()
        .with_key_format(KeyFormat::V2)
}

fn index(columns: Vec<usize>, unique: bool) -> Index {
    let mut definition = IndexDefinition::new(columns);
    definition.unique = unique;
    Index {
        id: IndexId(300),
        name: "idx".into(),
        definition,
        state: IndexState::Ready,
        constraint: false,
    }
}

fn int_probe(rng: &mut Rng, min: i64, max: i64) -> i64 {
    let edges = [
        min, max, 0, -1, 1, 127, 128, -128, -129, 255, 256, -256, -257,
    ];
    match rng.below(4) {
        0 => edges[rng.below(edges.len() as u64) as usize].clamp(min, max),
        1 => {
            // Every byte-length boundary ±1.
            let shift = 8 * (1 + rng.below(7));
            let base = 1i64 << shift;
            let v = [base - 1, base, -base, -base - 1][rng.below(4) as usize];
            v.clamp(min, max)
        }
        2 => (rng.next() as i64 % 300).clamp(min, max),
        _ => {
            let v = rng.next() as i64;
            if v < min || v > max {
                v.rem_euclid(max - min + 1) + min
            } else {
                v
            }
        }
    }
}

fn value(rng: &mut Rng, kind: DataType, nullable: bool) -> Value {
    if nullable && rng.below(8) == 0 {
        return Value::Null;
    }
    let text = |rng: &mut Rng| -> Vec<u8> {
        let len = rng.below(6) as usize;
        (0..len)
            .map(|_| [0u8, 1, b'a', b'b', 0xfe, 0xff][rng.below(6) as usize])
            .collect()
    };
    match kind {
        DataType::Int8 => Value::Int8(int_probe(rng, i8::MIN.into(), i8::MAX.into()) as i8),
        DataType::Int16 => Value::Int16(int_probe(rng, i16::MIN.into(), i16::MAX.into()) as i16),
        DataType::Int32 => Value::Int32(int_probe(rng, i32::MIN.into(), i32::MAX.into()) as i32),
        DataType::Int64 => Value::Int64(int_probe(rng, i64::MIN, i64::MAX)),
        DataType::UInt64 => Value::UInt64(match rng.below(3) {
            0 => [0, 1, 255, 256, u64::MAX, 1 << 56][rng.below(6) as usize],
            1 => rng.below(1000),
            _ => rng.next(),
        }),
        DataType::Boolean => Value::Boolean(rng.below(2) == 0),
        DataType::Text => {
            let bytes: Vec<u8> = text(rng).into_iter().map(|b| b & 0x7f).collect();
            Value::Text(String::from_utf8(bytes).unwrap())
        }
        DataType::Blob => Value::Blob(text(rng)),
        _ => unreachable!(),
    }
}

fn row(rng: &mut Rng, table: &TableDefinition, id: i64) -> Vec<Value> {
    let mut row: Vec<Value> = table
        .columns()
        .iter()
        .map(|column| value(rng, column.data_type(), column.is_nullable()))
        .collect();
    row[0] = Value::Int64(id);
    row
}

fn compare(a: &[Value], b: &[Value]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        let ordering = match (x, y) {
            (Value::Null, Value::Null) => Ordering::Equal,
            (Value::Null, _) => Ordering::Less,
            (_, Value::Null) => Ordering::Greater,
            _ => x.as_ref().compare(y.as_ref()).unwrap(),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    Ordering::Equal
}

fn primary(id: i64) -> Vec<u8> {
    let mut key = Vec::new();
    key::encode_value(KeyFormat::V2, &mut key, ValueRef::Int64(id)).unwrap();
    key
}

fn entries(index: &Index, table: &TableDefinition, rows: &[Vec<Value>]) -> Vec<(Vec<u8>, Vec<u8>)> {
    rows.iter()
        .map(|row| {
            let Value::Int64(id) = row[0] else {
                unreachable!()
            };
            entry(index, table, |c| Ok(row[c].as_ref()), &primary(id)).unwrap()
        })
        .collect()
}

const SHAPES: [&[usize]; 14] = [
    &[1],
    &[2],
    &[3],
    &[4],
    &[5],
    &[6],
    &[7],
    &[8],
    &[10],
    &[11],
    &[14],
    &[15],
    &[16],
    &[14, 6, 11, 15],
];

#[test]
fn varints_order_round_trip_and_reject_non_canonical_forms() {
    let mut rng = Rng(0x7a7);
    let mut values: Vec<i64> = (0..4000)
        .map(|_| int_probe(&mut rng, i64::MIN, i64::MAX))
        .collect();
    values.extend([i64::MIN, i64::MAX, 0, -1, 1]);
    let encoded: Vec<Vec<u8>> = values
        .iter()
        .map(|&v| {
            let mut out = Vec::new();
            key::put_svar(&mut out, v);
            assert_eq!(key::take_svar(&out).unwrap(), (v, &[][..]));
            out
        })
        .collect();
    for (a, ea) in values.iter().zip(&encoded) {
        for (b, eb) in values.iter().zip(&encoded).step_by(7) {
            assert_eq!(a.cmp(b), ea.cmp(eb), "{a} vs {b}");
        }
    }
    let mut out = Vec::new();
    key::put_svar(&mut out, -1);
    assert_eq!(out, [0x7f, 0xff]);
    out.clear();
    key::put_svar(&mut out, -256);
    assert_eq!(out, [0x7e, 0xff, 0x00]);
    out.clear();
    key::put_svar(&mut out, 0);
    assert_eq!(out, [0x80]);
    for unsigned in [0u64, 1, 255, 256, u64::MAX] {
        let mut out = Vec::new();
        key::put_uvar(&mut out, unsigned);
        assert_eq!(key::take_uvar(&out).unwrap(), (unsigned, &[][..]));
    }
    // Leading zero byte, wrong-sign padding, truncation and bad lengths are corrupt.
    for bad in [
        &[0x82, 0x00, 0x05][..],
        &[0x7e, 0xff, 0xff],
        &[0x82, 0x01],
        &[0x89, 0, 0, 0, 0, 0, 0, 0, 0, 1],
        &[0x77],
        &[],
    ] {
        assert!(key::take_svar(bad).is_err(), "{bad:?}");
    }
    for bad in [&[0x01, 0x00][..], &[0x09], &[0x02, 0x01], &[]] {
        assert!(key::take_uvar(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn encoded_order_matches_relational_order_unique_and_not() {
    let table = table();
    for (seed, columns) in SHAPES.iter().enumerate() {
        for unique in [false, true] {
            let mut rng = Rng(0x2e2d_0000 + seed as u64 * 2 + u64::from(unique));
            let index = index(columns.to_vec(), unique);
            let rows: Vec<Vec<Value>> =
                (0..300).map(|id| row(&mut rng, &table, id - 150)).collect();
            let keys = entries(&index, &table, &rows);
            for (ra, (ka, _)) in rows.iter().zip(&keys) {
                let a: Vec<Value> = columns.iter().map(|&c| ra[c].clone()).collect();
                for (rb, (kb, _)) in rows.iter().zip(&keys) {
                    let b: Vec<Value> = columns.iter().map(|&c| rb[c].clone()).collect();
                    let logical = compare(&a, &b);
                    if logical != Ordering::Equal {
                        assert_eq!(logical, ka.cmp(kb), "{columns:?} {a:?} vs {b:?}");
                    } else if !unique || a.contains(&Value::Null) {
                        // Equal values order by primary key through the suffix.
                        assert_eq!(ra[0].as_ref().compare(rb[0].as_ref()).unwrap(), ka.cmp(kb));
                    } else {
                        assert_eq!(ka, kb, "equal unique values share one key");
                    }
                }
            }
        }
    }
}

#[test]
fn components_round_trip_and_recover_the_primary_key() {
    let table = table();
    let mut rng = Rng(0xdec2);
    for unique in [false, true] {
        for columns in SHAPES {
            let index = index(columns.to_vec(), unique);
            for id in 0..200 {
                let id = id * 7919 - 500_000;
                let row = row(&mut rng, &table, id);
                let (key, value) =
                    entry(&index, &table, |c| Ok(row[c].as_ref()), &primary(id)).unwrap();
                assert_eq!(
                    super::primary(&index, &table, &key, &value).unwrap(),
                    primary(id)
                );
                let decoded: Vec<_> = Components::new(&index, &table, &key)
                    .unwrap()
                    .collect::<Result<_>>()
                    .unwrap();
                for (&column, part) in index.columns().iter().zip(decoded) {
                    match (part, &row[column]) {
                        (Component::Null, Value::Null) => {}
                        (Component::Value(got), want) => assert_eq!(got, want.as_ref()),
                        (Component::Escaped, Value::Text(text)) => assert!(text.contains('\0')),
                        (Component::Escaped, Value::Blob(bytes)) => assert!(bytes.contains(&0)),
                        (part, want) => panic!("column {column}: {part:?} for {want:?}"),
                    }
                }
            }
        }
    }
}

fn inside(key: &[u8], (lower, upper): &(Bound<Vec<u8>>, Bound<Vec<u8>>)) -> bool {
    (match lower {
        Bound::Included(l) => key >= l.as_slice(),
        Bound::Excluded(l) => key > l.as_slice(),
        Bound::Unbounded => true,
    }) && (match upper {
        Bound::Included(u) => key <= u.as_slice(),
        Bound::Excluded(u) => key < u.as_slice(),
        Bound::Unbounded => true,
    })
}

fn within(x: &Value, lo: &Bound<Value>, hi: &Bound<Value>) -> bool {
    if *x == Value::Null {
        return false;
    }
    let cmp = |b: &Value| x.as_ref().compare(b.as_ref()).unwrap();
    (match lo {
        Bound::Included(l) => cmp(l) != Ordering::Less,
        Bound::Excluded(l) => cmp(l) == Ordering::Greater,
        Bound::Unbounded => true,
    }) && (match hi {
        Bound::Included(h) => cmp(h) != Ordering::Greater,
        Bound::Excluded(h) => cmp(h) == Ordering::Less,
        Bound::Unbounded => true,
    })
}

/// Every bound shape on the next column, after an equality prefix, for terminated,
/// unterminated (last text or blob of a unique index), tagged and untagged columns.
#[test]
fn bounds_select_exactly_the_matching_entries() {
    let table = table();
    let cases: [(&[usize], bool); 8] = [
        (&[11], false),
        (&[11], true),
        (&[14], true),
        (&[6], true),
        (&[15], true),
        (&[16], false),
        (&[11, 14], true),
        (&[14, 3], false),
    ];
    let mut checked = 0usize;
    for (seed, (columns, unique)) in cases.into_iter().enumerate() {
        let mut rng = Rng(0xb0b2 + seed as u64);
        let index = index(columns.to_vec(), unique);
        let rows: Vec<Vec<Value>> = (0..400).map(|id| row(&mut rng, &table, id)).collect();
        let keys = entries(&index, &table, &rows);
        let last = *columns.last().unwrap();
        for probe_row in rows.iter().take(40) {
            let equal: Vec<Value> = columns[..columns.len() - 1]
                .iter()
                .map(|&c| probe_row[c].clone())
                .collect();
            if equal.contains(&Value::Null) {
                continue;
            }
            let probe = probe_row[last].clone();
            if probe == Value::Null {
                continue;
            }
            let other = rows[rng.below(rows.len() as u64) as usize][last].clone();
            let mut shapes = vec![
                (Bound::Included(probe.clone()), Bound::Unbounded),
                (Bound::Excluded(probe.clone()), Bound::Unbounded),
                (Bound::Unbounded, Bound::Included(probe.clone())),
                (Bound::Unbounded, Bound::Excluded(probe.clone())),
            ];
            if other != Value::Null {
                shapes.push((
                    Bound::Included(probe.clone()),
                    Bound::Included(other.clone()),
                ));
                shapes.push((
                    Bound::Excluded(probe.clone()),
                    Bound::Excluded(other.clone()),
                ));
                shapes.push((
                    Bound::Excluded(other.clone()),
                    Bound::Included(probe.clone()),
                ));
            }
            let equal_refs: Vec<ValueRef<'_>> = equal.iter().map(Value::as_ref).collect();
            for (lo, hi) in shapes {
                let encoded = bounds(
                    &index,
                    &table,
                    &equal_refs,
                    lo.as_ref().map(Value::as_ref),
                    hi.as_ref().map(Value::as_ref),
                )
                .unwrap()
                .unwrap();
                for (row, (key, _)) in rows.iter().zip(&keys) {
                    let prefix_matches = columns[..columns.len() - 1]
                        .iter()
                        .zip(&equal)
                        .all(|(&c, v)| row[c] == *v);
                    let want = prefix_matches && within(&row[last], &lo, &hi);
                    assert_eq!(
                        inside(key, &encoded),
                        want,
                        "{columns:?} {lo:?}..{hi:?} {:?}",
                        row[last]
                    );
                    checked += 1;
                }
            }
            // Equality on every column.
            let mut all = equal_refs.clone();
            all.push(probe.as_ref());
            let encoded = bounds(&index, &table, &all, Bound::Unbounded, Bound::Unbounded)
                .unwrap()
                .unwrap();
            for (row, (key, _)) in rows.iter().zip(&keys) {
                let want = columns
                    .iter()
                    .zip(&all)
                    .all(|(&c, v)| row[c].as_ref() == *v);
                assert_eq!(inside(key, &encoded), want, "{columns:?} = {all:?}");
            }
        }
    }
    assert!(checked > 50_000, "{checked}");
}

#[test]
fn compact_entries_are_smaller_and_corruption_is_rejected() {
    let table = table();
    let v1 = table.clone().with_key_format(KeyFormat::V1);
    let index = index(vec![11, 16], false);
    let row: Vec<Value> = (0..17)
        .map(|c| match c {
            0 => Value::Int64(50_000),
            11 => Value::Int32(7),
            16 => Value::Int64(50_000),
            _ => Value::Null,
        })
        .collect();
    let (compact, _) = entry(&index, &table, |c| Ok(row[c].as_ref()), &primary(50_000)).unwrap();
    let mut long_pk = Vec::new();
    key::encode_value(KeyFormat::V1, &mut long_pk, ValueRef::Int64(50_000)).unwrap();
    let (wide, _) = entry(&index, &v1, |c| Ok(row[c].as_ref()), &long_pk).unwrap();
    // 0x21, uvar(300) = 02 01 2C, svar(7), svar(50000) twice.
    assert_eq!(
        compact,
        [
            0x21, 0x02, 0x01, 0x2c, 0x81, 0x07, 0x82, 0xc3, 0x50, 0x82, 0xc3, 0x50
        ]
    );
    assert_eq!(wide.len(), 9 + (1 + 4) + (1 + 8) + 8);
    // Truncations and a non-canonical integer never decode.
    // Cutting inside the two index components never decodes; the primary-key suffix
    // after them is validated by `primary`.
    for cut in 4..9 {
        let parts: Result<Vec<_>> = Components::new(&index, &table, &compact[..cut])
            .unwrap()
            .collect();
        assert!(parts.is_err(), "cut {cut}");
    }
    let mut bad = compact.clone();
    bad[4..6].copy_from_slice(&[0x82, 0x00]);
    assert!(
        Components::new(&index, &table, &bad)
            .unwrap()
            .collect::<Result<Vec<_>>>()
            .is_err()
    );
    // An unterminated unique text component may not end in a lone 0x00.
    let unique = self::index(vec![14], true);
    let mut key = prefix(KeyFormat::V2, unique.id);
    key.extend([b'a', 0x00]);
    assert!(
        Components::new(&unique, &table, &key)
            .unwrap()
            .collect::<Result<Vec<_>>>()
            .is_err()
    );
    // NULL in a NOT NULL component cannot be encoded.
    let mut nulled = row.clone();
    nulled[11] = Value::Null;
    assert!(entry(&index, &table, |c| Ok(nulled[c].as_ref()), &primary(1)).is_err());
}

#[test]
fn varints_leave_following_components_intact_at_every_width() {
    let suffix = [0xff, 0, 0x80];
    for width in 0..=8 {
        let unsigned = if width == 0 {
            0
        } else {
            1u64 << (8 * (width - 1))
        };
        let mut bytes = Vec::new();
        key::put_uvar(&mut bytes, unsigned);
        bytes.extend_from_slice(&suffix);
        assert_eq!(
            key::take_uvar(&bytes).unwrap(),
            (unsigned, suffix.as_slice())
        );
        for signed in [unsigned.cast_signed(), !unsigned.cast_signed()] {
            bytes.clear();
            key::put_svar(&mut bytes, signed);
            bytes.extend_from_slice(&suffix);
            assert_eq!(key::take_svar(&bytes).unwrap(), (signed, suffix.as_slice()));
        }
    }
}

/// What `IndexCursor::next_covered_values` reads through the general decoder.
fn general<'k>(
    index: &Index,
    table: &TableDefinition,
    key: &'k [u8],
    value: &'k [u8],
) -> Result<Vec<Component<'k>>> {
    let mut parts = Vec::new();
    let primary = visit_primary(index, table, key, value, |part| parts.push(part))?;
    for part in Components::primary(table, primary) {
        parts.push(part?);
    }
    Ok(parts)
}

#[test]
fn integer_entries_decode_as_the_general_decoder_does() {
    let mut rng = Rng(0x1e7);
    let table = table();
    // Integer columns that format 2 stores as varints, nullable and NOT NULL.
    let integers = [2, 3, 4, 8, 10, 11, 12, 16];
    let (mut direct, mut refused) = (0, 0);
    for round in 0..400 {
        let width = 1 + rng.below(3) as usize;
        let start = rng.below(8) as usize;
        let columns: Vec<usize> = (0..width).map(|n| integers[(start + n * 3) % 8]).collect();
        let index = index(columns.clone(), round % 2 == 0);
        let decoder = IntegerEntries::new(&index, &table).expect("integer index");
        let rows: Vec<_> = (0..8)
            .map(|_| {
                let id = int_probe(&mut rng, i64::MIN, i64::MAX);
                row(&mut rng, &table, id)
            })
            .collect();
        for (row, (key, value)) in rows.iter().zip(entries(&index, &table, &rows)) {
            let mut slots = [ValueRef::Null; MAX_INTEGER_PARTS];
            let null = columns.iter().any(|&column| row[column] == Value::Null);
            let decoded = decoder.decode(&key, &value, &mut slots);
            assert_eq!(
                decoded.is_none(),
                null,
                "only NULLs need the general decoder"
            );
            if let Some(values) = decoded {
                let expected = columns
                    .iter()
                    .chain([&0])
                    .map(|&column| row[column].as_ref());
                assert!(values.iter().copied().eq(expected));
            }
            if value.is_empty() {
                // Both decoders refuse a value on an entry that keeps its key in the key.
                let mut slots = [ValueRef::Null; MAX_INTEGER_PARTS];
                assert!(decoder.decode(&key, &[0x80], &mut slots).is_none());
                assert!(general(&index, &table, &key, &[0x80]).is_err());
            }
            // Damaged entries: whatever is accepted, the general decoder reads the same.
            for _ in 0..40 {
                let (mut key, mut value) = (key.clone(), value.clone());
                let target = if value.is_empty() || rng.below(3) != 0 {
                    &mut key
                } else {
                    &mut value
                };
                let at = rng.below(target.len() as u64) as usize;
                match rng.below(4) {
                    0 => target[at] ^= 1 << rng.below(8),
                    1 => target.truncate(at),
                    2 => target.push(rng.next() as u8),
                    _ => target.insert(at, rng.next() as u8),
                }
                let mut slots = [ValueRef::Null; MAX_INTEGER_PARTS];
                let Some(values) = decoder.decode(&key, &value, &mut slots) else {
                    refused += 1;
                    continue;
                };
                direct += 1;
                let parts = general(&index, &table, &key, &value)
                    .expect("the general decoder accepts the entry");
                assert!(
                    parts
                        .into_iter()
                        .eq(values.iter().map(|&value| Component::Value(value))),
                    "{key:02x?} {value:02x?}"
                );
            }
        }
    }
    assert!(direct > 1000 && refused > 1000, "{direct} {refused}");
}

#[test]
fn integer_entries_leave_other_shapes_to_the_general_decoder() {
    let v2 = table();
    // INT8, BOOLEAN, TEXT and BLOB, alone and after an integer.
    for column in [1, 5, 6, 7, 9, 13, 14, 15] {
        assert!(IntegerEntries::new(&index(vec![column], false), &v2).is_none());
        assert!(IntegerEntries::new(&index(vec![16, column], true), &v2).is_none());
    }
    let v1 = table().with_key_format(KeyFormat::V1);
    assert!(IntegerEntries::new(&index(vec![16], false), &v1).is_none());
    // The widest entry that fits, and one component more.
    let fits = vec![2, 3, 4, 8, 10, 11, 12];
    assert!(IntegerEntries::new(&index(fits.clone(), false), &v2).is_some());
    let wide = [fits, vec![16]].concat();
    assert!(IntegerEntries::new(&index(wide, false), &v2).is_none());
}
