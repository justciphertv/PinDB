// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Stage profile of a non-covering unique-index lookup on the `idxbench` fixture:
//! `items(id BIGINT PRIMARY KEY, email TEXT, grp BIGINT, score BIGINT, note TEXT)` with a unique
//! index on `email`, a composite index on `(grp, score)` and an index on `score`.
//!
//! Each stage adds one step, so adjacent rows split the cost:
//!
//! * `begin`: `begin_read` + `open_table`.
//! * `pk_row`: + borrowed primary-key lookup (`with_row`), reads `score`.
//! * `idx_seek`: + `scan_index` on `email`, cursor built, no entry read.
//! * `idx_entry`: + first entry (index-only, no row read).
//! * `idx_row`: + the entry's row from the same snapshot, reads `score`.
//! * `sql_pk`: `SELECT id, score FROM items WHERE id = $1` via `visit_prepared_ref`.
//! * `sql_unique`: `SELECT id, score FROM items WHERE email = $1` via `visit_prepared_ref`.
//! * `sql_unique_owned`: the same through `execute_prepared` (owned result).
//! * `sql_range_nc`: `SELECT id, note FROM items WHERE score >= $1 AND score < $2`, 32 rows,
//!   non-covering (`note` is not in any index), via `visit_prepared_ref`.
//!
//! Per stage: mean and p50 ns, allocations and bytes per op, buffer-pool hits and misses per
//! op. `PINPROFILE_CACHE_MIB` (default 16), `PINPROFILE_ROWS` (default 100000),
//! `PINPROFILE_TRIALS` (default 5) and `PINPROFILE_STAGE` (one stage only) tune the run.

use std::{env, hint::black_box, ops::Bound, ops::ControlFlow, path::Path, time::Instant};

use pincore::relational::{RelationalDatabase, Value, ValueRef};
use pinsql::{QueryResult, Session};

use crate::alloc;
use crate::fixture::{self, BenchResult};

const OPS: usize = 10_000;
const SPAN: u64 = 32;
const ROW_BYTES: usize = 4096;
const LOAD_BATCH: u64 = 800;
const NOTE: &str = "indexed-fixture-row-note";

fn email_of(id: u64) -> String {
    format!("u{id:08}@x.test")
}

fn score_of(rows: u64, id: u64) -> u64 {
    id * 7919 % rows
}

fn env_or<T: std::str::FromStr>(name: &str, default: T) -> T {
    env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn draws(seed: u64, bound: u64) -> Vec<u64> {
    let mut state = seed | 1;
    (0..OPS)
        .map(|_| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545_F491_4F6C_DD1D) % bound
        })
        .collect()
}

fn load(base: &Path, rows: u64, cache_mib: usize) -> BenchResult<RelationalDatabase> {
    let (tree, wal, start) = fixture::files(base, "lookup")?;
    let max_pages = usize::try_from(rows / 4 + 4096)?;
    let db = RelationalDatabase::create(tree, wal, max_pages, start, fixture::config(cache_mib))?;
    let mut s = Session::new(&db);
    s.execute(
        "CREATE TABLE items (id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, \
         score BIGINT NOT NULL, note TEXT NOT NULL)",
        &[],
    )?;
    s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
    s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
    s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    let groups = (rows / 16).max(1);
    let mut id = 0;
    while id < rows {
        let end = (id + LOAD_BATCH).min(rows);
        let emails: Vec<String> = (id..end).map(email_of).collect();
        let batch: Vec<[ValueRef<'_>; 5]> = (id..end)
            .zip(&emails)
            .map(|(row, email)| {
                [
                    ValueRef::Int64(row as i64),
                    ValueRef::Text(email),
                    ValueRef::Int64((row % groups) as i64),
                    ValueRef::Int64(score_of(rows, row) as i64),
                    ValueRef::Text(NOTE),
                ]
            })
            .collect();
        let mut tx = db.begin_write()?;
        tx.open_table("public", "items")?
            .insert_batch(batch.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}

type Stage<'a> = Box<dyn FnMut(u64) -> BenchResult<()> + 'a>;

struct Sample {
    mean: f64,
    p50: u64,
    allocs: f64,
    bytes: f64,
    hits: f64,
    misses: f64,
}

fn pool(db: &RelationalDatabase) -> BenchResult<(u64, u64)> {
    let stats = db.stats()?.buffer_pool;
    Ok((stats.reads.hits, stats.reads.misses))
}

fn measure(db: &RelationalDatabase, draws: &[u64], stage: &mut Stage<'_>) -> BenchResult<Sample> {
    for &d in draws.iter().take(200) {
        stage(d)?;
    }
    let mut lat = Vec::with_capacity(draws.len());
    let (h0, m0) = pool(db)?;
    let (a0, b0) = alloc::totals();
    alloc::set_counting(true);
    for &d in draws {
        let t = Instant::now();
        stage(d)?;
        lat.push(t.elapsed().as_nanos() as u64);
    }
    alloc::set_counting(false);
    let (a1, b1) = alloc::totals();
    let (h1, m1) = pool(db)?;
    let n = draws.len() as f64;
    let mean = lat.iter().sum::<u64>() as f64 / n;
    lat.sort_unstable();
    Ok(Sample {
        mean,
        p50: lat[lat.len() / 2],
        allocs: (a1 - a0) as f64 / n,
        bytes: (b1 - b0) as f64 / n,
        hits: (h1 - h0) as f64 / n,
        misses: (m1 - m0) as f64 / n,
    })
}

fn score_ok(rows: u64, id: u64, value: ValueRef<'_>) -> BenchResult<()> {
    match value {
        ValueRef::Int64(s) if s as u64 == score_of(rows, id) => Ok(()),
        _ => Err(format!("row {id}: wrong score").into()),
    }
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let rows: u64 = env_or("PINPROFILE_ROWS", 100_000);
    let cache_mib: usize = env_or("PINPROFILE_CACHE_MIB", 16);
    let trials: usize = env_or("PINPROFILE_TRIALS", 5);
    let only = env::var("PINPROFILE_STAGE").ok();
    let db = load(scratch, rows, cache_mib)?;
    let tree_bytes = std::fs::metadata(scratch.join("lookup").join("tree"))?.len();
    println!("# tree_file_bytes={tree_bytes} pages={}", tree_bytes / 8192);

    let email_index = {
        let read = db.begin_read()?;
        let table = read.open_table("public", "items")?;
        table
            .definition()
            .indexes()
            .iter()
            .find(|index| index.name() == "by_email")
            .ok_or("by_email missing")?
            .id()
    };
    // Every score in [0, rows) belongs to exactly one id; ids of a score range are not adjacent,
    // so a range of scores is a non-covering scan over scattered rows.
    let emails: Vec<String> = (0..rows).map(email_of).collect();

    let mut sql_pk = Session::new(&db);
    let mut sql_pk_stmt = sql_pk.prepare("SELECT id, score FROM items WHERE id = $1")?;
    let mut sql_un = Session::new(&db);
    let mut sql_un_stmt = sql_un.prepare("SELECT id, score FROM items WHERE email = $1")?;
    let mut sql_own = Session::new(&db);
    let mut sql_own_stmt = sql_own.prepare("SELECT id, score FROM items WHERE email = $1")?;
    let mut sql_rng = Session::new(&db);
    let mut sql_rng_stmt =
        sql_rng.prepare("SELECT id, note FROM items WHERE score >= $1 AND score < $2")?;
    for (session, stmt, want) in [
        (&mut sql_un, &mut sql_un_stmt, "by_email"),
        (&mut sql_rng, &mut sql_rng_stmt, "by_score"),
    ] {
        let _ = stmt;
        let QueryResult::Select { rows, .. } = session.execute(
            &format!(
                "EXPLAIN {}",
                if want == "by_email" {
                    "SELECT id, score FROM items WHERE email = 'x'"
                } else {
                    "SELECT id, note FROM items WHERE score >= 1 AND score < 2"
                }
            ),
            &[],
        )?
        else {
            return Err("EXPLAIN returned no rows".into());
        };
        let plan: Vec<String> = rows.iter().map(|row| format!("{:?}", row.get(0))).collect();
        let plan = plan.join(" | ");
        if !plan.contains(want) || plan.contains("covering") {
            return Err(format!("unexpected plan: {plan}").into());
        }
        println!("# plan {want}: {plan}");
    }

    let mut stages: Vec<(&str, Stage<'_>)> = vec![
        (
            "begin",
            Box::new(|_| {
                let read = db.begin_read()?;
                black_box(read.open_table("public", "items")?);
                Ok(())
            }),
        ),
        (
            "pk_row",
            Box::new(|id| {
                let read = db.begin_read()?;
                let table = read.open_table("public", "items")?;
                table
                    .with_row(&[ValueRef::Int64(id as i64)], |row| {
                        Ok(score_ok(rows, id, row.get(3)?))
                    })?
                    .ok_or("missing row")??;
                Ok(())
            }),
        ),
        (
            "idx_seek",
            Box::new(|id| {
                let read = db.begin_read()?;
                let table = read.open_table("public", "items")?;
                let email = ValueRef::Text(&emails[id as usize]);
                black_box(table.scan_index(
                    email_index,
                    &[email],
                    Bound::Unbounded,
                    Bound::Unbounded,
                )?);
                Ok(())
            }),
        ),
        (
            "idx_entry",
            Box::new(|id| {
                let read = db.begin_read()?;
                let table = read.open_table("public", "items")?;
                let email = ValueRef::Text(&emails[id as usize]);
                let mut cursor = table
                    .scan_index(email_index, &[email], Bound::Unbounded, Bound::Unbounded)?
                    .ok_or("empty bounds")?;
                black_box(cursor.next_entry()?.ok_or("no entry")?.primary_suffix());
                Ok(())
            }),
        ),
        (
            "idx_row",
            Box::new(|id| {
                let read = db.begin_read()?;
                let table = read.open_table("public", "items")?;
                let email = ValueRef::Text(&emails[id as usize]);
                let mut cursor = table
                    .scan_index(email_index, &[email], Bound::Unbounded, Bound::Unbounded)?
                    .ok_or("empty bounds")?;
                cursor
                    .next_row(|_, row| Ok(score_ok(rows, id, row.get(3)?)))?
                    .ok_or("no entry")??;
                Ok(())
            }),
        ),
        (
            "sql_pk",
            Box::new(|id| {
                let mut ok = false;
                sql_pk.visit_prepared_ref(
                    &mut sql_pk_stmt,
                    &[Value::Int64(id as i64)],
                    ROW_BYTES,
                    |_, row| {
                        ok = score_ok(rows, id, row[1]).is_ok();
                        ControlFlow::Continue(())
                    },
                )?;
                if !ok {
                    return Err("sql_pk mismatch".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_unique",
            Box::new(|id| {
                let mut ok = false;
                sql_un.visit_prepared_ref(
                    &mut sql_un_stmt,
                    &[Value::Text(emails[id as usize].clone())],
                    ROW_BYTES,
                    |_, row| {
                        ok = score_ok(rows, id, row[1]).is_ok();
                        ControlFlow::Continue(())
                    },
                )?;
                if !ok {
                    return Err("sql_unique mismatch".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_unique_owned",
            Box::new(|id| {
                let QueryResult::Select { rows: out, .. } = sql_own.execute_prepared(
                    &mut sql_own_stmt,
                    &[Value::Text(emails[id as usize].clone())],
                )?
                else {
                    return Err("not a SELECT".into());
                };
                if out.len() != 1
                    || out.first().and_then(|row| row.get(1))
                        != Some(pincore::relational::ValueRef::Int64(
                            score_of(rows, id) as i64
                        ))
                {
                    return Err("sql_unique_owned mismatch".into());
                }
                Ok(())
            }),
        ),
        (
            "sql_range_nc",
            Box::new(|start| {
                let start = start % (rows - SPAN);
                let mut count = 0u64;
                sql_rng.visit_prepared_ref(
                    &mut sql_rng_stmt,
                    &[
                        Value::Int64(start as i64),
                        Value::Int64((start + SPAN) as i64),
                    ],
                    ROW_BYTES,
                    |_, _| {
                        count += 1;
                        ControlFlow::Continue(())
                    },
                )?;
                if count != SPAN {
                    return Err("sql_range_nc count".into());
                }
                Ok(())
            }),
        ),
    ];
    if let Some(only) = &only {
        stages.retain(|(name, _)| name == only);
    }
    let mut samples: Vec<Vec<Sample>> = stages.iter().map(|_| Vec::new()).collect();
    for trial in 0..trials {
        let ids = draws(0x9e37_79b9 + trial as u64, rows);
        let order: Vec<usize> = if trial % 2 == 0 {
            (0..stages.len()).collect()
        } else {
            (0..stages.len()).rev().collect()
        };
        for i in order {
            samples[i].push(measure(&db, &ids, &mut stages[i].1)?);
        }
    }
    let p = db.stats()?.buffer_pool;
    println!(
        "# lookup rows={rows} cache_mib={cache_mib} ops={OPS} trials={trials} capacity_pages={} \
         resident={} leaf_loads={} internal_loads={}",
        p.capacity_pages, p.reads.resident_pages, p.leaf_loads, p.internal_loads
    );
    println!(
        "stage,ns_per_op,p50_ns,allocs_per_op,alloc_bytes_per_op,pool_hits_per_op,pool_misses_per_op"
    );
    for ((name, _), runs) in stages.iter().zip(&mut samples) {
        runs.sort_by(|a, b| a.mean.total_cmp(&b.mean));
        let m = &runs[runs.len() / 2];
        println!(
            "{name},{:.1},{},{:.2},{:.1},{:.2},{:.2}",
            m.mean, m.p50, m.allocs, m.bytes, m.hits, m.misses
        );
    }
    Ok(())
}
