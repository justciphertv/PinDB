// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Stage profile of a 32-row primary-key range read, from raw storage to an owned SQL result.
//!
//! Each stage adds one step to the one before it, so the difference between adjacent rows is the
//! cost of that step. Every stage runs one read snapshot per operation, as `sqlbench` does.
//!
//! * `raw_scan`: pincore `Database` cursor over the raw fixture, checks key and balance.
//! * `typed_open`: `begin_read` + `open_table`, no scan.
//! * `typed_scan_setup`: + key-bound encoding and cursor creation, no rows read.
//! * `raw_begin`, `raw_seek`, `raw_get`: raw snapshot only; + cursor to the first entry; a raw
//!   point lookup instead. `typed_point` and `typed_scan_first` are the typed point lookup and
//!   the typed scan up to its first row. Together they split range start-up cost.
//! * `typed_decode`: + `next_row` for every row (row framing validation), no column access.
//! * `typed_borrowed`: + `RowRef::get` for every column (borrowed values, no allocation).
//! * `typed_owned`: + `RowRef::to_owned` (one `Vec` and one `String` per row).
//! * `sql_visit`: prepared statement through `Session::visit_prepared`.
//! * `sql_visit_empty`: `visit_prepared_ref` over an empty range: the fixed per-statement cost.
//! * `sql_visit_borrowed`: prepared statement through `Session::visit_prepared_ref`.
//! * `sql_prepared`: prepared statement through `Session::execute_prepared` (owned result).
//! * `sql_unprepared`: `Session::execute` with the SQL text built per operation.
//!
//! `PINPROFILE_STAGE=<name>` runs one stage only (for sampling profilers) and
//! `PINPROFILE_TRIALS=<n>` sets the trial count.
//!
//! Output is CSV on stdout: `stage,ns_per_op,p50_ns,allocs_per_op,alloc_bytes_per_op`, median
//! over trials. A counting global allocator measures allocations; it adds a few nanoseconds per
//! allocation, so compare stages with each other, not with `sqlbench` numbers. The work
//! directory must come from `PINBENCH_WORK_DIR`.

use std::{
    hint::black_box,
    ops::{Bound, ControlFlow},
    path::Path,
    time::Instant,
};

use pincore::relational::{Value, ValueRef};
use pinsql::{QueryResult, Session};

use crate::alloc;
use crate::fixture::{self, BenchResult, ROWS, balance_of, name_matches};

const SPAN: u64 = 32;
const OPS: usize = 10_000;
const TRIALS: usize = 5;
const ROW_BYTES: usize = 4096;

pub(crate) fn starts(seed: u64) -> Vec<u64> {
    let mut state = seed;
    (0..OPS)
        .map(|_| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545_F491_4F6C_DD1D) % (ROWS - SPAN)
        })
        .collect()
}

fn check(id: u64, row: &[ValueRef<'_>]) -> BenchResult<()> {
    match row {
        [
            ValueRef::Int64(got),
            ValueRef::Text(name),
            ValueRef::Int64(balance),
        ] if *got == i64::try_from(id)?
            && name_matches(id, name.as_bytes())
            && *balance == balance_of(id) =>
        {
            Ok(())
        }
        _ => Err(format!("row {id} mismatch").into()),
    }
}

fn check_view(id: u64, row: pinsql::exec::RowView<'_>) -> BenchResult<()> {
    match (row.len(), row.get(0), row.get(1), row.get(2)) {
        (
            3,
            Some(ValueRef::Int64(got)),
            Some(ValueRef::Text(name)),
            Some(ValueRef::Int64(balance)),
        ) if got == i64::try_from(id)?
            && name_matches(id, name.as_bytes())
            && balance == balance_of(id) =>
        {
            Ok(())
        }
        _ => Err(format!("row {id} mismatch").into()),
    }
}

fn check_owned(id: u64, row: &[Value]) -> BenchResult<()> {
    match row {
        [Value::Int64(got), Value::Text(name), Value::Int64(balance)]
            if *got == i64::try_from(id)?
                && name_matches(id, name.as_bytes())
                && *balance == balance_of(id) =>
        {
            Ok(())
        }
        _ => Err(format!("row {id} mismatch").into()),
    }
}

pub(crate) struct Sample {
    pub(crate) mean: f64,
    pub(crate) p50: u64,
    pub(crate) allocs: f64,
    pub(crate) bytes: f64,
}

pub(crate) fn measure(
    starts: &[u64],
    mut op: impl FnMut(u64) -> BenchResult<()>,
) -> BenchResult<Sample> {
    for &start in &starts[..starts.len().min(500)] {
        op(start)?;
    }
    let mut latencies = Vec::with_capacity(starts.len());
    let (allocs, bytes) = alloc::totals();
    let began = Instant::now();
    for &start in starts {
        let at = Instant::now();
        op(start)?;
        latencies.push(at.elapsed().as_nanos() as u64);
    }
    let total = began.elapsed().as_nanos() as f64;
    let count = starts.len() as f64;
    latencies.sort_unstable();
    Ok(Sample {
        mean: total / count,
        p50: latencies[latencies.len() / 2],
        allocs: (alloc::totals().0 - allocs) as f64 / count,
        bytes: (alloc::totals().1 - bytes) as f64 / count,
    })
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

type Stage<'a> = (&'static str, Box<dyn FnMut(u64) -> BenchResult<()> + 'a>);

pub fn run(scratch: &Path) -> BenchResult<()> {
    let raw = fixture::raw(scratch)?;
    let db = fixture::accounts(scratch)?;
    let mut session = Session::new(&db);
    let mut statement =
        session.prepare("SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?")?;
    let mut borrowed_session = Session::new(&db);
    let mut borrowed_statement = borrowed_session
        .prepare("SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?")?;
    let mut empty_session = Session::new(&db);
    let mut empty_statement =
        empty_session.prepare("SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?")?;
    let mut owned_session = Session::new(&db);
    let mut owned_statement =
        owned_session.prepare("SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?")?;
    let mut text_session = Session::new(&db);
    let params = |start: u64| -> BenchResult<[Value; 2]> {
        Ok([
            Value::Int64(i64::try_from(start)?),
            Value::Int64(i64::try_from(start + SPAN)?),
        ])
    };
    let bounds = |start: u64| -> BenchResult<([ValueRef<'static>; 1], [ValueRef<'static>; 1])> {
        Ok((
            [ValueRef::Int64(i64::try_from(start)?)],
            [ValueRef::Int64(i64::try_from(start + SPAN)?)],
        ))
    };

    let mut stages: Vec<Stage<'_>> = vec![
        (
            "raw_scan",
            Box::new(|start| {
                let tx = raw.begin_read()?;
                let mut cursor = tx.scan(
                    Bound::Included(&start.to_be_bytes()),
                    Bound::Excluded(&(start + SPAN).to_be_bytes()),
                )?;
                let mut id = start;
                while let Some((key, value)) = cursor.next_entry()? {
                    let balance = i64::from_le_bytes(value[8..16].try_into()?);
                    if key != id.to_be_bytes()
                        || balance != balance_of(id)
                        || !name_matches(id, &value[16..])
                    {
                        return Err("raw mismatch".into());
                    }
                    id += 1;
                }
                if id != start + SPAN {
                    return Err("raw count".into());
                }
                Ok(())
            }),
        ),
        (
            "typed_open",
            Box::new(|_| {
                let tx = db.begin_read()?;
                black_box(tx.open_table("public", "accounts")?);
                Ok(())
            }),
        ),
        (
            "typed_scan_setup",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, high) = bounds(start)?;
                black_box(table.scan(Bound::Included(&low), Bound::Excluded(&high))?);
                Ok(())
            }),
        ),
        (
            "raw_begin",
            Box::new(|_| {
                black_box(raw.begin_read()?);
                Ok(())
            }),
        ),
        (
            "raw_seek",
            Box::new(|start| {
                let tx = raw.begin_read()?;
                let mut cursor = tx.scan(
                    Bound::Included(&start.to_be_bytes()),
                    Bound::Excluded(&(start + SPAN).to_be_bytes()),
                )?;
                black_box(cursor.next_entry()?.is_some());
                Ok(())
            }),
        ),
        (
            "raw_get",
            Box::new(|start| {
                let tx = raw.begin_read()?;
                if tx.with_value(&start.to_be_bytes(), |v| v.len())?.is_none() {
                    return Err("raw get missed".into());
                }
                Ok(())
            }),
        ),
        (
            "typed_point",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, _) = bounds(start)?;
                if table
                    .with_row(&low, |row| Ok(black_box(row.get(0).is_ok())))?
                    .is_none()
                {
                    return Err("typed point missed".into());
                }
                Ok(())
            }),
        ),
        (
            "typed_scan_first",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, high) = bounds(start)?;
                let mut cursor = table.scan(Bound::Included(&low), Bound::Excluded(&high))?;
                black_box(cursor.next_row()?.is_some());
                Ok(())
            }),
        ),
        (
            "typed_decode",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, high) = bounds(start)?;
                let mut cursor = table.scan(Bound::Included(&low), Bound::Excluded(&high))?;
                let mut count = 0;
                while let Some(row) = cursor.next_row()? {
                    black_box(&row);
                    count += 1;
                }
                if count != SPAN {
                    return Err("decode count".into());
                }
                Ok(())
            }),
        ),
        (
            "typed_borrowed",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, high) = bounds(start)?;
                let mut cursor = table.scan(Bound::Included(&low), Bound::Excluded(&high))?;
                let mut id = start;
                while let Some(row) = cursor.next_row()? {
                    check(id, &[row.get(0)?, row.get(1)?, row.get(2)?])?;
                    id += 1;
                }
                if id != start + SPAN {
                    return Err("borrowed count".into());
                }
                Ok(())
            }),
        ),
        (
            "typed_owned",
            Box::new(|start| {
                let tx = db.begin_read()?;
                let table = tx.open_table("public", "accounts")?;
                let (low, high) = bounds(start)?;
                let mut cursor = table.scan(Bound::Included(&low), Bound::Excluded(&high))?;
                let mut id = start;
                while let Some(row) = cursor.next_row()? {
                    check_owned(id, &row.to_owned()?)?;
                    id += 1;
                }
                if id != start + SPAN {
                    return Err("owned count".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_visit",
            Box::new(|start| {
                let mut id = start;
                let mut failed = false;
                let count = session.visit_prepared(
                    &mut statement,
                    &params(start)?,
                    ROW_BYTES,
                    |_, row| {
                        if check_owned(id, row).is_err() {
                            failed = true;
                            return ControlFlow::Break(());
                        }
                        id += 1;
                        ControlFlow::Continue(())
                    },
                )?;
                if failed || count != SPAN {
                    return Err("visit mismatch".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_visit_empty",
            Box::new(|start| {
                // Fixed per-statement cost: the same statement over a range past the last row.
                let empty = start + ROWS;
                let count = empty_session.visit_prepared_ref(
                    &mut empty_statement,
                    &params(empty)?,
                    ROW_BYTES,
                    |_, _| ControlFlow::Continue(()),
                )?;
                if count != 0 {
                    return Err("empty range returned rows".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_visit_borrowed",
            Box::new(|start| {
                let mut id = start;
                let mut failed = false;
                let count = borrowed_session.visit_prepared_ref(
                    &mut borrowed_statement,
                    &params(start)?,
                    ROW_BYTES,
                    |_, row| {
                        if check(id, row).is_err() {
                            failed = true;
                            return ControlFlow::Break(());
                        }
                        id += 1;
                        ControlFlow::Continue(())
                    },
                )?;
                if failed || count != SPAN {
                    return Err("borrowed visit mismatch".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_prepared",
            Box::new(|start| {
                let result =
                    owned_session.execute_prepared(&mut owned_statement, &params(start)?)?;
                let QueryResult::Select { rows, .. } = result else {
                    return Err("expected rows".into());
                };
                if rows.len() as u64 != SPAN {
                    return Err("prepared count".into());
                }
                for (offset, row) in rows.iter().enumerate() {
                    check_view(start + offset as u64, row)?;
                }
                Ok(())
            }),
        ),
        (
            "sql_unprepared",
            Box::new(|start| {
                let sql = format!(
                    "SELECT id, name, balance FROM accounts WHERE id >= {start} AND id < {}",
                    start + SPAN
                );
                let result = text_session.execute(&sql, &[])?;
                let QueryResult::Select { rows, .. } = result else {
                    return Err("expected rows".into());
                };
                if rows.len() as u64 != SPAN {
                    return Err("unprepared count".into());
                }
                for (offset, row) in rows.iter().enumerate() {
                    check_view(start + offset as u64, row)?;
                }
                Ok(())
            }),
        ),
    ];

    if let Ok(only) = std::env::var("PINPROFILE_STAGE") {
        stages.retain(|(name, _)| *name == only);
        if stages.is_empty() {
            return Err(format!("unknown PINPROFILE_STAGE {only:?}").into());
        }
    }
    let mut samples: Vec<Vec<Sample>> = stages.iter().map(|_| Vec::new()).collect();
    let trials = match std::env::var("PINPROFILE_TRIALS") {
        Ok(value) => value.parse()?,
        Err(_) => TRIALS,
    };
    for trial in 0..trials {
        let ids = starts(0x2000 + trial as u64);
        // Alternate stage order per trial so no stage always runs on the warmest cache.
        let order: Vec<usize> = if trial % 2 == 0 {
            (0..stages.len()).collect()
        } else {
            (0..stages.len()).rev().collect()
        };
        for index in order {
            samples[index].push(measure(&ids, &mut stages[index].1)?);
        }
    }
    println!("# rowprofile rows={ROWS} span={SPAN} ops={OPS} trials={trials}");
    let pool = db.stats()?.buffer_pool;
    println!(
        "# relational buffer pool: capacity={} resident={} hits={} misses={} collisions={} \
         evictions={} leaf_loads={} internal_loads={}",
        pool.capacity_pages,
        pool.reads.resident_pages,
        pool.reads.hits,
        pool.reads.misses,
        pool.collisions,
        pool.evictions,
        pool.leaf_loads,
        pool.internal_loads,
    );
    println!("stage,ns_per_op,p50_ns,allocs_per_op,alloc_bytes_per_op");
    for ((name, _), runs) in stages.iter().zip(&samples) {
        let mean = median(&mut runs.iter().map(|s| s.mean).collect::<Vec<_>>());
        let p50 = median(&mut runs.iter().map(|s| s.p50 as f64).collect::<Vec<_>>());
        let allocs = median(&mut runs.iter().map(|s| s.allocs).collect::<Vec<_>>());
        let bytes = median(&mut runs.iter().map(|s| s.bytes).collect::<Vec<_>>());
        println!("{name},{mean:.1},{p50:.0},{allocs:.1},{bytes:.0}");
    }
    Ok(())
}
