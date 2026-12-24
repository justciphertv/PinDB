// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `ORDER BY` against a reference model: every ordering a random query asks for is checked
//! against the same rows sorted in Rust, with and without `LIMIT`/`OFFSET`, through every access
//! path. Also checks sort elision, top-k memory and the statement budget.

use std::cmp::Ordering;
use std::ops::ControlFlow;
use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, Limits, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-order-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [3; 16],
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

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// `t(id BIGINT PK, a INT, b TEXT, c DOUBLE, d BOOLEAN)` with NULLs and duplicates in every
/// non-key column, an index on `a` and one on `(b, a)`.
fn fixture(session: &mut Session<'_>, count: i64) -> Vec<Vec<Value>> {
    run(
        session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, a INT, b TEXT, c DOUBLE, d BOOLEAN)",
    );
    run(session, "CREATE INDEX t_a ON t (a)");
    run(session, "CREATE INDEX t_ba ON t (b, a)");
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut model = Vec::new();
    let mut values = Vec::new();
    for id in 0..count {
        let a = (rng.below(8) != 0).then(|| (rng.below(20) as i32) - 10);
        let b = (rng.below(6) != 0).then(|| format!("w{}", rng.below(12)));
        let c = (rng.below(5) != 0).then(|| match rng.below(10) {
            0 => -0.0,
            1 => 0.0,
            n => (n as f64) * 1.25 - 6.0,
        });
        let d = (rng.below(4) != 0).then(|| rng.below(2) == 0);
        values.push(format!(
            "({id}, {}, {}, {}, {})",
            a.map_or("NULL".to_owned(), |a| a.to_string()),
            b.as_ref().map_or("NULL".to_owned(), |b| format!("'{b}'")),
            c.map_or("NULL".to_owned(), |c| format!("{c:?}")),
            d.map_or("NULL".to_owned(), |d| d.to_string().to_uppercase()),
        ));
        model.push(vec![
            Value::Int64(id),
            a.map_or(Value::Null, Value::Int32),
            b.map_or(Value::Null, Value::Text),
            c.map_or(Value::Null, Value::Float64),
            d.map_or(Value::Null, Value::Boolean),
        ]);
        if values.len() == 500 {
            run(
                session,
                &format!("INSERT INTO t VALUES {}", values.join(", ")),
            );
            values.clear();
        }
    }
    if !values.is_empty() {
        run(
            session,
            &format!("INSERT INTO t VALUES {}", values.join(", ")),
        );
    }
    model
}

/// The reference order of one non-NULL pair.
fn value_order(x: &Value, y: &Value) -> Ordering {
    match (x, y) {
        (Value::Int64(a), Value::Int64(b)) => a.cmp(b),
        (Value::Int32(a), Value::Int32(b)) => a.cmp(b),
        (Value::Text(a), Value::Text(b)) => a.as_bytes().cmp(b.as_bytes()),
        (Value::Float64(a), Value::Float64(b)) => a.partial_cmp(b).unwrap(),
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        other => panic!("unexpected pair {other:?}"),
    }
}

#[derive(Clone, Copy)]
struct Key {
    column: usize,
    descending: bool,
    nulls_first: bool,
}

fn reference(model: &[Vec<Value>], keys: &[Key], filter: impl Fn(&[Value]) -> bool) -> Vec<i64> {
    let mut kept: Vec<&Vec<Value>> = model.iter().filter(|row| filter(row)).collect();
    kept.sort_by(|r, s| {
        for key in keys {
            let (x, y) = (&r[key.column], &s[key.column]);
            let order = match (matches!(x, Value::Null), matches!(y, Value::Null)) {
                (true, true) => Ordering::Equal,
                (true, false) if key.nulls_first => Ordering::Less,
                (true, false) => Ordering::Greater,
                (false, true) if key.nulls_first => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) if key.descending => value_order(x, y).reverse(),
                (false, false) => value_order(x, y),
            };
            if order.is_ne() {
                return order;
            }
        }
        Ordering::Equal
    });
    kept.iter()
        .map(|row| match row[0] {
            Value::Int64(id) => id,
            _ => unreachable!(),
        })
        .collect()
}

/// A WHERE clause's reference twin.
type RowFilter = fn(&[Value]) -> bool;

const NAMES: [&str; 5] = ["id", "a", "b", "c", "d"];

fn ids(rows: Vec<Vec<Value>>) -> Vec<i64> {
    rows.into_iter()
        .map(|row| match row[0] {
            Value::Int64(id) => id,
            ref other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn random_orderings_match_the_reference_model() {
    let scratch = Scratch::new("model");
    let db = scratch.database();
    let mut session = Session::new(&db);
    let model = fixture(&mut session, 1200);
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let filters: [(&str, RowFilter); 5] = [
        ("", |_| true),
        (" WHERE a = 3", |row| row[1] == Value::Int32(3)),
        (
            " WHERE id >= 100 AND id < 400",
            |row| matches!(row[0], Value::Int64(id) if (100..400).contains(&id)),
        ),
        (" WHERE b = 'w4'", |row| row[2] == Value::Text("w4".into())),
        (
            " WHERE c > 1.0",
            |row| matches!(row[3], Value::Float64(c) if c > 1.0),
        ),
    ];
    for _ in 0..300 {
        let (where_sql, filter) = filters[rng.below(filters.len() as u64) as usize];
        let count = 1 + rng.below(3) as usize;
        let mut keys: Vec<Key> = (0..count)
            .map(|_| {
                let descending = rng.below(2) == 0;
                Key {
                    column: 1 + rng.below(4) as usize,
                    descending,
                    nulls_first: match rng.below(3) {
                        0 => true,
                        1 => false,
                        _ => !descending,
                    },
                }
            })
            .collect();
        // The primary key makes the order total, so LIMIT and OFFSET pick one exact slice.
        keys.push(Key {
            column: 0,
            descending: rng.below(2) == 0,
            nulls_first: true,
        });
        let order: Vec<String> = keys
            .iter()
            .map(|key| {
                format!(
                    "{} {} NULLS {}",
                    NAMES[key.column],
                    if key.descending { "DESC" } else { "ASC" },
                    if key.nulls_first { "FIRST" } else { "LAST" }
                )
            })
            .collect();
        let mut expected = reference(&model, &keys, filter);
        let mut sql = format!("SELECT id FROM t{where_sql} ORDER BY {}", order.join(", "));
        match rng.below(3) {
            0 => {}
            1 => {
                let limit = rng.below(40) as usize;
                sql.push_str(&format!(" LIMIT {limit}"));
                expected.truncate(limit);
            }
            _ => {
                let (limit, offset) = (rng.below(40) as usize, rng.below(60) as usize);
                sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));
                expected = expected.into_iter().skip(offset).take(limit).collect();
            }
        }
        assert_eq!(ids(rows(&mut session, &sql)), expected, "{sql}");
    }
}

#[test]
fn defaults_aliases_numbers_and_expressions() {
    let scratch = Scratch::new("forms");
    let db = scratch.database();
    let mut session = Session::new(&db);
    let model = fixture(&mut session, 300);
    // Default NULL placement: first for ASC, last for DESC.
    let asc = reference(
        &model,
        &[
            Key {
                column: 1,
                descending: false,
                nulls_first: true,
            },
            Key {
                column: 0,
                descending: false,
                nulls_first: true,
            },
        ],
        |_| true,
    );
    let desc = reference(
        &model,
        &[
            Key {
                column: 1,
                descending: true,
                nulls_first: false,
            },
            Key {
                column: 0,
                descending: false,
                nulls_first: true,
            },
        ],
        |_| true,
    );
    assert_eq!(
        ids(rows(&mut session, "SELECT id FROM t ORDER BY a, id")),
        asc
    );
    assert_eq!(
        ids(rows(&mut session, "SELECT id FROM t ORDER BY a DESC, id")),
        desc
    );
    // A column number and an alias name the output column.
    assert_eq!(
        ids(rows(&mut session, "SELECT id, a AS x FROM t ORDER BY 2, 1")),
        asc
    );
    assert_eq!(
        ids(rows(
            &mut session,
            "SELECT id, a AS x FROM t ORDER BY x DESC, id"
        )),
        desc
    );
    // An alias wins over a column of the same name.
    let by_alias = ids(rows(
        &mut session,
        "SELECT id, -id AS a FROM t ORDER BY a LIMIT 3",
    ));
    assert_eq!(by_alias, vec![299, 298, 297]);
    // Expressions, including ones not in the select list.
    let by_expr = ids(rows(
        &mut session,
        "SELECT id FROM t ORDER BY id % 10, id DESC LIMIT 4",
    ));
    assert_eq!(by_expr, vec![290, 280, 270, 260]);
    // A number outside the select list is an error.
    let error = session
        .execute("SELECT id FROM t ORDER BY 2", &[])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Semantic);
    // ORDER BY with a parameter-typed LIMIT.
    let QueryResult::Select { rows: found, .. } = session
        .execute(
            "SELECT id FROM t ORDER BY id DESC LIMIT ? OFFSET ?",
            &[Value::UInt64(2), Value::UInt64(1)],
        )
        .unwrap()
    else {
        panic!("rows");
    };
    assert_eq!(ids(found.into_vecs()), vec![298, 297]);
}

#[test]
fn floats_sort_with_negative_zero_equal_to_zero() {
    let scratch = Scratch::new("floats");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE f (id BIGINT PRIMARY KEY, x DOUBLE)",
    );
    run(
        &mut session,
        "INSERT INTO f VALUES (1, 0.0), (2, -0.0), (3, -1.5), (4, NULL), (5, 2.0), (6, 0.0 / 0.0)",
    );
    let order = ids(rows(&mut session, "SELECT id FROM f ORDER BY x, id"));
    // NULL first, then numbers (-0.0 and 0.0 tie, so id breaks it), then NaN last.
    assert_eq!(order, vec![4, 3, 1, 2, 5, 6]);
}

#[test]
fn the_planner_skips_the_sort_when_the_access_path_has_the_order() {
    let scratch = Scratch::new("elide");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session, 50);
    run(
        &mut session,
        "CREATE TABLE p (x BIGINT, y BIGINT, z BIGINT NOT NULL, PRIMARY KEY (x, y))",
    );
    run(&mut session, "CREATE INDEX p_z ON p (z)");
    for (sql, sorted) in [
        ("SELECT id FROM t ORDER BY id", false),
        ("SELECT id FROM t ORDER BY id DESC", true),
        ("SELECT id FROM t WHERE id = 3 ORDER BY a DESC", false),
        ("SELECT id FROM t WHERE a = 3 ORDER BY id", false),
        ("SELECT id FROM t WHERE a = 3 ORDER BY a, id", false),
        ("SELECT id FROM t WHERE a > 3 ORDER BY a, id", false),
        ("SELECT id FROM t WHERE a > 3 ORDER BY id", true),
        ("SELECT id FROM t WHERE b = 'w1' ORDER BY a", false),
        ("SELECT id FROM t ORDER BY a", true),
        ("SELECT id FROM t ORDER BY a DESC LIMIT 3", true),
        ("SELECT id FROM t ORDER BY a NULLS LAST LIMIT 3", true),
        ("SELECT * FROM p ORDER BY x, y", false),
        ("SELECT * FROM p WHERE x = 1 ORDER BY y", false),
        ("SELECT * FROM p ORDER BY y", true),
        ("SELECT * FROM p WHERE x = 1 AND y > 4 ORDER BY y", false),
        ("SELECT * FROM p ORDER BY z NULLS LAST LIMIT 2", false),
    ] {
        let plan = explain(&mut session, sql);
        assert_eq!(
            plan.contains("Sort") || plan.contains("TopK"),
            sorted,
            "{sql}\n{plan}"
        );
    }
    // ORDER BY a LIMIT reads the index on a instead of sorting the table.
    let plan = explain(&mut session, "SELECT id FROM t ORDER BY a LIMIT 5");
    assert!(plan.contains("Index t_a []"), "{plan}");
    assert!(!plan.contains("TopK"), "{plan}");
    let plan = explain(
        &mut session,
        "SELECT id FROM t ORDER BY c DESC LIMIT 5 OFFSET 2",
    );
    assert!(plan.contains("TopK [c DESC] count=5 offset=2"), "{plan}");
}

#[test]
fn elided_and_index_ordered_results_match_a_sort() {
    let scratch = Scratch::new("elide-rows");
    let db = scratch.database();
    let mut session = Session::new(&db);
    let model = fixture(&mut session, 400);
    let by_a = reference(
        &model,
        &[
            Key {
                column: 1,
                descending: false,
                nulls_first: true,
            },
            Key {
                column: 0,
                descending: false,
                nulls_first: true,
            },
        ],
        |_| true,
    );
    // Read through the index t_a (the planner rewrites the full scan), NULLs first.
    let found = ids(rows(&mut session, "SELECT id FROM t ORDER BY a LIMIT 50"));
    assert_eq!(found, by_a[..50]);
    // The same rows through an in-memory sort of the whole table.
    let found = ids(rows(&mut session, "SELECT id FROM t ORDER BY a, id"));
    assert_eq!(found, by_a);
}

#[test]
fn a_sort_is_charged_to_the_statement_budget_and_top_k_is_not() {
    let scratch = Scratch::new("budget");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    run(
        &mut setup,
        "CREATE TABLE w (id BIGINT PRIMARY KEY, body TEXT NOT NULL, rank BIGINT NOT NULL)",
    );
    for chunk in 0..20 {
        let values: Vec<String> = (0..500)
            .map(|i| {
                let id = chunk * 500 + i;
                format!("({id}, '{}', {})", "x".repeat(200), (id * 7919) % 10_007)
            })
            .collect();
        run(
            &mut setup,
            &format!("INSERT INTO w VALUES {}", values.join(", ")),
        );
    }
    // 10,000 rows of over 200 bytes: a full sort needs more than 2 MiB.
    let limits = Limits {
        max_result_bytes: 1 << 20,
        ..Limits::DEFAULT
    };
    let mut session = Session::with_limits(&db, limits);
    let error = session
        .execute("SELECT id FROM w ORDER BY rank", &[])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    // Top-k holds about 2k rows, whatever the table size.
    let top = ids(rows(
        &mut session,
        "SELECT id FROM w ORDER BY rank DESC LIMIT 5",
    ));
    let mut expected: Vec<(i64, i64)> = (0..10_000).map(|id| ((id * 7919) % 10_007, id)).collect();
    expected.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    assert_eq!(
        top,
        expected
            .iter()
            .take(5)
            .map(|(_, id)| *id)
            .collect::<Vec<_>>()
    );
}

#[test]
fn ordered_row_visits_stop_early_and_stay_in_order() {
    let scratch = Scratch::new("visit");
    let db = scratch.database();
    let mut session = Session::new(&db);
    let model = fixture(&mut session, 200);
    let expected = reference(
        &model,
        &[
            Key {
                column: 2,
                descending: true,
                nulls_first: false,
            },
            Key {
                column: 0,
                descending: false,
                nulls_first: true,
            },
        ],
        |_| true,
    );
    let mut statement = session
        .prepare("SELECT id FROM t ORDER BY b DESC, id")
        .unwrap();
    let mut seen = Vec::new();
    session
        .visit_prepared_ref(&mut statement, &[], 4096, |_, row| {
            if let ValueRef::Int64(id) = row[0] {
                seen.push(id);
            }
            if seen.len() == 25 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
    assert_eq!(seen, expected[..25]);
}

#[test]
fn top_k_over_a_scan_matches_the_full_sort_with_expressions_and_ties() {
    let scratch = Scratch::new("top-k-scan");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session, 3000);
    // Keys that are not bare columns, and keys with many ties that only input order breaks,
    // over enough rows that the top-k cuts its buffer many times.
    let orders = [
        "a % 3 DESC",
        "a % 3 ASC NULLS LAST",
        "-a NULLS FIRST",
        "c * -1.0 DESC NULLS LAST",
        "d, b DESC",
        "b NULLS FIRST, a % 4",
        "a + 1 DESC, c",
    ];
    let filters = ["", " WHERE id >= 400", " WHERE a > -3", " WHERE b = 'w7'"];
    for order in orders {
        for where_sql in filters {
            let base = format!("SELECT id, a, b FROM t{where_sql} ORDER BY {order}");
            let full = rows(&mut session, &base);
            for (limit, offset) in [(1, 0), (10, 0), (37, 0), (25, 40), (5, 2900)] {
                let sql = format!("{base} LIMIT {limit} OFFSET {offset}");
                let expected: Vec<_> = full.iter().skip(offset).take(limit).cloned().collect();
                assert_eq!(rows(&mut session, &sql), expected, "{sql}");
            }
        }
    }
}
