// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row encode/decode microbenchmark: the current row format against Row Format 3, with and
//! without its field-offset table. CPU only; the layouts come from real databases created
//! with `create_with_formats`, so the timed code is the engine's own.
//!
//! Output is CSV on stdout: `format,operation,ns_per_row,bytes_per_row`, median of 7 passes
//! over 50,000 rows of a table shaped like the `idxbench` items (`id` key, two BIGINTs, a
//! nullable BOOLEAN and a 40-byte note). Operations: `encode`, `decode_validate` (framing
//! check only), `decode_all` (every column borrowed), `col_grp`, `col_score`, `col_note`
//! (one column after decoding the row), `to_owned`.

use std::{hint::black_box, path::Path, time::Instant};

use pincore::relational::{
    Column, DataType, KeyFormat, RowFormat, RowLayout, TableDefinition, Value, ValueRef,
};

use crate::fixture::{self, BenchResult};

const ROWS: usize = 50_000;
const PASSES: usize = 7;

fn definition() -> BenchResult<TableDefinition> {
    Ok(TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("grp", DataType::Int64),
            Column::new("score", DataType::Int64),
            Column::new("flag", DataType::Boolean).nullable(),
            Column::new("note", DataType::Text),
        ],
        vec![0],
    )?)
}

fn layout(
    base: &Path,
    name: &str,
    key: KeyFormat,
    row: RowFormat,
) -> BenchResult<(RowLayout, pincore::relational::RelationalDatabase)> {
    let (tree, wal, start) = fixture::files(base, name)?;
    let db = pincore::relational::RelationalDatabase::create_with_formats(
        tree,
        wal,
        4096,
        start,
        fixture::config(16),
        key,
        row,
    )?;
    let mut tx = db.begin_write()?;
    tx.create_table("public", "items", definition()?)?;
    tx.commit()?;
    let layout = db
        .begin_read()?
        .open_table("public", "items")?
        .definition()
        .layout()
        .clone();
    Ok((layout, db))
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn time(mut pass: impl FnMut()) -> f64 {
    let samples = (0..PASSES)
        .map(|_| {
            let start = Instant::now();
            pass();
            start.elapsed().as_nanos() as f64 / ROWS as f64
        })
        .collect();
    median(samples)
}

pub(crate) fn run(scratch: &Path) -> BenchResult<()> {
    println!("format,operation,ns_per_row,bytes_per_row");
    let notes: Vec<String> = (0..ROWS).map(|n| format!("{:040}", n * 7919)).collect();
    let rows: Vec<[Value; 5]> = (0..ROWS)
        .map(|n| {
            [
                Value::Int64(n as i64),
                Value::Int64((n % 100) as i64),
                Value::Int64(n as i64 * 3),
                if n % 4 == 0 {
                    Value::Null
                } else {
                    Value::Boolean(n % 2 == 0)
                },
                Value::Text(notes[n].clone()),
            ]
        })
        .collect();
    let formats = [
        ("current", KeyFormat::V2, RowFormat::Current, false),
        ("row3", KeyFormat::V2, RowFormat::V3, false),
        ("row3_offsets", KeyFormat::V2, RowFormat::V3, true),
    ];
    for (name, key, row, offsets) in formats {
        let (layout, db) = layout(scratch, name, key, row)?;
        let layout = layout.with_offset_table(offsets);
        let refs: Vec<Vec<ValueRef<'_>>> = rows
            .iter()
            .map(|r| r.iter().map(Value::as_ref).collect())
            .collect();
        let keys: Vec<_> = {
            let read = db.begin_read()?;
            let table = read.open_table("public", "items")?;
            refs.iter()
                .map(|r| table.prepare_key(&r[..1]))
                .collect::<Result<_, _>>()?
        };
        let encoded: Vec<Vec<u8>> = refs
            .iter()
            .map(|r| layout.encode(r))
            .collect::<Result<_, _>>()?;
        let bytes = encoded.iter().map(Vec::len).sum::<usize>() as f64 / ROWS as f64;
        let report = |op: &str, ns: f64| println!("{name},{op},{ns:.1},{bytes:.2}");

        let mut buffer = Vec::new();
        report(
            "encode",
            time(|| {
                for r in &refs {
                    layout.encode_into(black_box(r), &mut buffer).unwrap();
                    black_box(&buffer);
                }
            }),
        );
        report(
            "decode_validate",
            time(|| {
                for (k, b) in keys.iter().zip(&encoded) {
                    black_box(layout.decode(k.as_bytes(), black_box(b)).unwrap());
                }
            }),
        );
        report(
            "decode_all",
            time(|| {
                for (k, b) in keys.iter().zip(&encoded) {
                    let row = layout.decode(k.as_bytes(), black_box(b)).unwrap();
                    for column in 0..5 {
                        black_box(row.get(column).unwrap());
                    }
                }
            }),
        );
        for (op, column) in [("col_grp", 1), ("col_score", 2), ("col_note", 4)] {
            report(
                op,
                time(|| {
                    for (k, b) in keys.iter().zip(&encoded) {
                        let row = layout.decode(k.as_bytes(), black_box(b)).unwrap();
                        black_box(row.get(column).unwrap());
                    }
                }),
            );
        }
        report(
            "to_owned",
            time(|| {
                for (k, b) in keys.iter().zip(&encoded) {
                    let row = layout.decode(k.as_bytes(), black_box(b)).unwrap();
                    black_box(row.to_owned().unwrap());
                }
            }),
        );
        db.shutdown()?;
    }
    Ok(())
}
