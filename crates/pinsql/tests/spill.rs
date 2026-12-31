// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Sorts and hash joins that write temporary files past their memory budget (Phase 14I): results
//! ten times the budget complete, in the same order as in memory, and no temporary file
//! outlives its statement, whether it succeeds, fails or is cancelled, or its process.

use std::fs::{self, File};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{CancelToken, ErrorKind, Limits, Session};

/// The spill directory is one per process: these tests take turns.
static SERIAL: Mutex<()> = Mutex::new(());

/// The statement budget, and the threshold at which sorts and hash joins spill.
const BUDGET: usize = 512 << 10;

fn limits() -> Limits {
    Limits {
        max_result_bytes: BUDGET,
        spill_threshold_bytes: BUDGET / 2,
        ..Limits::DEFAULT
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-spill-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("spill")).unwrap();
        pinsql::set_spill_directory(Some(dir.join("spill")));
        Self(dir)
    }

    fn spill(&self) -> PathBuf {
        self.0.join("spill")
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [9; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        };
        RelationalDatabase::create(
            self.0.join("tree.pin"),
            self.0.join("pages.pin"),
            32_768,
            start,
            TransactionConfig::default(),
        )
        .unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Temporary files under `dir`, at any depth.
fn spill_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(spill_files(&path));
        } else if path.extension().is_some_and(|ext| ext == "run") {
            out.push(path);
        }
    }
    out
}

fn mix(n: i64) -> i64 {
    ((n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 24) as i64
}

/// `big(id, k, pad)`: 24,000 rows of about 250 bytes, `k` spread over 6,000 values with
/// duplicates; `other(id, k, w)`: 24,000 rows, `k` over the same values, some NULL.
fn fixture(db: &RelationalDatabase) {
    let mut session = Session::new(db);
    for sql in [
        "CREATE TABLE big (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, pad TEXT NOT NULL)",
        "CREATE TABLE other (id BIGINT PRIMARY KEY, k BIGINT, w TEXT NOT NULL)",
    ] {
        session.execute(sql, &[]).unwrap();
    }
    for start in (0..24_000).step_by(500) {
        let big: Vec<String> = (start..start + 500)
            .map(|n| format!("({n}, {}, '{:0>200}')", mix(n) % 6_000, n))
            .collect();
        session
            .execute(&format!("INSERT INTO big VALUES {}", big.join(", ")), &[])
            .unwrap();
        let other: Vec<String> = (start..start + 500)
            .map(|n| {
                let k = if n % 97 == 0 {
                    "NULL".to_owned()
                } else {
                    (mix(n + 11) % 6_000).to_string()
                };
                format!("({n}, {k}, 'w-{n:0>100}')")
            })
            .collect();
        session
            .execute(
                &format!("INSERT INTO other VALUES {}", other.join(", ")),
                &[],
            )
            .unwrap();
    }
}

/// Every row of `sql`, streamed (not collected against the statement budget), and the bytes
/// of values it returned.
fn stream(session: &mut Session<'_>, sql: &str) -> pinsql::Result<(Vec<Vec<Value>>, usize)> {
    let mut statement = session.prepare(sql)?;
    let mut rows = Vec::new();
    let mut bytes = 0;
    session.visit_prepared(&mut statement, &[], 1 << 20, |_, row| {
        bytes += row
            .iter()
            .map(|value| match value {
                Value::Text(text) => text.len() + 16,
                _ => 16,
            })
            .sum::<usize>();
        rows.push(row.to_vec());
        ControlFlow::Continue(())
    })?;
    Ok((rows, bytes))
}

fn explain(session: &mut Session<'_>, sql: &str) -> String {
    match session.execute(&format!("EXPLAIN {sql}"), &[]).unwrap() {
        pinsql::QueryResult::Select { rows, .. } => format!("{:?}", rows.into_vecs()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_sort_ten_times_its_budget_completes_in_order() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("sort");
    let db = scratch.database();
    fixture(&db);
    let sql = "SELECT k, id, pad FROM big ORDER BY k DESC, pad";

    // In memory, the statement budget is too small.
    let mut memory = Session::with_limits(
        &db,
        Limits {
            spill_threshold_bytes: usize::MAX,
            ..limits()
        },
    );
    let error = stream(&mut memory, sql).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");

    let mut session = Session::with_limits(&db, limits());
    let (rows, bytes) = stream(&mut session, sql).unwrap();
    assert_eq!(rows.len(), 24_000);
    assert!(bytes >= 10 * BUDGET, "{bytes} bytes");
    let mut expected: Vec<(i64, String, i64)> = (0..24_000)
        .map(|n| (mix(n) % 6_000, format!("{:0>200}", n), n))
        .collect();
    expected.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (row, (k, pad, id)) in rows.iter().zip(&expected) {
        assert_eq!(
            row,
            &[
                Value::Int64(*k),
                Value::Int64(*id),
                Value::Text(pad.clone())
            ]
        );
    }
    assert!(spill_files(&scratch.spill()).is_empty());

    // The same order as an in-memory sort with room for it, ties included.
    let mut roomy = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: 64 << 20,
            spill_threshold_bytes: usize::MAX,
            ..Limits::DEFAULT
        },
    );
    let sql = "SELECT k, id FROM big ORDER BY k";
    assert_eq!(
        stream(&mut session, sql).unwrap().0,
        stream(&mut roomy, sql).unwrap().0
    );
    // So small a threshold that the runs need a merge of merges.
    let mut tiny = Session::with_limits(
        &db,
        Limits {
            spill_threshold_bytes: 4 << 10,
            ..limits()
        },
    );
    assert_eq!(
        stream(&mut tiny, sql).unwrap().0,
        stream(&mut roomy, sql).unwrap().0
    );
    assert!(spill_files(&scratch.spill()).is_empty());
}

#[test]
fn a_hash_join_ten_times_its_budget_completes_in_order() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("join");
    let db = scratch.database();
    fixture(&db);
    let mut session = Session::with_limits(&db, limits());
    let mut roomy = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: 256 << 20,
            spill_threshold_bytes: usize::MAX,
            ..Limits::DEFAULT
        },
    );
    for sql in [
        "SELECT big.id, big.pad, other.id, other.w FROM big JOIN other ON other.k = big.k",
        "SELECT big.id, other.w FROM big LEFT JOIN other ON other.k = big.k AND other.id % 4 = big.id % 4",
        "SELECT big.id, other.id FROM big JOIN other ON other.k = big.k WHERE other.id % 3 = 0 \
         ORDER BY big.id LIMIT 500",
    ] {
        let plan = explain(&mut session, sql);
        assert!(plan.contains("hash"), "{sql}\n{plan}");
        let (rows, bytes) = stream(&mut session, sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
        let (expected, _) = stream(&mut roomy, sql).unwrap();
        assert_eq!(rows.len(), expected.len(), "{sql}");
        assert!(rows == expected, "{sql}: rows or their order differ");
        assert!(spill_files(&scratch.spill()).is_empty(), "{sql}");
        // The first join's result is the one ten times the budget.
        if sql.contains("big.pad") {
            assert!(bytes >= 10 * BUDGET, "{sql}: {bytes} bytes");
        }
    }
    // Without temporary files the same join does not fit.
    let mut memory = Session::with_limits(
        &db,
        Limits {
            spill_threshold_bytes: usize::MAX,
            ..limits()
        },
    );
    let sql = "SELECT big.id, other.id FROM big JOIN other ON other.k = big.k";
    let error = stream(&mut memory, sql).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    // The build side alone is several times the budget, so partitions split again.
    let mut tight = Session::with_limits(
        &db,
        Limits {
            spill_threshold_bytes: 16 << 10,
            ..limits()
        },
    );
    assert!(stream(&mut tight, sql).unwrap().0 == stream(&mut roomy, sql).unwrap().0);
    assert!(spill_files(&scratch.spill()).is_empty());
}

#[test]
fn no_temporary_file_outlives_a_failed_or_cancelled_statement() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("cleanup");
    let db = scratch.database();
    fixture(&db);
    let sort = "SELECT k, pad FROM big ORDER BY pad DESC";

    // Past the temporary file limit: an error, and the files written so far are gone.
    let mut capped = Session::with_limits(
        &db,
        Limits {
            max_spill_bytes: 600 << 10,
            ..limits()
        },
    );
    let error = stream(&mut capped, sort).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert!(spill_files(&scratch.spill()).is_empty());

    // An error in the statement after files were written.
    let mut session = Session::with_limits(&db, limits());
    let error = stream(
        &mut session,
        "SELECT k, pad, 1 / (id - 23999) FROM big ORDER BY pad",
    )
    .unwrap_err();
    assert_ne!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert!(spill_files(&scratch.spill()).is_empty());

    // Cancelled while it writes runs. The cancel comes from another thread once the first run
    // file appears; a sort that wins the race and finishes is tried again.
    let token = CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    let mut cancelled = false;
    for _ in 0..10 {
        token.reset();
        let watched = scratch.spill();
        let watcher = {
            let token = token.clone();
            std::thread::spawn(move || {
                for _ in 0..200_000 {
                    if !spill_files(&watched).is_empty() {
                        token.cancel();
                        return;
                    }
                    std::thread::yield_now();
                }
            })
        };
        let result = stream(&mut session, sort);
        watcher.join().unwrap();
        assert!(spill_files(&scratch.spill()).is_empty());
        match result {
            Err(error) => {
                assert_eq!(error.kind(), ErrorKind::Cancelled, "{error}");
                cancelled = true;
                break;
            }
            Ok((rows, _)) => assert_eq!(rows.len(), 24_000),
        }
    }
    assert!(
        cancelled,
        "the sort always finished before the cancel arrived"
    );
    token.reset();
    session.set_cancel_token(None);
}

#[test]
fn files_left_by_a_process_that_died_are_removed() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("stale");
    // A process that ended without cleaning up: its lock file is not held.
    let dead = scratch.spill().join("p4000000-1");
    fs::create_dir_all(&dead).unwrap();
    File::create(dead.join("lock")).unwrap();
    fs::write(dead.join("7.run"), b"left over").unwrap();
    // A process that is still running: it holds its lock.
    let live = scratch.spill().join("p4000001-1");
    fs::create_dir_all(&live).unwrap();
    let held = File::create(live.join("lock")).unwrap();
    held.try_lock().unwrap();
    fs::write(live.join("3.run"), b"in use").unwrap();

    let db = scratch.database();
    fixture(&db);
    let mut session = Session::with_limits(&db, limits());
    stream(&mut session, "SELECT k, pad FROM big ORDER BY pad").unwrap();
    assert!(!dead.exists(), "the dead process's files are still there");
    assert!(
        live.join("3.run").exists(),
        "a live process's files were removed"
    );
    drop(held);
}

/// The spill directory may be one the application also uses. Cleaning up after dead processes
/// deletes only the lock and run files of directories named as PinSQL names them, never a
/// directory with anything else in it, and nothing recursively.
#[test]
fn a_spill_does_not_delete_directories_of_other_programs() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("others");
    // Another program's folders, one with an unlocked file named `lock`, one named like ours.
    let profiles = scratch.spill().join("profiles");
    fs::create_dir_all(profiles.join("ann")).unwrap();
    File::create(profiles.join("lock")).unwrap();
    fs::write(profiles.join("ann").join("photo.jpg"), b"jpeg").unwrap();
    let lookalike = scratch.spill().join("p4000002-1");
    fs::create_dir_all(&lookalike).unwrap();
    File::create(lookalike.join("lock")).unwrap();
    fs::write(lookalike.join("7.run"), b"run").unwrap();
    fs::write(lookalike.join("notes.txt"), b"keep me").unwrap();
    // A dead process of ours, named as this build names them.
    let dead = scratch.spill().join("pinsql-4000003-1");
    fs::create_dir_all(&dead).unwrap();
    File::create(dead.join("lock")).unwrap();
    fs::write(dead.join("12.run"), b"left over").unwrap();

    let db = scratch.database();
    fixture(&db);
    let mut session = Session::with_limits(&db, limits());
    stream(&mut session, "SELECT k, pad FROM big ORDER BY pad").unwrap();
    assert!(!dead.exists(), "the dead process's files are still there");
    assert_eq!(
        fs::read(profiles.join("ann").join("photo.jpg")).unwrap(),
        b"jpeg"
    );
    assert!(profiles.join("lock").exists());
    assert_eq!(fs::read(lookalike.join("notes.txt")).unwrap(), b"keep me");
    assert!(
        lookalike.join("7.run").exists(),
        "a directory holding other files is left whole"
    );
    // This process's own directory is private to the user.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let own: Vec<_> = fs::read_dir(scratch.spill())
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry.file_type().unwrap().is_dir()
                    && entry.file_name().to_string_lossy().starts_with("pinsql-")
            })
            .collect();
        assert_eq!(own.len(), 1, "{own:?}");
        let mode = own[0].metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{mode:o}");
    }
}

#[test]
fn spilling_can_be_turned_off() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("off");
    let db = scratch.database();
    fixture(&db);
    pinsql::set_spill_directory(None);
    assert_eq!(pinsql::spill_directory(), None);
    let mut session = Session::with_limits(&db, limits());
    let error = stream(&mut session, "SELECT k, pad FROM big ORDER BY pad").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert!(spill_files(&scratch.spill()).is_empty());
    pinsql::set_spill_directory(Some(scratch.spill()));
}

/// Files this process has open.
#[cfg(target_os = "linux")]
fn open_files() -> usize {
    fs::read_dir("/proc/self/fd").unwrap().count()
}

#[cfg(target_os = "linux")]
#[test]
fn the_runs_of_a_sort_on_disk_are_held_to_the_limit() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("runs");
    let db = scratch.database();
    fixture(&db);
    let sql = "SELECT k, id, pad FROM big ORDER BY k DESC, pad";
    let mut session = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: 2 << 20,
            spill_threshold_bytes: 16 << 10,
            ..Limits::DEFAULT
        },
    );
    // About 6 MB of rows in runs of 16 KiB: each run kept a 64 KiB buffer and an open file
    // until the sort ended, hundreds of them.
    let before = open_files();
    let mut most = 0;
    let mut rows = Vec::new();
    let mut statement = session.prepare(sql).unwrap();
    session
        .visit_prepared(&mut statement, &[], 1 << 20, |_, row| {
            if rows.len() % 1_000 == 0 {
                most = most.max(open_files());
            }
            rows.push(row.to_vec());
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(rows.len(), 24_000);
    let mut roomy = Session::new(&db);
    assert_eq!(rows, stream(&mut roomy, sql).unwrap().0);
    let held = most.saturating_sub(before);
    assert!(held <= 16, "{held} files open");
    assert!(spill_files(&scratch.spill()).is_empty());
}

/// The process's peak resident memory in bytes (`VmHWM`), after Linux reset it to the
/// current size if `reset`.
#[cfg(target_os = "linux")]
fn peak_resident(reset: bool) -> usize {
    if reset {
        fs::write("/proc/self/clear_refs", "5").unwrap();
    }
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap();
    let kib: usize = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    kib << 10
}

#[cfg(target_os = "linux")]
#[test]
fn a_partition_split_again_releases_its_rows() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("resplit");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    setup
        .execute(
            "CREATE TABLE one (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, t TEXT NOT NULL)",
            &[],
        )
        .unwrap();
    setup
        .execute("INSERT INTO one VALUES (1, 7, '')", &[])
        .unwrap();
    setup
        .execute(
            "CREATE TABLE many (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, pad TEXT NOT NULL)",
            &[],
        )
        .unwrap();
    // 60,000 rows of about 500 bytes, all with one key: no split can make them smaller.
    for start in (0..60_000).step_by(500) {
        let rows: Vec<String> = (start..start + 500)
            .map(|n| format!("({n}, 7, '{n:0>480}')"))
            .collect();
        setup
            .execute(&format!("INSERT INTO many VALUES {}", rows.join(", ")), &[])
            .unwrap();
    }
    // The pad is compared in the join, so the build side holds it.
    let sql = "SELECT one.id, many.id FROM one JOIN many ON many.k = one.k AND many.pad > one.t";
    let budget = 96 << 20;
    let mut session = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: budget,
            spill_threshold_bytes: 16 << 20,
            ..Limits::DEFAULT
        },
    );
    let plan = explain(&mut session, sql);
    assert!(plan.contains("hash"), "{plan}");
    let before = peak_resident(true);
    let (rows, _) = stream(&mut session, sql).unwrap();
    let rise = peak_resident(false).saturating_sub(before);
    assert_eq!(rows.len(), 60_000);
    // The deepest split holds all 41 MB of rows. The two splits above it held 16 MiB each
    // that they had given back (92 MiB at the peak, against 61 MiB once they drop them).
    assert!(rise < 76 << 20, "{} MiB", rise >> 20);
    assert!(spill_files(&scratch.spill()).is_empty());
}

/// With a memory limit below the spill threshold (the default threshold is 128 MiB), or with
/// several operators sharing the budget, sorts and hash joins write to disk once the budget
/// runs out, instead of failing.
#[test]
fn sorts_and_joins_spill_when_the_budget_runs_out() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("budget");
    let db = scratch.database();
    fixture(&db);
    let mut small = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: 1 << 20,
            ..Limits::DEFAULT
        },
    );
    let mut roomy = Session::with_limits(
        &db,
        Limits {
            max_result_bytes: 256 << 20,
            spill_threshold_bytes: usize::MAX,
            ..Limits::DEFAULT
        },
    );
    for sql in [
        "SELECT k, id, pad FROM big ORDER BY k DESC, pad",
        "SELECT big.id, big.pad, other.id, other.w FROM big JOIN other ON other.k = big.k",
        "SELECT big.id, other.w FROM big JOIN other ON other.k = big.k ORDER BY other.w, big.id",
    ] {
        let (rows, _) = stream(&mut small, sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
        let (expected, _) = stream(&mut roomy, sql).unwrap();
        assert!(rows == expected, "{sql}: rows or their order differ");
        assert!(spill_files(&scratch.spill()).is_empty(), "{sql}");
    }
}

/// A cleaner that empties the temporary folder takes this process's spill directory with it.
/// The next statement that needs disk makes a new one.
#[test]
fn a_removed_spill_directory_is_made_again() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("removed");
    let db = scratch.database();
    fixture(&db);
    let sql = "SELECT k, id FROM big ORDER BY k, id";
    let mut session = Session::with_limits(&db, limits());
    let (first, _) = stream(&mut session, sql).unwrap();
    fs::remove_dir_all(scratch.spill()).unwrap();
    let (again, _) = stream(&mut session, sql).unwrap_or_else(|e| panic!("after removal: {e}"));
    assert_eq!(first, again);
    assert!(spill_files(&scratch.spill()).is_empty());
}

/// Processes that start together and spill into one directory do not remove each other's
/// subdirectory. Each of six child processes runs this test binary's `spill_child` test,
/// whose every sort makes a new subdirectory; without the directory lock some failed in every
/// run.
#[test]
fn processes_starting_together_keep_their_spill_directories() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("together");
    let exe = std::env::current_exe().unwrap();
    for _ in 0..2 {
        let children: Vec<_> = (0..6)
            .map(|child| {
                std::process::Command::new(&exe)
                    .args(["--exact", "spill_child", "--include-ignored", "--quiet"])
                    .env(
                        "PINSQL_SPILL_CHILD",
                        scratch.0.join(format!("child{child}")),
                    )
                    .env("PINSQL_SPILL_DIR", scratch.spill())
                    .spawn()
                    .unwrap()
            })
            .collect();
        for mut child in children {
            assert!(child.wait().unwrap().success());
        }
    }
}

/// One child of [`processes_starting_together_keep_their_spill_directories`]: 80 sorts that
/// each spill, each making a new subdirectory, in a process of its own.
#[test]
#[ignore = "run by processes_starting_together_keep_their_spill_directories"]
fn spill_child() {
    let (Some(dir), Some(spill)) = (
        std::env::var_os("PINSQL_SPILL_CHILD"),
        std::env::var_os("PINSQL_SPILL_DIR"),
    ) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    pinsql::set_spill_directory(Some(PathBuf::from(spill)));
    let db = Scratch(dir).database();
    let mut session = Session::new(&db);
    session
        .execute(
            "CREATE TABLE t (id BIGINT PRIMARY KEY, pad TEXT NOT NULL)",
            &[],
        )
        .unwrap();
    let rows: Vec<String> = (0..2_000)
        .map(|n| format!("({n}, '{:0>100}')", n * 7 % 2_000))
        .collect();
    session
        .execute(&format!("INSERT INTO t VALUES {}", rows.join(", ")), &[])
        .unwrap();
    for _ in 0..80 {
        pinsql::set_spill_directory(Some(PathBuf::from(
            std::env::var_os("PINSQL_SPILL_DIR").unwrap(),
        )));
        let mut sorting = Session::with_limits(
            &db,
            Limits {
                spill_threshold_bytes: 16 << 10,
                ..Limits::DEFAULT
            },
        );
        let (rows, _) = stream(&mut sorting, "SELECT pad FROM t ORDER BY pad").unwrap();
        assert_eq!(rows.len(), 2_000);
    }
}

/// A statement keeps the spill directory it started with: one set while it runs is used by
/// the statements that start after.
#[test]
fn a_running_statement_keeps_its_spill_directory() {
    let _turn = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new("moved");
    let db = scratch.database();
    fixture(&db);
    let other = scratch.0.join("other");
    let sql = "SELECT k, id, pad FROM big ORDER BY k DESC, pad";
    let mut session = Session::with_limits(
        &db,
        Limits {
            spill_threshold_bytes: 16 << 10,
            ..limits()
        },
    );
    // Once the statement's first run file appears, another thread moves the directory.
    let watched = scratch.spill();
    let moved = std::sync::atomic::AtomicBool::new(false);
    let rows = std::thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..2_000_000 {
                if !spill_files(&watched).is_empty() {
                    pinsql::set_spill_directory(Some(other.clone()));
                    moved.store(true, std::sync::atomic::Ordering::Release);
                    return;
                }
                std::thread::yield_now();
            }
        });
        stream(&mut session, sql).unwrap().0
    });
    assert!(moved.load(std::sync::atomic::Ordering::Acquire));
    assert_eq!(rows.len(), 24_000);
    let entries = fs::read_dir(&other).map_or(0, |entries| entries.count());
    assert_eq!(
        entries, 0,
        "the running statement wrote in the new directory"
    );
    // The next statement uses the new directory.
    stream(&mut session, sql).unwrap();
    assert!(fs::read_dir(&other).unwrap().count() > 0);
    pinsql::set_spill_directory(Some(scratch.spill()));
}
