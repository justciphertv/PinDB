// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Concurrency, startup and memory benchmark for the release gate.
//! `benchmarks/sqlite-concbench.c` runs the same fixture, statements, seeds and checks against
//! SQLite with one connection per thread, so the two CSVs line up row for row.
//!
//! Fixture: the `items` table of `idxbench` (same columns, values and three secondary indexes),
//! loaded in 800-row transactions and checkpointed.
//!
//! Cells, for each thread count in `--threads`:
//!
//! | mode | each thread runs | reported |
//! | --- | --- | --- |
//! | `readers` | `--read-ops` prepared `SELECT id, score FROM items WHERE id = $1`, every row checked | reads per second |
//! | `writers` | `--update-ops` durable `UPDATE items SET score = $2 WHERE id = $1` on its own ids | commits per second |
//! | `mixed_reads` / `mixed_writes` | half the threads read, half update, at the same time | each side's rate |
//!
//! Ids are partitioned by thread (`id % threads == thread`), so updates never write the same
//! row and PinDB's optimistic validation sees no conflicts on disjoint rows; any conflict that
//! does occur is retried and counted. Every cell starts all threads on one barrier and times the
//! wall clock from the barrier to the last thread's finish.
//!
//! `startup`: after the fixture is checkpointed and shut down cleanly, `--startup-trials` reopens,
//! each timing the open (`open`), then the first primary key read (`first_read`), and their sum
//! for each trial (`to_first_row`: opening until the first row arrives, since the engines do
//! their setup at different stages).
//!
//! Output: a `#` header, then `mode,threads,ops,per_s,p50_ns,p99_ns,peak_rss_kib,conflicts` on
//! stdout. Each side's rate counts from the barrier to the last of its own threads to finish.
//! For the `startup_*` rows `ops` is the trial count, `per_s` holds the mean in nanoseconds and
//! `p50_ns`/`p99_ns` the median and maximum.
//! `peak_rss_kib` is the process `VmHWM` reset before each cell (Linux; empty elsewhere).
//!
//! Usage: `concbench [--rows N] [--threads 1,4,8,16] [--read-ops N] [--update-ops N]
//! [--cache-mib N] [--wal 1|2] [--checkpoint-mib N] [--key-format 1|2] [--row-format 1|3] [--leaf-format 1|2]
//! [--startup-trials N] [--commit-flushes 1|2]`. `--commit-flushes 1` selects the opt-in one-flush
//! commit (ADR 0028) with its default lag; the default 2 is the two-flush commit. The work directory comes from `PINBENCH_WORK_DIR`.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Barrier,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::BufferPoolConfig,
    database::{CheckpointPolicy, DatabaseError, TransactionConfig},
    relational::{KeyFormat, LeafFormat, RelationalDatabase, RowFormat, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_tree::AnchorLag,
    wal_v2::WalFormat,
};
use pinsql::{QueryResult, Session};

type BenchResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const LOAD_BATCH: u64 = 800;
const NOTE: &str = "indexed-fixture-row-note";
const COLUMNS: &str = "(id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, \
                       score BIGINT NOT NULL, note TEXT NOT NULL)";
const START: WalStart = WalStart {
    identity: WalIdentity {
        database_id: [0x5d; 16],
        epoch: 1,
    },
    position: WalPosition {
        first_lsn: 1,
        commit_sequence: 1,
    },
};

struct Config {
    rows: u64,
    threads: Vec<usize>,
    read_ops: usize,
    update_ops: usize,
    cache_mib: usize,
    wal: u64,
    checkpoint_mib: u64,
    key_format: u64,
    row_format: u64,
    leaf_format: u64,
    startup_trials: usize,
    commit_flushes: u64,
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        rows: 100_000,
        threads: vec![1, 4, 8, 16],
        read_ops: 20_000,
        update_ops: 200,
        cache_mib: 16,
        wal: 1,
        checkpoint_mib: 64,
        key_format: 1,
        row_format: 1,
        leaf_format: 1,
        startup_trials: 5,
        commit_flushes: 2,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(format!("{flag} needs a value"))?;
        if flag == "--threads" {
            config.threads = value.split(',').map(str::parse).collect::<Result<_, _>>()?;
            if config.threads.contains(&0) {
                return Err("--threads must be positive".into());
            }
            continue;
        }
        let number: u64 = value.parse()?;
        match flag.as_str() {
            "--rows" => config.rows = number,
            "--read-ops" => config.read_ops = number.try_into()?,
            "--update-ops" => config.update_ops = number.try_into()?,
            "--cache-mib" => config.cache_mib = number.try_into()?,
            "--wal" if matches!(number, 1 | 2) => config.wal = number,
            "--checkpoint-mib" if number > 0 => config.checkpoint_mib = number,
            "--key-format" if matches!(number, 1 | 2) => config.key_format = number,
            "--row-format" if matches!(number, 1 | 3) => config.row_format = number,
            "--leaf-format" if matches!(number, 1 | 2) => config.leaf_format = number,
            "--startup-trials" if number > 0 => config.startup_trials = number.try_into()?,
            "--commit-flushes" if matches!(number, 1 | 2) => config.commit_flushes = number,
            _ => return Err(format!("unknown or invalid flag {flag} {value}").into()),
        }
    }
    if config.rows < 10_000 || !config.rows.is_multiple_of(16) || config.rows.is_multiple_of(7919) {
        return Err("--rows must be at least 10000, a multiple of 16, coprime with 7919".into());
    }
    if config.read_ops == 0 || config.update_ops == 0 {
        return Err("--read-ops and --update-ops must be positive".into());
    }
    Ok(config)
}

/// The same xorshift generator and seeding as `idxbench` and the C harnesses.
struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % bound
    }
}

/// `count` ids owned by `thread` of `threads`: `id % threads == thread`.
fn owned_ids(seed: u64, rows: u64, thread: usize, threads: usize, count: usize) -> Vec<u64> {
    let threads = threads as u64;
    let slots = rows / threads;
    let mut rng = Rng(seed | 1);
    (0..count)
        .map(|_| rng.below(slots) * threads + thread as u64)
        .collect()
}

fn score_of(rows: u64, id: u64) -> u64 {
    id * 7919 % rows
}

fn int(v: u64) -> Value {
    Value::Int64(i64::try_from(v).expect("fits i64"))
}

fn config_of(options: &Config) -> TransactionConfig {
    TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: options.cache_mib << 20,
            ..BufferPoolConfig::default()
        },
        wal_format: if options.wal == 2 {
            WalFormat::V2_DEFAULT
        } else {
            WalFormat::V1
        },
        checkpoint: CheckpointPolicy {
            wal_bytes: Some(options.checkpoint_mib << 20),
            ..CheckpointPolicy::default()
        },
        one_flush_commit: (options.commit_flushes == 1).then_some(AnchorLag::DEFAULT),
        ..TransactionConfig::default()
    }
}

fn max_pages(options: &Config) -> BenchResult<usize> {
    Ok(usize::try_from(options.rows / 4 + 4096)?)
}

fn create(dir: &Path, options: &Config) -> BenchResult<RelationalDatabase> {
    let key_format = if options.key_format == 2 {
        KeyFormat::V2
    } else {
        KeyFormat::V1
    };
    let row_format = if options.row_format == 3 {
        RowFormat::V3
    } else {
        RowFormat::Current
    };
    let leaf_format = if options.leaf_format == 2 {
        LeafFormat::V2
    } else {
        LeafFormat::V1
    };
    Ok(RelationalDatabase::create_with_all_formats(
        dir.join("tree"),
        dir.join("wal"),
        max_pages(options)?,
        START,
        config_of(options),
        key_format,
        row_format,
        leaf_format,
    )?)
}

fn open(dir: &Path, options: &Config) -> BenchResult<RelationalDatabase> {
    Ok(RelationalDatabase::open(
        dir.join("tree"),
        dir.join("wal"),
        max_pages(options)?,
        START,
        config_of(options),
    )?)
}

fn load(db: &RelationalDatabase, rows: u64) -> BenchResult<()> {
    let mut s = Session::new(db);
    s.execute(&format!("CREATE TABLE items {COLUMNS}"), &[])?;
    s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
    s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
    s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    let groups = rows / 16;
    let mut id = 0;
    while id < rows {
        let end = (id + LOAD_BATCH).min(rows);
        let emails: Vec<String> = (id..end).map(|row| format!("u{row:08}@x.test")).collect();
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
    Ok(())
}

fn get_u64_ref(value: Option<pincore::relational::ValueRef<'_>>) -> BenchResult<u64> {
    match value {
        Some(pincore::relational::ValueRef::Int64(v)) => Ok(u64::try_from(v)?),
        other => Err(format!("expected BIGINT, got {other:?}").into()),
    }
}

#[allow(dead_code)]
fn get_u64(value: &Value) -> BenchResult<u64> {
    match value {
        Value::Int64(v) => Ok(u64::try_from(*v)?),
        other => Err(format!("expected BIGINT, got {other:?}").into()),
    }
}

fn is_conflict(error: &pinsql::Error) -> bool {
    let mut source = Error::source(error);
    while let Some(inner) = source {
        if let Some(pincore::relational::Error::Storage(DatabaseError::Conflict)) =
            inner.downcast_ref::<pincore::relational::Error>()
        {
            return true;
        }
        source = inner.source();
    }
    false
}

/// Resets the process high-water mark (Linux `clear_refs` 5); a no-op elsewhere.
fn reset_peak_rss() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

fn peak_rss_kib() -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1).map(str::to_owned))
        })
        .unwrap_or_default()
}

struct Side {
    latencies: Vec<u64>,
    conflicts: u64,
    finished: Instant,
}

fn read_side(
    db: &RelationalDatabase,
    rows: u64,
    ids: &[u64],
    barrier: &Barrier,
) -> BenchResult<Side> {
    let mut s = Session::new(db);
    let mut stmt = s.prepare("SELECT id, score FROM items WHERE id = $1")?;
    let mut latencies = Vec::with_capacity(ids.len());
    barrier.wait();
    for &id in ids {
        let started = Instant::now();
        let QueryResult::Select { rows: got, .. } = s.execute_prepared(&mut stmt, &[int(id)])?
        else {
            return Err("not a SELECT".into());
        };
        // Updated rows carry scores at or above `rows`; untouched rows keep the fixture's.
        let (Some(row), 1) = (got.first(), got.len()) else {
            return Err(format!("id {id}: {} rows", got.len()).into());
        };
        let (got_id, score) = (get_u64_ref(row.get(0))?, get_u64_ref(row.get(1))?);
        if got_id != id || (score < rows && score != score_of(rows, id)) {
            return Err(format!("id {id}: wrong row ({got_id}, {score})").into());
        }
        latencies.push(u64::try_from(started.elapsed().as_nanos())?);
    }
    Ok(Side {
        latencies,
        conflicts: 0,
        finished: Instant::now(),
    })
}

fn write_side(
    db: &RelationalDatabase,
    ids: &[u64],
    next_score: &AtomicU64,
    barrier: &Barrier,
) -> BenchResult<Side> {
    let mut s = Session::new(db);
    let mut stmt = s.prepare("UPDATE items SET score = $2 WHERE id = $1")?;
    let mut latencies = Vec::with_capacity(ids.len());
    let mut conflicts = 0;
    barrier.wait();
    for &id in ids {
        let score = next_score.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        loop {
            match s.execute_prepared(&mut stmt, &[int(id), int(score)]) {
                Ok(QueryResult::Affected(1)) => break,
                Ok(other) => return Err(format!("update affected {other:?}").into()),
                Err(error) if is_conflict(&error) => conflicts += 1,
                Err(error) => return Err(error.into()),
            }
        }
        latencies.push(u64::try_from(started.elapsed().as_nanos())?);
    }
    Ok(Side {
        latencies,
        conflicts,
        finished: Instant::now(),
    })
}

fn pick(sorted: &[u64], pct: usize) -> u64 {
    sorted[(sorted.len() * pct).div_ceil(100).max(1) - 1]
}

fn emit(mode: &str, threads: usize, sides: Vec<Side>, started: Instant, rss: &str) {
    let seconds = sides
        .iter()
        .map(|side| side.finished.duration_since(started).as_secs_f64())
        .fold(0.0, f64::max);
    let conflicts: u64 = sides.iter().map(|side| side.conflicts).sum();
    let mut all: Vec<u64> = sides.into_iter().flat_map(|side| side.latencies).collect();
    all.sort_unstable();
    println!(
        "{mode},{threads},{},{:.1},{},{},{rss},{conflicts}",
        all.len(),
        all.len() as f64 / seconds,
        pick(&all, 50),
        pick(&all, 99),
    );
}

/// Runs one cell: `readers` threads reading and `writers` threads updating at the same time.
fn cell(
    db: &RelationalDatabase,
    config: &Config,
    next_score: &AtomicU64,
    readers: usize,
    writers: usize,
    seed: u64,
) -> BenchResult<(Vec<Side>, Vec<Side>, Instant)> {
    let total = readers + writers;
    let barrier = Barrier::new(total + 1);
    let rows = config.rows;
    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(total);
        for t in 0..total {
            let barrier = &barrier;
            let is_reader = t < readers;
            let ids = if is_reader {
                owned_ids(seed + t as u64 * 131, rows, t, total, config.read_ops)
            } else {
                owned_ids(seed + t as u64 * 131, rows, t, total, config.update_ops)
            };
            handles.push((
                is_reader,
                scope.spawn(move || {
                    if is_reader {
                        read_side(db, rows, &ids, barrier)
                    } else {
                        write_side(db, &ids, next_score, barrier)
                    }
                }),
            ));
        }
        barrier.wait();
        let started = Instant::now();
        let mut reads = Vec::new();
        let mut writes = Vec::new();
        for (is_reader, handle) in handles {
            let side = handle.join().map_err(|_| "worker panicked")??;
            if is_reader {
                reads.push(side);
            } else {
                writes.push(side);
            }
        }
        Ok((reads, writes, started))
    })
}

fn startup(dir: &Path, config: &Config) -> BenchResult<()> {
    let mut opens = Vec::with_capacity(config.startup_trials);
    let mut firsts = Vec::with_capacity(config.startup_trials);
    let mut totals = Vec::with_capacity(config.startup_trials);
    for _ in 0..config.startup_trials {
        let started = Instant::now();
        let db = open(dir, config)?;
        opens.push(u64::try_from(started.elapsed().as_nanos())?);
        let mut s = Session::new(&db);
        let started = Instant::now();
        let QueryResult::Select { rows, .. } = s.execute(
            "SELECT id, score FROM items WHERE id = $1",
            &[int(config.rows / 2)],
        )?
        else {
            return Err("not a SELECT".into());
        };
        firsts.push(u64::try_from(started.elapsed().as_nanos())?);
        totals.push(opens[opens.len() - 1] + firsts[firsts.len() - 1]);
        if rows.len() != 1 {
            return Err("startup read returned no row".into());
        }
        drop(s);
        db.shutdown()?;
    }
    for (mode, mut values) in [
        ("startup_open", opens),
        ("startup_first_read", firsts),
        ("startup_to_first_row", totals),
    ] {
        values.sort_unstable();
        let median = values[values.len() / 2];
        let max = values[values.len() - 1];
        let mean = values.iter().sum::<u64>() as f64 / values.len() as f64;
        println!("{mode},1,{},{mean:.1},{median},{max},,0", values.len());
    }
    Ok(())
}

fn revision() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_else(|| "unknown".into())
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let work = PathBuf::from(env::var("PINBENCH_WORK_DIR").map_err(|_| "set PINBENCH_WORK_DIR")?);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = work.join(format!("concbench-{}-{nanos}", std::process::id()));
    println!(
        "# concbench engine=pindb revision={} rows={} threads={:?} read_ops={} update_ops={} \
         cache_mib={} wal={} checkpoint_mib={} key_format={} row_format={} commit_flushes={}",
        revision(),
        config.rows,
        config.threads,
        config.read_ops,
        config.update_ops,
        config.cache_mib,
        config.wal,
        config.checkpoint_mib,
        config.key_format,
        config.row_format,
        config.commit_flushes,
    );
    println!("mode,threads,ops,per_s,p50_ns,p99_ns,peak_rss_kib,conflicts");
    fs::create_dir(&dir)?;
    let db = create(&dir, &config)?;
    load(&db, config.rows)?;
    db.shutdown()?;
    startup(&dir, &config)?;

    let db = open(&dir, &config)?;
    let next_score = AtomicU64::new(config.rows);
    for (index, &threads) in config.threads.iter().enumerate() {
        let seed = 0xC0_0000 + index as u64 * 7;
        for mode in ["readers", "writers", "mixed"] {
            let (readers, writers) = match mode {
                "readers" => (threads, 0),
                "writers" => (0, threads),
                _ if threads >= 2 => (threads / 2, threads - threads / 2),
                _ => continue,
            };
            reset_peak_rss();
            let (reads, writes, started) = cell(&db, &config, &next_score, readers, writers, seed)?;
            let rss = peak_rss_kib();
            match mode {
                "readers" => emit("readers", threads, reads, started, &rss),
                "writers" => emit("writers", threads, writes, started, &rss),
                _ => {
                    emit("mixed_reads", threads, reads, started, &rss);
                    emit("mixed_writes", threads, writes, started, &rss);
                }
            }
        }
    }
    db.shutdown()?;
    fs::remove_dir_all(&dir)?;
    Ok(())
}
