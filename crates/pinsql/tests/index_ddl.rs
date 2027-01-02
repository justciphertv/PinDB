// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `CREATE [UNIQUE] INDEX` and `DROP INDEX` executed against a real `RelationalDatabase`.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{IndexState, RelationalDatabase},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-index-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn database(scratch: &Scratch) -> RelationalDatabase {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [7; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    RelationalDatabase::create(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        512,
        start,
        TransactionConfig::default(),
    )
    .unwrap()
}

fn run(session: &mut Session<'_>, sql: &str) -> QueryResult {
    session
        .execute(sql, &[])
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn fail(session: &mut Session<'_>, sql: &str) -> pinsql::Error {
    match session.execute(sql, &[]) {
        Ok(result) => panic!("{sql} unexpectedly succeeded: {result:?}"),
        Err(error) => error,
    }
}

/// `(name, columns, unique, ready)` for every index on `public.t`.
fn indexes(db: &RelationalDatabase) -> Vec<(String, Vec<usize>, bool, bool)> {
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "t").unwrap();
    let check = table.verify_indexes().unwrap();
    assert!(check.is_consistent(), "{check:?}");
    table
        .definition()
        .indexes()
        .iter()
        .map(|index| {
            (
                index.name().to_owned(),
                index.columns().to_vec(),
                index.is_unique(),
                index.state() == IndexState::Ready,
            )
        })
        .collect()
}

fn seed(session: &mut Session<'_>) {
    run(
        session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, email TEXT, team INT NOT NULL, score DOUBLE)",
    );
    run(
        session,
        "INSERT INTO t VALUES (1, 'a@x', 1, 1.0), (2, 'b@x', 1, 2.0), (3, NULL, 2, 3.0), \
         (4, NULL, 2, 4.0)",
    );
}

#[test]
fn create_and_drop_index_round_trip() {
    let scratch = Scratch::new("round-trip");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);

    assert!(matches!(
        run(&mut s, "CREATE INDEX by_team ON t (team ASC, email)"),
        QueryResult::Ddl
    ));
    run(&mut s, "CREATE UNIQUE INDEX by_email ON public.t (email)");
    assert_eq!(
        indexes(&db),
        vec![
            ("by_team".to_owned(), vec![2, 1], false, true),
            ("by_email".to_owned(), vec![1], true, true),
        ]
    );

    // Existing name: an error, or a no-op with IF NOT EXISTS (even with different columns).
    let error = fail(&mut s, "CREATE INDEX by_team ON t (id)");
    assert_eq!(error.kind(), ErrorKind::Semantic, "{error}");
    run(&mut s, "CREATE INDEX IF NOT EXISTS by_team ON t (id)");
    assert_eq!(indexes(&db).len(), 2);

    run(&mut s, "DROP INDEX by_team");
    run(&mut s, "DROP INDEX IF EXISTS by_team");
    let error = fail(&mut s, "DROP INDEX by_team");
    assert_eq!(error.kind(), ErrorKind::UnknownTable, "{error}");
    run(&mut s, "DROP INDEX public.by_email");
    assert!(indexes(&db).is_empty());
}

#[test]
fn unique_index_is_enforced_and_allows_repeated_nulls() {
    let scratch = Scratch::new("unique");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);
    run(&mut s, "CREATE UNIQUE INDEX by_email ON t (email)");

    let error = fail(&mut s, "INSERT INTO t VALUES (5, 'a@x', 3, 0.0)");
    assert!(
        matches!(
            error.engine_error(),
            Some(pincore::relational::Error::UniqueViolation(_))
        ),
        "{error}"
    );
    let error = fail(&mut s, "UPDATE t SET email = 'b@x' WHERE id = 1");
    assert!(
        matches!(
            error.engine_error(),
            Some(pincore::relational::Error::UniqueViolation(_))
        ),
        "{error}"
    );
    // NULLs are distinct, and moving a value off and back on works.
    run(&mut s, "INSERT INTO t VALUES (5, NULL, 3, 0.0)");
    run(&mut s, "UPDATE t SET email = 'c@x' WHERE id = 1");
    run(&mut s, "INSERT INTO t VALUES (6, 'a@x', 3, 0.0)");
    assert_eq!(indexes(&db).len(), 1);
}

#[test]
fn unique_build_over_duplicates_fails_and_leaves_no_index() {
    let scratch = Scratch::new("bad-build");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);

    let error = fail(&mut s, "CREATE UNIQUE INDEX by_team ON t (team)");
    assert!(
        matches!(
            error.engine_error(),
            Some(pincore::relational::Error::UniqueViolation(_))
        ),
        "{error}"
    );
    assert!(indexes(&db).is_empty());
    // The name is free again.
    run(&mut s, "CREATE INDEX by_team ON t (team)");
    assert_eq!(indexes(&db).len(), 1);
}

#[test]
fn index_ddl_follows_transaction_outcome() {
    let scratch = Scratch::new("tx");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);

    run(&mut s, "BEGIN");
    run(&mut s, "CREATE INDEX by_team ON t (team)");
    run(&mut s, "INSERT INTO t VALUES (9, 'z@x', 5, 0.0)");
    run(&mut s, "ROLLBACK");
    assert!(indexes(&db).is_empty());

    run(&mut s, "BEGIN");
    run(&mut s, "CREATE INDEX by_team ON t (team)");
    run(&mut s, "INSERT INTO t VALUES (9, 'z@x', 5, 0.0)");
    run(&mut s, "COMMIT");
    assert_eq!(indexes(&db).len(), 1);

    // A failed statement inside a transaction leaves earlier index DDL intact.
    run(&mut s, "BEGIN");
    run(&mut s, "DROP INDEX by_team");
    fail(&mut s, "CREATE UNIQUE INDEX dup ON t (team)");
    run(&mut s, "COMMIT");
    assert!(indexes(&db).is_empty());
}

#[test]
fn invalid_index_definitions_are_rejected_before_execution() {
    let scratch = Scratch::new("invalid");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);

    for (sql, kind) in [
        ("CREATE INDEX i ON t (score)", ErrorKind::Semantic),
        ("CREATE INDEX i ON t (team, team)", ErrorKind::Semantic),
        ("CREATE INDEX i ON t (missing)", ErrorKind::UnknownColumn),
        ("CREATE INDEX i ON nope (id)", ErrorKind::UnknownTable),
        ("CREATE INDEX i ON t (team DESC)", ErrorKind::Unsupported),
        ("DROP INDEX nope.i", ErrorKind::UnknownTable),
    ] {
        let error = fail(&mut s, sql);
        assert_eq!(error.kind(), kind, "{sql}: {error}");
    }
    assert!(indexes(&db).is_empty());
}

#[test]
fn prepared_index_ddl_rechecks_existence_at_execution() {
    let scratch = Scratch::new("prepared");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed(&mut s);

    let mut create = s
        .prepare("CREATE INDEX IF NOT EXISTS by_team ON t (team)")
        .unwrap();
    let mut drop = s.prepare("DROP INDEX IF EXISTS by_team").unwrap();
    for _ in 0..2 {
        s.execute_prepared(&mut create, &[]).unwrap();
        s.execute_prepared(&mut create, &[]).unwrap();
        assert_eq!(indexes(&db).len(), 1);
        s.execute_prepared(&mut drop, &[]).unwrap();
        s.execute_prepared(&mut drop, &[]).unwrap();
        assert!(indexes(&db).is_empty());
    }
}

#[test]
fn create_index_outside_begin_builds_a_large_table_in_steps() {
    let scratch = Scratch::new("steps");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE big (id BIGINT PRIMARY KEY, v BIGINT)");
    for chunk in 0..10 {
        let values: Vec<String> = (0..500)
            .map(|i| format!("({}, {})", chunk * 500 + i, (chunk * 500 + i) % 97))
            .collect();
        run(
            &mut s,
            &format!("INSERT INTO big VALUES {}", values.join(", ")),
        );
    }
    // Inside BEGIN the build is one transaction, which 5,000 entries do not fit.
    run(&mut s, "BEGIN");
    assert!(s.execute("CREATE INDEX big_v ON big (v)", &[]).is_err());
    run(&mut s, "ROLLBACK");
    // Outside BEGIN it builds in steps.
    run(&mut s, "CREATE INDEX big_v ON big (v)");
    run(&mut s, "CREATE INDEX IF NOT EXISTS big_v ON big (v)");
    assert!(s.execute("CREATE INDEX big_v ON big (v)", &[]).is_err());
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "big").unwrap();
    let report = table.verify_indexes().unwrap();
    assert!(report.is_consistent(), "{report:?}");
    assert_eq!((report.rows, report.entries), (5000, 5000));
}

/// `CREATE INDEX IF NOT EXISTS` succeeds only on a finished index. While another session's
/// build is still filling an index, as after a build a crash interrupted, the name exists but
/// the index enforces and serves nothing, so the statement says so instead.
#[test]
fn if_not_exists_refuses_an_unfinished_index() {
    let scratch = Scratch::new("unfinished");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, v BIGINT NOT NULL)",
    );
    for batch in 0..60 {
        let values: Vec<String> = (0..500)
            .map(|i| {
                let id = batch * 500 + i;
                format!("({id}, {id})")
            })
            .collect();
        run(
            &mut s,
            &format!("INSERT INTO t VALUES {}", values.join(", ")),
        );
    }
    let status = || {
        db.begin_read()
            .unwrap()
            .index_status("public", "by_v")
            .unwrap()
            .map(|(_, state)| state)
    };
    let mut refused = 0;
    for attempt in 0..3 {
        std::thread::scope(|scope| {
            let builder = scope.spawn(|| {
                let mut s = Session::new(&db);
                run(&mut s, "CREATE UNIQUE INDEX by_v ON t (v)");
            });
            while status() != Some(IndexState::Building) && !builder.is_finished() {
                std::thread::yield_now();
            }
            let mut s = Session::new(&db);
            match s.execute("CREATE UNIQUE INDEX IF NOT EXISTS by_v ON t (v)", &[]) {
                Ok(_) => assert_eq!(status(), Some(IndexState::Ready), "attempt {attempt}"),
                Err(error) => {
                    assert!(
                        error.to_string().contains("has not finished"),
                        "attempt {attempt}: {error}"
                    );
                    refused += 1;
                }
            }
            builder.join().unwrap();
        });
        assert_eq!(status(), Some(IndexState::Ready));
        // Finished, the same statement is a no-op.
        run(&mut s, "CREATE UNIQUE INDEX IF NOT EXISTS by_v ON t (v)");
        run(&mut s, "DROP INDEX by_v");
    }
    assert!(refused > 0, "no attempt saw the build unfinished");
}

/// CREATE INDEX stops between its build steps when the statement is cancelled, and removes the
/// unfinished index. Another thread cancels once the index appears in the catalog; a build
/// that wins the race and finishes is dropped and tried again.
#[test]
fn create_index_can_be_cancelled() {
    let scratch = Scratch::new("cancel-build");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, v BIGINT NOT NULL)",
    );
    for start in (0..40_000).step_by(1_000) {
        let rows: Vec<String> = (start..start + 1_000)
            .map(|n| format!("({n}, {})", n % 97))
            .collect();
        run(&mut s, &format!("INSERT INTO t VALUES {}", rows.join(", ")));
    }
    let token = pinsql::CancelToken::new();
    s.set_cancel_token(Some(token.clone()));
    let mut cancelled = false;
    for _ in 0..10 {
        token.reset();
        let result = std::thread::scope(|scope| {
            let watcher = scope.spawn(|| {
                for _ in 0..2_000_000 {
                    let read = db.begin_read().unwrap();
                    if read.index_status("public", "t_v").unwrap().is_some() {
                        token.cancel();
                        return;
                    }
                    drop(read);
                    std::thread::yield_now();
                }
            });
            let result = s.execute("CREATE INDEX t_v ON t (v)", &[]);
            watcher.join().unwrap();
            result
        });
        match result {
            Err(error) => {
                assert_eq!(error.kind(), ErrorKind::Cancelled, "{error}");
                let read = db.begin_read().unwrap();
                assert_eq!(read.index_status("public", "t_v").unwrap(), None);
                cancelled = true;
                break;
            }
            Ok(_) => {
                token.reset();
                run(&mut s, "DROP INDEX t_v");
            }
        }
    }
    assert!(cancelled, "every build finished before the cancel");
    token.reset();
    run(&mut s, "CREATE INDEX t_v ON t (v)");
}

/// ANALYZE of every table checks for cancellation between tables, however small each is.
///
/// The cancel comes from another thread once the second table has statistics, so a runner that
/// leaves that thread waiting can let ANALYZE finish first (seen once on Windows CI). Each try
/// starts from a new database; the test fails only when every try finishes before the cancel.
#[test]
fn analyze_of_many_tables_can_be_cancelled() {
    let tries = 5;
    for attempt in 0..tries {
        if analyze_cancelled_between_tables(attempt) {
            return;
        }
    }
    panic!("ANALYZE finished every table before the cancel in all {tries} tries");
}

/// One try of [`analyze_of_many_tables_can_be_cancelled`]: false when ANALYZE finished before
/// the cancel reached it.
fn analyze_cancelled_between_tables(attempt: usize) -> bool {
    let scratch = Scratch::new(&format!("cancel-analyze-{attempt}"));
    let db = database(&scratch);
    let mut s = Session::new(&db);
    for table in 0..300 {
        run(
            &mut s,
            &format!("CREATE TABLE t{table:03} (id BIGINT PRIMARY KEY)"),
        );
        run(
            &mut s,
            &format!("INSERT INTO t{table:03} VALUES (1), (2), (3)"),
        );
    }
    // A large table right after the one the watcher waits for, so ANALYZE is still working
    // when the cancel lands, however fast the machine is.
    for batch in 0..30 {
        let values: Vec<String> = (0..1000)
            .map(|row| format!("({})", 4 + batch * 1000 + row))
            .collect();
        run(
            &mut s,
            &format!("INSERT INTO t002 VALUES {}", values.join(", ")),
        );
    }
    let token = pinsql::CancelToken::new();
    s.set_cancel_token(Some(token.clone()));
    let has_statistics = |name: &str| {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", name).unwrap();
        read.statistics(table.definition()).is_some()
    };
    let done = std::sync::atomic::AtomicBool::new(false);
    let result = std::thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            while !done.load(std::sync::atomic::Ordering::Acquire) {
                if has_statistics("t001") {
                    token.cancel();
                    return;
                }
                std::thread::yield_now();
            }
        });
        let result = s.execute("ANALYZE", &[]);
        done.store(true, std::sync::atomic::Ordering::Release);
        watcher.join().unwrap();
        result
    });
    let Err(error) = result else {
        return false;
    };
    assert_eq!(error.kind(), ErrorKind::Cancelled, "{error}");
    assert!(!has_statistics("t299"));
    true
}
