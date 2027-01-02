// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Secondary-index benchmark for PinSQL. `benchmarks/sqlite-idxbench.c` runs the same fixture,
//! statements, seeds and checks against SQLite, so the two CSVs line up row for row.
//!
//! Fixture: `items(id BIGINT PRIMARY KEY, email TEXT, grp BIGINT, score BIGINT, note TEXT)` with
//! `UNIQUE by_email(email)`, `by_grp_score(grp, score)` and `by_score(score)`, plus `plain`, the
//! same table with no secondary index. For `n` rows (a power of ten):
//!
//! * `email = "u<id:08>@x.test"` (unique)
//! * `grp = id % (n / 16)` (16 rows per group, spread over the primary key)
//! * `score = id * 7919 % n` (a permutation of `0..n`)
//!
//! Workloads (prepared statements; reads use autocommit snapshots):
//!
//! | workload | statement | rows |
//! | --- | --- | --- |
//! | `pk_point` | `WHERE id = $1` | 1 |
//! | `unique_point` | `WHERE email = $1` | 1 |
//! | `prefix_eq16` | `WHERE grp = $1` (composite leftmost prefix) | 16 |
//! | `composite_eq_range` | `WHERE grp = $1 AND score < $2` | about 8 |
//! | `range32` / `range1024` | `WHERE score >= $1 AND score < $2` | 32 / 1024 |
//! | `update_indexed` | durable `UPDATE items SET score = $2 WHERE id = $1` | 1 |
//! | `insert_indexed` / `insert_plain` | 500 INSERTs in one durable transaction, per row | 500 |
//!
//! Paths: `pindb_prepared` (owned `QueryResult`) and `pindb_visit_ref` (borrowed rows, reads
//! only). Every read checks every returned row inside the timed loop.
//!
//! Usage: `idxbench [--rows N] [--trials T] [--ops N] [--update-ops N] [--insert-batches N]
//! [--cache-mib N] [--cache-ways 1|4] [--wal 1|2] [--wal-reuse 0|1]
//! [--checkpoint-mib N] [--key-format 1|2] [--row-format 1|3] [--leaf-format 1|2] [--analyze 0|1]
//! [--commit-flushes 1|2]` (buffer pool size, default 16; WAL record revision, default 1;
//! `--commit-flushes 1` is the opt-in one-flush commit of ADR 0028, default 2).
//! Output as in `sqlbench`: a `#` header (including the `EXPLAIN` of each read), then
//! `workload,path,rows,ops,ns_per_op,p50_ns,p99_ns` medians on stdout and per-trial rows on
//! stderr, along with `pool,` rows: buffer-pool hits, misses, internal and leaf loads of each
//! read trial. The work directory comes from `PINBENCH_WORK_DIR`.

use std::{
    env, error::Error, fs, ops::ControlFlow, path::PathBuf, process::Command, time::Instant,
    time::SystemTime, time::UNIX_EPOCH,
};

use pincore::{
    btree::{BufferPoolConfig, BufferPoolPolicy},
    database::{CheckpointPolicy, TransactionConfig},
    relational::{KeyFormat, LeafFormat, RelationalDatabase, RowFormat, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_v2::WalFormat,
};
use pinsql::{PreparedStatement, QueryResult, Session};
use std::sync::{
    Mutex, OnceLock,
    mpsc::{Receiver, sync_channel},
};

use pincore::{
    database::{CommitGroupSample, Database},
    wal_tree::{AnchorLag, WalTree},
};

static SAMPLES: OnceLock<Mutex<Receiver<CommitGroupSample>>> = OnceLock::new();

/// Drains queued commit samples; with `keep`, returns them.
fn drain_samples(keep: bool) -> Vec<CommitGroupSample> {
    let Some(receiver) = SAMPLES.get() else {
        return Vec::new();
    };
    let receiver = receiver.lock().expect("sample lock");
    let mut out = Vec::new();
    while let Ok(sample) = receiver.try_recv() {
        if keep {
            out.push(sample);
        }
    }
    out
}

/// Median phase times of the sampled commits, in microseconds.
fn print_samples(workload: &str, samples: &[CommitGroupSample]) {
    if samples.is_empty() {
        return;
    }
    let median = |f: &dyn Fn(&CommitGroupSample) -> std::time::Duration| {
        let mut values: Vec<u128> = samples.iter().map(|s| f(s).as_micros()).collect();
        values.sort_unstable();
        values[values.len() / 2]
    };
    let zero = std::time::Duration::ZERO;
    println!(
        "# commit_phases {workload} n={} queue_ns={} formation_ns={} service_us={} reservation_us={} capture_us={} staging_us={} wal_append_us={} wal_sync_us={} journal_us={} publication_us={} gate_us={} visibility_us={} pin_release_us={}",
        samples.len(),
        median(&|s| s.max_queue_wait * 1000),
        median(&|s| s.formation * 1000),
        median(&|s| s.service),
        median(&|s| s.history_reservation),
        median(&|s| s.history_capture),
        median(&|s| s.persistence.staging),
        median(&|s| s.persistence.wal_append.unwrap_or(zero)),
        median(&|s| s.persistence.wal_sync.unwrap_or(zero)),
        median(&|s| s.persistence.journal.unwrap_or(zero)),
        median(&|s| s.persistence.publication.unwrap_or(zero)),
        median(&|s| s.publication_gate_wait),
        median(&|s| s.visibility),
        median(&|s| s.pin_release),
    );
}

type BenchResult<T> = Result<T, Box<dyn Error>>;

const INSERT_BATCH: u64 = 500;
const LOAD_BATCH: u64 = 800;
const DEFAULT_CACHE_MIB: usize = 16;
const ROW_BYTES: usize = 4096;

struct Config {
    rows: u64,
    trials: usize,
    ops: usize,
    update_ops: usize,
    insert_batches: usize,
    cache_mib: usize,
    cache_policy: BufferPoolPolicy,
    wal: u64,
    wal_reuse: bool,
    checkpoint_mib: u64,
    key_format: u64,
    row_format: u64,
    leaf_format: u64,
    /// `--analyze 1`: run `ANALYZE` before the reads are prepared, so the cost-based planner
    /// (Phase 14F) plans them. Default 0: the rule planner, as before Phase 14F.
    analyze: bool,
    /// `--commit-flushes 1`: the opt-in one-flush commit (ADR 0028) with its default lag.
    /// Default 2: the two-flush commit.
    commit_flushes: u64,
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        rows: 100_000,
        trials: 3,
        ops: 10_000,
        update_ops: 200,
        insert_batches: 5,
        cache_mib: DEFAULT_CACHE_MIB,
        cache_policy: BufferPoolPolicy::default(),
        wal: 1,
        wal_reuse: true,
        checkpoint_mib: 64,
        key_format: 1,
        row_format: 1,
        leaf_format: 1,
        analyze: false,
        commit_flushes: 2,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let value: u64 = args
            .next()
            .ok_or_else(|| format!("{flag} needs a value"))?
            .parse()?;
        match flag.as_str() {
            "--rows" => config.rows = value,
            "--trials" => config.trials = value.try_into()?,
            "--ops" => config.ops = value.try_into()?,
            "--update-ops" => config.update_ops = value.try_into()?,
            "--insert-batches" => config.insert_batches = value.try_into()?,
            "--cache-mib" => config.cache_mib = value.try_into()?,
            "--cache-ways" => {
                config.cache_policy = match value {
                    1 => BufferPoolPolicy::Direct,
                    4 => BufferPoolPolicy::Associative,
                    _ => return Err("--cache-ways must be 1 or 4".into()),
                }
            }
            "--wal" if matches!(value, 1 | 2) => config.wal = value,
            "--wal-reuse" if matches!(value, 0 | 1) => config.wal_reuse = value == 1,
            "--checkpoint-mib" if value > 0 => config.checkpoint_mib = value,
            "--key-format" if matches!(value, 1 | 2) => config.key_format = value,
            "--row-format" if matches!(value, 1 | 3) => config.row_format = value,
            "--leaf-format" if matches!(value, 1 | 2) => config.leaf_format = value,
            "--analyze" if matches!(value, 0 | 1) => config.analyze = value == 1,
            "--commit-flushes" if matches!(value, 1 | 2) => config.commit_flushes = value,
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    if config.rows < 10_000 || !config.rows.is_multiple_of(16) || config.rows.is_multiple_of(7919) {
        return Err("--rows must be at least 10000, a multiple of 16, coprime with 7919".into());
    }
    if config.trials == 0 || config.ops == 0 {
        return Err("--trials and --ops must be positive".into());
    }
    Ok(config)
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % bound
    }
}

fn draws(seed: u64, bound: u64, count: usize) -> Vec<u64> {
    let mut rng = Rng(seed | 1);
    (0..count).map(|_| rng.below(bound)).collect()
}

fn email_of(id: u64) -> String {
    format!("u{id:08}@x.test")
}

const NOTE: &str = "indexed-fixture-row-note";

struct Fixture {
    rows: u64,
    groups: u64,
}

impl Fixture {
    fn grp(&self, id: u64) -> u64 {
        id % self.groups
    }
    fn score(&self, id: u64) -> u64 {
        id * 7919 % self.rows
    }
    /// The ids of group `g`, ascending.
    fn group(&self, g: u64) -> impl Iterator<Item = u64> + '_ {
        (0..16).map(move |k| g + k * self.groups)
    }
}

fn int(v: u64) -> Value {
    Value::Int64(i64::try_from(v).expect("fits i64"))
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

fn ref_u64(value: ValueRef<'_>) -> BenchResult<u64> {
    match value {
        ValueRef::Int64(v) => Ok(u64::try_from(v)?),
        other => Err(format!("expected BIGINT, got {other:?}").into()),
    }
}

struct Trial {
    mean_ns: f64,
    p50_ns: u64,
    p99_ns: u64,
}

fn summarize(latencies: &mut [u64]) -> Trial {
    let total: u128 = latencies.iter().map(|&ns| u128::from(ns)).sum();
    latencies.sort_unstable();
    let pick = |pct: usize| latencies[(latencies.len() * pct).div_ceil(100).max(1) - 1];
    Trial {
        mean_ns: total as f64 / latencies.len() as f64,
        p50_ns: pick(50),
        p99_ns: pick(99),
    }
}

fn time_ops(count: usize, mut op: impl FnMut(usize) -> BenchResult<()>) -> BenchResult<Vec<u64>> {
    let mut latencies = Vec::with_capacity(count);
    for index in 0..count {
        let started = Instant::now();
        op(index)?;
        latencies.push(u64::try_from(started.elapsed().as_nanos())?);
    }
    Ok(latencies)
}

type Results = Vec<(String, String, usize, Vec<Trial>)>;

fn record(results: &mut Results, workload: &str, path: &str, ops: usize, trial: usize, t: Trial) {
    eprintln!(
        "trial,{workload},{path},{trial},{ops},{:.1},{},{}",
        t.mean_ns, t.p50_ns, t.p99_ns
    );
    if let Some(entry) = results
        .iter_mut()
        .find(|(w, p, _, _)| w == workload && p == path)
    {
        entry.3.push(t);
    } else {
        results.push((workload.to_owned(), path.to_owned(), ops, vec![t]));
    }
}

fn median<T: Copy>(mut values: Vec<T>, cmp: impl Fn(&T, &T) -> std::cmp::Ordering) -> T {
    values.sort_by(cmp);
    values[values.len() / 2]
}

/// A read workload: statement text, how many operations, and how to draw and check one.
struct Read {
    name: &'static str,
    sql: &'static str,
    ops: usize,
}

fn reads(config: &Config) -> Vec<Read> {
    let few = (config.ops / 10).max(1);
    vec![
        Read {
            name: "pk_point",
            sql: "SELECT id, score FROM items WHERE id = $1",
            ops: config.ops,
        },
        Read {
            name: "unique_point",
            sql: "SELECT id, score FROM items WHERE email = $1",
            ops: config.ops,
        },
        Read {
            name: "prefix_eq16",
            sql: "SELECT id, score FROM items WHERE grp = $1",
            ops: config.ops,
        },
        Read {
            name: "composite_eq_range",
            sql: "SELECT id, score FROM items WHERE grp = $1 AND score < $2",
            ops: config.ops,
        },
        Read {
            name: "range32",
            sql: "SELECT id, score FROM items WHERE score >= $1 AND score < $2",
            ops: config.ops,
        },
        Read {
            name: "range1024",
            sql: "SELECT id, score FROM items WHERE score >= $1 AND score < $2",
            ops: few,
        },
    ]
}

/// Parameters for operation `draw` of a workload, and the expected `(id, score)` rows in any
/// order.
fn operation(fx: &Fixture, name: &str, draw: u64) -> (Vec<Value>, Vec<(u64, u64)>) {
    match name {
        "pk_point" => (vec![int(draw)], vec![(draw, fx.score(draw))]),
        "unique_point" => (
            vec![Value::Text(email_of(draw))],
            vec![(draw, fx.score(draw))],
        ),
        "prefix_eq16" | "composite_eq_range" => {
            let g = draw % fx.groups;
            let limit = fx.rows / 2;
            let expect = fx
                .group(g)
                .map(|id| (id, fx.score(id)))
                .filter(|&(_, s)| name == "prefix_eq16" || s < limit)
                .collect();
            let mut params = vec![int(g)];
            if name == "composite_eq_range" {
                params.push(int(limit));
            }
            (params, expect)
        }
        _ => {
            let span = if name == "range32" { 32 } else { 1024 };
            let start = draw % (fx.rows - span);
            // score is a permutation: s = id * 7919 % n, so id = s * inverse % n.
            let expect = (start..start + span)
                .map(|s| (id_of_score(fx, s), s))
                .collect();
            (vec![int(start), int(start + span)], expect)
        }
    }
}

fn id_of_score(fx: &Fixture, score: u64) -> u64 {
    // Modular inverse of 7919 mod n by extended Euclid, computed once per call; n is fixed.
    fn inverse(a: i128, n: i128) -> i128 {
        let (mut t, mut new_t, mut r, mut new_r) = (0i128, 1i128, n, a);
        while new_r != 0 {
            let q = r / new_r;
            (t, new_t) = (new_t, t - q * new_t);
            (r, new_r) = (new_r, r - q * new_r);
        }
        t.rem_euclid(n)
    }
    let n = i128::from(fx.rows);
    let inv = inverse(7919, n);
    u64::try_from(i128::from(score) * inv % n).expect("id")
}

/// `expect` is sorted when the operation is drawn, outside the timed loop.
fn check(mut got: Vec<(u64, u64)>, expect: &[(u64, u64)]) -> BenchResult<()> {
    got.sort_unstable();
    if got == expect {
        Ok(())
    } else {
        Err(format!(
            "wrong rows: got {} rows, expected {}",
            got.len(),
            expect.len()
        )
        .into())
    }
}

fn database(dir: &PathBuf, options: &Config) -> BenchResult<RelationalDatabase> {
    fs::create_dir(dir)?;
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
            memory_budget_bytes: options.cache_mib << 20,
            policy: options.cache_policy,
        },
        wal_format: if options.wal == 2 {
            WalFormat::V2_DEFAULT
        } else {
            WalFormat::V1
        },
        reuse_wal_space: options.wal_reuse,
        one_flush_commit: (options.commit_flushes == 1).then_some(AnchorLag::DEFAULT),
        checkpoint: CheckpointPolicy {
            wal_bytes: Some(options.checkpoint_mib << 20),
            ..CheckpointPolicy::default()
        },
        ..TransactionConfig::default()
    };
    let max_pages = usize::try_from(options.rows / 4 + 4096)?;
    let format = if options.key_format == 2 {
        KeyFormat::V2
    } else {
        KeyFormat::V1
    };
    let db = RelationalDatabase::create_with_all_formats(
        dir.join("tree"),
        dir.join("wal"),
        max_pages,
        start,
        config,
        format,
        if options.row_format == 3 {
            RowFormat::V3
        } else {
            RowFormat::Current
        },
        if options.leaf_format == 2 {
            LeafFormat::V2
        } else {
            LeafFormat::V1
        },
    )?;
    if env::var_os("PINBENCH_COMMIT_SAMPLES").is_none() {
        return Ok(db);
    }
    // Reopen with the coordinator's per-group phase samples attached.
    db.shutdown()?;
    let tree = WalTree::open(dir.join("tree"), dir.join("wal"), max_pages, start)?;
    let (sender, receiver) = sync_channel(1 << 16);
    SAMPLES
        .set(Mutex::new(receiver))
        .map_err(|_| "commit samples already attached")?;
    let storage = Database::from_tree_profiled(tree, config, sender)?;
    Ok(RelationalDatabase::from_storage(storage, start, config)?)
}

const COLUMNS: &str = "(id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, \
                       score BIGINT NOT NULL, note TEXT NOT NULL)";

fn load(db: &RelationalDatabase, fx: &Fixture) -> BenchResult<()> {
    let mut s = Session::new(db);
    s.execute(&format!("CREATE TABLE items {COLUMNS}"), &[])?;
    s.execute(&format!("CREATE TABLE plain {COLUMNS}"), &[])?;
    s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
    s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
    s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    for table in ["items", "plain"] {
        let mut id = 0;
        while id < fx.rows {
            let end = (id + LOAD_BATCH).min(fx.rows);
            let emails: Vec<String> = (id..end).map(email_of).collect();
            let rows: Vec<[ValueRef<'_>; 5]> = (id..end)
                .zip(&emails)
                .map(|(row, email)| {
                    [
                        ValueRef::Int64(row as i64),
                        ValueRef::Text(email),
                        ValueRef::Int64(fx.grp(row) as i64),
                        ValueRef::Int64(fx.score(row) as i64),
                        ValueRef::Text(NOTE),
                    ]
                })
                .collect();
            let mut tx = db.begin_write()?;
            tx.open_table("public", table)?
                .insert_batch(rows.iter().map(|row| row.as_slice()))?;
            tx.commit()?;
            id = end;
        }
    }
    db.checkpoint()?;
    Ok(())
}

fn explain(s: &mut Session<'_>, sql: &str) -> BenchResult<Vec<String>> {
    let QueryResult::Select { rows, .. } = s.execute(&format!("EXPLAIN {sql}"), &[])? else {
        return Err("EXPLAIN returned no rows".into());
    };
    Ok(rows
        .iter()
        .map(|row| match row.get(0) {
            Some(pincore::relational::ValueRef::Text(line)) => line.to_owned(),
            _ => String::new(),
        })
        .collect())
}

fn run_reads(
    db: &RelationalDatabase,
    fx: &Fixture,
    config: &Config,
    results: &mut Results,
) -> BenchResult<()> {
    let mut s = Session::new(db);
    if config.analyze {
        s.execute("ANALYZE", &[])?;
    }
    for read in reads(config) {
        let mut stmt: PreparedStatement = s.prepare(read.sql)?;
        for trial in 0..config.trials {
            let seed = 0x1D_0000 + trial as u64 * 31 + read.name.len() as u64;
            let ops: Vec<_> = draws(seed, fx.rows, read.ops)
                .into_iter()
                .map(|d| {
                    let (params, mut expect) = operation(fx, read.name, d);
                    expect.sort_unstable();
                    (params, expect)
                })
                .collect();
            let before = db.stats()?.buffer_pool;
            let mut lat = time_ops(read.ops, |i| {
                let (params, expect) = &ops[i];
                let QueryResult::Select { rows, .. } = s.execute_prepared(&mut stmt, params)?
                else {
                    return Err("not a SELECT".into());
                };
                let got = rows
                    .iter()
                    .map(|row| Ok((get_u64_ref(row.get(0))?, get_u64_ref(row.get(1))?)))
                    .collect::<BenchResult<Vec<_>>>()?;
                check(got, expect)
            })?;
            record(
                results,
                read.name,
                "pindb_prepared",
                read.ops,
                trial,
                summarize(&mut lat),
            );
            let after = db.stats()?.buffer_pool;
            eprintln!(
                "pool,{},{trial},{},{},{},{}",
                read.name,
                after.reads.hits - before.reads.hits,
                after.reads.misses - before.reads.misses,
                after.internal_loads - before.internal_loads,
                after.leaf_loads - before.leaf_loads,
            );

            let mut lat = time_ops(read.ops, |i| {
                let (params, expect) = &ops[i];
                let mut got = Vec::with_capacity(expect.len());
                let mut failure = None;
                s.visit_prepared_ref(&mut stmt, params, ROW_BYTES, |_, row| {
                    match (ref_u64(row[0]), ref_u64(row[1])) {
                        (Ok(id), Ok(score)) => got.push((id, score)),
                        (Err(e), _) | (_, Err(e)) => failure = Some(e),
                    }
                    ControlFlow::Continue(())
                })?;
                if let Some(e) = failure {
                    return Err(e);
                }
                check(got, expect)
            })?;
            record(
                results,
                read.name,
                "pindb_visit_ref",
                read.ops,
                trial,
                summarize(&mut lat),
            );
        }
    }
    Ok(())
}

fn run_writes(
    db: &RelationalDatabase,
    fx: &Fixture,
    config: &Config,
    results: &mut Results,
) -> BenchResult<()> {
    let mut s = Session::new(db);
    let mut update = s.prepare("UPDATE items SET score = $2 WHERE id = $1")?;
    let mut next_score = fx.rows;
    let before = db.stats()?.checkpoint;
    let staging_before = pincore::staging_counters();
    drain_samples(false);
    for trial in 0..config.trials {
        let ids = draws(0x0B_0000 + trial as u64, fx.rows, config.update_ops);
        let mut lat = time_ops(config.update_ops, |i| {
            next_score += 1;
            match s.execute_prepared(&mut update, &[int(ids[i]), int(next_score)])? {
                QueryResult::Affected(1) => Ok(()),
                other => Err(format!("update affected {other:?}").into()),
            }
        })?;
        record(
            results,
            "update_indexed",
            "pindb_prepared",
            config.update_ops,
            trial,
            summarize(&mut lat),
        );
    }

    // Automatic checkpoints show whether a workload ran long enough to rotate the log.
    let after = db.stats()?.checkpoint;
    println!(
        "# wal_bytes_per_commit update_indexed={} checkpoints={}",
        (after.wal_bytes_appended - before.wal_bytes_appended)
            / (config.trials * config.update_ops).max(1) as u64,
        after.automatic - before.automatic
    );
    let commits = (config.trials * config.update_ops).max(1) as u64;
    let (now, then) = (pincore::staging_counters(), staging_before);
    let per = |a: u64, b: u64| (a - b) / commits;
    println!(
        "# staging_per_commit update_indexed stage_us={} read_us={} base_reads={} staged_reads={} check_reads={} node_copies={}",
        per(now.stage_ns, then.stage_ns) / 1000,
        per(now.read_ns, then.read_ns) / 1000,
        per(now.base_reads, then.base_reads),
        per(now.staged_reads, then.staged_reads),
        per(now.check_reads, then.check_reads),
        per(now.node_copies, then.node_copies),
    );
    print_samples("update_indexed", &drain_samples(true));

    let mut next_id = fx.rows * 2;
    for table in ["items", "plain"] {
        let mut insert = s.prepare(&format!("INSERT INTO {table} VALUES ($1, $2, $3, $4, $5)"))?;
        let workload = format!(
            "insert_{}",
            if table == "items" { "indexed" } else { "plain" }
        );
        let before = db.stats()?.checkpoint;
        let mut commits = 0_u64;
        let mut commit_ns = Vec::new();
        let staging_before = pincore::staging_counters();
        drain_samples(false);
        for trial in 0..config.trials {
            let mut per_row = Vec::with_capacity(config.insert_batches);
            for _ in 0..config.insert_batches {
                commits += 1;
                let started = Instant::now();
                s.execute("BEGIN", &[])?;
                for _ in 0..INSERT_BATCH {
                    let id = next_id;
                    next_id += 1;
                    let params = [
                        int(id),
                        Value::Text(email_of(id)),
                        int(fx.grp(id)),
                        int(id),
                        Value::Text(NOTE.to_owned()),
                    ];
                    s.execute_prepared(&mut insert, &params)?;
                }
                let committing = Instant::now();
                s.execute("COMMIT", &[])?;
                commit_ns.push(u64::try_from(committing.elapsed().as_nanos())?);
                per_row.push(u64::try_from(started.elapsed().as_nanos())? / INSERT_BATCH);
            }
            record(
                results,
                &workload,
                "pindb_prepared",
                config.insert_batches,
                trial,
                summarize(&mut per_row),
            );
        }
        // WAL bytes per durable insert transaction (checkpoint records are 64 bytes each).
        let after = db.stats()?.checkpoint;
        println!(
            "# wal_bytes_per_commit {workload}={} checkpoints={}",
            (after.wal_bytes_appended - before.wal_bytes_appended) / commits.max(1),
            after.automatic - before.automatic
        );
        // Staging phases per commit; zero unless built with `pincore/staging-profile`.
        let (now, then) = (pincore::staging_counters(), staging_before);
        let per = |a: u64, b: u64| (a - b) / commits.max(1);
        println!(
            "# staging_per_commit {workload} stage_us={} read_us={} flush_us={} alloc_us={} frames_us={} prepare_us={} base_reads={} allocations={} node_copies={}",
            per(now.stage_ns, then.stage_ns) / 1000,
            per(now.read_ns, then.read_ns) / 1000,
            per(now.flush_ns, then.flush_ns) / 1000,
            per(now.alloc_ns, then.alloc_ns) / 1000,
            per(now.frames_ns, then.frames_ns) / 1000,
            per(now.prepare_ns, then.prepare_ns) / 1000,
            per(now.base_reads, then.base_reads),
            per(now.allocations, then.allocations),
            per(now.node_copies, then.node_copies),
        );
        print_samples(&workload, &drain_samples(true));
        commit_ns.sort_unstable();
        println!(
            "# commit_us_median {workload}={}",
            commit_ns.get(commit_ns.len() / 2).copied().unwrap_or(0) / 1000
        );
    }
    // The writes are checked by reading back the last updated row and the last inserted id.
    let QueryResult::Select { rows, .. } = s.execute(
        "SELECT score FROM items WHERE score = $1",
        &[int(next_score)],
    )?
    else {
        return Err("readback".into());
    };
    if rows.len() != 1 {
        return Err("last update not visible".into());
    }
    let QueryResult::Select { rows, .. } =
        s.execute("SELECT id FROM plain WHERE id = $1", &[int(next_id - 1)])?
    else {
        return Err("readback".into());
    };
    if rows.len() != 1 {
        return Err("last insert not visible".into());
    }
    Ok(())
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let base = PathBuf::from(env::var_os("PINBENCH_WORK_DIR").ok_or("set PINBENCH_WORK_DIR")?);
    if !base.is_dir() {
        return Err(format!("{} is not a directory", base.display()).into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let scratch = base.join(format!("idxbench-{}-{nonce}", std::process::id()));
    fs::create_dir(&scratch)?;
    let outcome = run(&config, &scratch);
    if outcome.is_ok() {
        let _ = fs::remove_dir_all(&scratch);
    } else {
        // The database may be the only evidence of what went wrong.
        eprintln!("failed; database kept in {}", scratch.display());
    }
    outcome
}

fn run(config: &Config, scratch: &std::path::Path) -> BenchResult<()> {
    let fx = Fixture {
        rows: config.rows,
        groups: config.rows / 16,
    };
    let started = Instant::now();
    let db = database(&scratch.join("db"), config)?;
    load(&db, &fx)?;
    println!("# idxbench (PinSQL Phase 13)");
    println!("# commit={}", git_commit());
    println!("# os={} arch={}", env::consts::OS, env::consts::ARCH);
    println!("# wal_revision={}", config.wal);
    println!("# commit_flushes={}", config.commit_flushes);
    println!(
        "# wal_reuse={} checkpoint_mib={}",
        config.wal_reuse, config.checkpoint_mib
    );
    println!("# key_format={}", config.key_format);
    println!("# row_format={}", config.row_format);
    println!(
        "# rows={} trials={} ops={} update_ops={} insert_batches={}x{INSERT_BATCH} cache_mib={} cache_policy={:?}",
        config.rows,
        config.trials,
        config.ops,
        config.update_ops,
        config.insert_batches,
        config.cache_mib,
        config.cache_policy
    );
    println!("# load_s={:.1}", started.elapsed().as_secs_f64());
    let tree = fs::metadata(scratch.join("db").join("tree"))?.len();
    println!("# footprint_pages={} footprint_bytes={tree}", tree / 8192);
    {
        let mut s = Session::new(&db);
        if config.analyze {
            s.execute("ANALYZE", &[])?;
        }
        println!("# analyze={}", u8::from(config.analyze));
        for read in reads(config) {
            for line in explain(&mut s, read.sql)? {
                println!("# plan {}: {line}", read.name);
            }
        }
    }
    println!("workload,path,rows,ops,ns_per_op,p50_ns,p99_ns");
    eprintln!("trial,workload,path,index,ops,ns_per_op,p50_ns,p99_ns");
    let mut results = Results::new();
    run_reads(&db, &fx, config, &mut results)?;
    run_writes(&db, &fx, config, &mut results)?;
    db.shutdown()?;
    for (workload, path, ops, trials) in &results {
        println!(
            "{workload},{path},{},{ops},{:.1},{},{}",
            config.rows,
            median(trials.iter().map(|t| t.mean_ns).collect(), f64::total_cmp),
            median(trials.iter().map(|t| t.p50_ns).collect(), Ord::cmp),
            median(trials.iter().map(|t| t.p99_ns).collect(), Ord::cmp),
        );
    }
    Ok(())
}
