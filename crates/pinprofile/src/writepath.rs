// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Per-row write-path cost breakdown (`pinprofile writepath [history]`).
//!
//! Builds the `idxbench` fixture (`items` with three secondary indexes and `plain` with none, 100k
//! rows by default) and measures, per row, where time and allocations go for: typed native indexed
//! insert, native batch insert, prepared SQL indexed insert, unprepared SQL insert, plain
//! insert (SQL and native, plus SQL with scattered keys) and durable indexed update. Inserts commit 500 rows per transaction as
//! `idxbench` does. Build with `--features pincore/staging-profile` for the phase columns; without
//! it only wall time, allocation counts and WAL bytes are produced (the phase instrumentation costs
//! about 30 ns per scope switch, so compare wall time between the two builds to see its overhead).
//!
//! Output (stdout): `workload,keyfmt,wal,kind,name,value`, with kinds `scalar`, `phase_us` (µs per
//! row), `phase_allocs` (allocation calls per row), `phase_entries` (scope entries per row),
//! `counter` (events per commit), `sample_us` (median coordinator phase per commit) and
//! `tail_us` (mean phases of the slowest 1% by service time, minimum 100 complete samples).
//!
//! `history` mode measures version history created by commits with 0, 1 and 4 active snapshots.
//!
//! Environment: `PINPROFILE_ROWS` (default 100000), `PINPROFILE_KEYFMT` (1 or 2, default 2),
//! `PINPROFILE_WAL` (1 or 2, default 1), `PINPROFILE_COMMITS` (measured commits per workload,
//! default 12), `PINPROFILE_UPDATES` (measured updates, default 300).

use std::{
    env,
    path::Path,
    sync::mpsc::{Receiver, sync_channel},
    time::{Duration, Instant},
};

use pincore::{
    btree::BufferPoolConfig,
    database::{CheckpointPolicy, CommitGroupSample, Database, TransactionConfig},
    profile::{self, Counter, Phase, PhaseTotals},
    relational::{KeyFormat, RelationalDatabase, Value, ValueRef},
    wal_file::WalStart,
    wal_tree::WalTree,
    wal_v2::WalFormat,
};
use pinsql::Session;

use crate::alloc;
use crate::fixture::{BenchResult, start};

const BATCH: u64 = 500;
const LOAD_BATCH: u64 = 800;
const NOTE: &str = "indexed-fixture-row-note";
const COLUMNS: &str = "(id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, \
                       score BIGINT NOT NULL, note TEXT NOT NULL)";

fn email_of(id: u64) -> String {
    format!("u{id:08}@x.test")
}

fn int(v: u64) -> Value {
    Value::Int64(i64::try_from(v).expect("fits i64"))
}

struct Env {
    rows: u64,
    keyfmt: u64,
    wal: u64,
    /// Write new WAL generations over the retired log.
    reuse: u64,
    checkpoint_mib: u64,
    commits: u64,
    updates: u64,
}

fn number(name: &str, default: u64) -> BenchResult<u64> {
    Ok(env::var(name).map_or(Ok(default), |v| v.parse())?)
}

fn open(dir: &Path, cfg: &Env) -> BenchResult<(RelationalDatabase, Receiver<CommitGroupSample>)> {
    std::fs::create_dir(dir)?;
    let begin: WalStart = start();
    let config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 16 << 20,
            ..BufferPoolConfig::default()
        },
        wal_format: if cfg.wal == 2 {
            WalFormat::V2_DEFAULT
        } else {
            WalFormat::V1
        },
        reuse_wal_space: cfg.reuse == 1,
        checkpoint: CheckpointPolicy {
            wal_bytes: Some(cfg.checkpoint_mib << 20),
            ..CheckpointPolicy::default()
        },
        ..TransactionConfig::default()
    };
    let max_pages = usize::try_from(cfg.rows / 4 + 4096)?;
    let format = if cfg.keyfmt == 2 {
        KeyFormat::V2
    } else {
        KeyFormat::V1
    };
    let db = RelationalDatabase::create_with_key_format(
        dir.join("tree"),
        dir.join("wal"),
        max_pages,
        begin,
        config,
        format,
    )?;
    db.shutdown()?;
    let tree = WalTree::open(dir.join("tree"), dir.join("wal"), max_pages, begin)?;
    let (sender, receiver) = sync_channel(1 << 16);
    let storage = Database::from_tree_profiled(tree, config, sender)?;
    Ok((
        RelationalDatabase::from_storage(storage, begin, config)?,
        receiver,
    ))
}

fn load(db: &RelationalDatabase, rows: u64) -> BenchResult<()> {
    let groups = rows / 16;
    let mut s = Session::new(db);
    s.execute(&format!("CREATE TABLE items {COLUMNS}"), &[])?;
    s.execute(&format!("CREATE TABLE plain {COLUMNS}"), &[])?;
    s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
    s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
    s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    for table in ["items", "plain"] {
        let mut id = 0;
        while id < rows {
            let end = (id + LOAD_BATCH).min(rows);
            let emails: Vec<String> = (id..end).map(email_of).collect();
            let data: Vec<[ValueRef<'_>; 5]> = (id..end)
                .zip(&emails)
                .map(|(row, email)| {
                    [
                        ValueRef::Int64(row as i64),
                        ValueRef::Text(email),
                        ValueRef::Int64((row % groups) as i64),
                        ValueRef::Int64((row * 7919 % rows) as i64),
                        ValueRef::Text(NOTE),
                    ]
                })
                .collect();
            let mut tx = db.begin_write()?;
            tx.open_table("public", table)?
                .insert_batch(data.iter().map(|row| row.as_slice()))?;
            tx.commit()?;
            id = end;
        }
    }
    db.checkpoint()?;
    Ok(())
}

#[derive(Clone)]
struct Snap {
    phases: Vec<(Phase, PhaseTotals)>,
    events: Vec<(Counter, u64)>,
    calls: u64,
    bytes: u64,
    wal: u64,
    automatic_checkpoints: u64,
}

fn snap(db: &RelationalDatabase) -> BenchResult<Snap> {
    let (calls, bytes) = alloc::totals();
    let stats = db.stats()?;
    Ok(Snap {
        phases: profile::totals(),
        events: profile::events(),
        calls,
        bytes,
        wal: stats.checkpoint.wal_bytes_appended,
        automatic_checkpoints: stats.checkpoint.automatic,
    })
}

struct Out {
    keyfmt: u64,
    wal: u64,
}

impl Out {
    fn line(&self, workload: &str, kind: &str, name: &str, value: f64) {
        println!(
            "{workload},{},{},{kind},{name},{value:.4}",
            self.keyfmt, self.wal
        );
    }
}

fn median_us(samples: &[CommitGroupSample], f: impl Fn(&CommitGroupSample) -> Duration) -> f64 {
    let mut v: Vec<f64> = samples.iter().map(|s| f(s).as_secs_f64() * 1e6).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Emits the difference between two snapshots, per row and per commit.
#[allow(clippy::too_many_arguments)]
fn emit(
    out: &Out,
    workload: &str,
    rows: u64,
    commits: u64,
    before: &Snap,
    after: &Snap,
    stmt_ns: u64,
    commit_ns: u64,
    samples: &[CommitGroupSample],
) {
    let per_row = |v: f64| v / rows as f64;
    let per_commit = |v: f64| v / commits.max(1) as f64;
    out.line(workload, "scalar", "rows", rows as f64);
    out.line(workload, "scalar", "commits", commits as f64);
    out.line(
        workload,
        "scalar",
        "wall_us_row",
        per_row((stmt_ns + commit_ns) as f64 / 1e3),
    );
    out.line(
        workload,
        "scalar",
        "stmt_us_row",
        per_row(stmt_ns as f64 / 1e3),
    );
    out.line(
        workload,
        "scalar",
        "commit_us_row",
        per_row(commit_ns as f64 / 1e3),
    );
    out.line(
        workload,
        "scalar",
        "allocs_row",
        per_row((after.calls - before.calls) as f64),
    );
    out.line(
        workload,
        "scalar",
        "alloc_bytes_row",
        per_row((after.bytes - before.bytes) as f64),
    );
    out.line(
        workload,
        "scalar",
        "wal_bytes_commit",
        per_commit((after.wal - before.wal) as f64),
    );
    out.line(
        workload,
        "scalar",
        "auto_checkpoints",
        (after.automatic_checkpoints - before.automatic_checkpoints) as f64,
    );
    for ((phase, a), (_, b)) in after.phases.iter().zip(&before.phases) {
        let nanos = a.nanos - b.nanos;
        if nanos == 0 && a.entries == b.entries {
            continue;
        }
        out.line(
            workload,
            "phase_us",
            phase.name(),
            per_row(nanos as f64 / 1e3),
        );
        out.line(
            workload,
            "phase_allocs",
            phase.name(),
            per_row((a.allocs - b.allocs) as f64),
        );
        out.line(
            workload,
            "phase_entries",
            phase.name(),
            per_row((a.entries - b.entries) as f64),
        );
    }
    for ((counter, a), (_, b)) in after.events.iter().zip(&before.events) {
        out.line(
            workload,
            "counter",
            counter.name(),
            per_commit((a - b) as f64),
        );
    }
    // Compare phases of the same slow commits. Independent phase percentiles
    // may describe entirely different groups. Exclude incomplete/retried groups.
    let mut complete: Vec<_> = samples
        .iter()
        .filter(|s| {
            !s.retried
                && s.persistence.wal_sync.is_some()
                && s.persistence.journal.is_some()
                && s.persistence.publication.is_some()
        })
        .collect();
    out.line(workload, "scalar", "complete_groups", complete.len() as f64);
    if complete.len() >= 100 {
        let count = complete.len().div_ceil(100);
        complete.select_nth_unstable_by_key(count - 1, |s| std::cmp::Reverse(s.service));
        let tail = &complete[..count];
        out.line(workload, "scalar", "tail_groups", count as f64);
        let mean = |name, phase: fn(&CommitGroupSample) -> Duration| {
            let total: f64 = tail.iter().map(|s| phase(s).as_secs_f64()).sum();
            out.line(workload, "tail_us", name, total * 1e6 / count as f64);
        };
        mean("service", |s| s.service);
        mean("staging", |s| s.persistence.staging);
        mean("history_capture", |s| s.history_capture);
        mean("wal_sync", |s| s.persistence.wal_sync.unwrap());
        mean("journal", |s| s.persistence.journal.unwrap());
        mean("publication_write", |s| s.persistence.publication.unwrap());
    }
    if !samples.is_empty() {
        out.line(
            workload,
            "sample_us",
            "service",
            median_us(samples, |s| s.service),
        );
        out.line(
            workload,
            "sample_us",
            "staging",
            median_us(samples, |s| s.persistence.staging),
        );
        out.line(
            workload,
            "sample_us",
            "history_reservation",
            median_us(samples, |s| s.history_reservation),
        );
        out.line(
            workload,
            "sample_us",
            "history_capture",
            median_us(samples, |s| s.history_capture),
        );
        out.line(
            workload,
            "sample_us",
            "wal_append_incl_sync",
            median_us(samples, |s| s.persistence.wal_append.unwrap_or_default()),
        );
        out.line(
            workload,
            "sample_us",
            "wal_sync",
            median_us(samples, |s| s.persistence.wal_sync.unwrap_or_default()),
        );
        out.line(
            workload,
            "sample_us",
            "journal",
            median_us(samples, |s| s.persistence.journal.unwrap_or_default()),
        );
        out.line(
            workload,
            "sample_us",
            "publication_write",
            median_us(samples, |s| s.persistence.publication.unwrap_or_default()),
        );
        out.line(
            workload,
            "sample_us",
            "publication_gate_wait",
            median_us(samples, |s| s.publication_gate_wait),
        );
        out.line(
            workload,
            "sample_us",
            "pin_release",
            median_us(samples, |s| s.pin_release),
        );
    }
}

fn drain(receiver: &Receiver<CommitGroupSample>) -> Vec<CommitGroupSample> {
    receiver.try_iter().collect()
}

/// Runs `warm` unmeasured then `units` measured repetitions of `one`, which returns the
/// statement and commit nanoseconds of one unit of `rows_per_unit` rows.
#[allow(clippy::too_many_arguments)]
fn measure(
    out: &Out,
    db: &RelationalDatabase,
    receiver: &Receiver<CommitGroupSample>,
    workload: &str,
    rows_per_unit: u64,
    warm: u64,
    units: u64,
    mut one: impl FnMut() -> BenchResult<(u64, u64)>,
) -> BenchResult<()> {
    for _ in 0..warm {
        one()?;
    }
    drain(receiver);
    let before = snap(db)?;
    let (mut stmt, mut commit) = (0, 0);
    for _ in 0..units {
        let (s, c) = one()?;
        stmt += s;
        commit += c;
    }
    let after = snap(db)?;
    let samples = drain(receiver);
    emit(
        out,
        workload,
        units * rows_per_unit,
        units,
        &before,
        &after,
        stmt,
        commit,
        &samples,
    );
    Ok(())
}

fn nanos(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

struct Ids {
    items: u64,
    plain: u64,
}

fn prepared_params(first: u64, rows: u64, groups: u64) -> Vec<[Value; 5]> {
    (first..first + BATCH)
        .map(|id| {
            [
                int(id),
                Value::Text(email_of(id)),
                int(id % groups),
                int(id),
                Value::Text(NOTE.to_owned()),
            ]
        })
        .inspect(|_| {
            let _ = rows;
        })
        .collect()
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let cfg = Env {
        rows: number("PINPROFILE_ROWS", 100_000)?,
        keyfmt: number("PINPROFILE_KEYFMT", 2)?,
        wal: number("PINPROFILE_WAL", 1)?,
        reuse: number("PINPROFILE_WAL_REUSE", 0)?,
        checkpoint_mib: number("PINPROFILE_CHECKPOINT_MIB", 64)?,
        commits: number("PINPROFILE_COMMITS", 12)?,
        updates: number("PINPROFILE_UPDATES", 300)?,
    };
    profile::set_alloc_probe(alloc::thread_calls);
    let (db, receiver) = open(&scratch.join("wp"), &cfg)?;
    load(&db, cfg.rows)?;
    drain(&receiver);
    let out = Out {
        keyfmt: cfg.keyfmt,
        wal: cfg.wal,
    };
    if env::args().nth(2).as_deref() == Some("history") {
        history(&out, &db, &receiver, &cfg)?;
    } else {
        workloads(&out, &db, &receiver, &cfg)?;
    }
    db.shutdown()?;
    Ok(())
}

fn workloads(
    out: &Out,
    db: &RelationalDatabase,
    receiver: &Receiver<CommitGroupSample>,
    cfg: &Env,
) -> BenchResult<()> {
    let groups = cfg.rows / 16;
    let mut ids = Ids {
        items: cfg.rows * 2,
        plain: cfg.rows * 2,
    };
    let mut s = Session::new(db);
    let (warm, units) = (2, cfg.commits);

    // (a) typed native indexed insert, one `insert` call per row.
    native(
        out,
        db,
        receiver,
        "native_indexed",
        "items",
        &mut ids.items,
        groups,
        warm,
        units,
        false,
    )?;
    // (a') typed native batch insert (one `insert_batch` per commit).
    native(
        out,
        db,
        receiver,
        "native_indexed_batch",
        "items",
        &mut ids.items,
        groups,
        warm,
        units,
        true,
    )?;
    // (d') typed native plain insert.
    native(
        out,
        db,
        receiver,
        "native_plain",
        "plain",
        &mut ids.plain,
        groups,
        warm,
        units,
        false,
    )?;

    // (b) prepared SQL indexed insert and (d) prepared SQL plain insert.
    for (workload, table) in [
        ("sql_prepared_indexed", "items"),
        ("sql_prepared_plain", "plain"),
    ] {
        let mut insert = s.prepare(&format!("INSERT INTO {table} VALUES ($1, $2, $3, $4, $5)"))?;
        let next = if table == "items" {
            &mut ids.items
        } else {
            &mut ids.plain
        };
        let mut begin = s.prepare("BEGIN")?;
        let mut commit_stmt = s.prepare("COMMIT")?;
        measure(out, db, receiver, workload, BATCH, warm, units, || {
            let params = prepared_params(*next, cfg.rows, groups);
            *next += BATCH;
            let started = Instant::now();
            s.execute_prepared(&mut begin, &[])?;
            for row in &params {
                s.execute_prepared(&mut insert, row)?;
            }
            let stmt = nanos(started);
            let committing = Instant::now();
            s.execute_prepared(&mut commit_stmt, &[])?;
            Ok((stmt, nanos(committing)))
        })?;
    }

    // (c) unprepared SQL insert: the statement text is parsed, bound and planned per row.
    {
        let sql = "INSERT INTO items VALUES ($1, $2, $3, $4, $5)";
        let next = &mut ids.items;
        let mut begin = s.prepare("BEGIN")?;
        let mut commit_stmt = s.prepare("COMMIT")?;
        measure(
            out,
            db,
            receiver,
            "sql_unprepared_indexed",
            BATCH,
            warm,
            units,
            || {
                let params = prepared_params(*next, cfg.rows, groups);
                *next += BATCH;
                let started = Instant::now();
                s.execute_prepared(&mut begin, &[])?;
                for row in &params {
                    s.execute(sql, row)?;
                }
                let stmt = nanos(started);
                let committing = Instant::now();
                s.execute_prepared(&mut commit_stmt, &[])?;
                Ok((stmt, nanos(committing)))
            },
        )?;
    }

    // (e) durable indexed update: autocommit, one row and one commit per operation.
    {
        let mut update = s.prepare("UPDATE items SET score = $2 WHERE id = $1")?;
        let mut rng = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next_score = cfg.rows * 4;
        measure(
            out,
            db,
            receiver,
            "update_indexed",
            1,
            20,
            cfg.updates,
            || {
                rng ^= rng >> 12;
                rng ^= rng << 25;
                rng ^= rng >> 27;
                let id = rng.wrapping_mul(0x2545_F491_4F6C_DD1D) % cfg.rows;
                next_score += 1;
                let params = [int(id), int(next_score)];
                let started = Instant::now();
                s.execute_prepared(&mut update, &params)?;
                Ok((nanos(started), 0))
            },
        )?;
    }

    // (f) prepared plain insert with scattered keys: consecutive rows rarely share a leaf.
    {
        let mut insert = s.prepare("INSERT INTO plain VALUES ($1, $2, $3, $4, $5)")?;
        let mut begin = s.prepare("BEGIN")?;
        let mut commit_stmt = s.prepare("COMMIT")?;
        let mut next = 0_u64;
        measure(
            out,
            db,
            receiver,
            "sql_prepared_plain_scattered",
            BATCH,
            warm,
            units,
            || {
                let mut params = prepared_params(next, cfg.rows, groups);
                for (index, row) in (next..).zip(&mut params) {
                    // An odd multiplier permutes 40-bit values, so the ids are distinct.
                    let scattered = index.wrapping_mul(0x9E_3779_B97F) & ((1 << 40) - 1);
                    row[0] = int((1 << 40) + scattered);
                }
                next += BATCH;
                let started = Instant::now();
                s.execute_prepared(&mut begin, &[])?;
                for row in &params {
                    s.execute_prepared(&mut insert, row)?;
                }
                let stmt = nanos(started);
                let committing = Instant::now();
                s.execute_prepared(&mut commit_stmt, &[])?;
                Ok((stmt, nanos(committing)))
            },
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn native(
    out: &Out,
    db: &RelationalDatabase,
    receiver: &Receiver<CommitGroupSample>,
    workload: &str,
    table: &str,
    next: &mut u64,
    groups: u64,
    warm: u64,
    units: u64,
    batch: bool,
) -> BenchResult<()> {
    measure(out, db, receiver, workload, BATCH, warm, units, || {
        let first = *next;
        *next += BATCH;
        let emails: Vec<String> = (first..first + BATCH).map(email_of).collect();
        let started = Instant::now();
        let mut tx = db.begin_write()?;
        {
            let mut handle = tx.open_table("public", table)?;
            if batch {
                let data: Vec<[ValueRef<'_>; 5]> = (first..first + BATCH)
                    .zip(&emails)
                    .map(|(id, email)| row_ref(id, email, groups))
                    .collect();
                handle.insert_batch(data.iter().map(|row| row.as_slice()))?;
            } else {
                for (id, email) in (first..first + BATCH).zip(&emails) {
                    handle.insert(&row_ref(id, email, groups))?;
                }
            }
        }
        let stmt = nanos(started);
        let committing = Instant::now();
        tx.commit()?;
        Ok((stmt, nanos(committing)))
    })
}

fn row_ref(id: u64, email: &str, groups: u64) -> [ValueRef<'_>; 5] {
    [
        ValueRef::Int64(id as i64),
        ValueRef::Text(email),
        ValueRef::Int64((id % groups) as i64),
        ValueRef::Int64(id as i64),
        ValueRef::Text(NOTE),
    ]
}

/// Version history created by commits while 0, 1 and 4 snapshots are active.
fn history(
    out: &Out,
    db: &RelationalDatabase,
    receiver: &Receiver<CommitGroupSample>,
    cfg: &Env,
) -> BenchResult<()> {
    let groups = cfg.rows / 16;
    let mut next = cfg.rows * 2;
    let mut rng = 0x1234_5678_9ABC_DEF1_u64;
    let mut next_score = cfg.rows * 4;
    for snapshots in [0_usize, 1, 4] {
        // Settle: drain history left by the previous scenario.
        for _ in 0..3 {
            history_insert(db, &mut next, groups)?;
        }
        let held: Vec<_> = (0..snapshots)
            .map(|_| db.begin_read())
            .collect::<Result<_, _>>()?;
        for kind in ["insert", "update"] {
            let workload = format!("history_{kind}_snapshots{snapshots}");
            drain(receiver);
            let before = snap(db)?;
            let mut stmt = 0;
            let mut commit = 0;
            // Random updates retain ~1,500 pages (12 MB) per commit; with a snapshot held, the 64 MiB
            // history budget (`HistoryFull`) allows only a few before commits are refused.
            let commits = if kind == "update" && snapshots > 0 {
                3
            } else {
                cfg.commits
            };
            for _ in 0..commits {
                let (s, c) = if kind == "insert" {
                    history_insert(db, &mut next, groups)?
                } else {
                    history_update(db, &mut rng, &mut next_score, cfg.rows, groups)?
                };
                stmt += s;
                commit += c;
            }
            let after = snap(db)?;
            let samples = drain(receiver);
            emit(
                out,
                &workload,
                commits * BATCH,
                commits,
                &before,
                &after,
                stmt,
                commit,
                &samples,
            );
            let stats = db.stats()?;
            out.line(
                &workload,
                "scalar",
                "retained_pages",
                stats.retained_pages as f64,
            );
            out.line(
                &workload,
                "scalar",
                "accounted_history_bytes",
                stats.accounted_history_bytes as f64,
            );
            out.line(
                &workload,
                "scalar",
                "reclaimed_entries",
                stats.reclaimed_entries as f64,
            );
        }
        drop(held);
        history_insert(db, &mut next, groups)?;
        let stats = db.stats()?;
        let workload = format!("history_after_release_snapshots{snapshots}");
        out.line(
            &workload,
            "scalar",
            "retained_pages",
            stats.retained_pages as f64,
        );
        out.line(
            &workload,
            "scalar",
            "accounted_history_bytes",
            stats.accounted_history_bytes as f64,
        );
    }
    Ok(())
}

fn history_insert(db: &RelationalDatabase, next: &mut u64, groups: u64) -> BenchResult<(u64, u64)> {
    let first = *next;
    *next += BATCH;
    let emails: Vec<String> = (first..first + BATCH).map(email_of).collect();
    let started = Instant::now();
    let mut tx = db.begin_write()?;
    {
        let mut handle = tx.open_table("public", "items")?;
        for (id, email) in (first..first + BATCH).zip(&emails) {
            handle.insert(&row_ref(id, email, groups))?;
        }
    }
    let stmt = nanos(started);
    let committing = Instant::now();
    tx.commit()?;
    Ok((stmt, nanos(committing)))
}

fn history_update(
    db: &RelationalDatabase,
    rng: &mut u64,
    next_score: &mut u64,
    rows: u64,
    groups: u64,
) -> BenchResult<(u64, u64)> {
    let started = Instant::now();
    let mut tx = db.begin_write()?;
    {
        let mut handle = tx.open_table("public", "items")?;
        for _ in 0..BATCH {
            *rng ^= *rng >> 12;
            *rng ^= *rng << 25;
            *rng ^= *rng >> 27;
            let id = rng.wrapping_mul(0x2545_F491_4F6C_DD1D) % rows;
            *next_score += 1;
            let email = email_of(id);
            let mut row = row_ref(id, &email, groups);
            row[3] = ValueRef::Int64(*next_score as i64);
            handle.update(&[ValueRef::Int64(id as i64)], &row)?;
        }
    }
    let stmt = nanos(started);
    let committing = Instant::now();
    tx.commit()?;
    Ok((stmt, nanos(committing)))
}
