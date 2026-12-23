// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Cancellation latency: how long a running full scan takes to stop after its token is cancelled.
//!
//! Builds `accounts(id BIGINT PRIMARY KEY, name TEXT, balance BIGINT)` with `--rows` rows
//! (default 1,000,000), then repeatedly runs `SELECT id, name, balance FROM accounts WHERE
//! balance < 0` (a full scan that matches nothing) on one thread while another thread cancels it
//! after `--delay-ms` (default 20). It measures from the `cancel` call to the statement's
//! `Cancelled` error, for the fused pipeline (`execute`) and for the operator tree (the same scan
//! under `ORDER BY balance DESC`, which runs through a sort operator).
//!
//! Output: one CSV line per run, `path,run,stop_us`, then `path,max_us,p50_us`. The work
//! directory must come from `PINBENCH_WORK_DIR`. Acceptance (Phase 14A): every stop within 10 ms.

use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::BufferPoolConfig,
    database::TransactionConfig,
    relational::{Column, DataType, RelationalDatabase, TableDefinition, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{CancelToken, ErrorKind, Session};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Config {
    rows: u64,
    runs: usize,
    delay_ms: u64,
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        rows: 1_000_000,
        runs: 20,
        delay_ms: 20,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--rows" => config.rows = value()?.parse()?,
            "--runs" => config.runs = value()?.parse()?,
            "--delay-ms" => config.delay_ms = value()?.parse()?,
            other => {
                return Err(format!(
                    "unknown flag {other}; usage: cancelbench [--rows N] [--runs N] [--delay-ms N]"
                )
                .into());
            }
        }
    }
    Ok(config)
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(scratch: &Scratch, rows: u64) -> BenchResult<RelationalDatabase> {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [0x5c; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 64 << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let db = RelationalDatabase::create(
        scratch.0.join("tree"),
        scratch.0.join("wal"),
        rows.div_ceil(32) as usize + 128,
        start,
        config,
    )?;
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
            Column::new("balance", DataType::Int64),
        ],
        vec![0],
    )?;
    let mut ddl = db.begin_write()?;
    ddl.create_table("public", "accounts", definition)?;
    ddl.commit()?;
    let mut id = 0;
    while id < rows {
        let end = (id + 1_000).min(rows);
        let names: Vec<String> = (id..end).map(|row| format!("account-{row:08}")).collect();
        let batch: Vec<[ValueRef<'_>; 3]> = (id..end)
            .zip(&names)
            .map(|(row, name)| {
                let row = i64::try_from(row).expect("row fits i64");
                [
                    ValueRef::Int64(row),
                    ValueRef::Text(name),
                    ValueRef::Int64(row % 10_000),
                ]
            })
            .collect();
        let mut tx = db.begin_write()?;
        tx.open_table("public", "accounts")?
            .insert_batch(batch.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}

/// Runs `sql` while another thread cancels it after `delay`; returns microseconds from the
/// `cancel` call to the error.
fn stop_time(db: &RelationalDatabase, sql: &str, delay: Duration) -> BenchResult<f64> {
    let token = CancelToken::new();
    let mut session = Session::new(db);
    session.set_cancel_token(Some(token.clone()));
    let (sent, received) = mpsc::channel();
    let canceller = thread::spawn(move || {
        thread::sleep(delay);
        let at = Instant::now();
        token.cancel();
        sent.send(at).expect("main thread waits");
    });
    let outcome = session.execute(sql, &[]);
    let done = Instant::now();
    canceller.join().map_err(|_| "canceller panicked")?;
    let cancelled_at = received.recv()?;
    match outcome {
        Err(error) if error.kind() == ErrorKind::Cancelled => {}
        Err(error) => return Err(format!("{sql}: {error}").into()),
        Ok(_) => {
            return Err(format!("{sql} finished before the cancel; raise --rows").into());
        }
    }
    Ok(done.saturating_duration_since(cancelled_at).as_secs_f64() * 1e6)
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let base = PathBuf::from(
        env::var_os("PINBENCH_WORK_DIR")
            .ok_or("PINBENCH_WORK_DIR is not set; point it at the benchmark volume")?,
    );
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let scratch = Scratch(base.join(format!("cancelbench-{}-{nonce}", std::process::id())));
    fs::create_dir(&scratch.0)?;
    let db = fixture(&scratch, config.rows)?;
    let paths: &[(&str, &str)] = &[
        (
            "fused_scan",
            "SELECT id, name, balance FROM accounts WHERE balance < 0",
        ),
        (
            "operator_sort",
            "SELECT id, name, balance FROM accounts WHERE balance < 0 ORDER BY balance DESC",
        ),
    ];
    println!("path,run,stop_us");
    let mut summary = Vec::new();
    for (path, sql) in paths {
        let mut stops = Vec::with_capacity(config.runs);
        for run in 0..config.runs {
            let stop = stop_time(&db, sql, Duration::from_millis(config.delay_ms))?;
            println!("{path},{run},{stop:.1}");
            stops.push(stop);
        }
        stops.sort_by(f64::total_cmp);
        summary.push((*path, stops[stops.len() - 1], stops[stops.len() / 2]));
    }
    println!("path,max_us,p50_us");
    for (path, max, p50) in summary {
        println!("{path},{max:.1},{p50:.1}");
    }
    Ok(())
}
