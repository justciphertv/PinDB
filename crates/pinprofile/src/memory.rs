// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Peak heap of one full-table SELECT over the 100,000-row `accounts` fixture, per result path.
//!
//! * `owned`: `Session::execute_prepared`, which collects every row into a `QueryResult`.
//! * `visit`: `Session::visit_prepared`, one owned row at a time.
//! * `visit_ref`: `Session::visit_prepared_ref`, borrowed values.
//! * `visit_limit`: `visit_prepared_ref` with `LIMIT 10`, which stops the scan early.
//!
//! The statement is prepared and run once before measuring so that descriptor and statement
//! caches are warm. `peak_bytes` is the highest heap size above the size when the run started,
//! from the counting allocator; it includes buffer-pool pages read during the scan, which are
//! bounded by the fixture's 16 MiB cache budget. Output is CSV on stdout:
//! `path,rows,peak_bytes,retained_bytes,allocs,alloc_bytes`; `retained_bytes` is the heap still
//! held after the run (cache growth), which should be near zero once caches are warm.

use std::{hint::black_box, ops::ControlFlow, path::Path};

use pinsql::{QueryResult, Session};

use crate::alloc;
use crate::fixture::{self, BenchResult, ROWS};

const ROW_BYTES: usize = 4096;

pub fn run(scratch: &Path) -> BenchResult<()> {
    let db = fixture::accounts(scratch)?;
    let mut session = Session::new(&db);
    println!("path,rows,peak_bytes,retained_bytes,allocs,alloc_bytes");
    for (path, sql) in [
        ("owned", "SELECT id, name, balance FROM accounts"),
        ("visit", "SELECT id, name, balance FROM accounts"),
        ("visit_ref", "SELECT id, name, balance FROM accounts"),
        (
            "visit_limit",
            "SELECT id, name, balance FROM accounts LIMIT 10",
        ),
    ] {
        let mut statement = session.prepare(sql)?;
        let mut once = |session: &mut Session<'_>| -> BenchResult<u64> {
            Ok(match path {
                "owned" => match session.execute_prepared(&mut statement, &[])? {
                    QueryResult::Select { rows, .. } => black_box(rows).len() as u64,
                    _ => return Err("not a row result".into()),
                },
                "visit" => session.visit_prepared(&mut statement, &[], ROW_BYTES, |_, row| {
                    black_box(row);
                    ControlFlow::Continue(())
                })?,
                _ => session.visit_prepared_ref(&mut statement, &[], ROW_BYTES, |_, row| {
                    black_box(row);
                    ControlFlow::Continue(())
                })?,
            })
        };
        once(&mut session)?;
        let base = alloc::reset_peak();
        let (calls, bytes) = alloc::totals();
        let rows = once(&mut session)?;
        let peak = alloc::peak().saturating_sub(base);
        let retained = alloc::live().saturating_sub(base);
        let (calls_after, bytes_after) = alloc::totals();
        let expected = if path == "visit_limit" { 10 } else { ROWS };
        if rows != expected {
            return Err(format!("{path}: {rows} rows, expected {expected}").into());
        }
        println!(
            "{path},{rows},{peak},{retained},{},{}",
            calls_after - calls,
            bytes_after - bytes
        );
    }
    drop(session);
    db.shutdown()?;
    Ok(())
}
