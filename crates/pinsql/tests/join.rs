// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Joins against a reference model: inner, LEFT and CROSS joins of two to four tables, with NULL
//! keys, LEFT padding, predicates in WHERE and ON, every join strategy, read snapshots and write
//! transactions, budgets and prepared-statement revalidation.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-join-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [6; 16],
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
            4096,
            start,
            TransactionConfig::default(),
        )
        .unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(session: &mut Session<'_>, sql: &str) -> QueryResult {
    session
        .execute(sql, &[])
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn rows(session: &mut Session<'_>, sql: &str) -> Vec<Vec<Value>> {
    match run(session, sql) {
        QueryResult::Select { rows, .. } => rows.into_vecs(),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

fn explain(session: &mut Session<'_>, sql: &str) -> String {
    rows(session, &format!("EXPLAIN {sql}"))
        .into_iter()
        .map(|row| match &row[0] {
            Value::Text(line) => line.clone(),
            other => panic!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Customers, orders and items, with NULL foreign keys and keys that match nothing.
/// `c(id, region, name)`, `o(id, cid, amount, note)`, `i(oid, line, sku, qty)`, `r(code, label)`.
struct Model {
    customers: Vec<(i64, Option<i64>, Option<String>)>,
    orders: Vec<(i64, Option<i64>, i64, Option<String>)>,
    items: Vec<(i64, i64, Option<i64>, i64)>,
    regions: Vec<(i64, String)>,
}

fn fixture(session: &mut Session<'_>) -> Model {
    run(
        session,
        "CREATE TABLE c (id BIGINT PRIMARY KEY, region BIGINT, name TEXT)",
    );
    run(
        session,
        "CREATE TABLE o (id BIGINT PRIMARY KEY, cid BIGINT, amount BIGINT NOT NULL, note TEXT)",
    );
    run(session, "CREATE INDEX o_cid ON o (cid)");
    run(
        session,
        "CREATE TABLE i (oid BIGINT, line BIGINT, sku BIGINT, qty BIGINT NOT NULL, \
         PRIMARY KEY (oid, line))",
    );
    run(
        session,
        "CREATE TABLE r (code BIGINT PRIMARY KEY, label TEXT NOT NULL)",
    );
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let regions: Vec<(i64, String)> = (0..4).map(|code| (code, format!("r{code}"))).collect();
    let customers: Vec<(i64, Option<i64>, Option<String>)> = (0..60)
        .map(|id| {
            let n = next();
            (
                id,
                (n % 6 != 0).then_some((n % 6) as i64 - 1),
                (n % 5 != 0).then(|| format!("c{}", n % 17)),
            )
        })
        .collect();
    let orders: Vec<(i64, Option<i64>, i64, Option<String>)> = (0..200)
        .map(|id| {
            let n = next();
            (
                id,
                (n % 10 != 0).then_some((n % 80) as i64),
                (n % 1000) as i64,
                (n % 3 == 0).then(|| format!("n{}", n % 4)),
            )
        })
        .collect();
    let mut items = Vec::new();
    for (oid, _, _, _) in &orders {
        for line in 0..(next() % 4) as i64 {
            let n = next();
            items.push((
                *oid,
                line,
                (n % 7 != 0).then_some((n % 30) as i64),
                (n % 9) as i64,
            ));
        }
    }
    let text = |value: &Option<String>| {
        value
            .as_ref()
            .map_or("NULL".to_owned(), |v| format!("'{v}'"))
    };
    let int = |value: &Option<i64>| value.map_or("NULL".to_owned(), |v| v.to_string());
    let values: Vec<String> = regions
        .iter()
        .map(|(code, label)| format!("({code}, '{label}')"))
        .collect();
    run(
        session,
        &format!("INSERT INTO r VALUES {}", values.join(", ")),
    );
    let values: Vec<String> = customers
        .iter()
        .map(|(id, region, name)| format!("({id}, {}, {})", int(region), text(name)))
        .collect();
    run(
        session,
        &format!("INSERT INTO c VALUES {}", values.join(", ")),
    );
    let values: Vec<String> = orders
        .iter()
        .map(|(id, cid, amount, note)| format!("({id}, {}, {amount}, {})", int(cid), text(note)))
        .collect();
    run(
        session,
        &format!("INSERT INTO o VALUES {}", values.join(", ")),
    );
    for chunk in items.chunks(200) {
        let values: Vec<String> = chunk
            .iter()
            .map(|(oid, line, sku, qty)| format!("({oid}, {line}, {}, {qty})", int(sku)))
            .collect();
        run(
            session,
            &format!("INSERT INTO i VALUES {}", values.join(", ")),
        );
    }
    Model {
        customers,
        orders,
        items,
        regions,
    }
}

fn int(value: i64) -> Value {
    Value::Int64(value)
}

fn opt(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::Int64)
}

fn sorted(mut rows: Vec<Vec<Value>>) -> Vec<Vec<Value>> {
    rows.sort_by_key(|row| format!("{row:?}"));
    rows
}

#[test]
fn inner_and_left_joins_match_the_model() {
    let scratch = Scratch::new("model");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let m = fixture(&mut s);

    // Orders with their customer: an index nested loop on c's primary key.
    let sql = "SELECT o.id, c.id, c.name FROM o JOIN c ON c.id = o.cid ORDER BY o.id";
    assert!(explain(&mut s, sql).contains("index_nested_loop"));
    let mut expected = Vec::new();
    for (oid, cid, _, _) in &m.orders {
        for (id, _, name) in &m.customers {
            if Some(*id) == *cid {
                expected.push(vec![
                    int(*oid),
                    int(*id),
                    name.clone().map_or(Value::Null, Value::Text),
                ]);
            }
        }
    }
    assert_eq!(rows(&mut s, sql), expected);

    // Customers with their orders, padded: an index nested loop through o_cid.
    let sql = "SELECT c.id, o.id, o.amount FROM c LEFT JOIN o ON o.cid = c.id ORDER BY c.id, o.id";
    let mut expected = Vec::new();
    for (id, _, _) in &m.customers {
        let mut found = false;
        for (oid, cid, amount, _) in &m.orders {
            if *cid == Some(*id) {
                expected.push(vec![int(*id), int(*oid), int(*amount)]);
                found = true;
            }
        }
        if !found {
            expected.push(vec![int(*id), Value::Null, Value::Null]);
        }
    }
    assert_eq!(rows(&mut s, sql), expected);

    // ON versus WHERE for a LEFT join: in ON the filter only decides matches.
    let on = "SELECT c.id, o.id FROM c LEFT JOIN o ON o.cid = c.id AND o.amount > 500 \
              ORDER BY c.id, o.id";
    let r#where = "SELECT c.id, o.id FROM c LEFT JOIN o ON o.cid = c.id WHERE o.amount > 500 \
                   ORDER BY c.id, o.id";
    let mut expected_on = Vec::new();
    let mut expected_where = Vec::new();
    for (id, _, _) in &m.customers {
        let matches: Vec<i64> = m
            .orders
            .iter()
            .filter(|(_, cid, amount, _)| *cid == Some(*id) && *amount > 500)
            .map(|(oid, ..)| *oid)
            .collect();
        if matches.is_empty() {
            expected_on.push(vec![int(*id), Value::Null]);
        }
        for oid in matches {
            expected_on.push(vec![int(*id), int(oid)]);
            expected_where.push(vec![int(*id), int(oid)]);
        }
    }
    assert_eq!(rows(&mut s, on), expected_on);
    assert_eq!(rows(&mut s, r#where), expected_where);
    // IS NULL on the padded side finds customers without orders.
    let lonely = rows(
        &mut s,
        "SELECT c.id FROM c LEFT JOIN o ON o.cid = c.id WHERE o.id IS NULL ORDER BY c.id",
    );
    let expected: Vec<Vec<Value>> = m
        .customers
        .iter()
        .filter(|(id, ..)| !m.orders.iter().any(|(_, cid, ..)| *cid == Some(*id)))
        .map(|(id, ..)| vec![int(*id)])
        .collect();
    assert_eq!(lonely, expected);
}

#[test]
fn every_strategy_gives_the_same_rows() {
    let scratch = Scratch::new("strategies");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let m = fixture(&mut s);
    // The same equality three ways: an index probe, a hash join (the key is an expression, so
    // no index serves it) and a nested loop (only a range condition).
    let index = "SELECT o.id, c.id FROM o JOIN c ON c.id = o.cid";
    let hash = "SELECT o.id, c.id FROM o JOIN c ON c.id + 0 = o.cid";
    let nested = "SELECT o.id, c.id FROM o JOIN c ON c.id + 0 <= o.cid AND c.id + 0 >= o.cid";
    assert!(explain(&mut s, index).contains("index_nested_loop"));
    assert!(explain(&mut s, hash).contains("Join hash"));
    assert!(explain(&mut s, nested).contains("nested_loop"));
    let a = sorted(rows(&mut s, index));
    assert_eq!(a, sorted(rows(&mut s, hash)));
    assert_eq!(a, sorted(rows(&mut s, nested)));
    assert_eq!(
        a.len(),
        m.orders
            .iter()
            .filter(|(_, cid, ..)| cid.is_some_and(|cid| cid < 60))
            .count()
    );
    // LEFT joins pad the same way under each strategy.
    let index = "SELECT c.id, o.id FROM c LEFT JOIN o ON o.cid = c.id";
    let hash = "SELECT c.id, o.id FROM c LEFT JOIN o ON o.cid + 0 = c.id";
    let nested = "SELECT c.id, o.id FROM c LEFT JOIN o ON o.cid + 0 >= c.id AND o.cid + 0 <= c.id";
    assert!(explain(&mut s, hash).contains("LeftJoin hash"));
    assert!(explain(&mut s, nested).contains("LeftJoin nested_loop"));
    let a = sorted(rows(&mut s, index));
    assert_eq!(a, sorted(rows(&mut s, hash)));
    assert_eq!(a, sorted(rows(&mut s, nested)));
}

#[test]
fn three_and_four_table_joins_with_null_keys() {
    let scratch = Scratch::new("star");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let m = fixture(&mut s);
    let sql = "SELECT o.id, i.line, i.sku, c.name, r.label FROM o \
               JOIN i ON i.oid = o.id \
               LEFT JOIN c ON c.id = o.cid \
               LEFT JOIN r ON r.code = c.region \
               WHERE i.qty > 2 ORDER BY o.id, i.line";
    let mut expected = Vec::new();
    for (oid, cid, _, _) in &m.orders {
        for (item_oid, line, sku, qty) in &m.items {
            if item_oid != oid || *qty <= 2 {
                continue;
            }
            let customer = m.customers.iter().find(|(id, ..)| Some(*id) == *cid);
            let region = customer
                .and_then(|(_, region, _)| *region)
                .and_then(|code| m.regions.iter().find(|(c, _)| *c == code));
            expected.push(vec![
                int(*oid),
                int(*line),
                opt(*sku),
                customer
                    .and_then(|(_, _, name)| name.clone())
                    .map_or(Value::Null, Value::Text),
                region.map_or(Value::Null, |(_, label)| Value::Text(label.clone())),
            ]);
        }
    }
    assert!(!expected.is_empty());
    assert_eq!(rows(&mut s, sql), expected);
    // Aggregation over a join: orders and quantity per customer, customers without orders kept.
    let sql = "SELECT c.id, COUNT(DISTINCT o.id), SUM(i.qty) FROM c LEFT JOIN o ON o.cid = c.id \
               LEFT JOIN i ON i.oid = o.id GROUP BY c.id ORDER BY c.id";
    let found = rows(&mut s, sql);
    assert_eq!(found.len(), m.customers.len());
    for row in found {
        let Value::Int64(id) = row[0] else { panic!() };
        let orders: Vec<i64> = m
            .orders
            .iter()
            .filter(|(_, cid, ..)| *cid == Some(id))
            .map(|(oid, ..)| *oid)
            .collect();
        let quantity: Vec<i64> = m
            .items
            .iter()
            .filter(|(oid, ..)| orders.contains(oid))
            .map(|(.., qty)| *qty)
            .collect();
        assert_eq!(row[1], int(orders.len() as i64), "{id}");
        let sum = if quantity.is_empty() {
            Value::Null
        } else {
            int(quantity.iter().sum())
        };
        assert_eq!(row[2], sum, "{id}");
    }
}

#[test]
fn cross_joins_self_joins_and_the_binder_rules() {
    let scratch = Scratch::new("forms");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let m = fixture(&mut s);
    let found = rows(
        &mut s,
        "SELECT r.code, x.code FROM r CROSS JOIN r x ORDER BY 1, 2",
    );
    assert_eq!(found.len(), m.regions.len() * m.regions.len());
    // A self-join needs an alias for one side.
    let pairs = rows(
        &mut s,
        "SELECT a.id, b.id FROM c a JOIN c b ON b.region = a.region AND b.id > a.id \
         ORDER BY a.id, b.id",
    );
    let mut expected = Vec::new();
    for (a, ra, _) in &m.customers {
        for (b, rb, _) in &m.customers {
            if ra.is_some() && ra == rb && b > a {
                expected.push(vec![int(*a), int(*b)]);
            }
        }
    }
    assert_eq!(pairs, expected);
    // `*` expands every table in FROM order.
    let star = rows(
        &mut s,
        "SELECT * FROM r JOIN c ON c.region = r.code ORDER BY c.id LIMIT 1",
    );
    assert_eq!(star[0].len(), 2 + 3);
    for (sql, kind) in [
        (
            "SELECT id FROM c JOIN o ON o.cid = c.id",
            ErrorKind::Semantic,
        ),
        (
            "SELECT c.id FROM c JOIN c ON c.id = c.id",
            ErrorKind::Semantic,
        ),
        (
            "SELECT c.id FROM c x JOIN o ON o.cid = x.id",
            ErrorKind::UnknownTable,
        ),
        (
            "SELECT q.id FROM c JOIN o ON o.cid = c.id",
            ErrorKind::UnknownTable,
        ),
        (
            "SELECT c.nope FROM c JOIN o ON o.cid = c.id",
            ErrorKind::UnknownColumn,
        ),
        (
            "SELECT c.id FROM c JOIN o ON i.oid = c.id JOIN i ON i.oid = o.id",
            ErrorKind::UnknownTable,
        ),
        (
            "SELECT c.id FROM c JOIN o ON o.cid",
            ErrorKind::TypeMismatch,
        ),
        (
            "SELECT c.id FROM c JOIN o ON COUNT(*) > 1",
            ErrorKind::Semantic,
        ),
        (
            "SELECT c.id FROM c RIGHT JOIN o ON o.cid = c.id",
            ErrorKind::Unsupported,
        ),
        (
            "SELECT c.id FROM c JOIN o USING (id)",
            ErrorKind::Unsupported,
        ),
        ("SELECT c.id FROM c, o", ErrorKind::Unsupported),
        ("SELECT c.id FROM c JOIN o", ErrorKind::Syntax),
    ] {
        let error = s.execute(sql, &[]).unwrap_err();
        assert_eq!(error.kind(), kind, "{sql}: {error}");
    }
}

#[test]
fn joins_inside_a_transaction_see_its_writes() {
    let scratch = Scratch::new("tx");
    let db = scratch.database();
    let mut s = Session::new(&db);
    fixture(&mut s);
    let sql = "SELECT c.id, o.id FROM c JOIN o ON o.cid = c.id WHERE c.id = 7 ORDER BY o.id";
    let before = rows(&mut s, sql);
    run(&mut s, "BEGIN");
    run(
        &mut s,
        "INSERT INTO o VALUES (5000, 7, 1, NULL), (5001, 7, 2, NULL)",
    );
    run(&mut s, "UPDATE c SET name = 'seven' WHERE id = 7");
    let inside = rows(&mut s, sql);
    assert_eq!(inside.len(), before.len() + 2);
    let names = rows(
        &mut s,
        "SELECT c.name FROM o JOIN c ON c.id = o.cid WHERE o.id = 5001",
    );
    assert_eq!(names, vec![vec![Value::Text("seven".into())]]);
    run(&mut s, "ROLLBACK");
    assert_eq!(rows(&mut s, sql), before);
}

#[test]
fn join_state_is_charged_to_the_budget() {
    let scratch = Scratch::new("budget");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    run(
        &mut setup,
        "CREATE TABLE big (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, body TEXT NOT NULL)",
    );
    for chunk in 0..10 {
        let values: Vec<String> = (0..500)
            .map(|i| {
                let id = chunk * 500 + i;
                format!("({id}, {}, '{}')", id % 100, "y".repeat(100))
            })
            .collect();
        run(
            &mut setup,
            &format!("INSERT INTO big VALUES {}", values.join(", ")),
        );
    }
    // Without temporary files: with them the join would write its rows to disk once the budget
    // runs out (tests/spill.rs).
    let limits = Limits {
        max_result_bytes: 256 << 10,
        spill_threshold_bytes: usize::MAX,
        ..Limits::DEFAULT
    };
    let mut s = Session::with_limits(&db, limits);
    // The hash table holds all 5,000 right rows of over 100 bytes each.
    let hash = "SELECT a.id FROM big a JOIN big b ON b.k = a.k + 0 WHERE a.id = 1";
    assert!(explain(&mut s, hash).contains("hash"));
    assert_eq!(
        s.execute(hash, &[]).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
    // An index probe holds nothing per left row on a read snapshot.
    let probe = "SELECT a.id, b.id FROM big a JOIN big b ON b.id = a.id";
    assert!(explain(&mut s, probe).contains("index_nested_loop"));
    let mut statement = s.prepare(probe).unwrap();
    let mut seen = 0u64;
    s.visit_prepared_ref(&mut statement, &[], 4096, |_, _| {
        seen += 1;
        std::ops::ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(seen, 5000);
}

#[test]
fn prepared_joins_rebind_when_a_joined_table_changes() {
    let scratch = Scratch::new("prepared");
    let db = scratch.database();
    let mut s = Session::new(&db);
    fixture(&mut s);
    let mut statement = s
        .prepare("SELECT o.id, c.name FROM o JOIN c ON c.id = o.cid WHERE o.id = ?")
        .unwrap();
    let first = s.execute_prepared(&mut statement, &[int(3)]).unwrap();
    // An index on the joined table changes the plan's inputs: the statement rebinds and gives
    // the same answer.
    run(&mut s, "CREATE INDEX c_name ON c (name)");
    let second = s.execute_prepared(&mut statement, &[int(3)]).unwrap();
    assert_eq!(first, second);
    // Dropping the joined table is an error, not a stale plan.
    run(&mut s, "DROP TABLE c");
    let error = s.execute_prepared(&mut statement, &[int(3)]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnknownTable, "{error}");
}

#[test]
fn hash_join_keys_never_match_null_or_nan() {
    let scratch = Scratch::new("nan");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE p (id BIGINT PRIMARY KEY, x DOUBLE)");
    run(&mut s, "CREATE TABLE q (id BIGINT PRIMARY KEY, y DOUBLE)");
    run(
        &mut s,
        "INSERT INTO p VALUES (1, 0.0 / 0.0), (2, NULL), (3, -0.0), (4, 2.5)",
    );
    run(
        &mut s,
        "INSERT INTO q VALUES (1, 0.0 / 0.0), (2, NULL), (3, 0.0), (4, 2.5)",
    );
    let sql = "SELECT p.id, q.id FROM p LEFT JOIN q ON q.y = p.x ORDER BY p.id";
    assert!(explain(&mut s, sql).contains("hash"));
    assert_eq!(
        rows(&mut s, sql),
        vec![
            vec![int(1), Value::Null],
            vec![int(2), Value::Null],
            vec![int(3), int(3)],
            vec![int(4), int(4)],
        ]
    );
}

/// `t t0 JOIN t t1 ON ... JOIN t t{n-1} ON ...`: `n` tables in all.
fn chain(n: usize) -> String {
    let mut sql = String::from("SELECT t0.id FROM t t0");
    for i in 1..n {
        sql.push_str(&format!(" JOIN t t{i} ON t{i}.id = t{}.id", i - 1));
    }
    sql
}

#[test]
fn a_select_joins_at_most_64_tables() {
    let scratch = Scratch::new("many");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY)");
    run(&mut s, "INSERT INTO t VALUES (1)");
    assert_eq!(pinsql::MAX_JOINED_TABLES, 64);
    // The largest allowed statement runs, and explains, on a 2 MiB stack (Rust's default for
    // spawned threads) in a debug build.
    let found = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn_scoped(scope, || {
                let mut s = Session::new(&db);
                let sql = chain(64);
                let found = rows(&mut s, &sql);
                assert_eq!(explain(&mut s, &sql).matches("Join ").count(), 63);
                found
            })
            .unwrap()
            .join()
            .unwrap()
    });
    assert_eq!(found, vec![vec![int(1)]]);
    for sql in [chain(65), format!("EXPLAIN {}", chain(65))] {
        assert_eq!(
            s.execute(&sql, &[]).unwrap_err().kind(),
            ErrorKind::LimitExceeded
        );
    }
}

/// `ON` conditions as a balanced AND tree of `2^depth` comparisons.
fn balanced_and(depth: u32) -> String {
    if depth == 0 {
        return "b.id = a.id".into();
    }
    let half = balanced_and(depth - 1);
    format!("({half} AND {half})")
}

#[test]
fn join_conditions_are_planned_as_a_list() {
    let scratch = Scratch::new("conjuncts");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY)");
    run(&mut s, "INSERT INTO t VALUES (1), (2)");
    // 4,096 conditions, nested 12 deep.
    let sql = format!(
        "SELECT a.id FROM t a JOIN t b ON {} ORDER BY a.id",
        balanced_and(12)
    );
    let found = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(256 << 10)
            .spawn_scoped(scope, || {
                let mut s = Session::new(&db);
                let found = rows(&mut s, &sql);
                assert!(!explain(&mut s, &sql).is_empty());
                found
            })
            .unwrap()
            .join()
            .unwrap()
    });
    assert_eq!(found, vec![vec![int(1)], vec![int(2)]]);
}

#[test]
fn joined_rows_are_charged_to_the_budget() {
    let scratch = Scratch::new("wide");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    let columns: Vec<String> = (1..32).map(|i| format!("c{i} BIGINT")).collect();
    run(
        &mut setup,
        &format!(
            "CREATE TABLE t (id BIGINT PRIMARY KEY, {})",
            columns.join(", ")
        ),
    );
    let values = vec!["0"; 31].join(", ");
    run(&mut setup, &format!("INSERT INTO t VALUES (1, {values})"));
    let limits = Limits {
        max_result_bytes: 256 << 10,
        ..Limits::DEFAULT
    };
    let mut s = Session::with_limits(&db, limits);
    // A few joins of the 32-column row fit.
    assert_eq!(rows(&mut s, &chain(4)), vec![vec![int(1)]]);
    // Each join holds a row as wide as the tables before it: 64 tables hold over 1.5 MB.
    assert_eq!(
        s.execute(&chain(64), &[]).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn a_guard_protects_a_join_expression_that_reads_its_table() {
    let scratch = Scratch::new("guard");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE ga (id BIGINT PRIMARY KEY, d BIGINT)");
    run(&mut s, "CREATE TABLE gb (id BIGINT PRIMARY KEY, x BIGINT)");
    run(&mut s, "INSERT INTO ga VALUES (1, 0), (2, 2)");
    run(&mut s, "INSERT INTO gb VALUES (1, 4), (2, 6)");
    // The guard reads `ga`, so it runs in `ga`'s scan before the join tests the division.
    let found = rows(
        &mut s,
        "SELECT ga.id, gb.id FROM ga JOIN gb ON gb.id = ga.id WHERE ga.d <> 0 AND gb.x / ga.d > 2",
    );
    assert_eq!(found, [vec![int(2), int(2)]]);
}
