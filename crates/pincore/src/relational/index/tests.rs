// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Property tests: the index-key encoding orders exactly as the relational comparison does.

use std::cmp::Ordering;
use std::ops::Bound;

use super::*;
use crate::relational::{Column, Value};

/// A small deterministic generator (SplitMix64), so failures reproduce from the seed.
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

fn table() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("i8", DataType::Int8).nullable(),
            Column::new("i16", DataType::Int16).nullable(),
            Column::new("i32", DataType::Int32).nullable(),
            Column::new("u64", DataType::UInt64).nullable(),
            Column::new("flag", DataType::Boolean).nullable(),
            Column::new("name", DataType::Text).nullable(),
            Column::new("data", DataType::Blob).nullable(),
            Column::new("i64", DataType::Int64).nullable(),
        ],
        vec![0],
    )
    .unwrap()
}

fn index(columns: Vec<usize>, unique: bool) -> Index {
    let mut definition = IndexDefinition::new(columns);
    definition.unique = unique;
    Index {
        id: IndexId(7),
        name: "idx".into(),
        definition,
        state: IndexState::Ready,
        constraint: false,
    }
}

/// Boundary-heavy values: extremes, zero, empty and NUL-containing strings and blobs.
fn value(rng: &mut Rng, kind: DataType) -> Value {
    if rng.below(8) == 0 {
        return Value::Null;
    }
    let pick = rng.below(6);
    match kind {
        DataType::Int8 => Value::Int8(match pick {
            0 => i8::MIN,
            1 => i8::MAX,
            2 => 0,
            3 => -1,
            _ => rng.next() as i8,
        }),
        DataType::Int16 => Value::Int16(match pick {
            0 => i16::MIN,
            1 => i16::MAX,
            2 => 0,
            _ => rng.next() as i16,
        }),
        DataType::Int32 => Value::Int32(match pick {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => -1,
            _ => rng.next() as i32,
        }),
        DataType::Int64 => Value::Int64(match pick {
            0 => i64::MIN,
            1 => i64::MAX,
            2 => 0,
            _ => rng.next() as i64,
        }),
        DataType::UInt64 => Value::UInt64(match pick {
            0 => 0,
            1 => u64::MAX,
            2 => u64::MAX - 1,
            _ => rng.next(),
        }),
        DataType::Boolean => Value::Boolean(rng.below(2) == 1),
        DataType::Text => {
            let alphabet = [
                "", "a", "\0", "a\0", "ab", "b", "\u{ff}", "a\0b", "\0\0", "z",
            ];
            let len = rng.below(3);
            let text: String = (0..len)
                .map(|_| alphabet[rng.below(alphabet.len() as u64) as usize])
                .collect();
            Value::Text(text)
        }
        DataType::Blob => {
            let alphabet = [0x00, 0x01, 0xfe, 0xff, 0x7f];
            let len = rng.below(4);
            Value::Blob(
                (0..len)
                    .map(|_| alphabet[rng.below(alphabet.len() as u64) as usize])
                    .collect(),
            )
        }
        DataType::Float32 | DataType::Float64 => unreachable!("floats are not indexable"),
    }
}

/// The documented order: NULL first, then the relational comparison, component by component.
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

fn row(rng: &mut Rng, table: &TableDefinition, id: i64) -> Vec<Value> {
    let mut row: Vec<Value> = table
        .columns()
        .iter()
        .map(|column| value(rng, column.data_type()))
        .collect();
    row[0] = Value::Int64(id);
    row
}

fn primary(id: i64) -> Vec<u8> {
    let mut key = Vec::new();
    key::encode_value(KeyFormat::V1, &mut key, ValueRef::Int64(id)).unwrap();
    key
}

#[test]
fn encoded_order_matches_relational_order_for_every_type_and_composite() {
    let table = table();
    let shapes: [&[usize]; 8] = [&[1], &[2], &[3], &[4], &[5], &[6], &[7], &[6, 7, 3, 8]];
    for (seed, columns) in shapes.iter().enumerate() {
        let mut rng = Rng(0x5eed_0000 + seed as u64);
        let index = index(columns.to_vec(), false);
        let rows: Vec<Vec<Value>> = (0..400).map(|id| row(&mut rng, &table, id)).collect();
        let entries: Vec<(Vec<Value>, Vec<u8>)> = rows
            .iter()
            .map(|row| {
                let key = entry(
                    &index,
                    &table,
                    |c| Ok(row[c].as_ref()),
                    &primary(match row[0] {
                        Value::Int64(id) => id,
                        _ => unreachable!(),
                    }),
                )
                .unwrap()
                .0;
                let values = columns.iter().map(|&c| row[c].clone()).collect();
                (values, key)
            })
            .collect();
        for (a, ka) in &entries {
            for (b, kb) in &entries {
                let logical = compare(a, b);
                let physical = ka[..ka.len() - 8].cmp(&kb[..kb.len() - 8]);
                assert_eq!(logical, physical, "seed {seed}: {a:?} vs {b:?}");
            }
        }
    }
}

#[test]
fn components_decode_to_the_encoded_values_or_report_escapes() {
    let table = table();
    let index = index(vec![6, 7, 1, 2, 3, 4, 5, 8], false);
    let mut rng = Rng(0xdec0de);
    for id in 0..2000 {
        let row = row(&mut rng, &table, id);
        let (key, value) = entry(&index, &table, |c| Ok(row[c].as_ref()), &primary(id)).unwrap();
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

#[test]
fn unique_entries_omit_the_primary_key_unless_a_component_is_null() {
    let table = table();
    let index = index(vec![6, 1], true);
    let a = [
        Value::Int64(1),
        Value::Int8(5),
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Text("x".into()),
        Value::Null,
        Value::Null,
    ];
    let mut b = a.clone();
    b[0] = Value::Int64(2);
    let ka = entry(&index, &table, |c| Ok(a[c].as_ref()), &primary(1)).unwrap();
    let kb = entry(&index, &table, |c| Ok(b[c].as_ref()), &primary(2)).unwrap();
    assert_eq!(ka.0, kb.0, "equal non-null values share one key");
    assert_ne!(ka.1, kb.1);
    assert!(is_unique_form(&index, &ka.0, &table).unwrap());
    let mut c = a.clone();
    c[1] = Value::Null;
    let mut d = c.clone();
    d[0] = Value::Int64(2);
    let kc = entry(&index, &table, |i| Ok(c[i].as_ref()), &primary(1)).unwrap();
    let kd = entry(&index, &table, |i| Ok(d[i].as_ref()), &primary(2)).unwrap();
    assert_ne!(kc.0, kd.0, "NULL components never collide");
    assert!(kc.1.is_empty());
    assert!(!is_unique_form(&index, &kc.0, &table).unwrap());
    assert_eq!(
        super::primary(&index, &table, &kc.0, &kc.1).unwrap(),
        primary(1)
    );
}

#[test]
fn bounds_select_exactly_the_matching_entries() {
    let table = table();
    let index = index(vec![3, 6], false);
    let mut rng = Rng(0xb0b);
    let rows: Vec<Vec<Value>> = (0..600).map(|id| row(&mut rng, &table, id)).collect();
    let keyed: Vec<(&Vec<Value>, Vec<u8>)> = rows
        .iter()
        .enumerate()
        .map(|(id, row)| {
            let key = entry(&index, &table, |c| Ok(row[c].as_ref()), &primary(id as i64))
                .unwrap()
                .0;
            (row, key)
        })
        .collect();
    let inside = |key: &[u8], (lower, upper): &(Bound<Vec<u8>>, Bound<Vec<u8>>)| {
        (match lower {
            Bound::Included(l) => key >= l.as_slice(),
            Bound::Excluded(l) => key > l.as_slice(),
            Bound::Unbounded => true,
        }) && (match upper {
            Bound::Included(u) => key <= u.as_slice(),
            Bound::Excluded(u) => key < u.as_slice(),
            Bound::Unbounded => true,
        })
    };
    let probes = [i32::MIN, -1, 0, 1, i32::MAX];
    let mut checked = 0;
    for probe in rows
        .iter()
        .map(|r| r[3].clone())
        .chain(probes.map(Value::Int32))
        .take(80)
    {
        let Value::Int32(v) = probe else { continue };
        let cases: [(Bound<i32>, Bound<i32>); 6] = [
            (Bound::Included(v), Bound::Unbounded),
            (Bound::Excluded(v), Bound::Unbounded),
            (Bound::Unbounded, Bound::Included(v)),
            (Bound::Unbounded, Bound::Excluded(v)),
            (Bound::Included(v), Bound::Included(v.saturating_add(1000))),
            (Bound::Excluded(v), Bound::Excluded(v.saturating_add(1000))),
        ];
        for (lo, hi) in cases {
            let encoded = bounds(
                &index,
                &table,
                &[],
                lo.map(ValueRef::Int32),
                hi.map(ValueRef::Int32),
            )
            .unwrap()
            .unwrap();
            for (row, key) in &keyed {
                let want = match row[3] {
                    Value::Int32(x) => {
                        (match lo {
                            Bound::Included(l) => x >= l,
                            Bound::Excluded(l) => x > l,
                            Bound::Unbounded => true,
                        }) && (match hi {
                            Bound::Included(h) => x <= h,
                            Bound::Excluded(h) => x < h,
                            Bound::Unbounded => true,
                        })
                    }
                    _ => false,
                };
                assert_eq!(
                    inside(key, &encoded),
                    want,
                    "{lo:?}..{hi:?} on {:?}",
                    row[3]
                );
                checked += 1;
            }
        }
        // Equality on the first column, every value of the second.
        let encoded = bounds(
            &index,
            &table,
            &[ValueRef::Int32(v)],
            Bound::Unbounded,
            Bound::Unbounded,
        )
        .unwrap()
        .unwrap();
        for (row, key) in &keyed {
            assert_eq!(inside(key, &encoded), row[3] == Value::Int32(v));
        }
    }
    assert!(checked > 10_000);
    assert!(
        bounds(
            &index,
            &table,
            &[ValueRef::Null],
            Bound::Unbounded,
            Bound::Unbounded
        )
        .unwrap()
        .is_none()
    );
    assert!(matches!(
        bounds(
            &index,
            &table,
            &[ValueRef::Int32(1), ValueRef::Text("a")],
            Bound::Included(ValueRef::Int32(1)),
            Bound::Unbounded
        ),
        Err(Error::FieldCount)
    ));
}

#[test]
fn definitions_reject_floats_repeats_and_bad_counts() {
    let table = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("score", DataType::Float64),
        ],
        vec![0],
    )
    .unwrap();
    assert!(IndexDefinition::new(vec![1]).validate(&table).is_err());
    assert!(IndexDefinition::new(vec![0, 0]).validate(&table).is_err());
    assert!(IndexDefinition::new(vec![]).validate(&table).is_err());
    assert!(matches!(
        IndexDefinition::new(vec![5]).validate(&table),
        Err(Error::ColumnOutOfRange)
    ));
    IndexDefinition::new(vec![0])
        .unique()
        .validate(&table)
        .unwrap();
}

#[test]
fn corrupt_entries_are_rejected() {
    let table = table();
    let index = index(vec![6], false);
    let mut key = prefix(KeyFormat::V1, index.id).to_vec();
    for bad in [&[0x02][..], &[0x01, b'a'], &[0x01, 0x00, 0x07]] {
        let mut k = key.clone();
        k.extend_from_slice(bad);
        assert!(
            Components::new(&index, &table, &k)
                .unwrap()
                .next()
                .unwrap()
                .is_err()
        );
    }
    key.extend([0x01, b'a', 0, 0]);
    assert!(matches!(
        super::primary(&index, &table, &key, &[]),
        Err(Error::Corrupt(_))
    ));
    let other = prefix(KeyFormat::V1, IndexId(8)).to_vec();
    assert!(Components::new(&index, &table, &other).is_err());
}
