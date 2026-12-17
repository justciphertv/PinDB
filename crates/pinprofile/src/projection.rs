// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Projection-width cost (Phase 13.5 Stage 4B).
//!
//! Six tables (`t_int`, `t_float`, ... ; the bare names are SQL keywords) of `PINPROFILE_ROWS` rows (default 100,000), each with 32 columns (the relational
//! column limit), keyed by `id BIGINT`:
//!
//! * `int`: 31 `BIGINT`.
//! * `float`: 31 `DOUBLE`.
//! * `nullable`: 31 nullable `BIGINT`, every other value NULL.
//! * `text`: 31 `TEXT` of 16 bytes.
//! * `blob`: 31 `BLOB` of 16 bytes.
//! * `mixed`: the five column kinds above in rotation.
//!
//! For each table, projection width (1, 4, 8, 16, 32 and 64 columns; 64 lists every column
//! twice, since a table holds at most 32) and result size (1 row through the primary-key point
//! path, otherwise `id >= ? AND id < ?`), two paths run: `owned` (`execute_prepared`, then every
//! value read, then the result dropped) and `stream` (`visit_prepared_ref`, every value read).
//!
//! Columns: `ns_per_row` and `rows_per_s` over the whole operation; `allocs` and `alloc_bytes`
//! per operation; `peak_bytes` the heap high-water mark of one more operation above its start;
//! `retained_bytes` the result-chunk cache total after the row. An owned cell whose result is
//! refused by `Limits::max_result_bytes` (256 MiB) prints `limit` and is not timed. `PINPROFILE_TABLES`,
//! `PINPROFILE_WIDTHS` and `PINPROFILE_SIZES` restrict the matrix.

use std::{env, hint::black_box, ops::ControlFlow, path::Path, time::Instant};

use pincore::relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef};
use pinsql::{ErrorKind, QueryResult};

use crate::alloc;
use crate::cache_cfg;
use crate::fixture::{BenchResult, config, files};
use crate::results::{Lcg, list};

const TABLES: [&str; 6] = [
    "t_int",
    "t_float",
    "t_nullable",
    "t_text",
    "t_blob",
    "t_mixed",
];
const WIDTHS: [usize; 6] = [1, 4, 8, 16, 32, 64];
const SIZES: [u64; 5] = [1, 32, 1_024, 10_000, 100_000];
const COLUMNS: usize = 32;
const ROW_BYTES: usize = 64 << 10;

/// The kind of column `i` (1..32) of `table`.
fn kind(table: &str, i: usize) -> &'static str {
    match table.trim_start_matches("t_") {
        "mixed" => ["int", "float", "nullable", "text", "blob"][i % 5],
        "int" => "int",
        "float" => "float",
        "nullable" => "nullable",
        "text" => "text",
        _ => "blob",
    }
}

fn definition(table: &str) -> BenchResult<TableDefinition> {
    let columns = std::iter::once(Column::new("id", DataType::Int64))
        .chain((1..COLUMNS).map(|i| {
            let name = format!("c{i}");
            match kind(table, i) {
                "int" => Column::new(name, DataType::Int64),
                "float" => Column::new(name, DataType::Float64),
                "nullable" => Column::new(name, DataType::Int64).nullable(),
                "text" => Column::new(name, DataType::Text),
                _ => Column::new(name, DataType::Blob),
            }
        }))
        .collect();
    Ok(TableDefinition::new(columns, vec![0])?)
}

fn row_of(table: &str, id: u64) -> Vec<Value> {
    let n = id as i64;
    std::iter::once(Value::Int64(n))
        .chain((1..COLUMNS).map(|i| match kind(table, i) {
            "int" => Value::Int64(n ^ i as i64),
            "float" => Value::Float64(n as f64 + i as f64 / 8.0),
            "nullable" if (id + i as u64).is_multiple_of(2) => Value::Null,
            "nullable" => Value::Int64(n + i as i64),
            "text" => Value::Text(format!("{id:010}-{i:05}")),
            _ => Value::Blob(vec![(id as u8) ^ (i as u8); 16]),
        }))
        .collect()
}

fn build(scratch: &Path, tables: &[&str], total: u64) -> BenchResult<RelationalDatabase> {
    let (tree, wal, start) = files(scratch, "projection")?;
    // About 12 text or blob rows per page; leave headroom for splits.
    let pages = usize::try_from((total * tables.len() as u64 / 4).max(60_000))?;
    let db = RelationalDatabase::create(tree, wal, pages, start, config(128))?;
    let mut ddl = db.begin_write()?;
    for table in tables {
        ddl.create_table("public", table, definition(table)?)?;
    }
    ddl.commit()?;
    for table in tables {
        let mut id = 0;
        while id < total {
            let end = (id + 100).min(total);
            let owned: Vec<Vec<Value>> = (id..end).map(|row| row_of(table, row)).collect();
            let refs: Vec<Vec<ValueRef<'_>>> = owned
                .iter()
                .map(|row| row.iter().map(Value::as_ref).collect())
                .collect();
            let mut tx = db.begin_write()?;
            tx.open_table("public", table)?
                .insert_batch(refs.iter().map(Vec::as_slice))?;
            tx.commit()?;
            id = end;
        }
        db.checkpoint()?;
    }
    Ok(db)
}

fn touch(value: &Value) -> u64 {
    match value {
        Value::Int64(v) => *v as u64,
        Value::Float64(v) => v.to_bits(),
        Value::Text(s) => s.len() as u64,
        Value::Blob(b) => b.len() as u64,
        Value::Null => 1,
        _ => 2,
    }
}

fn touch_ref(value: ValueRef<'_>) -> u64 {
    match value {
        ValueRef::Int64(v) => v as u64,
        ValueRef::Float64(v) => v.to_bits(),
        ValueRef::Text(s) => s.len() as u64,
        ValueRef::Blob(b) => b.len() as u64,
        ValueRef::Null => 1,
        _ => 2,
    }
}

fn parsed<T>(name: &str, all: &[T]) -> BenchResult<Vec<T>>
where
    T: Copy + std::str::FromStr,
    T::Err: std::error::Error + 'static,
{
    match env::var(name) {
        Ok(only) => Ok(only
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?),
        Err(_) => Ok(all.to_vec()),
    }
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let tables = list("PINPROFILE_TABLES", &TABLES);
    let widths = parsed("PINPROFILE_WIDTHS", &WIDTHS)?;
    let sizes = parsed("PINPROFILE_SIZES", &SIZES)?;
    let total: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let db = build(scratch, &tables, total)?;
    let mut session = cache_cfg::session(&db);
    println!(
        "table,width,path,rows,ops,ns_per_row,rows_per_s,allocs,alloc_bytes,peak_bytes,retained_bytes"
    );
    for table in &tables {
        for &width in &widths {
            let projection = (0..width)
                .map(|i| match i % COLUMNS {
                    0 => "id".to_owned(),
                    c => format!("c{c}"),
                })
                .collect::<Vec<_>>()
                .join(", ");
            for &size in &sizes {
                if size > total {
                    continue;
                }
                let ops = (400_000 / (size * width.max(4) as u64 / 4)).clamp(8, 20_000);
                let mut statement = session.prepare(&if size == 1 {
                    format!("SELECT {projection} FROM {table} WHERE id = ?")
                } else {
                    format!("SELECT {projection} FROM {table} WHERE id >= ? AND id < ?")
                })?;
                let params = |start: u64| -> Vec<Value> {
                    if size == 1 {
                        vec![Value::Int64(start as i64)]
                    } else {
                        vec![
                            Value::Int64(start as i64),
                            Value::Int64((start + size) as i64),
                        ]
                    }
                };
                let mut rng = Lcg(size ^ width as u64 ^ 0x9e37);

                // owned
                let mut owned = |session: &mut pinsql::Session<'_>, start| -> BenchResult<u64> {
                    let result = match session.execute_prepared(&mut statement, &params(start)) {
                        // A result over `Limits::max_result_bytes` is refused, as it should be.
                        Err(error) if error.kind() == ErrorKind::LimitExceeded => {
                            return Ok(u64::MAX);
                        }
                        other => other?,
                    };
                    let QueryResult::Select { rows, .. } = result else {
                        return Err("not a row result".into());
                    };
                    let mut sum = 0u64;
                    for row in &rows {
                        for value in row {
                            sum = sum.wrapping_add(touch(value));
                        }
                    }
                    black_box(sum);
                    Ok(rows.len() as u64)
                };
                let mut refused = false;
                for _ in 0..ops.min(20) {
                    refused |= owned(&mut session, rng.start_in(total, size))? == u64::MAX;
                }
                if refused {
                    println!("{table},{width},owned,{size},0,limit,,,,,");
                }
                let (c0, b0) = alloc::totals();
                if !refused {
                    let t0 = Instant::now();
                    for _ in 0..ops {
                        let got = owned(&mut session, rng.start_in(total, size))?;
                        if got != size {
                            return Err(format!("{table}/{width} owned: {got} rows").into());
                        }
                    }
                    let elapsed = t0.elapsed();
                    let (c1, b1) = alloc::totals();
                    let base = alloc::reset_peak();
                    owned(&mut session, rng.start_in(total, size))?;
                    let peak = alloc::peak().saturating_sub(base);
                    report(
                        table,
                        width,
                        "owned",
                        size,
                        ops,
                        elapsed,
                        c1 - c0,
                        b1 - b0,
                        peak,
                    );
                }

                // stream
                let mut stream = |session: &mut pinsql::Session<'_>, start| -> BenchResult<u64> {
                    let mut sum = 0u64;
                    let count = session.visit_prepared_ref(
                        &mut statement,
                        &params(start),
                        ROW_BYTES,
                        |_, row| {
                            for value in row {
                                sum = sum.wrapping_add(touch_ref(*value));
                            }
                            ControlFlow::Continue(())
                        },
                    )?;
                    black_box(sum);
                    Ok(count)
                };
                for _ in 0..ops.min(20) {
                    stream(&mut session, rng.start_in(total, size))?;
                }
                let (c0, b0) = alloc::totals();
                let t0 = Instant::now();
                for _ in 0..ops {
                    let got = stream(&mut session, rng.start_in(total, size))?;
                    if got != size {
                        return Err(format!("{table}/{width} stream: {got} rows").into());
                    }
                }
                let elapsed = t0.elapsed();
                let (c1, b1) = alloc::totals();
                let base = alloc::reset_peak();
                stream(&mut session, rng.start_in(total, size))?;
                let peak = alloc::peak().saturating_sub(base);
                report(
                    table,
                    width,
                    "stream",
                    size,
                    ops,
                    elapsed,
                    c1 - c0,
                    b1 - b0,
                    peak,
                );
            }
        }
    }
    drop(session);
    db.shutdown()?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn report(
    table: &str,
    width: usize,
    path: &str,
    size: u64,
    ops: u64,
    elapsed: std::time::Duration,
    allocs: u64,
    bytes: u64,
    peak: usize,
) {
    let rows = (size * ops) as f64;
    let ns = elapsed.as_nanos() as f64;
    println!(
        "{table},{width},{path},{size},{ops},{:.1},{:.0},{:.2},{:.1},{peak},{}",
        ns / rows,
        rows * 1e9 / ns,
        allocs as f64 / ops as f64,
        bytes as f64 / ops as f64,
        cache_cfg::retained(),
    );
}
