// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! SQL benchmark for PinSQL against the same `accounts` fixture on each path.
//!
//! Workloads (one fixture table, `accounts(id BIGINT PRIMARY KEY, name TEXT, balance BIGINT)`):
//! `point_read`, `range_read` (32 rows) and `update_one` (one row by primary key).
//!
//! Paths, each on its own freshly built fixture so no path sees another's writes:
//! * `raw_autocommit`: pincore `Database`, one `begin_read` or `begin_write` per operation.
//! * `raw_read_txn`: pincore `Database`, one read transaction held for a whole trial. Reads only.
//! * `relational_typed`: `RelationalDatabase` typed API, one transaction per operation.
//! * `sql_unprepared`: `Session::execute` with the SQL text built per operation.
//! * `sql_prepared`: `Session::prepare` once, then `execute_prepared` per operation.
//! * `sql_visit`: the prepared range consumed through `Session::visit_prepared` (range only).
//! * `sql_visit_ref`: the prepared range through `Session::visit_prepared_ref`, borrowed values.
//!
//! Every operation checks the row it returned (identity and values). Read checks run inside the
//! timed loop. Write checks read the row back after the timed section.
//!
//! Output: stdout gets a `#` header and the CSV `workload,path,rows,ops,ns_per_op,p50_ns,p99_ns`,
//! where each value is the median over trials. Stderr gets the same columns per trial, prefixed by
//! `trial`. The work directory must come from `PINBENCH_WORK_DIR`. Run
//! `pwsh -NoProfile -File benchmarks/bench-env.ps1 -WorkDir <dir> -MinFreeGiB 2` first and save its
//! output with the CSVs. See `docs/SQL_BENCHMARKS.md`.

use std::{
    cell::Cell, env, error::Error, fs, ops::Bound, ops::ControlFlow, path::PathBuf,
    process::Command, time::Instant, time::SystemTime, time::UNIX_EPOCH,
};

use std::collections::BTreeMap;

use pincore::{
    btree::BufferPoolConfig,
    database::{Database, TransactionConfig},
    relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{QueryResult, Session};

type BenchResult<T> = Result<T, Box<dyn Error>>;

const READ_SPAN: u64 = 32;
/// Row budget for `sql_visit`: three value slots plus a short name.
const VISIT_ROW_BYTES: usize = 4096;
const BASE_OPS: usize = 10_000;
const BASE_UPDATE_OPS: usize = 300;
const DEFAULT_ROWS: u64 = 100_000;
const DEFAULT_TRIALS: usize = 3;
const DEFAULT_CACHE_MIB: usize = 16;

struct Config {
    rows: u64,
    trials: usize,
    read_ops: usize,
    update_ops: usize,
    cache_mib: usize,
    device_label: String,
}

fn usage() -> &'static str {
    "usage: sqlbench [--rows N] [--trials N] [--ops N] [--update-ops N] [--cache-mib N] \
     [--device-label TEXT]\n  PINBENCH_WORK_DIR must name an existing directory."
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        rows: DEFAULT_ROWS,
        trials: DEFAULT_TRIALS,
        read_ops: BASE_OPS,
        update_ops: BASE_UPDATE_OPS,
        cache_mib: DEFAULT_CACHE_MIB,
        device_label: "unspecified (see env CSV from bench-env.ps1)".to_owned(),
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("{flag} needs a value\n{}", usage()))
        };
        match flag.as_str() {
            "--rows" => config.rows = value()?.parse()?,
            "--trials" => config.trials = value()?.parse()?,
            "--ops" => config.read_ops = value()?.parse()?,
            "--update-ops" => config.update_ops = value()?.parse()?,
            "--cache-mib" => config.cache_mib = value()?.parse()?,
            "--device-label" => config.device_label = value()?,
            "--help" | "-h" => return Err(usage().into()),
            other => return Err(format!("unknown argument {other}\n{}", usage()).into()),
        }
    }
    if !(READ_SPAN..=u64::from(u32::MAX)).contains(&config.rows) {
        return Err(format!("--rows must be between {READ_SPAN} and {}", u32::MAX).into());
    }
    if config.trials == 0 || config.read_ops == 0 || config.update_ops == 0 {
        return Err("--trials, --ops and --update-ops must be positive".into());
    }
    if config.cache_mib == 0 {
        return Err("--cache-mib must be positive".into());
    }
    Ok(config)
}

/// A fixed PRNG so every trial and path draws the same ids.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }
}

/// The fixture row for `id`: a deterministic name and balance.
fn name_of(id: u64) -> String {
    format!("acct-{id:08}")
}

/// Whether `name` equals [`name_of`]`(id)`. Checks run inside timed loops, so this formats the
/// digits by hand instead of allocating; `benchmarks/sqlite-sqlbench.c` does the same.
fn name_matches(id: u64, name: &[u8]) -> bool {
    let [b'a', b'c', b'c', b't', b'-', digits @ ..] = name else {
        return false;
    };
    let mut rest = id;
    let mut expected = [b'0'; 8];
    for slot in expected.iter_mut().rev() {
        *slot = b'0' + (rest % 10) as u8;
        rest /= 10;
    }
    rest == 0 && digits == expected
}

fn balance_of(id: u64) -> i64 {
    i64::try_from((id * 37) % 100_003).expect("small balance")
}

/// Raw value encoding: id (8 bytes BE), balance (8 bytes LE), then the name bytes.
fn raw_value(id: u64, balance: i64) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(16 + 13);
    bytes.extend_from_slice(&id.to_be_bytes());
    bytes.extend_from_slice(&balance.to_le_bytes());
    bytes.extend_from_slice(name_of(id).as_bytes());
    bytes
}

fn raw_key(id: u64) -> [u8; 8] {
    id.to_be_bytes()
}

/// Decodes a raw value and checks its embedded id and name. Returns the balance.
fn check_raw(id: u64, bytes: &[u8]) -> BenchResult<i64> {
    if bytes.len() < 16 {
        return Err(format!("raw row for {id} is too short").into());
    }
    let stored_id = u64::from_be_bytes(bytes[0..8].try_into()?);
    let balance = i64::from_le_bytes(bytes[8..16].try_into()?);
    if stored_id != id {
        return Err(format!("raw row identity {stored_id} for key {id}").into());
    }
    if !name_matches(id, &bytes[16..]) {
        return Err(format!("raw row name mismatch for {id}").into());
    }
    Ok(balance)
}

fn check_typed(id: u64, row: &[Value], balance: i64) -> BenchResult<()> {
    let ok = match row {
        [Value::Int64(got), Value::Text(name), Value::Int64(stored)] => {
            *got == i64::try_from(id)? && name_matches(id, name.as_bytes()) && *stored == balance
        }
        _ => false,
    };
    if !ok {
        return Err(format!("typed row for {id} is {row:?}, expected balance {balance}").into());
    }
    Ok(())
}

fn check_view(id: u64, row: pinsql::exec::RowView<'_>, balance: i64) -> BenchResult<()> {
    let ok = match (row.len(), row.get(0), row.get(1), row.get(2)) {
        (
            3,
            Some(ValueRef::Int64(got)),
            Some(ValueRef::Text(name)),
            Some(ValueRef::Int64(stored)),
        ) => got == i64::try_from(id)? && name_matches(id, name.as_bytes()) && stored == balance,
        _ => false,
    };
    if !ok {
        return Err(format!("row for {id} is {row:?}, expected balance {balance}").into());
    }
    Ok(())
}

fn check_ref(id: u64, row: &[ValueRef<'_>], balance: i64) -> BenchResult<()> {
    let ok = match row {
        [
            ValueRef::Int64(got),
            ValueRef::Text(name),
            ValueRef::Int64(stored),
        ] => *got == i64::try_from(id)? && name_matches(id, name.as_bytes()) && *stored == balance,
        _ => false,
    };
    if !ok {
        return Err(format!("borrowed row for {id} is {row:?}, expected balance {balance}").into());
    }
    Ok(())
}

fn check_rows(result: QueryResult, ids: &[u64], balances: &[i64]) -> BenchResult<()> {
    let QueryResult::Select { rows, .. } = result else {
        return Err("expected a SELECT result".into());
    };
    if rows.len() != ids.len() {
        return Err(format!("expected {} rows, got {}", ids.len(), rows.len()).into());
    }
    for ((row, id), balance) in rows.iter().zip(ids).zip(balances) {
        check_view(*id, row, *balance)?;
    }
    Ok(())
}

fn fixture_config(cache_mib: usize) -> TransactionConfig {
    TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: cache_mib << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    }
}

/// Scratch directory for one run, created exclusively and removed when the run ends.
struct Scratch {
    directory: PathBuf,
    /// Numbers each fixture directory, so the same path name can be built more than once.
    fixtures: Cell<u32>,
}

impl Scratch {
    fn create() -> BenchResult<Self> {
        let base = PathBuf::from(
            env::var_os("PINBENCH_WORK_DIR")
                .ok_or("PINBENCH_WORK_DIR is not set; point it at the benchmark volume")?,
        );
        if !base.is_dir() {
            return Err(format!("PINBENCH_WORK_DIR {} is not a directory", base.display()).into());
        }
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let directory = base.join(format!("sqlbench-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory)?;
        Ok(Self {
            directory,
            fixtures: Cell::new(0),
        })
    }

    fn files(&self, name: &str) -> BenchResult<(PathBuf, PathBuf, WalStart)> {
        let number = self.fixtures.get();
        self.fixtures.set(number + 1);
        let directory = self.directory.join(format!("{name}-{number}"));
        fs::create_dir(&directory)?;
        let start = WalStart {
            identity: WalIdentity {
                database_id: [0x5b; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        };
        Ok((directory.join("tree"), directory.join("wal"), start))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // The directory was created exclusively for this run.
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn max_pages(rows: u64) -> usize {
    rows.div_ceil(32) as usize + 128
}

/// Builds the raw fixture: keys are big-endian ids, so key order equals id order.
fn raw_fixture(scratch: &Scratch, config: &Config) -> BenchResult<Database> {
    let (tree, wal, start) = scratch.files("raw")?;
    let db = Database::create(
        tree,
        wal,
        max_pages(config.rows),
        start,
        fixture_config(config.cache_mib),
    )?;
    let mut id = 0;
    while id < config.rows {
        let end = (id + 1_000).min(config.rows);
        let mut tx = db.begin_write()?;
        for row in id..end {
            tx.put(&raw_key(row), &raw_value(row, balance_of(row)))?;
        }
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}

/// Builds the relational fixture with the same logical rows.
fn relational_fixture(scratch: &Scratch, config: &Config) -> BenchResult<RelationalDatabase> {
    let (tree, wal, start) = scratch.files("relational")?;
    let db = RelationalDatabase::create(
        tree,
        wal,
        max_pages(config.rows),
        start,
        fixture_config(config.cache_mib),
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
    while id < config.rows {
        let end = (id + 1_000).min(config.rows);
        let names: Vec<String> = (id..end).map(name_of).collect();
        let rows: Vec<[ValueRef<'_>; 3]> = (id..end)
            .zip(&names)
            .map(|(row, name)| {
                [
                    ValueRef::Int64(i64::try_from(row).expect("row fits i64")),
                    ValueRef::Text(name),
                    ValueRef::Int64(balance_of(row)),
                ]
            })
            .collect();
        let mut tx = db.begin_write()?;
        tx.open_table("public", "accounts")?
            .insert_batch(rows.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}

/// Median-of-trials summary for one workload and path.
#[derive(Clone, Copy)]
struct Trial {
    mean_ns: f64,
    p50_ns: u64,
    p99_ns: u64,
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    // Nearest rank: the smallest value with at least pct% of samples at or below it.
    let rank = (sorted.len() * pct).div_ceil(100).max(1);
    sorted[rank - 1]
}

fn summarize(latencies: &mut [u64]) -> Trial {
    let total: u128 = latencies.iter().map(|&ns| u128::from(ns)).sum();
    latencies.sort_unstable();
    Trial {
        mean_ns: total as f64 / latencies.len() as f64,
        p50_ns: percentile(latencies, 50),
        p99_ns: percentile(latencies, 99),
    }
}

fn median_f64(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}

fn median_u64(values: &mut [u64]) -> u64 {
    values.sort_unstable();
    values[values.len() / 2]
}

/// Records one trial, then prints its per-trial row to stderr.
fn record(
    trials: &mut Vec<Trial>,
    workload: &str,
    path: &str,
    index: usize,
    rows: u64,
    ops: usize,
    trial: Trial,
) {
    eprintln!(
        "trial,{workload},{path},{index},{rows},{ops},{:.1},{},{}",
        trial.mean_ns, trial.p50_ns, trial.p99_ns
    );
    trials.push(trial);
}

/// Prints the median row across trials to stdout.
fn print_median(workload: &str, path: &str, rows: u64, ops: usize, trials: &[Trial]) {
    let mut means: Vec<f64> = trials.iter().map(|t| t.mean_ns).collect();
    let mut p50: Vec<u64> = trials.iter().map(|t| t.p50_ns).collect();
    let mut p99: Vec<u64> = trials.iter().map(|t| t.p99_ns).collect();
    println!(
        "{workload},{path},{rows},{ops},{:.1},{},{}",
        median_f64(&mut means),
        median_u64(&mut p50),
        median_u64(&mut p99)
    );
}

/// Times `count` calls of `op`, returning per-call nanoseconds.
fn time_ops(count: usize, mut op: impl FnMut(usize) -> BenchResult<()>) -> BenchResult<Vec<u64>> {
    let mut latencies = Vec::with_capacity(count);
    for index in 0..count {
        let started = Instant::now();
        op(index)?;
        latencies.push(u64::try_from(started.elapsed().as_nanos())?);
    }
    Ok(latencies)
}

fn trial_ids(seed: u64, rows: u64, count: usize) -> Vec<u64> {
    let mut rng = Rng(seed | 1);
    (0..count).map(|_| rng.below(rows)).collect()
}

fn range_starts(seed: u64, rows: u64, count: usize) -> Vec<u64> {
    let mut rng = Rng(seed | 1);
    (0..count).map(|_| rng.below(rows - READ_SPAN)).collect()
}

fn update_balance(trial: usize, index: usize) -> i64 {
    i64::try_from(trial as u64 * 1_000_000_000 + index as u64 + 1).expect("update value")
}

/// The value each updated id must hold after a trial. Ids can repeat within a trial, so the last
/// write to an id wins.
fn last_writes(trial: usize, ids: &[u64]) -> BTreeMap<u64, i64> {
    ids.iter()
        .enumerate()
        .map(|(index, &id)| (id, update_balance(trial, index)))
        .collect()
}

/// Workloads for the raw pincore path. `per_op` selects a fresh transaction for each operation.
fn run_raw(
    db: &Database,
    config: &Config,
    per_op: bool,
    path: &str,
    results: &mut Vec<(String, String, u64, usize, Vec<Trial>)>,
) -> BenchResult<()> {
    let rows = config.rows;
    let mut point = Vec::new();
    let mut range = Vec::new();
    for trial in 0..config.trials {
        let ids = trial_ids(0x1000 + trial as u64, rows, config.read_ops);
        let starts = range_starts(0x2000 + trial as u64, rows, config.read_ops);
        let shared = if per_op { None } else { Some(db.begin_read()?) };
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let found = match &shared {
                Some(tx) => tx.get(&raw_key(id))?,
                None => db.begin_read()?.get(&raw_key(id))?,
            };
            let bytes = found.ok_or_else(|| format!("raw point read missed {id}"))?;
            if check_raw(id, &bytes)? != balance_of(id) {
                return Err(format!("raw point read balance for {id}").into());
            }
            Ok(())
        })?;
        record(
            &mut point,
            "point_read",
            path,
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );

        let mut latencies = time_ops(starts.len(), |index| {
            let start = starts[index];
            let owned;
            let tx = match &shared {
                Some(tx) => tx,
                None => {
                    owned = db.begin_read()?;
                    &owned
                }
            };
            let mut cursor = tx.scan(
                Bound::Included(&raw_key(start)),
                Bound::Excluded(&raw_key(start + READ_SPAN)),
            )?;
            let mut count = 0;
            while let Some((key, value)) = cursor.next_entry()? {
                let id = start + count;
                if key != raw_key(id) {
                    return Err(format!("raw range key {key:?} at position {count}").into());
                }
                if check_raw(id, value)? != balance_of(id) {
                    return Err(format!("raw range balance for {id}").into());
                }
                count += 1;
            }
            if count != READ_SPAN {
                return Err(format!("raw range {start} returned {count} rows").into());
            }
            Ok(())
        })?;
        record(
            &mut range,
            "range_read",
            path,
            trial,
            rows,
            starts.len(),
            summarize(&mut latencies),
        );
    }
    results.push((
        "point_read".into(),
        path.into(),
        rows,
        config.read_ops,
        point,
    ));
    results.push((
        "range_read".into(),
        path.into(),
        rows,
        config.read_ops,
        range,
    ));
    Ok(())
}

/// Raw update path: one write transaction per update, put and commit.
fn run_raw_update(
    db: &Database,
    config: &Config,
    results: &mut Vec<(String, String, u64, usize, Vec<Trial>)>,
) -> BenchResult<()> {
    let rows = config.rows;
    let mut trials = Vec::new();
    for trial in 0..config.trials {
        let ids = trial_ids(0x3000 + trial as u64, rows, config.update_ops);
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let balance = update_balance(trial, index);
            let mut tx = db.begin_write()?;
            tx.put(&raw_key(id), &raw_value(id, balance))?;
            tx.commit()?;
            Ok(())
        })?;
        // Untimed read-back: each updated row must hold the value just written.
        for (&id, &balance) in &last_writes(trial, &ids) {
            let found = db
                .begin_read()?
                .get(&raw_key(id))?
                .ok_or("raw update row missing")?;
            if check_raw(id, &found)? != balance {
                return Err(format!("raw update not visible for {id}").into());
            }
        }
        record(
            &mut trials,
            "update_one",
            "raw_autocommit",
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );
    }
    results.push((
        "update_one".into(),
        "raw_autocommit".into(),
        rows,
        config.update_ops,
        trials,
    ));
    Ok(())
}

/// Typed relational path: one read or write transaction per operation.
fn run_typed(
    db: &RelationalDatabase,
    config: &Config,
    results: &mut Vec<(String, String, u64, usize, Vec<Trial>)>,
) -> BenchResult<()> {
    let rows = config.rows;
    let path = "relational_typed";
    let (mut point, mut range, mut update) = (Vec::new(), Vec::new(), Vec::new());
    for trial in 0..config.trials {
        let ids = trial_ids(0x1000 + trial as u64, rows, config.read_ops);
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let tx = db.begin_read()?;
            let table = tx.open_table("public", "accounts")?;
            let row = table
                .get(&[ValueRef::Int64(i64::try_from(id)?)])?
                .ok_or_else(|| format!("typed point read missed {id}"))?;
            check_typed(id, &row, balance_of(id))
        })?;
        record(
            &mut point,
            "point_read",
            path,
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );

        let starts = range_starts(0x2000 + trial as u64, rows, config.read_ops);
        let mut latencies = time_ops(starts.len(), |index| {
            let start = starts[index];
            let tx = db.begin_read()?;
            let table = tx.open_table("public", "accounts")?;
            let low = [ValueRef::Int64(i64::try_from(start)?)];
            let high = [ValueRef::Int64(i64::try_from(start + READ_SPAN)?)];
            let mut cursor = table.scan(Bound::Included(&low), Bound::Excluded(&high))?;
            let mut count = 0;
            while let Some(row) = cursor.next_row()? {
                let id = start + count;
                check_typed(id, &row.to_owned()?, balance_of(id))?;
                count += 1;
            }
            if count != READ_SPAN {
                return Err(format!("typed range {start} returned {count} rows").into());
            }
            Ok(())
        })?;
        record(
            &mut range,
            "range_read",
            path,
            trial,
            rows,
            starts.len(),
            summarize(&mut latencies),
        );
    }
    results.push((
        "point_read".into(),
        path.into(),
        rows,
        config.read_ops,
        point,
    ));
    results.push((
        "range_read".into(),
        path.into(),
        rows,
        config.read_ops,
        range,
    ));

    for trial in 0..config.trials {
        let ids = trial_ids(0x3000 + trial as u64, rows, config.update_ops);
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let balance = update_balance(trial, index);
            let mut tx = db.begin_write()?;
            {
                let mut table = tx.open_table("public", "accounts")?;
                let key = [ValueRef::Int64(i64::try_from(id)?)];
                let name = name_of(id);
                table.update(
                    &key,
                    &[
                        ValueRef::Int64(i64::try_from(id)?),
                        ValueRef::Text(&name),
                        ValueRef::Int64(balance),
                    ],
                )?;
            }
            tx.commit()?;
            Ok(())
        })?;
        for (&id, &balance) in &last_writes(trial, &ids) {
            let tx = db.begin_read()?;
            let table = tx.open_table("public", "accounts")?;
            let row = table
                .get(&[ValueRef::Int64(i64::try_from(id)?)])?
                .ok_or("typed update row missing")?;
            check_typed(id, &row, balance)?;
        }
        record(
            &mut update,
            "update_one",
            path,
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );
    }
    results.push((
        "update_one".into(),
        path.into(),
        rows,
        config.update_ops,
        update,
    ));
    Ok(())
}

fn point_sql(id: u64) -> String {
    format!("SELECT id, name, balance FROM accounts WHERE id = {id}")
}

fn range_sql(start: u64) -> String {
    format!(
        "SELECT id, name, balance FROM accounts WHERE id >= {start} AND id < {}",
        start + READ_SPAN
    )
}

fn update_sql(id: u64, balance: i64) -> String {
    format!("UPDATE accounts SET balance = {balance} WHERE id = {id}")
}

fn expect_affected(result: QueryResult, expected: u64) -> BenchResult<()> {
    match result {
        QueryResult::Affected(count) if count == expected => Ok(()),
        other => Err(format!("expected {expected} affected rows, got {other:?}").into()),
    }
}

/// Unprepared and prepared SQL paths. Each uses one `Session` in autocommit mode.
fn run_sql(
    db: &RelationalDatabase,
    config: &Config,
    prepared: bool,
    results: &mut Vec<(String, String, u64, usize, Vec<Trial>)>,
) -> BenchResult<()> {
    let rows = config.rows;
    let path = if prepared {
        "sql_prepared"
    } else {
        "sql_unprepared"
    };
    let mut session = Session::new(db);
    let mut point_statement = if prepared {
        Some(session.prepare("SELECT id, name, balance FROM accounts WHERE id = ?")?)
    } else {
        None
    };
    let mut range_statement = if prepared {
        Some(session.prepare("SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?")?)
    } else {
        None
    };
    let mut update_statement = if prepared {
        Some(session.prepare("UPDATE accounts SET balance = ? WHERE id = ?")?)
    } else {
        None
    };

    let (mut point, mut range, mut update) = (Vec::new(), Vec::new(), Vec::new());
    let mut visit = Vec::new();
    let mut visit_ref = Vec::new();
    for trial in 0..config.trials {
        let ids = trial_ids(0x1000 + trial as u64, rows, config.read_ops);
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let result = match point_statement.as_mut() {
                Some(statement) => {
                    session.execute_prepared(statement, &[Value::Int64(i64::try_from(id)?)])?
                }
                None => session.execute(&point_sql(id), &[])?,
            };
            check_rows(result, &[id], &[balance_of(id)])
        })?;
        record(
            &mut point,
            "point_read",
            path,
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );

        let starts = range_starts(0x2000 + trial as u64, rows, config.read_ops);
        let mut latencies = time_ops(starts.len(), |index| {
            let start = starts[index];
            let result = match range_statement.as_mut() {
                Some(statement) => session.execute_prepared(
                    statement,
                    &[
                        Value::Int64(i64::try_from(start)?),
                        Value::Int64(i64::try_from(start + READ_SPAN)?),
                    ],
                )?,
                None => session.execute(&range_sql(start), &[])?,
            };
            let span_ids: Vec<u64> = (start..start + READ_SPAN).collect();
            let span_balances: Vec<i64> = span_ids.iter().map(|&id| balance_of(id)).collect();
            check_rows(result, &span_ids, &span_balances)
        })?;
        record(
            &mut range,
            "range_read",
            path,
            trial,
            rows,
            starts.len(),
            summarize(&mut latencies),
        );

        // The same prepared range, consumed through the streaming row visitor.
        if let Some(statement) = range_statement.as_mut() {
            let mut latencies = time_ops(starts.len(), |index| {
                let start = starts[index];
                let mut next = start;
                let mut failure = None;
                let count = session.visit_prepared(
                    statement,
                    &[
                        Value::Int64(i64::try_from(start)?),
                        Value::Int64(i64::try_from(start + READ_SPAN)?),
                    ],
                    VISIT_ROW_BYTES,
                    |_, row| match check_typed(next, row, balance_of(next)) {
                        Ok(()) => {
                            next += 1;
                            ControlFlow::Continue(())
                        }
                        Err(error) => {
                            failure = Some(error);
                            ControlFlow::Break(())
                        }
                    },
                )?;
                if let Some(error) = failure {
                    return Err(error);
                }
                if count != READ_SPAN {
                    return Err(format!("visited {count} rows, expected {READ_SPAN}").into());
                }
                Ok(())
            })?;
            record(
                &mut visit,
                "range_read",
                "sql_visit",
                trial,
                rows,
                starts.len(),
                summarize(&mut latencies),
            );

            // The same prepared range through the borrowed visitor: values are not copied.
            let mut latencies = time_ops(starts.len(), |index| {
                let start = starts[index];
                let mut next = start;
                let mut failure = None;
                let count = session.visit_prepared_ref(
                    statement,
                    &[
                        Value::Int64(i64::try_from(start)?),
                        Value::Int64(i64::try_from(start + READ_SPAN)?),
                    ],
                    VISIT_ROW_BYTES,
                    |_, row| match check_ref(next, row, balance_of(next)) {
                        Ok(()) => {
                            next += 1;
                            ControlFlow::Continue(())
                        }
                        Err(error) => {
                            failure = Some(error);
                            ControlFlow::Break(())
                        }
                    },
                )?;
                if let Some(error) = failure {
                    return Err(error);
                }
                if count != READ_SPAN {
                    return Err(format!("visited {count} rows, expected {READ_SPAN}").into());
                }
                Ok(())
            })?;
            record(
                &mut visit_ref,
                "range_read",
                "sql_visit_ref",
                trial,
                rows,
                starts.len(),
                summarize(&mut latencies),
            );
        }
    }
    results.push((
        "point_read".into(),
        path.into(),
        rows,
        config.read_ops,
        point,
    ));
    results.push((
        "range_read".into(),
        path.into(),
        rows,
        config.read_ops,
        range,
    ));
    if !visit.is_empty() {
        results.push((
            "range_read".into(),
            "sql_visit".into(),
            rows,
            config.read_ops,
            visit,
        ));
        results.push((
            "range_read".into(),
            "sql_visit_ref".into(),
            rows,
            config.read_ops,
            visit_ref,
        ));
    }

    for trial in 0..config.trials {
        let ids = trial_ids(0x3000 + trial as u64, rows, config.update_ops);
        let mut latencies = time_ops(ids.len(), |index| {
            let id = ids[index];
            let balance = update_balance(trial, index);
            let result = match update_statement.as_mut() {
                Some(statement) => session.execute_prepared(
                    statement,
                    &[Value::Int64(balance), Value::Int64(i64::try_from(id)?)],
                )?,
                None => session.execute(&update_sql(id, balance), &[])?,
            };
            expect_affected(result, 1)
        })?;
        for (&id, &balance) in &last_writes(trial, &ids) {
            let result = session.execute(&point_sql(id), &[])?;
            check_rows(result, &[id], &[balance])?;
        }
        record(
            &mut update,
            "update_one",
            path,
            trial,
            rows,
            ids.len(),
            summarize(&mut latencies),
        );
    }
    results.push((
        "update_one".into(),
        path.into(),
        rows,
        config.update_ops,
        update,
    ));
    Ok(())
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|sha| !sha.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let scratch = Scratch::create()?;
    let work_dir = env::var("PINBENCH_WORK_DIR")?;
    let drive = work_dir
        .chars()
        .next()
        .filter(|c| c.is_ascii_alphabetic() && work_dir.as_bytes().get(1) == Some(&b':'))
        .map_or_else(
            || "unknown".to_owned(),
            |c| format!("{}:", c.to_ascii_uppercase()),
        );

    println!("# sqlbench (PinSQL Phase 11.9)");
    println!("# commit={}", git_commit());
    println!("# os={} arch={}", env::consts::OS, env::consts::ARCH);
    println!("# work_dir={work_dir} drive={drive}");
    println!("# device={}", config.device_label);
    println!(
        "# cache_mib={} rows={} trials={} read_ops={} update_ops={}",
        config.cache_mib, config.rows, config.trials, config.read_ops, config.update_ops
    );
    println!("workload,path,rows,ops,ns_per_op,p50_ns,p99_ns");
    eprintln!("trial,workload,path,index,rows,ops,ns_per_op,p50_ns,p99_ns");

    let mut results = Vec::new();

    let raw = raw_fixture(&scratch, &config)?;
    run_raw(&raw, &config, true, "raw_autocommit", &mut results)?;
    // The read-transaction path reads from the same fixture in a separate pass. The update
    // workload runs last on each fixture, so reads always see the original balances.
    run_raw(&raw, &config, false, "raw_read_txn", &mut results)?;
    raw.shutdown()?;
    let raw = raw_fixture(&scratch, &config)?;
    run_raw_update(&raw, &config, &mut results)?;
    raw.shutdown()?;

    let typed = relational_fixture(&scratch, &config)?;
    run_typed(&typed, &config, &mut results)?;
    typed.shutdown()?;

    let sql = relational_fixture(&scratch, &config)?;
    run_sql(&sql, &config, false, &mut results)?;
    sql.shutdown()?;

    let sql = relational_fixture(&scratch, &config)?;
    run_sql(&sql, &config, true, &mut results)?;
    sql.shutdown()?;

    for (workload, path, rows, ops, trials) in &results {
        print_median(workload, path, *rows, *ops, trials);
    }
    Ok(())
}
