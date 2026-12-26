// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prepared-statement invalidation by index DDL, and index-backed query execution, against a
//! real `RelationalDatabase`.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{IndexDefinition, RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, QueryResult, Revalidation, Session, prepare};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-index-query-{name}-{}", std::process::id()));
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
            database_id: [9; 16],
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

fn accounts(db: &RelationalDatabase) {
    let mut s = Session::new(db);
    run(
        &mut s,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, email TEXT, balance BIGINT NOT NULL)",
    );
    run(
        &mut s,
        "INSERT INTO accounts VALUES (1, 'a@x', 10), (2, 'b@x', 20), (3, NULL, 30)",
    );
}

fn index_section(stmt: &pinsql::PreparedStatement) -> Vec<u8> {
    stmt.dependencies()[0]
        .index_fingerprint()
        .expect("SELECT stamps record indexes")
        .to_vec()
}

#[test]
fn select_is_replanned_after_every_index_change() {
    let scratch = Scratch::new("replan");
    let db = database(&scratch);
    accounts(&db);
    let sql = "SELECT id FROM accounts WHERE email = ?";
    let mut stmt = prepare(sql, &Limits::DEFAULT, &mut db.begin_read().unwrap()).unwrap();
    let none = index_section(&stmt);
    let mut s = Session::new(&db);

    run(&mut s, "CREATE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
    let first = index_section(&stmt);
    assert_ne!(first, none);

    run(&mut s, "DROP INDEX by_email");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), none);

    // Same name, same column, new object: the plan must not mistake it for the dropped one.
    run(&mut s, "CREATE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    let second = index_section(&stmt);
    assert_ne!(second, first, "a recreated index has a new identity");

    // Uniqueness is part of the identity the plan depends on.
    run(&mut s, "DROP INDEX by_email");
    run(&mut s, "CREATE UNIQUE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_ne!(index_section(&stmt), second);
}

#[test]
fn insert_is_not_invalidated_by_index_ddl() {
    let scratch = Scratch::new("insert");
    let db = database(&scratch);
    accounts(&db);
    let mut stmt = prepare(
        "INSERT INTO accounts VALUES (?, ?, ?)",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE UNIQUE INDEX by_email ON accounts (email)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
    // The index is still maintained and enforced through the unchanged statement.
    s.execute_prepared(
        &mut stmt,
        &[Value::Int64(4), Value::Text("a@x".into()), Value::Int64(1)],
    )
    .expect_err("duplicate email");
    s.execute_prepared(
        &mut stmt,
        &[Value::Int64(4), Value::Text("d@x".into()), Value::Int64(1)],
    )
    .unwrap();
}

#[test]
fn unrelated_table_index_does_not_invalidate() {
    let scratch = Scratch::new("unrelated");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE other (id BIGINT PRIMARY KEY, v INT)");
    let mut stmt = prepare(
        "SELECT id FROM accounts WHERE balance > 5",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    run(&mut s, "CREATE INDEX by_v ON other (v)");
    let mut read = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut read).unwrap(), Revalidation::Unchanged);
}

#[test]
fn historical_snapshots_and_rolled_back_ddl_rebind_to_their_own_indexes() {
    let scratch = Scratch::new("history");
    let db = database(&scratch);
    accounts(&db);
    let mut old = db.begin_read().unwrap();
    let mut stmt = prepare(
        "SELECT id FROM accounts WHERE email = 'a@x'",
        &Limits::DEFAULT,
        &mut db.begin_read().unwrap(),
    )
    .unwrap();
    let none = index_section(&stmt);
    run(
        &mut Session::new(&db),
        "CREATE INDEX by_email ON accounts (email)",
    );

    let mut new = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut new).unwrap(), Revalidation::Rebound);
    let with = index_section(&stmt);
    // The snapshot taken before CREATE INDEX does not have the index.
    assert_eq!(stmt.revalidate(&mut old).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), none);
    drop(old);

    // Index DDL inside a write transaction is visible to that transaction only, and rollback
    // leaves no trace.
    let mut write = db.begin_write().unwrap();
    write.drop_index("public", "by_email").unwrap();
    write
        .create_index(
            "public",
            "accounts",
            "by_balance",
            IndexDefinition::new(vec![2]),
        )
        .unwrap();
    assert_eq!(stmt.revalidate(&mut new).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), with);
    assert_eq!(stmt.revalidate(&mut write).unwrap(), Revalidation::Rebound);
    let in_tx = index_section(&stmt);
    assert_ne!(in_tx, with);
    assert_ne!(in_tx, none);
    write.rollback();
    let mut after = db.begin_read().unwrap();
    assert_eq!(stmt.revalidate(&mut after).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&stmt), with);

    // The same through SQL: DDL rolled back inside BEGIN.
    let mut s = Session::new(&db);
    run(&mut s, "BEGIN");
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");
    let in_tx = s
        .prepare("SELECT id FROM accounts WHERE email = 'a@x'")
        .unwrap();
    assert_ne!(index_section(&in_tx), with);
    run(&mut s, "ROLLBACK");
    let mut in_tx = in_tx;
    let mut read = db.begin_read().unwrap();
    assert_eq!(in_tx.revalidate(&mut read).unwrap(), Revalidation::Rebound);
    assert_eq!(index_section(&in_tx), with);
}

#[test]
fn concurrent_index_ddl_replans_a_prepared_statement_between_executions() {
    let scratch = Scratch::new("concurrent");
    let db = database(&scratch);
    accounts(&db);
    let mut reader = Session::new(&db);
    let mut stmt = reader
        .prepare("SELECT id, balance FROM accounts WHERE email = ?")
        .unwrap();
    let args = [Value::Text("b@x".into())];
    let expect = vec![vec![Value::Int64(2), Value::Int64(20)]];
    let rows = |result: QueryResult| match result {
        QueryResult::Select { rows, .. } => rows.into_vecs(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
    let writer = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut writer = Session::new(&db);
                run(
                    &mut writer,
                    "CREATE UNIQUE INDEX by_email ON accounts (email)",
                );
            })
            .join()
    });
    writer.unwrap();
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
    run(&mut Session::new(&db), "DROP INDEX by_email");
    assert_eq!(
        rows(reader.execute_prepared(&mut stmt, &args).unwrap()),
        expect
    );
}

// ---- Index-backed execution versus full scans ----------------------------------------------

/// A small deterministic generator (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const TABLE: &str =
    "CREATE TABLE t (id BIGINT PRIMARY KEY, a INT, b TEXT, c BIGINT NOT NULL, e BIGINT)";
const INDEXES: &[&str] = &[
    "CREATE INDEX by_a ON t (a)",
    "CREATE INDEX by_a_b ON t (a, b)",
    "CREATE UNIQUE INDEX by_e ON t (e)",
    "CREATE INDEX by_c ON t (c)",
    "CREATE INDEX by_b_c ON t (b, c)",
];
const TEXTS: &[&str] = &["''", "'x'", "'xy'", "'y'", "'z'"];

fn a_value(rng: &mut Rng) -> String {
    match rng.below(7) {
        0 => "NULL".to_owned(),
        n => (n - 1).to_string(),
    }
}

fn b_value(rng: &mut Rng) -> String {
    match rng.below(6) {
        0 => "NULL".to_owned(),
        n => TEXTS[(n - 1) as usize].to_owned(),
    }
}

/// One comparison on a random column, with a literal (sometimes NULL) of its type.
fn comparison(rng: &mut Rng) -> String {
    let column = rng.below(5);
    comparison_on(rng, column)
}

/// A comparison on column number `column` (0 id, 1 a, 2 b, 3 c, 4 e).
fn comparison_on(rng: &mut Rng, column: u64) -> String {
    let op = ["=", "=", "<", "<=", ">", ">="][rng.below(6) as usize];
    let (column, value) = match column {
        0 => ("id", rng.below(60).to_string()),
        1 => ("a", a_value(rng)),
        2 => ("b", b_value(rng)),
        3 => ("c", rng.below(12).to_string()),
        _ => (
            "e",
            match rng.below(4) {
                0 => "NULL".to_owned(),
                _ => (rng.below(60) * 1_000_000 + rng.below(3)).to_string(),
            },
        ),
    };
    if rng.below(4) == 0 {
        format!("{value} {} {column}", flip(op))
    } else {
        format!("{column} {op} {value}")
    }
}

fn flip(op: &str) -> &str {
    match op {
        "<" => ">",
        "<=" => ">=",
        ">" => "<",
        ">=" => "<=",
        other => other,
    }
}

/// A WHERE clause: a conjunction of comparisons, sometimes with a residual-only term.
fn predicate(rng: &mut Rng) -> String {
    let mut terms: Vec<String> = (0..=rng.below(3)).map(|_| comparison(rng)).collect();
    // Several bounds on one column exercise the planner's choice of the tightest bound.
    if rng.below(3) == 0 {
        let column = rng.below(5);
        for _ in 0..=rng.below(2) {
            terms.push(comparison_on(rng, column));
        }
    }
    match rng.below(6) {
        0 => terms.push("a IS NULL".to_owned()),
        1 => terms.push(format!("({} OR {})", comparison(rng), comparison(rng))),
        2 => terms.push("b IS NOT NULL".to_owned()),
        _ => {}
    }
    terms.join(" AND ")
}

fn sorted(result: QueryResult) -> Vec<Vec<Value>> {
    let QueryResult::Select { rows, .. } = result else {
        panic!("not a select: {result:?}");
    };
    let mut rows = rows.into_vecs();
    rows.sort_by(|x, y| format!("{x:?}").cmp(&format!("{y:?}")));
    rows
}

/// Two databases with the same rows, one with indexes. Every statement runs on both.
struct Pair<'a> {
    plain: Session<'a>,
    indexed: Session<'a>,
    queries: usize,
    index_paths: usize,
    /// Narrow projections answered from index entries alone (EXPLAIN says `covering`).
    covering: usize,
    applied: usize,
    failed: usize,
}

/// Projections narrow enough for some index to cover them (index columns plus `id`), so the
/// differential also exercises index-only scans.
const NARROW: &[&str] = &["id, a", "b, a, id", "c, b", "e", "c + 1, id", "a"];

impl Pair<'_> {
    fn both(&mut self, sql: &str) {
        let a = self.plain.execute(sql, &[]);
        let b = self.indexed.execute(sql, &[]);
        match (a, b) {
            (Ok(a), Ok(b)) => {
                self.applied += 1;
                assert_eq!(
                    matches!(a, QueryResult::Select { .. }),
                    matches!(b, QueryResult::Select { .. })
                );
            }
            (Err(a), Err(b)) => {
                self.failed += 1;
                if std::env::var_os("PINSQL_SHOW_FAILURES").is_some() {
                    eprintln!("{sql}: {a}");
                }
                assert_eq!(a.kind(), b.kind(), "{sql}: {a} / {b}");
            }
            (a, b) => panic!("{sql}: plain {a:?}, indexed {b:?}"),
        }
    }

    fn compare(&mut self, filter: &str) {
        let sql = format!("SELECT id, a, b, c, e FROM t WHERE {filter}");
        let plan = self.indexed.prepare(&sql).unwrap().plan().to_string();
        self.queries += 1;
        if plan.contains("Index ") {
            self.index_paths += 1;
        }
        let a = sorted(self.plain.execute(&sql, &[]).unwrap());
        let b = sorted(self.indexed.execute(&sql, &[]).unwrap());
        assert_eq!(a, b, "{sql}\n{plan}");
        // The same through a prepared statement with parameters and the borrowed visitor.
        let count = |session: &mut Session<'_>| {
            let mut stmt = session.prepare(&sql).unwrap();
            let mut n = 0_usize;
            session
                .visit_prepared_ref(&mut stmt, &[], usize::MAX, |_, _| {
                    n += 1;
                    std::ops::ControlFlow::Continue(())
                })
                .unwrap();
            n
        };
        assert_eq!(count(&mut self.plain), count(&mut self.indexed), "{sql}");

        for columns in NARROW {
            let sql = format!("SELECT {columns} FROM t WHERE {filter}");
            let plan = self.indexed.prepare(&sql).unwrap().plan().to_string();
            if plan.contains(" covering") {
                self.covering += 1;
            }
            let a = sorted(self.plain.execute(&sql, &[]).unwrap());
            let b = sorted(self.indexed.execute(&sql, &[]).unwrap());
            assert_eq!(a, b, "{sql}\n{plan}");
        }
    }

    fn compare_all(&mut self) -> usize {
        let sql = "SELECT id, a, b, c, e FROM t";
        let a = sorted(self.plain.execute(sql, &[]).unwrap());
        let b = sorted(self.indexed.execute(sql, &[]).unwrap());
        assert_eq!(a, b);
        a.len()
    }
}

fn mutation(rng: &mut Rng, next_id: &mut u64, generation: &mut u64) -> String {
    *generation += 1;
    match rng.below(5) {
        0 | 1 => {
            let rows: Vec<String> = (0..=rng.below(4))
                .map(|_| {
                    let id = *next_id;
                    *next_id += 1;
                    let e = if rng.below(3) == 0 {
                        "NULL".to_owned()
                    } else {
                        (id * 1_000_000 + *generation % 3).to_string()
                    };
                    format!(
                        "({id}, {}, {}, {}, {e})",
                        a_value(rng),
                        b_value(rng),
                        rng.below(12)
                    )
                })
                .collect();
            format!("INSERT INTO t VALUES {}", rows.join(", "))
        }
        2 => format!(
            "UPDATE t SET a = {}, c = c + 1 WHERE {}",
            a_value(rng),
            predicate(rng)
        ),
        3 => format!(
            "UPDATE t SET e = id * 1000000 + {}, b = {} WHERE {}",
            *generation % 1_000,
            b_value(rng),
            predicate(rng)
        ),
        _ => format!("DELETE FROM t WHERE {}", predicate(rng)),
    }
}

#[test]
fn index_backed_execution_matches_full_scans() {
    let (sa, sb) = (Scratch::new("diff-plain"), Scratch::new("diff-indexed"));
    let (plain, indexed) = (database(&sa), database(&sb));
    let mut setup = (Session::new(&plain), Session::new(&indexed));
    run(&mut setup.0, TABLE);
    run(&mut setup.1, TABLE);
    for sql in INDEXES {
        run(&mut setup.1, sql);
    }
    drop(setup);
    let mut rng = Rng(0x1DE5_EED5);
    let (mut next_id, mut generation) = (0_u64, 0_u64);
    {
        let mut pair = Pair {
            plain: Session::new(&plain),
            indexed: Session::new(&indexed),
            queries: 0,
            index_paths: 0,
            covering: 0,
            applied: 0,
            failed: 0,
        };
        pair.both("BEGIN");
        for _ in 0..12 {
            let sql = mutation(&mut rng, &mut next_id, &mut generation).replace("UPDATE", "INSERT");
            if sql.starts_with("INSERT INTO") {
                pair.both(&sql);
            }
        }
        pair.both("COMMIT");

        for round in 0..24 {
            // Committed state, read through autocommit snapshots.
            for _ in 0..6 {
                pair.compare(&predicate(&mut rng));
            }
            // An explicit transaction: its own writes are visible to its index reads, and a
            // savepoint rollback restores both rows and index entries.
            pair.both("BEGIN");
            for _ in 0..4 {
                pair.both(&mutation(&mut rng, &mut next_id, &mut generation));
                pair.compare(&predicate(&mut rng));
            }
            // A statement that fails inside BEGIN is undone by its own statement savepoint,
            // index entries included: new rows, then a duplicate primary key at the end.
            // (SQL SAVEPOINT / ROLLBACK TO are not executable; see docs/SQL_DIALECT.md.)
            let fresh = next_id;
            next_id += 2;
            let failed = pair.failed;
            pair.both(&format!(
                "INSERT INTO t VALUES ({fresh}, 1, 'x', 1, {}), ({}, 2, 'y', 2, NULL), ({fresh}, 0, '', 0, NULL)",
                fresh * 1_000_000 + 7,
                fresh + 1
            ));
            assert_eq!(pair.failed, failed + 1, "the duplicate key must fail");
            pair.compare(&format!("id >= {fresh}"));
            pair.compare("a = 1 AND b = 'x'");
            pair.compare(&predicate(&mut rng));
            pair.compare_all();
            pair.both(if round % 4 == 3 { "ROLLBACK" } else { "COMMIT" });
            if round % 8 == 5 {
                indexed.checkpoint().unwrap();
            }
        }
        let rows = pair.compare_all();
        eprintln!(
            "rows {rows}, statements applied {}, failed {}, index paths {}/{}, covering {}",
            pair.applied, pair.failed, pair.index_paths, pair.queries, pair.covering
        );
        assert!(
            pair.covering * 6 > pair.queries,
            "only {} covering scans in {} filters",
            pair.covering,
            pair.queries
        );
        assert!(rows >= 10, "only {rows} rows left");
        // 24 failures are the intended duplicate-key inserts.
        assert!(
            pair.failed < 24 + pair.applied / 10,
            "too many statements failed"
        );
        assert!(
            pair.index_paths * 3 > pair.queries,
            "only {} of {} queries used an index",
            pair.index_paths,
            pair.queries
        );
    }

    // Index entries survive a restart, and still agree with the table.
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
    indexed.shutdown().unwrap();
    let indexed = RelationalDatabase::open(
        sb.0.join("tree.pin"),
        sb.0.join("pages.pin"),
        512,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let check = indexed
        .begin_read()
        .unwrap()
        .open_table("public", "t")
        .unwrap()
        .verify_indexes()
        .unwrap();
    assert!(check.is_consistent(), "{check:?}");
    let mut pair = Pair {
        plain: Session::new(&plain),
        indexed: Session::new(&indexed),
        queries: 0,
        index_paths: 0,
        covering: 0,
        applied: 0,
        failed: 0,
    };
    for _ in 0..40 {
        pair.compare(&predicate(&mut rng));
    }
    pair.compare_all();
}

#[test]
fn index_reads_see_their_snapshot() {
    let scratch = Scratch::new("snapshot");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");
    let sql = "SELECT id FROM accounts WHERE balance >= 20";
    let mut stmt = s.prepare(sql).unwrap();
    assert!(stmt.plan().to_string().contains("Index by_balance"));
    let old = db.begin_read().unwrap();
    run(&mut s, "UPDATE accounts SET balance = 5 WHERE id = 3");
    run(&mut s, "INSERT INTO accounts VALUES (4, 'd@x', 40)");
    let ids = |result: QueryResult| {
        sorted(result)
            .into_iter()
            .map(|row| row[0].clone())
            .collect::<Vec<_>>()
    };
    let mut old_session_catalog = old;
    stmt.revalidate(&mut old_session_catalog).unwrap();
    let mut before = Vec::new();
    {
        let table = old_session_catalog
            .open_table("public", "accounts")
            .unwrap();
        let id = table.definition().indexes()[0].id();
        let mut cursor = table
            .scan_index(
                id,
                &[],
                std::ops::Bound::Included(pincore::relational::ValueRef::Int64(20)),
                std::ops::Bound::Unbounded,
            )
            .unwrap()
            .unwrap();
        while let Some(id) = cursor
            .next_row(|_, row| Ok(row.get(0)?.to_owned()))
            .unwrap()
        {
            before.push(id);
        }
    }
    assert_eq!(
        before,
        vec![Value::Int64(2), Value::Int64(3)],
        "old snapshot, index order"
    );
    assert_eq!(
        ids(s.execute_prepared(&mut stmt, &[]).unwrap()),
        vec![Value::Int64(2), Value::Int64(4)]
    );
}

#[test]
fn update_outcome_does_not_depend_on_the_access_path() {
    // Shifting every primary key up by one fails in primary-key order (row 1 moves onto row 2).
    // The statement must fail the same way whether it reads through an index or not.
    let (sa, sb) = (Scratch::new("order-plain"), Scratch::new("order-indexed"));
    let (plain, indexed) = (database(&sa), database(&sb));
    let mut results = Vec::new();
    for (db, index) in [(&plain, false), (&indexed, true)] {
        let mut s = Session::new(db);
        run(
            &mut s,
            "CREATE TABLE k (id BIGINT PRIMARY KEY, g INT NOT NULL, r INT NOT NULL)",
        );
        run(
            &mut s,
            "INSERT INTO k VALUES (1, 0, 3), (2, 0, 2), (3, 0, 1), (10, 1, 0)",
        );
        if index {
            run(&mut s, "CREATE INDEX by_g_r ON k (g, r)");
        }
        let sql = "UPDATE k SET id = id + 1 WHERE g = 0";
        let plan = s.prepare(sql).unwrap().plan().to_string();
        assert_eq!(plan.contains("Index by_g_r"), index, "{plan}");
        results.push(s.execute(sql, &[]).map_err(|error| error.kind()));
        let rows = sorted(run(&mut s, "SELECT id FROM k"));
        assert_eq!(rows.len(), 4);
    }
    assert!(results[0].is_err(), "{results:?}");
    assert_eq!(results[0].as_ref().err(), results[1].as_ref().err());
}

// ---- EXPLAIN -------------------------------------------------------------------------------

fn explain(s: &mut Session<'_>, sql: &str) -> Vec<String> {
    let QueryResult::Select { columns, rows } = s.execute(sql, &[]).unwrap() else {
        panic!("EXPLAIN returns rows");
    };
    assert_eq!(columns.len(), 1);
    assert_eq!(columns[0].name, "plan");
    rows.into_vecs()
        .into_iter()
        .map(|row| match &row[0] {
            Value::Text(line) => line.clone(),
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn explain_shows_the_chosen_access_path() {
    let scratch = Scratch::new("explain");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE UNIQUE INDEX by_email ON accounts (email)");
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");

    assert_eq!(
        explain(&mut s, "EXPLAIN SELECT id FROM accounts WHERE email = $1"),
        [
            "Project [id]",
            "  Scan public.accounts UniqueIndex by_email [email: $1] covering"
        ]
    );
    assert_eq!(
        explain(
            &mut s,
            "EXPLAIN SELECT id FROM accounts WHERE balance > 10 AND balance <= $1 AND id <> 2 LIMIT 5"
        ),
        [
            "Limit count=5",
            "  Project [id]",
            "    Filter (id <> 2)",
            "      Scan public.accounts Index by_balance [] balance>10 balance<=$1 covering"
        ]
    );
    assert_eq!(
        explain(&mut s, "EXPLAIN SELECT id FROM accounts WHERE id = 1"),
        ["Project [id]", "  Scan public.accounts PointLookup [id: 1]"]
    );
    assert_eq!(
        explain(&mut s, "EXPLAIN DELETE FROM accounts WHERE balance = 0"),
        [
            "Delete public.accounts",
            "  Scan public.accounts Index by_balance [balance: 0]"
        ]
    );
    let insert = explain(&mut s, "EXPLAIN INSERT INTO accounts VALUES (9, 'z@x', 0)");
    assert_eq!(insert[0], "Insert public.accounts rows=1");

    // Nothing was executed.
    let QueryResult::Select { rows, .. } = run(&mut s, "SELECT id FROM accounts") else {
        panic!()
    };
    assert_eq!(rows.len(), 3);
    run(&mut s, "EXPLAIN UPDATE accounts SET balance = 0");
    let QueryResult::Select { rows, .. } = run(&mut s, "SELECT id FROM accounts WHERE balance = 0")
    else {
        panic!()
    };
    assert_eq!(rows.len(), 0);
}

#[test]
fn explain_follows_index_changes_and_the_transaction() {
    let scratch = Scratch::new("explain-tx");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    let sql = "EXPLAIN SELECT id FROM accounts WHERE balance = 1";
    let mut stmt = s.prepare(sql).unwrap();
    let text = |s: &mut Session<'_>, stmt: &mut pinsql::PreparedStatement| {
        let QueryResult::Select { rows, .. } = s.execute_prepared(stmt, &[]).unwrap() else {
            panic!()
        };
        format!("{:?}", rows.into_vecs())
    };
    assert!(text(&mut s, &mut stmt).contains("FullScan"));
    run(&mut s, "BEGIN");
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");
    assert!(
        text(&mut s, &mut stmt).contains("Index by_balance"),
        "own DDL"
    );
    run(&mut s, "ROLLBACK");
    assert!(text(&mut s, &mut stmt).contains("FullScan"), "rolled back");
    run(&mut s, "CREATE INDEX by_balance ON accounts (balance)");
    assert!(
        text(&mut s, &mut stmt).contains("Index by_balance"),
        "committed"
    );
    run(&mut s, "DROP INDEX by_balance");
    assert!(text(&mut s, &mut stmt).contains("FullScan"), "dropped");
}

#[test]
fn explain_rejects_what_it_cannot_explain() {
    let scratch = Scratch::new("explain-reject");
    let db = database(&scratch);
    accounts(&db);
    let mut s = Session::new(&db);
    for sql in [
        "EXPLAIN BEGIN",
        "EXPLAIN CREATE TABLE z (a INT PRIMARY KEY)",
        "EXPLAIN DROP INDEX x",
        "EXPLAIN EXPLAIN SELECT id FROM accounts",
        "EXPLAIN ANALYZE DELETE FROM accounts",
        "EXPLAIN COSTS EXPLAIN SELECT id FROM accounts",
    ] {
        let error = s.execute(sql, &[]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported, "{sql}: {error}");
    }
    let error = s.execute("EXPLAIN", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Syntax);
    // Parameter values are optional, but checked when given.
    run(&mut s, "EXPLAIN SELECT id FROM accounts WHERE id = $1");
    s.execute(
        "EXPLAIN SELECT id FROM accounts WHERE id = $1",
        &[Value::Int64(1)],
    )
    .unwrap();
    let error = s
        .execute(
            "EXPLAIN SELECT id FROM accounts WHERE id = $1",
            &[Value::Text("x".into())],
        )
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);
    // `explain` is still an ordinary name.
    run(&mut s, "CREATE TABLE explain (explain INT PRIMARY KEY)");
    run(&mut s, "INSERT INTO explain VALUES (1)");
}

#[test]
fn covering_scans_read_only_index_and_key_columns() {
    let scratch = Scratch::new("covering");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE m (g BIGINT, k TEXT, v TEXT, w BIGINT, PRIMARY KEY (g, k))",
    );
    run(&mut s, "CREATE INDEX by_v ON m (v)");
    run(&mut s, "CREATE INDEX by_w_v ON m (w, v)");
    // Covered: index columns and primary-key columns, in any order and in expressions.
    for sql in [
        "SELECT v FROM m WHERE v = 'x'",
        "SELECT k, g, v FROM m WHERE v >= 'a'",
        "SELECT v, w FROM m WHERE w = 1",
        "SELECT g + 1 FROM m WHERE w = 1 AND v > 'b'",
        "SELECT k FROM m WHERE w = 1 AND g > 2",
    ] {
        let plan = explain(&mut s, &format!("EXPLAIN {sql}")).join("\n");
        assert!(plan.contains(" covering"), "{sql}\n{plan}");
    }
    // Not covered: a column outside the index (`w` for by_v), in the projection or a residual
    // predicate; and never for UPDATE or DELETE, which need whole rows.
    for sql in [
        "SELECT w FROM m WHERE v = 'x'",
        "SELECT v FROM m WHERE v = 'x' AND w > 0",
        "UPDATE m SET w = 2 WHERE v = 'x'",
        "DELETE FROM m WHERE v = 'x'",
    ] {
        let plan = explain(&mut s, &format!("EXPLAIN {sql}")).join("\n");
        assert!(
            plan.contains("Index") && !plan.contains("covering"),
            "{sql}\n{plan}"
        );
    }

    // TEXT with a NUL byte is escaped in index keys; those entries fall back to the row, so
    // results still match the stored values exactly. NULL components come back as NULL.
    let mut insert = s.prepare("INSERT INTO m VALUES ($1, $2, $3, $4)").unwrap();
    let rows: Vec<[Value; 4]> = vec![
        [
            Value::Int64(1),
            Value::Text("a\0b".into()),
            Value::Text("x\0y".into()),
            Value::Int64(1),
        ],
        [
            Value::Int64(1),
            Value::Text("plain".into()),
            Value::Text("x".into()),
            Value::Int64(1),
        ],
        [
            Value::Int64(2),
            Value::Text("n".into()),
            Value::Null,
            Value::Int64(1),
        ],
        [
            Value::Int64(3),
            Value::Text("\0".into()),
            Value::Text("\0".into()),
            Value::Null,
        ],
    ];
    for row in &rows {
        s.execute_prepared(&mut insert, row).unwrap();
    }
    let all = |s: &mut Session<'_>, sql: &str| sorted(s.execute(sql, &[]).unwrap());
    let covered = all(&mut s, "SELECT g, k, v FROM m WHERE v >= ''");
    assert_eq!(
        covered,
        vec![
            vec![
                Value::Int64(1),
                Value::Text("a\0b".into()),
                Value::Text("x\0y".into())
            ],
            vec![
                Value::Int64(1),
                Value::Text("plain".into()),
                Value::Text("x".into())
            ],
            vec![
                Value::Int64(3),
                Value::Text("\0".into()),
                Value::Text("\0".into())
            ],
        ]
    );
    let by_w = all(&mut s, "SELECT g, k, v FROM m WHERE w = 1");
    assert_eq!(by_w.len(), 3);
    assert!(by_w.contains(&vec![Value::Int64(2), Value::Text("n".into()), Value::Null]));

    // Inside a transaction, covering reads see the transaction's own writes and deletes.
    run(&mut s, "BEGIN");
    run(&mut s, "INSERT INTO m VALUES (9, 'new', 'x', 5)");
    run(&mut s, "DELETE FROM m WHERE g = 1 AND k = 'plain'");
    let inside = all(&mut s, "SELECT g, k FROM m WHERE v = 'x'");
    assert_eq!(
        inside,
        vec![vec![Value::Int64(9), Value::Text("new".into())]]
    );
    // A second session's snapshot does not see the uncommitted changes.
    let mut other = Session::new(&db);
    let outside = all(&mut other, "SELECT g, k FROM m WHERE v = 'x'");
    assert_eq!(
        outside,
        vec![vec![Value::Int64(1), Value::Text("plain".into())]]
    );
    run(&mut s, "ROLLBACK");
    assert_eq!(all(&mut s, "SELECT g, k FROM m WHERE v = 'x'"), outside);

    // The borrowed visitor goes through the same covering path.
    let mut stmt = s.prepare("SELECT k, v FROM m WHERE v >= $1").unwrap();
    let mut seen = Vec::new();
    s.visit_prepared_ref(
        &mut stmt,
        &[Value::Text(String::new())],
        usize::MAX,
        |_, row| {
            seen.push(format!("{row:?}"));
            std::ops::ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert_eq!(seen.len(), 3);
}

/// Several parameter bounds on one key or index column: the executor picks the tightest at
/// run time, and the result must equal a scan of an unindexed copy with every bound as a
/// filter. Values include equal bounds with mixed inclusiveness, contradictory and empty
/// ranges, and NULL parameters. One prepared statement is reused for every parameter set.
#[test]
fn parameter_bounds_pick_the_tightest_at_execution() {
    let scratch = Scratch::new("param-bounds");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, c BIGINT NOT NULL, k BIGINT NOT NULL, n BIGINT)",
    );
    run(
        &mut s,
        "CREATE TABLE plain (id BIGINT PRIMARY KEY, c BIGINT NOT NULL, k BIGINT NOT NULL, n BIGINT)",
    );
    run(&mut s, "CREATE INDEX by_c ON t (c)");
    run(&mut s, "CREATE INDEX by_k_c ON t (k, c)");
    for id in 0..60i64 {
        let n = if id % 7 == 0 {
            "NULL".to_string()
        } else {
            (id % 13).to_string()
        };
        for table in ["t", "plain"] {
            run(
                &mut s,
                &format!(
                    "INSERT INTO {table} VALUES ({id}, {}, {}, {n})",
                    (id * 17) % 40,
                    id % 3
                ),
            );
        }
    }
    let shapes = [
        ("id > $1 AND id >= $2 AND id < $3", "Range"),
        ("id >= $1 AND id > $2 AND id <= $3 AND id < $4", "Range"),
        ("c > $1 AND c >= $2 AND c < $3", "Index by_c"),
        ("c <= $1 AND c < $2 AND c >= $3 AND c > 5", "Index by_c"),
        ("k = $1 AND c > $2 AND c > $3 AND c < $4", "Index by_k_c"),
    ];
    let mut rng = Rng(0x5EED_B0B0);
    let mut checked = 0;
    for (predicate, path) in shapes {
        let params = predicate.matches('$').count();
        let indexed_sql = format!("SELECT id, c, k, n FROM t WHERE {predicate}");
        let plain_sql = format!("SELECT id, c, k, n FROM plain WHERE {predicate}");
        let mut indexed = s.prepare(&indexed_sql).unwrap();
        let plan = indexed.plan().to_string();
        assert!(plan.contains(path), "{indexed_sql}: {plan}");
        assert!(!plan.contains("Filter"), "every bound is consumed: {plan}");
        let mut plain = s.prepare(&plain_sql).unwrap();
        for _ in 0..300 {
            let values: Vec<Value> = (0..params)
                .map(|_| match rng.below(12) {
                    0 => Value::Null,
                    // Equal values exercise inclusive/exclusive ties.
                    1..=3 => Value::Int64(20),
                    _ => Value::Int64(rng.below(70) as i64 - 5),
                })
                .collect();
            let got = sorted(s.execute_prepared(&mut indexed, &values).unwrap());
            let want = sorted(s.execute_prepared(&mut plain, &values).unwrap());
            assert_eq!(got, want, "{indexed_sql} with {values:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 1500);
}

#[test]
fn wide_covering_scan_preserves_nulls_and_primary_key_order() {
    let scratch = Scratch::new("wide-cover");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE wide (id BIGINT PRIMARY KEY, a BIGINT, b BIGINT, c BIGINT, d BIGINT, e BIGINT, f BIGINT, g BIGINT, h TEXT)",
    );
    run(
        &mut s,
        "INSERT INTO wide VALUES (1, 2, 3, 4, NULL, 6, 7, 8, 'x'), (2, 2, 3, 4, 5, 6, 7, 8, 'y')",
    );
    let sql = "SELECT h, id, d, g, f, a FROM wide WHERE a = 2";
    let expected = sorted(run(&mut s, sql));
    run(
        &mut s,
        "CREATE INDEX wide_cover ON wide (a, b, c, d, e, f, g, h)",
    );
    let plan = explain(&mut s, &format!("EXPLAIN {sql}")).join("\n");
    assert!(plan.contains(" covering"), "{plan}");
    assert_eq!(sorted(run(&mut s, sql)), expected);
}

/// Text longer than any stored key, compared with an indexed or primary-key column: equality
/// matches nothing and a range gives the rows the comparison selects, as does a join on such a
/// key.
#[test]
fn long_text_bounds_on_keys_select_the_right_rows() {
    let scratch = Scratch::new("long-text");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    s.execute("CREATE TABLE a (k TEXT PRIMARY KEY)", &[])
        .unwrap();
    s.execute(
        "CREATE TABLE b (id BIGINT PRIMARY KEY, v TEXT NOT NULL)",
        &[],
    )
    .unwrap();
    s.execute("CREATE INDEX b_v ON b (v)", &[]).unwrap();
    // Keys up to near the key limit that share their start with the long text, and some that
    // sort around it.
    let mut values: Vec<String> = [0, 1, 500, 900, 990, 1000]
        .iter()
        .map(|&n| "x".repeat(n))
        .collect();
    values.extend([
        "x".repeat(900) + "y",
        "y".into(),
        "w".into(),
        "x".repeat(950) + "a",
    ]);
    for (id, value) in values.iter().enumerate() {
        let text = Value::Text(value.clone());
        s.execute("INSERT INTO a VALUES ($1)", std::slice::from_ref(&text))
            .unwrap();
        s.execute(
            "INSERT INTO b VALUES ($1, $2)",
            &[Value::Int64(id as i64), text],
        )
        .unwrap();
    }
    let long = "x".repeat(1500);
    let count = |s: &mut Session<'_>, sql: &str| -> usize {
        match s
            .execute(sql, &[Value::Text(long.clone())])
            .unwrap_or_else(|error| panic!("{sql}: {error}"))
        {
            QueryResult::Select { rows, .. } => rows.into_vecs().len(),
            other => panic!("{other:?}"),
        }
    };
    type Holds = fn(&str, &str) -> bool;
    let ops: [(&str, Holds); 5] = [
        ("=", |a, b| a == b),
        ("<", |a, b| a < b),
        ("<=", |a, b| a <= b),
        (">", |a, b| a > b),
        (">=", |a, b| a >= b),
    ];
    // On a read snapshot, then inside a transaction.
    for (round, (op, holds)) in ops.iter().chain(ops.iter()).enumerate() {
        if round == ops.len() {
            s.execute("BEGIN", &[]).unwrap();
        }
        let expected = values.iter().filter(|value| holds(value, &long)).count();
        assert_eq!(
            count(&mut s, &format!("SELECT k FROM a WHERE k {op} $1")),
            expected,
            "k {op}"
        );
        assert_eq!(
            count(&mut s, &format!("SELECT id FROM b WHERE v {op} $1")),
            expected,
            "v {op}"
        );
    }
    s.execute("COMMIT", &[]).unwrap();
    // A join on such a key finds no partner.
    s.execute(
        "CREATE TABLE j (id BIGINT PRIMARY KEY, jk TEXT NOT NULL)",
        &[],
    )
    .unwrap();
    s.execute("INSERT INTO j VALUES (1, $1)", &[Value::Text(long.clone())])
        .unwrap();
    assert_eq!(
        count(
            &mut s,
            "SELECT j.id FROM j JOIN a ON a.k = j.jk WHERE j.jk = $1"
        ),
        0
    );
    assert_eq!(
        count(
            &mut s,
            "SELECT j.id FROM j JOIN b ON b.v = j.jk WHERE j.jk = $1"
        ),
        0
    );
}
