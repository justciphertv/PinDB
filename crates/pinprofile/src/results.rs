// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Materialized-result cost by table shape and result size (Phase 12G).
//!
//! Five 100,000-row tables, each keyed by `id BIGINT`:
//!
//! * `narrow`: `id, v BIGINT` (primitive only).
//! * `wide`: `id` plus 15 `BIGINT` columns.
//! * `texts`: `id, a TEXT` (48 bytes) `, b TEXT` (12 bytes).
//! * `blobs`: `id, payload BLOB` (256 bytes).
//! * `nullable`: `id, a BIGINT NULL` (every 2nd row NULL) `, b TEXT NULL` (every 3rd row NULL).
//!
//! For each table and result size (1 row through the point fast path; 32, 128, 1,024, 10,000
//! and 100,000 rows through `id >= ? AND id < ?`) two paths run:
//!
//! * `owned`: `execute_prepared`; `exec_ns` is the call (scan plus materialization), `iter_ns`
//!   reads every value of the returned rows, `drop_ns` drops the result. The first row is only
//!   available when the call returns, so `first_row_ns == exec_ns`.
//! * `stream`: `visit_prepared_ref`; `exec_ns` is the whole visit including reading every value,
//!   `first_row_ns` the time to the first callback.
//!
//! `allocs` and `alloc_bytes` are per operation (call plus iteration plus drop) from the counting
//! allocator, which adds a few nanoseconds per allocation. `peak_bytes` is the heap high-water
//! mark of one more operation above its starting size. The source compiles against both the
//! nested (`Vec<Vec<Value>>`) and contiguous (`Rows`) result layouts so one file measures both.
//! Output is CSV on stdout. `PINPROFILE_TABLES` (comma list) and `PINPROFILE_SIZES` restrict the
//! matrix; `PINPROFILE_CACHE=off` disables the result-chunk cache. `retained_bytes` is the
//! process-wide cache total after the row and `rss_kib` the
//! process resident set after it (Linux only).

use std::{
    env,
    hint::black_box,
    ops::ControlFlow,
    path::Path,
    time::{Duration, Instant},
};

use pincore::relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef};
use pinsql::{QueryResult, Session};

use crate::cache_cfg;

use crate::alloc;
use crate::fixture::{BenchResult, config, files};

const ROWS: u64 = 100_000;
const SIZES: [u64; 6] = [1, 32, 128, 1_024, 10_000, 100_000];
const TABLES: [&str; 5] = ["narrow", "wide", "texts", "blobs", "nullable"];
const ROW_BYTES: usize = 64 << 10;

pub(crate) fn definition(table: &str) -> BenchResult<TableDefinition> {
    let id = Column::new("id", DataType::Int64);
    let columns = match table {
        "narrow" => vec![id, Column::new("v", DataType::Int64)],
        "wide" => std::iter::once(id)
            .chain((1..16).map(|i| Column::new(format!("c{i}"), DataType::Int64)))
            .collect(),
        "texts" => vec![
            id,
            Column::new("a", DataType::Text),
            Column::new("b", DataType::Text),
        ],
        "blobs" => vec![id, Column::new("payload", DataType::Blob)],
        "nullable" => vec![
            id,
            Column::new("a", DataType::Int64).nullable(),
            Column::new("b", DataType::Text).nullable(),
        ],
        _ => return Err(format!("unknown table {table}").into()),
    };
    Ok(TableDefinition::new(columns, vec![0])?)
}

/// Owned values of row `id` of `table`.
pub(crate) fn row_of(table: &str, id: u64) -> Vec<Value> {
    let key = Value::Int64(id as i64);
    let n = id as i64;
    match table {
        "narrow" => vec![key, Value::Int64(n.wrapping_mul(31))],
        "wide" => std::iter::once(key)
            .chain((1..16).map(|i| Value::Int64(n ^ i)))
            .collect(),
        "texts" => vec![
            key,
            Value::Text(format!("{id:08}-{}", "t".repeat(39))),
            Value::Text(format!("name{id:08}")),
        ],
        "blobs" => vec![key, Value::Blob(vec![(id % 251) as u8; 256])],
        _ => vec![
            key,
            if id.is_multiple_of(2) {
                Value::Null
            } else {
                Value::Int64(n)
            },
            if id.is_multiple_of(3) {
                Value::Null
            } else {
                Value::Text(format!("n{id}"))
            },
        ],
    }
}

pub(crate) fn build(
    scratch: &Path,
    tables: &[&str],
    total: u64,
) -> BenchResult<RelationalDatabase> {
    let (tree, wal, start) = files(scratch, "results")?;
    // Pages: room for the largest table shape (wide, about 30 rows per page) plus headroom.
    let pages = usize::try_from((total * tables.len() as u64 / 8).max(120_000))?;
    let db = RelationalDatabase::create(tree, wal, pages, start, config(128))?;
    let mut ddl = db.begin_write()?;
    for table in tables {
        ddl.create_table("public", table, definition(table)?)?;
    }
    ddl.commit()?;
    for table in tables {
        let mut id = 0;
        while id < total {
            let end = (id + 1_000).min(total);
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
    }
    db.checkpoint()?;
    Ok(db)
}

/// Touches every value so iteration cannot be optimized out.
pub(crate) fn touch(value: &Value) -> u64 {
    match value {
        Value::Int64(v) => *v as u64,
        Value::Text(s) => s.len() as u64,
        Value::Blob(b) => b.len() as u64,
        Value::Null => 1,
        _ => 2,
    }
}

fn touch_ref(value: ValueRef<'_>) -> u64 {
    match value {
        ValueRef::Int64(v) => v as u64,
        ValueRef::Text(s) => s.len() as u64,
        ValueRef::Blob(b) => b.len() as u64,
        ValueRef::Null => 1,
        _ => 2,
    }
}

pub(crate) struct Lcg(pub(crate) u64);

impl Lcg {
    fn start(&mut self, size: u64) -> u64 {
        self.start_in(ROWS, size)
    }

    pub(crate) fn start_in(&mut self, total: u64, size: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 17) % (total - size + 1)
    }
}

/// Resident set size in KiB after the row's operations (Linux `/proc`; empty elsewhere).
fn rss_kib() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1).map(str::to_owned))
        })
        .unwrap_or_default()
}

pub(crate) fn list<'a>(name: &str, all: &'a [&'a str]) -> Vec<&'a str> {
    match env::var(name) {
        Ok(only) => all
            .iter()
            .copied()
            .filter(|t| only.split(',').any(|o| o == *t))
            .collect(),
        Err(_) => all.to_vec(),
    }
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let tables = list("PINPROFILE_TABLES", &TABLES);
    let sizes: Vec<u64> = match env::var("PINPROFILE_SIZES") {
        Ok(only) => only.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => SIZES.to_vec(),
    };
    let db = build(scratch, &tables, ROWS)?;
    let mut session = cache_cfg::session(&db);
    println!(
        "table,path,rows,ops,exec_ns,iter_ns,drop_ns,first_row_ns,rows_per_s,allocs,alloc_bytes,peak_bytes,retained_bytes,rss_kib"
    );
    for table in &tables {
        for &size in &sizes {
            let ops = (400_000 / size).clamp(10, 20_000);
            let mut statement = session.prepare(&if size == 1 {
                format!("SELECT * FROM {table} WHERE id = ?")
            } else {
                format!("SELECT * FROM {table} WHERE id >= ? AND id < ?")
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

            // owned
            let mut once = |session: &mut Session<'_>,
                            start: u64,
                            timing: &mut [Duration; 3]|
             -> BenchResult<u64> {
                let args = params(start);
                let t0 = Instant::now();
                let result = session.execute_prepared(&mut statement, &args)?;
                let t1 = Instant::now();
                let QueryResult::Select { rows, .. } = result else {
                    return Err("not a row result".into());
                };
                let mut sum = 0u64;
                let mut count = 0u64;
                for row in &rows {
                    count += 1;
                    for value in row.iter() {
                        sum = sum.wrapping_add(touch(value));
                    }
                }
                black_box(sum);
                let t2 = Instant::now();
                drop(rows);
                let t3 = Instant::now();
                timing[0] += t1 - t0;
                timing[1] += t2 - t1;
                timing[2] += t3 - t2;
                Ok(count)
            };
            let mut rng = Lcg(size ^ 0x9e37);
            let mut warm = [Duration::ZERO; 3];
            for _ in 0..ops.min(50) {
                once(&mut session, rng.start(size), &mut warm)?;
            }
            let mut timing = [Duration::ZERO; 3];
            let (c0, b0) = alloc::totals();
            for _ in 0..ops {
                let got = once(&mut session, rng.start(size), &mut timing)?;
                if got != size {
                    return Err(format!("{table} owned: {got} rows, expected {size}").into());
                }
            }
            let (c1, b1) = alloc::totals();
            let base = alloc::reset_peak();
            once(&mut session, rng.start(size), &mut warm)?;
            let peak = alloc::peak().saturating_sub(base);
            let per = |d: Duration| d.as_nanos() as f64 / ops as f64;
            let exec = per(timing[0]);
            let total = exec + per(timing[1]) + per(timing[2]);
            println!(
                "{table},owned,{size},{ops},{exec:.1},{:.1},{:.1},{exec:.1},{:.0},{:.2},{:.1},{peak},{},{}",
                per(timing[1]),
                per(timing[2]),
                size as f64 * 1e9 / total,
                (c1 - c0) as f64 / ops as f64,
                (b1 - b0) as f64 / ops as f64,
                cache_cfg::retained(),
                rss_kib(),
            );

            // stream
            let mut first = Duration::ZERO;
            let mut whole = Duration::ZERO;
            let mut visit = |session: &mut Session<'_>,
                             start: u64,
                             first: &mut Duration,
                             whole: &mut Duration|
             -> BenchResult<u64> {
                let args = params(start);
                let mut sum = 0u64;
                let mut seen: Option<Instant> = None;
                let t0 = Instant::now();
                let count =
                    session.visit_prepared_ref(&mut statement, &args, ROW_BYTES, |_, row| {
                        if seen.is_none() {
                            seen = Some(Instant::now());
                        }
                        for value in row.iter() {
                            sum = sum.wrapping_add(touch_ref(*value));
                        }
                        ControlFlow::Continue(())
                    })?;
                let t1 = Instant::now();
                black_box(sum);
                *first += seen.unwrap_or(t1) - t0;
                *whole += t1 - t0;
                Ok(count)
            };
            let (mut wf, mut ww) = (Duration::ZERO, Duration::ZERO);
            for _ in 0..ops.min(50) {
                visit(&mut session, rng.start(size), &mut wf, &mut ww)?;
            }
            let (c0, b0) = alloc::totals();
            for _ in 0..ops {
                let got = visit(&mut session, rng.start(size), &mut first, &mut whole)?;
                if got != size {
                    return Err(format!("{table} stream: {got} rows, expected {size}").into());
                }
            }
            let (c1, b1) = alloc::totals();
            let base = alloc::reset_peak();
            visit(&mut session, rng.start(size), &mut wf, &mut ww)?;
            let peak = alloc::peak().saturating_sub(base);
            let exec = per(whole);
            println!(
                "{table},stream,{size},{ops},{exec:.1},0,0,{:.1},{:.0},{:.2},{:.1},{peak},{},{}",
                per(first),
                size as f64 * 1e9 / exec,
                (c1 - c0) as f64 / ops as f64,
                (b1 - b0) as f64 / ops as f64,
                cache_cfg::retained(),
                rss_kib(),
            );
        }
    }
    drop(session);
    db.shutdown()?;
    Ok(())
}
