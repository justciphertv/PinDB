// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Startup and memory engineering (Phase 13.5 Stage 5).
//!
//! For each database size in `PINPROFILE_SIZES` (rows; default `0,100000,1000000`) the harness
//! builds `s(id BIGINT PRIMARY KEY, v BIGINT, name TEXT)` with a secondary index `s_v ON s (v)`,
//! loads it in 1,000-row commits with increasing keys, checkpoints and shuts down. Then:
//!
//! * `clean`: `PINPROFILE_TRIALS` (default 3) reopens after a clean shutdown. Each trial opens
//!   the bare `WalTree` once for its phase timings (`files`, `wal_inspect`, `recovery_sync`,
//!   `replay`, `page_scan`, `tree_validate`, see `WalTreeOpenTimings`; `fast_path` is 1 when a
//!   clean-close record let it skip the whole-file checks) and then times a full
//!   `RelationalDatabase::open` (`open_ms`: phases plus transaction coordinator, buffer pool and
//!   catalog check), its idle heap (`idle_heap`), the first point read and `shutdown`.
//! * `dirty`: a child process (`pinprofile startup-dirty`) opens the database, commits
//!   `PINPROFILE_DIRTY_COMMITS` (default 200) transactions of 50 updates each without a
//!   checkpoint and exits without shutting down. The parent then reopens, which replays the WAL.
//! * `cycles`: 30 open/read/shutdown cycles on the largest size; `heap_first` and `heap_last`
//!   are the live heap after the first and last cycle, `fds_*` the open descriptors on Linux.
//! * `seq_read_ms`: one sequential read of the tree file through the OS (a page-cache-warm
//!   lower bound for any pass over the whole file).
//!
//! The memory matrix (`PINPROFILE_MEMORY=1`) reopens the largest database with buffer-pool
//! budgets 4, 16, 64, 128 and 512 MiB and runs 1, 4, 8, 16, 32 and 64 workers of random
//! prepared point reads for `PINPROFILE_SECONDS` (default 1.5). It reports the heap before the
//! workers, the highest sampled heap while they run, the heap after they stop and their sessions
//! are dropped, and on Linux `VmRSS` and `VmHWM`. Heap figures are bytes requested through the
//! global allocator (engine-accounted plus every other Rust allocation); RSS adds allocator
//! retention and code; the OS file cache is outside both.

use std::{
    env, fs,
    hint::black_box,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use pincore::{
    relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef},
    wal_file::WalStart,
    wal_tree::WalTree,
};
use pinsql::{QueryResult, Session};

use crate::alloc;
use crate::fixture::{self, BenchResult, config, files};
use crate::results::Lcg;

const BUDGETS: [usize; 5] = [4, 16, 64, 128, 512];
const WORKERS: [usize; 6] = [1, 4, 8, 16, 32, 64];

fn sizes() -> BenchResult<Vec<u64>> {
    Ok(env::var("PINPROFILE_SIZES")
        .unwrap_or_else(|_| "0,100000,1000000".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?)
}

fn env_u64(name: &str, default: u64) -> BenchResult<u64> {
    Ok(env::var(name).map_or(Ok(default), |v| v.parse())?)
}

fn max_pages(rows: u64) -> usize {
    usize::try_from(rows / 24 + 20_000).expect("page count fits usize")
}

fn name_of(id: u64) -> String {
    format!("name-{id:010}")
}

struct Paths {
    dir: PathBuf,
    tree: PathBuf,
    wal: PathBuf,
    start: WalStart,
    pages: usize,
}

fn build(scratch: &Path, rows: u64) -> BenchResult<(Paths, f64)> {
    let name = format!("startup-{rows}");
    let (tree, wal, start) = files(scratch, &name)?;
    let paths = Paths {
        dir: scratch.join(&name),
        tree,
        wal,
        start,
        pages: max_pages(rows),
    };
    let t0 = Instant::now();
    let db = RelationalDatabase::create(&paths.tree, &paths.wal, paths.pages, start, config(64))?;
    {
        let definition = TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("v", DataType::Int64),
                Column::new("name", DataType::Text),
            ],
            vec![0],
        )?;
        let mut ddl = db.begin_write()?;
        ddl.create_table("public", "s", definition)?;
        ddl.commit()?;
        let mut session = Session::new(&db);
        session.execute("CREATE INDEX s_v ON s (v)", &[])?;
    }
    let mut id = 0;
    while id < rows {
        let end = (id + 1_000).min(rows);
        let names: Vec<String> = (id..end).map(name_of).collect();
        let values: Vec<[ValueRef<'_>; 3]> = (id..end)
            .zip(&names)
            .map(|(row, name)| {
                [
                    ValueRef::Int64(row as i64),
                    ValueRef::Int64(row as i64 * 3),
                    ValueRef::Text(name),
                ]
            })
            .collect();
        let mut tx = db.begin_write()?;
        tx.open_table("public", "s")?
            .insert_batch(values.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        id = end;
        if id.is_multiple_of(200_000) {
            db.checkpoint()?;
        }
    }
    db.checkpoint()?;
    db.shutdown()?;
    Ok((paths, t0.elapsed().as_secs_f64()))
}

fn dir_bytes(dir: &Path) -> u64 {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum()
    })
}

fn seq_read_ms(path: &Path) -> BenchResult<f64> {
    let t0 = Instant::now();
    let mut file = fs::File::open(path)?;
    let mut buf = vec![0u8; 1 << 20];
    let mut sum = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sum = sum.wrapping_add(u64::from(buf[0]));
    }
    black_box(sum);
    Ok(t0.elapsed().as_secs_f64() * 1e3)
}

fn proc_status(field: &str) -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(field))
                .and_then(|l| l.split_whitespace().nth(1).map(str::to_owned))
        })
        .unwrap_or_default()
}

fn open_fds() -> String {
    fs::read_dir("/proc/self/fd").map_or(String::new(), |d| d.count().to_string())
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

/// One reopen: bare-tree phase timings, then a full relational open, idle heap, first read and
/// shutdown. Returns the CSV fields after `size,kind,trial`.
fn reopen(paths: &Paths, rows: u64, rng: &mut Lcg) -> BenchResult<String> {
    let t0 = Instant::now();
    let tree = WalTree::open(&paths.tree, &paths.wal, paths.pages, paths.start)?;
    let tree_ms = ms(t0.elapsed());
    let phases = tree.open_timings().ok_or("open returned no timings")?;
    drop(tree);

    let before = alloc::live();
    let t0 = Instant::now();
    let db = RelationalDatabase::open(
        &paths.tree,
        &paths.wal,
        paths.pages,
        paths.start,
        config(64),
    )?;
    let open_ms = ms(t0.elapsed());
    let idle_heap = alloc::live().saturating_sub(before);
    let first_us = {
        let mut session = Session::new(&db);
        let id = if rows == 0 { 0 } else { rng.start_in(rows, 1) };
        let t0 = Instant::now();
        let result = session.execute(
            "SELECT v, name FROM s WHERE id = $1",
            &[Value::Int64(id as i64)],
        )?;
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let QueryResult::Select { rows: got, .. } = result else {
            return Err("not rows".into());
        };
        if got.len() != usize::from(rows != 0) {
            return Err(format!("first read returned {} rows", got.len()).into());
        }
        us
    };
    let t0 = Instant::now();
    db.shutdown()?;
    let shutdown_ms = ms(t0.elapsed());
    Ok(format!(
        "{tree_ms:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{},{open_ms:.2},{idle_heap},{first_us:.1},{shutdown_ms:.2}",
        ms(phases.files),
        ms(phases.wal_inspect),
        ms(phases.recovery_sync),
        ms(phases.replay),
        ms(phases.page_scan),
        ms(phases.tree_validate),
        phases.page_slots,
        phases.replayed_batches,
        u8::from(phases.fast_path),
    ))
}

/// The `startup-dirty` child: writes without a checkpoint and exits without shutting down.
pub fn dirty_child() -> BenchResult<()> {
    let dir = PathBuf::from(env::var("PINPROFILE_DIRTY_DIR")?);
    let rows = env_u64("PINPROFILE_DIRTY_ROWS", 0)?.max(1);
    let commits = env_u64("PINPROFILE_DIRTY_COMMITS", 200)?;
    let start = fixture::start();
    let db = RelationalDatabase::open(
        dir.join("tree"),
        dir.join("wal"),
        max_pages(rows),
        start,
        config(64),
    )?;
    let mut session = Session::new(&db);
    let mut update = session.prepare("UPDATE s SET v = v + 1 WHERE id = $1")?;
    let mut rng = Lcg(commits ^ 0x51);
    for _ in 0..commits {
        session.execute("BEGIN", &[])?;
        for _ in 0..50 {
            let id = rng.start_in(rows, 1);
            session.execute_prepared(&mut update, &[Value::Int64(id as i64)])?;
        }
        session.execute("COMMIT", &[])?;
    }
    // Interrupted execution: no shutdown, no checkpoint, no destructors.
    std::process::exit(0);
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let trials = env_u64("PINPROFILE_TRIALS", 3)?;
    let dirty_commits = env_u64("PINPROFILE_DIRTY_COMMITS", 200)?;
    let mut built = Vec::new();
    println!(
        "rows,kind,trial,tree_open_ms,files_ms,wal_inspect_ms,recovery_sync_ms,replay_ms,page_scan_ms,tree_validate_ms,page_slots,replayed_batches,fast_path,open_ms,idle_heap,first_read_us,shutdown_ms,load_s,db_bytes,seq_read_ms"
    );
    for rows in sizes()? {
        let (paths, load_s) = build(scratch, rows)?;
        let bytes = dir_bytes(&paths.dir);
        let mut rng = Lcg(rows ^ 0x77);
        for trial in 0..trials {
            let seq = seq_read_ms(&paths.tree)?;
            let fields = reopen(&paths, rows, &mut rng)?;
            println!("{rows},clean,{trial},{fields},{load_s:.1},{bytes},{seq:.2}");
        }
        for trial in 0..trials {
            let status = Command::new(env::current_exe()?)
                .arg("startup-dirty")
                .env("PINPROFILE_DIRTY_DIR", &paths.dir)
                .env("PINPROFILE_DIRTY_ROWS", rows.to_string())
                .env("PINPROFILE_DIRTY_COMMITS", dirty_commits.to_string())
                .status()?;
            if !status.success() {
                return Err(format!("dirty child failed: {status}").into());
            }
            let dirty_bytes = dir_bytes(&paths.dir);
            let seq = seq_read_ms(&paths.tree)?;
            let fields = reopen(&paths, rows, &mut rng)?;
            println!("{rows},dirty,{trial},{fields},{load_s:.1},{dirty_bytes},{seq:.2}");
        }
        built.push((rows, paths));
    }

    if let Some((rows, paths)) = built.last() {
        let mut first = None;
        let mut last = 0;
        let fds_first = open_fds();
        let t0 = Instant::now();
        for cycle in 0..30 {
            let db = RelationalDatabase::open(
                &paths.tree,
                &paths.wal,
                paths.pages,
                paths.start,
                config(16),
            )?;
            {
                let mut session = Session::new(&db);
                session.execute("SELECT v FROM s WHERE id = 0", &[])?;
            }
            db.shutdown()?;
            last = alloc::live();
            if cycle == 0 {
                first = Some(last);
            }
        }
        println!(
            "# cycles rows={rows} cycles=30 mean_cycle_ms={:.2} heap_first={} heap_last={last} fds_first={fds_first} fds_last={}",
            ms(t0.elapsed()) / 30.0,
            first.unwrap_or(0),
            open_fds()
        );
        if env::var("PINPROFILE_MEMORY").is_ok_and(|v| v == "1") {
            memory_matrix(*rows, paths)?;
        }
    }
    Ok(())
}

fn memory_matrix(rows: u64, paths: &Paths) -> BenchResult<()> {
    let seconds: f64 = env::var("PINPROFILE_SECONDS").map_or(Ok(1.5), |v| v.parse())?;
    println!(
        "# memory rows={rows}\nbudget_mib,workers,ops_per_s,heap_open,heap_before,heap_peak,heap_after,heap_after_shutdown,rss_kib,hwm_kib"
    );
    for budget in BUDGETS {
        for workers in WORKERS {
            let base = alloc::live();
            let db = RelationalDatabase::open(
                &paths.tree,
                &paths.wal,
                paths.pages,
                paths.start,
                config(budget),
            )?;
            let heap_open = alloc::live().saturating_sub(base);
            let stop = AtomicBool::new(false);
            let ops = AtomicU64::new(0);
            let peak = Arc::new(AtomicUsize::new(0));
            let heap_before = alloc::live().saturating_sub(base);
            thread::scope(|scope| -> BenchResult<()> {
                let sampler = {
                    let peak = Arc::clone(&peak);
                    let stop = &stop;
                    scope.spawn(move || {
                        while !stop.load(Ordering::Relaxed) {
                            peak.fetch_max(alloc::live(), Ordering::Relaxed);
                            thread::sleep(Duration::from_millis(2));
                        }
                    })
                };
                let mut handles = Vec::new();
                for worker in 0..workers {
                    let (db, stop, ops) = (&db, &stop, &ops);
                    handles.push(scope.spawn(move || -> Result<(), String> {
                        let mut session = Session::new(db);
                        let mut point = session
                            .prepare("SELECT v, name FROM s WHERE id = $1")
                            .map_err(|e| e.to_string())?;
                        let mut rng = Lcg(worker as u64 * 7919 + 1);
                        let mut done = 0;
                        while !stop.load(Ordering::Relaxed) {
                            let id = rng.start_in(rows.max(1), 1);
                            let result = session
                                .execute_prepared(&mut point, &[Value::Int64(id as i64)])
                                .map_err(|e| e.to_string())?;
                            black_box(result);
                            done += 1;
                        }
                        ops.fetch_add(done, Ordering::Relaxed);
                        Ok(())
                    }));
                }
                thread::sleep(Duration::from_secs_f64(seconds));
                stop.store(true, Ordering::Relaxed);
                for handle in handles {
                    handle.join().map_err(|_| "worker panicked")??;
                }
                sampler.join().map_err(|_| "sampler panicked")?;
                Ok(())
            })?;
            let heap_peak = peak.load(Ordering::Relaxed).saturating_sub(base);
            let heap_after = alloc::live().saturating_sub(base);
            let (rss, hwm) = (proc_status("VmRSS:"), proc_status("VmHWM:"));
            db.shutdown()?;
            let heap_after_shutdown = alloc::live().saturating_sub(base);
            println!(
                "{budget},{workers},{:.0},{heap_open},{heap_before},{heap_peak},{heap_after},{heap_after_shutdown},{rss},{hwm}",
                ops.load(Ordering::Relaxed) as f64 / seconds,
            );
        }
    }
    Ok(())
}
