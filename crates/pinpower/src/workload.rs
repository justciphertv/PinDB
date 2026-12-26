// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The deterministic workload. Writer `w` commits transactions `seq = 1, 2, 3, ...` in order;
//! transaction `(w, seq)` inserts one `txlog` row and updates the writer's `heads` row in the same
//! transaction, so every committed state satisfies, per writer:
//!
//! * `txlog` holds exactly `seq = 1..=L` (no gaps), each row with the payload derived from
//!   `(w, seq)`;
//! * `heads.last_seq = L` and `heads.total = sum(a)` over those rows.
//!
//! Every value is a pure function of `(w, seq)`, so recovery is checked without trusting any
//! state written by the run itself.

use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use pincore::relational::{
    Column, DataType, Error, IndexDefinition, RelationalDatabase, TableDefinition, Value, ValueRef,
};
use pincore::wal::WalIdentity;
use pincore::wal_file::{WalPosition, WalStart};
use pincore::{
    database::{CheckpointPolicy, DatabaseError, TransactionConfig},
    wal_tree::AnchorLag,
    wal_v2::WalFormat,
};

use crate::Fallible;
use crate::ledger::Sink;

pub const MAX_PAGES: usize = 1 << 18;
const PAYLOAD: usize = 200;

pub fn tree_path(dir: &Path) -> PathBuf {
    dir.join("power.pin")
}

pub fn wal_path(dir: &Path) -> PathBuf {
    dir.join("power.wal")
}

pub const fn start() -> WalStart {
    WalStart {
        identity: WalIdentity {
            database_id: *b"pinpower-qualify",
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    }
}

pub fn a_of(writer: u32, seq: u64) -> i64 {
    ((u64::from(writer) * 1_000_003 + seq * 7_919) % 1_000_000) as i64
}

pub fn b_of(writer: u32, seq: u64) -> i64 {
    (seq as i64).wrapping_mul(31) ^ i64::from(writer)
}

pub fn payload_of(writer: u32, seq: u64) -> Vec<u8> {
    let mut state = (u64::from(writer) << 40) ^ seq ^ 0x9e37_79b9_7f4a_7c15;
    (0..PAYLOAD)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect()
}

pub fn create(dir: &Path) -> Fallible<()> {
    std::fs::create_dir_all(dir)?;
    let db = RelationalDatabase::create(
        tree_path(dir),
        wal_path(dir),
        MAX_PAGES,
        start(),
        TransactionConfig::default(),
    )?;
    let mut tx = db.begin_write()?;
    tx.create_table(
        "public",
        "txlog",
        TableDefinition::new(
            vec![
                Column::new("writer", DataType::Int64),
                Column::new("seq", DataType::Int64),
                Column::new("a", DataType::Int64),
                Column::new("b", DataType::Int64),
                Column::new("payload", DataType::Blob),
            ],
            vec![0, 1],
        )?,
    )?;
    // A secondary index on `a`, so recovery also checks that index entries match their rows.
    tx.create_index("public", "txlog", "txlog_a", IndexDefinition::new(vec![2]))?;
    tx.create_table(
        "public",
        "heads",
        TableDefinition::new(
            vec![
                Column::new("writer", DataType::Int64),
                Column::new("last_seq", DataType::Int64),
                Column::new("total", DataType::Int64),
            ],
            vec![0],
        )?,
    )?;
    tx.commit()?;
    db.shutdown()?;
    Ok(())
}

/// Opens with the engine's defaults, which include WAL space reuse.
pub fn open(dir: &Path) -> Result<RelationalDatabase, Error> {
    let defaults = TransactionConfig::default();
    open_with(
        dir,
        None,
        defaults.wal_format,
        defaults.reuse_wal_space,
        defaults.one_flush_commit,
    )
}

/// Opens with an automatic checkpoint every `checkpoint_mib` MiB of WAL, so a short run
/// rotates the WAL often and a kill can land inside an automatic checkpoint or rotation.
/// `None` keeps the default policy. `wal_format` selects the record format later commits use;
/// recovery reads every format. `reuse_wal_space` writes new generations over the retired log.
/// `one_flush_commit` selects the opt-in one-flush commit (ADR 0028).
pub fn open_with(
    dir: &Path,
    checkpoint_mib: Option<u64>,
    wal_format: WalFormat,
    reuse_wal_space: bool,
    one_flush_commit: Option<AnchorLag>,
) -> Result<RelationalDatabase, Error> {
    let mut config = TransactionConfig {
        wal_format,
        reuse_wal_space,
        one_flush_commit,
        ..TransactionConfig::default()
    };
    if let Some(mib) = checkpoint_mib {
        config.checkpoint = CheckpointPolicy {
            wal_bytes: Some(mib << 20),
            ..config.checkpoint
        };
    }
    RelationalDatabase::open(tree_path(dir), wal_path(dir), MAX_PAGES, start(), config)
}

/// The writer's committed head `(last_seq, total)`, or `(0, 0)` before its first commit.
pub fn head(db: &RelationalDatabase, writer: u32) -> Fallible<(u64, i64)> {
    let read = db.begin_read()?;
    let heads = read.open_table("public", "heads")?;
    Ok(match heads.get(&[ValueRef::Int64(i64::from(writer))])? {
        Some(row) => match (&row[1], &row[2]) {
            (Value::Int64(last), Value::Int64(total)) => (u64::try_from(*last)?, *total),
            _ => return Err("heads row has wrong types".into()),
        },
        None => (0, 0),
    })
}

/// Commits one transaction of `writer`.
fn commit(db: &RelationalDatabase, writer: u32, seq: u64, total: i64) -> Result<(), Error> {
    let w = i64::from(writer);
    let s = i64::try_from(seq).map_err(|_| Error::IntegerOverflow)?;
    let payload = payload_of(writer, seq);
    let mut tx = db.begin_write()?;
    tx.open_table("public", "txlog")?.insert(&[
        ValueRef::Int64(w),
        ValueRef::Int64(s),
        ValueRef::Int64(a_of(writer, seq)),
        ValueRef::Int64(b_of(writer, seq)),
        ValueRef::Blob(&payload),
    ])?;
    tx.open_table("public", "heads")?.upsert(&[
        ValueRef::Int64(w),
        ValueRef::Int64(s),
        ValueRef::Int64(total),
    ])?;
    tx.commit()?;
    Ok(())
}

pub struct RunStats {
    pub commits: u64,
    pub retries: u64,
}
// Signal peers before joining them, even if a writer panics.
fn stop_on_error<T>(
    stop: &AtomicBool,
    work: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err("writer panicked".to_owned()));
    if result.is_err() {
        stop.store(true, Ordering::Relaxed);
    }
    result
}

/// Runs `writers` writers until `deadline` (or forever) or `stop`. Each resumes after its
/// committed head. Returns on the first non-retryable error.
pub fn run(
    db: &RelationalDatabase,
    ledger: &Sink,
    writers: u32,
    deadline: Option<Instant>,
    stop: &AtomicBool,
) -> Fallible<RunStats> {
    let commits = AtomicU64::new(0);
    let retries = AtomicU64::new(0);
    let results: Vec<Result<(), String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..writers)
            .map(|writer| {
                let (commits, retries) = (&commits, &retries);
                scope.spawn(move || stop_on_error(stop, || -> Result<(), String> {
                    let (mut seq, mut total) = head(db, writer).map_err(|e| e.to_string())?;
                    while !stop.load(Ordering::Relaxed)
                        && deadline.is_none_or(|d| Instant::now() < d)
                    {
                        let next = seq + 1;
                        let next_total = total.wrapping_add(a_of(writer, next));
                        ledger.record('I', writer, next).map_err(|e| e.to_string())?;
                        match commit(db, writer, next, next_total) {
                            Ok(()) => {
                                ledger.record('A', writer, next).map_err(|e| e.to_string())?;
                                (seq, total) = (next, next_total);
                                commits.fetch_add(1, Ordering::Relaxed);
                            }
                            Err(error) => {
                                // A stable head alone cannot distinguish a retryable failure
                                // from a permanent error or an indeterminate commit outcome.
                                if !matches!(
                                    error,
                                    Error::Storage(
                                        DatabaseError::Conflict
                                            | DatabaseError::SnapshotBusy
                                            | DatabaseError::HistoryFull
                                            | DatabaseError::QueueFull
                                    )
                                ) {
                                    return Err(format!("commit of {writer}/{next} failed: {error}"));
                                }
                                let (now, now_total) =
                                    head(db, writer).map_err(|e| format!("{error}; then {e}"))?;
                                if now == next {
                                    return Err(format!(
                                        "commit of {writer}/{next} failed ({error}) but is visible"
                                    ));
                                }
                                if now != seq || now_total != total {
                                    return Err(format!("writer {writer} head moved unexpectedly"));
                                }
                                retries.fetch_add(1, Ordering::Relaxed);
                                std::thread::sleep(Duration::from_millis(1));
                            }
                        }
                    }
                    Ok(())
                }))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("writer panicked".to_owned()))
            })
            .collect()
    });
    for result in results {
        result.map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    }
    Ok(RunStats {
        commits: commits.into_inner(),
        retries: retries.into_inner(),
    })
}

/// Reads every `txlog` row of `writer` in key order.
pub fn visit_writer(
    db: &RelationalDatabase,
    writer: u32,
    mut visit: impl FnMut(u64, i64, i64, &[u8]) -> Fallible<()>,
) -> Fallible<()> {
    let read = db.begin_read()?;
    let txlog = read.open_table("public", "txlog")?;
    let w = [ValueRef::Int64(i64::from(writer))];
    let mut cursor = txlog.scan_prefix(&w)?;
    while let Some(row) = cursor.next_row()? {
        let (ValueRef::Int64(seq), ValueRef::Int64(a), ValueRef::Int64(b), ValueRef::Blob(p)) =
            (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)
        else {
            return Err("txlog row has wrong types".into());
        };
        visit(u64::try_from(seq)?, a, b, p)?;
    }
    Ok(())
}

/// Writers that have a `heads` row.
pub fn writers(db: &RelationalDatabase) -> Fallible<Vec<u32>> {
    let read = db.begin_read()?;
    let heads = read.open_table("public", "heads")?;
    let mut cursor = heads.scan(Bound::Unbounded, Bound::Unbounded)?;
    let mut out = Vec::new();
    while let Some(row) = cursor.next_row()? {
        let ValueRef::Int64(w) = row.get(0)? else {
            return Err("heads row has wrong types".into());
        };
        out.push(u32::try_from(w)?);
    }
    Ok(out)
}
#[cfg(test)]
#[test]
fn worker_failure_stops_peers() {
    let stop = AtomicBool::new(false);
    std::thread::scope(|s| {
        let peer = s.spawn(|| {
            let until = Instant::now() + Duration::from_secs(2);
            while !stop.load(Ordering::Relaxed) && Instant::now() < until {
                std::thread::yield_now();
            }
            stop.load(Ordering::Relaxed)
        });
        let failed = s.spawn(|| stop_on_error(&stop, || Err::<(), _>("failure".to_owned())));
        assert!(failed.join().unwrap().is_err());
        assert!(peer.join().unwrap());
    });
}
#[cfg(test)]
#[test]
fn worker_panic_stops_peers() {
    let stop = AtomicBool::new(false);
    let result = stop_on_error(&stop, || -> Result<(), String> { panic!("test panic") });
    assert!(result.is_err());
    assert!(stop.load(Ordering::Relaxed));
}

#[cfg(test)]
#[test]
fn duplicate_transaction_fails_without_retrying() {
    let dir = std::env::temp_dir().join(format!(
        "pinpower-duplicate-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    create(&dir).unwrap();
    let db = open(&dir).unwrap();
    // Seed a transaction with no matching head so the writer tries to insert it again.
    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "txlog")
        .unwrap()
        .insert(&[
            ValueRef::Int64(0),
            ValueRef::Int64(1),
            ValueRef::Int64(a_of(0, 1)),
            ValueRef::Int64(b_of(0, 1)),
            ValueRef::Blob(&payload_of(0, 1)),
        ])
        .unwrap();
    tx.commit().unwrap();

    let ledger = dir.join("ledger");
    let sink = Sink::file(&ledger).unwrap();
    let stop = AtomicBool::new(false);
    let result = run(
        &db,
        &sink,
        1,
        Some(Instant::now() + Duration::from_secs(2)),
        &stop,
    );
    drop(sink);
    let records = std::fs::read_to_string(ledger).unwrap();
    db.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();

    let Err(error) = result else {
        panic!("duplicate transaction was accepted");
    };
    assert_eq!(
        error.to_string(),
        "commit of 0/1 failed: primary key already exists"
    );
    assert_eq!(records, "I 0 1\n");
    assert!(stop.load(Ordering::Relaxed));
}
