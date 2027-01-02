// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Stage profile of an unprepared primary-key point read: the SQL text is built per operation,
//! as `sqlbench`'s `sql_unprepared` path does, and each stage adds one step to the one before it.
//!
//! * `format`: build the SQL text only.
//! * `tokenize`: + `pinsql::tokenize`.
//! * `parse`: `pinsql::parse` (tokenizes internally) instead of `tokenize`.
//! * `begin_read`: + a read snapshot, as `Session::execute` takes before binding.
//! * `bind`: + `pinsql::bind` against that snapshot's catalog.
//! * `prepare`: `pinsql::prepare` (parse, bind and plan) against the snapshot.
//! * `execute`: `Session::execute`, end to end, with the row check.
//! * `prepared`: `Session::execute_prepared` on a statement prepared once, for reference.
//!
//! Output is CSV on stdout: `stage,ns_per_op,p50_ns,allocs_per_op,alloc_bytes_per_op`, median
//! over trials, with the same caveats as `pinprofile rows`.

use std::{hint::black_box, path::Path};

use pincore::relational::{Value, ValueRef};
use pinsql::{Limits, QueryResult, Session};

use crate::fixture::{self, BenchResult, ROWS, balance_of, name_matches};
use crate::rows::{Sample, measure, starts};

const TRIALS: usize = 5;

type Stage<'a> = (&'static str, Box<dyn FnMut(u64) -> BenchResult<()> + 'a>);

fn check(id: u64, result: QueryResult) -> BenchResult<()> {
    match result {
        QueryResult::Select { rows, .. } => match (rows.len(), rows.first()) {
            (1, Some(row)) => match (row.len(), row.get(0), row.get(1), row.get(2)) {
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
            },
            _ => Err(format!("{} rows for {id}", rows.len()).into()),
        },
        _ => Err("not a row result".into()),
    }
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let db = fixture::accounts(scratch)?;
    let limits = Limits::DEFAULT;
    let mut session = Session::new(&db);
    let mut prepared_session = Session::new(&db);
    let mut statement =
        prepared_session.prepare("SELECT id, name, balance FROM accounts WHERE id = ?")?;

    let mut stages: Vec<Stage<'_>> = vec![
        (
            "format",
            Box::new(|id| {
                black_box(sql_text(id));
                Ok(())
            }),
        ),
        (
            "tokenize",
            Box::new(|id| {
                black_box(pinsql::tokenize(&sql_text(id), &limits)?);
                Ok(())
            }),
        ),
        (
            "parse",
            Box::new(|id| {
                black_box(pinsql::parse(&sql_text(id), &limits)?);
                Ok(())
            }),
        ),
        (
            "begin_read",
            Box::new(|id| {
                let parsed = pinsql::parse(&sql_text(id), &limits)?;
                let read = db.begin_read()?;
                black_box((parsed, read));
                Ok(())
            }),
        ),
        (
            "bind",
            Box::new(|id| {
                let parsed = pinsql::parse(&sql_text(id), &limits)?;
                let mut read = db.begin_read()?;
                black_box(pinsql::bind(&parsed, &mut read)?);
                Ok(())
            }),
        ),
        (
            "prepare",
            Box::new(|id| {
                let mut read = db.begin_read()?;
                black_box(pinsql::prepare(&sql_text(id), &limits, &mut read)?);
                Ok(())
            }),
        ),
        (
            "execute",
            Box::new(|id| check(id, session.execute(&sql_text(id), &[])?)),
        ),
        (
            "prepared",
            Box::new(|id| {
                let params = [Value::Int64(i64::try_from(id)?)];
                check(
                    id,
                    prepared_session.execute_prepared(&mut statement, &params)?,
                )
            }),
        ),
    ];

    let only = std::env::var("PINPROFILE_STAGE").ok();
    let trials = std::env::var("PINPROFILE_TRIALS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(TRIALS);
    println!("stage,ns_per_op,p50_ns,allocs_per_op,alloc_bytes_per_op");
    for (name, op) in &mut stages {
        if only.as_deref().is_some_and(|only| only != *name) {
            continue;
        }
        let mut samples: Vec<Sample> = Vec::with_capacity(trials);
        for trial in 0..trials {
            let ids: Vec<u64> = starts(0x2000 + trial as u64)
                .iter()
                .map(|id| id % ROWS)
                .collect();
            samples.push(measure(&ids, &mut **op)?);
        }
        let mut means: Vec<f64> = samples.iter().map(|sample| sample.mean).collect();
        let mut p50s: Vec<f64> = samples.iter().map(|sample| sample.p50 as f64).collect();
        let mut allocs: Vec<f64> = samples.iter().map(|sample| sample.allocs).collect();
        let mut bytes: Vec<f64> = samples.iter().map(|sample| sample.bytes).collect();
        println!(
            "{name},{:.1},{:.0},{:.1},{:.0}",
            mid(&mut means),
            mid(&mut p50s),
            mid(&mut allocs),
            mid(&mut bytes)
        );
    }
    drop(stages);
    drop(session);
    drop(prepared_session);
    db.shutdown()?;
    Ok(())
}

fn sql_text(id: u64) -> String {
    format!("SELECT id, name, balance FROM accounts WHERE id = {id}")
}

fn mid(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}
