// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Materialized-result throughput with concurrent workers (Phase 12 stabilization).
//!
//! Uses the five tables of `results` with `PINPROFILE_ROWS` rows each (default 100,000). For
//! every table, result size (`PINPROFILE_SIZES`, default 1, 32, 128, 1,024, 10,000, 100,000) and
//! worker count (`PINPROFILE_WORKERS`, default 1, 4, 8, 16, 32, 64), each worker runs its own
//! session and repeats one owned `execute_prepared` range query at random starts, reads every
//! value and drops the result, for `PINPROFILE_SECONDS` (default 1.5) after a short warm-up.
//! Allocation counting is off while timing so the counting allocator does not serialize workers.
//!
//! Columns: `ops_per_s` and `rows_per_s` across all workers; `p50_ns`, `p95_ns`, `p99_ns` of one
//! whole operation (call, iteration and drop); `cpu_ns_per_op` (user plus system), `minflt_per_op`
//! and `peak_rss_kib` (high-water mark during the cell, after `clear_refs`) from `/proc` on Linux,
//! empty elsewhere; `retained_max` is the largest process-wide result-cache total sampled during
//! the cell. Cells whose concurrent results would exceed about 2 GiB are skipped.
//! `PINPROFILE_CACHE=off` disables the cache.

use std::{
    env, fs,
    hint::black_box,
    path::Path,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

use pincore::relational::{RelationalDatabase, Value};
use pinsql::QueryResult;

use crate::alloc;
use crate::cache_cfg;
use crate::fixture::BenchResult;
use crate::results::{Lcg, build, definition, list, touch_ref};

const SIZES: [u64; 6] = [1, 32, 128, 1_024, 10_000, 100_000];
const WORKERS: [usize; 6] = [1, 4, 8, 16, 32, 64];
const TABLES: [&str; 5] = ["narrow", "wide", "texts", "blobs", "nullable"];
/// Rough per-value footprint of a materialized row value, including TEXT/BLOB payloads.
const VALUE_GUESS: u64 = 96;
const MEMORY_CAP: u64 = 2 << 30;

fn numbers<T>(name: &str, default: &[T]) -> BenchResult<Vec<T>>
where
    T: Copy + std::str::FromStr,
    T::Err: std::error::Error + 'static,
{
    match env::var(name) {
        Ok(v) => Ok(v
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<T>, _>>()?),
        Err(_) => Ok(default.to_vec()),
    }
}

/// Process counters from `/proc` (Linux only): (user+system ns, minor faults).
fn proc_stat() -> Option<(u64, u64)> {
    let stat = fs::read_to_string("/proc/self/stat").ok()?;
    // Fields after the parenthesized command name; minflt is field 10, utime 14, stime 15.
    let rest = &stat[stat.rfind(')')? + 2..];
    let fields: Vec<&str> = rest.split(' ').collect();
    let minflt = fields.get(7)?.parse::<u64>().ok()?;
    let utime = fields.get(11)?.parse::<u64>().ok()?;
    let stime = fields.get(12)?.parse::<u64>().ok()?;
    // Clock ticks are 100 Hz on every mainstream Linux configuration.
    Some(((utime + stime) * 10_000_000, minflt))
}

fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

fn reset_peak_rss() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[rank.min(sorted.len() - 1)]
}

struct Cell {
    ops: u64,
    latencies: Vec<u64>,
}

fn run_cell(
    db: &RelationalDatabase,
    table: &str,
    total: u64,
    size: u64,
    workers: usize,
    duration: Duration,
) -> BenchResult<Cell> {
    let sql = if size == 1 {
        format!("SELECT * FROM {table} WHERE id = ?")
    } else {
        format!("SELECT * FROM {table} WHERE id >= ? AND id < ?")
    };
    let measuring = AtomicBool::new(false);
    let stop = AtomicBool::new(false);
    let ready = AtomicUsize::new(0);
    let outcome: Vec<Result<(u64, Vec<u64>), String>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let (sql, measuring, stop, ready) = (&sql, &measuring, &stop, &ready);
                scope.spawn(move || -> Result<(u64, Vec<u64>), String> {
                    let mut session = cache_cfg::session(db);
                    let mut statement = session.prepare(sql).map_err(|e| e.to_string())?;
                    let mut rng = Lcg(size ^ (w as u64).wrapping_mul(0x9e37_79b9) ^ 0x5bd1);
                    let mut latencies = Vec::with_capacity(1 << 14);
                    let mut ops = 0u64;
                    ready.fetch_add(1, Ordering::Relaxed);
                    while !stop.load(Ordering::Relaxed) {
                        let start = rng.start_in(total, size);
                        let args = if size == 1 {
                            vec![Value::Int64(start as i64)]
                        } else {
                            vec![
                                Value::Int64(start as i64),
                                Value::Int64((start + size) as i64),
                            ]
                        };
                        let t0 = Instant::now();
                        let result = session
                            .execute_prepared(&mut statement, &args)
                            .map_err(|e| e.to_string())?;
                        let QueryResult::Select { rows, .. } = result else {
                            return Err("not a row result".into());
                        };
                        let mut sum = 0u64;
                        let mut count = 0u64;
                        for row in &rows {
                            count += 1;
                            for value in row.iter() {
                                sum = sum.wrapping_add(touch_ref(value));
                            }
                        }
                        drop(rows);
                        let elapsed = t0.elapsed().as_nanos() as u64;
                        black_box(sum);
                        if count != size {
                            return Err(format!("{table}: {count} rows, expected {size}"));
                        }
                        if measuring.load(Ordering::Relaxed) {
                            latencies.push(elapsed);
                            ops += 1;
                        }
                    }
                    Ok((ops, latencies))
                })
            })
            .collect();
        while ready.load(Ordering::Relaxed) < workers {
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(300));
        measuring.store(true, Ordering::Relaxed);
        thread::sleep(duration);
        measuring.store(false, Ordering::Relaxed);
        stop.store(true, Ordering::Relaxed);
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("worker panicked".to_owned()))
            })
            .collect()
    });
    let mut cell = Cell {
        ops: 0,
        latencies: Vec::new(),
    };
    for result in outcome {
        let (ops, latencies) = result.map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        cell.ops += ops;
        cell.latencies.extend(latencies);
    }
    cell.latencies.sort_unstable();
    Ok(cell)
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let tables = list("PINPROFILE_TABLES", &TABLES);
    let total: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let sizes = numbers("PINPROFILE_SIZES", &SIZES)?;
    let workers = numbers("PINPROFILE_WORKERS", &WORKERS)?;
    let seconds: f64 = env::var("PINPROFILE_SECONDS").map_or(Ok(1.5), |v| v.parse())?;
    let duration = Duration::from_secs_f64(seconds);
    let db = build(scratch, &tables, total)?;
    alloc::set_counting(false);
    println!(
        "table,rows,workers,ops,ops_per_s,rows_per_s,p50_ns,p95_ns,p99_ns,cpu_ns_per_op,minflt_per_op,peak_rss_kib,retained_max"
    );
    for table in &tables {
        let width = definition(table)?.columns().len() as u64;
        for &size in sizes.iter().filter(|&&s| s <= total) {
            for &n in &workers {
                if n as u64 * size * width * VALUE_GUESS > MEMORY_CAP {
                    eprintln!("skip {table} rows={size} workers={n}: over memory cap");
                    continue;
                }
                reset_peak_rss();
                let before = proc_stat();
                let sampling = AtomicBool::new(true);
                let retained_max = AtomicUsize::new(0);
                let cell = thread::scope(|scope| {
                    scope.spawn(|| {
                        while sampling.load(Ordering::Relaxed) {
                            retained_max.fetch_max(cache_cfg::retained(), Ordering::Relaxed);
                            thread::sleep(Duration::from_millis(5));
                        }
                    });
                    let cell = run_cell(&db, table, total, size, n, duration);
                    sampling.store(false, Ordering::Relaxed);
                    cell
                })?;
                let after = proc_stat();
                let ops = cell.ops.max(1);
                let (cpu, faults) = match (before, after) {
                    (Some((c0, f0)), Some((c1, f1))) => (
                        format!("{:.0}", (c1 - c0) as f64 / ops as f64),
                        format!("{:.2}", (f1 - f0) as f64 / ops as f64),
                    ),
                    _ => (String::new(), String::new()),
                };
                let rss = peak_rss_kib().map_or(String::new(), |k| k.to_string());
                let secs = duration.as_secs_f64();
                println!(
                    "{table},{size},{n},{},{:.0},{:.0},{},{},{},{cpu},{faults},{rss},{}",
                    cell.ops,
                    cell.ops as f64 / secs,
                    (cell.ops * size) as f64 / secs,
                    percentile(&cell.latencies, 0.50),
                    percentile(&cell.latencies, 0.95),
                    percentile(&cell.latencies, 0.99),
                    retained_max.load(Ordering::Relaxed),
                );
            }
        }
    }
    db.shutdown()?;
    Ok(())
}
