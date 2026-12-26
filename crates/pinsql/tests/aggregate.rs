// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Aggregates, `GROUP BY`, `HAVING` and `DISTINCT` against a real database: NULL semantics,
//! empty inputs, overflow, both aggregation strategies against a reference model, memory
//! budgets and the binder's rules.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{DataType, RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::binder::SqlType;
use pinsql::{ErrorKind, Limits, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-agg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [4; 16],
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

fn error(session: &mut Session<'_>, sql: &str) -> pinsql::Error {
    match session.execute(sql, &[]) {
        Ok(result) => panic!("{sql} unexpectedly succeeded: {result:?}"),
        Err(error) => error,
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

fn int(value: i64) -> Value {
    Value::Int64(value)
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// `t(id, g INT, h TEXT, v BIGINT, x DOUBLE)` with NULLs in every non-key column.
fn small(session: &mut Session<'_>) {
    run(
        session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, g INT, h TEXT, v BIGINT, x DOUBLE)",
    );
    run(
        session,
        "INSERT INTO t VALUES (1, 1, 'a', 10, 1.5), (2, 1, 'b', NULL, NULL), \
         (3, 2, 'a', 4, 2.25), (4, NULL, NULL, 6, -1.0), (5, 2, 'c', 4, 0.25), \
         (6, NULL, 'a', NULL, NULL)",
    );
}

#[test]
fn aggregates_skip_nulls_and_null_forms_one_group() {
    let scratch = Scratch::new("nulls");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    assert_eq!(
        rows(
            &mut s,
            "SELECT COUNT(*), COUNT(v), COUNT(h), SUM(v), AVG(v), MIN(h), MAX(h), MIN(x), MAX(x) \
             FROM t"
        ),
        vec![vec![
            int(6),
            int(4),
            int(5),
            int(24),
            Value::Float64(6.0),
            text("a"),
            text("c"),
            Value::Float64(-1.0),
            Value::Float64(2.25),
        ]]
    );
    assert_eq!(
        rows(
            &mut s,
            "SELECT g, COUNT(*), SUM(v), MAX(id) FROM t GROUP BY g ORDER BY g"
        ),
        vec![
            vec![Value::Null, int(2), int(6), int(6)],
            vec![Value::Int32(1), int(2), int(10), int(2)],
            vec![Value::Int32(2), int(2), int(8), int(5)],
        ]
    );
    // A group whose values are all NULL sums to NULL but counts its rows.
    assert_eq!(
        rows(
            &mut s,
            "SELECT h, COUNT(*), COUNT(v), SUM(v), AVG(x) FROM t WHERE h = 'b' GROUP BY h"
        ),
        vec![vec![text("b"), int(1), int(0), Value::Null, Value::Null]]
    );
}

#[test]
fn empty_input_gives_one_row_without_group_by_and_none_with_it() {
    let scratch = Scratch::new("empty");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    assert_eq!(
        rows(
            &mut s,
            "SELECT COUNT(*), COUNT(v), SUM(v), AVG(v), MIN(h) FROM t WHERE id > 100"
        ),
        vec![vec![int(0), int(0), Value::Null, Value::Null, Value::Null]]
    );
    assert!(
        rows(
            &mut s,
            "SELECT g, COUNT(*) FROM t WHERE id > 100 GROUP BY g"
        )
        .is_empty()
    );
    // HAVING can reject the single group.
    assert!(rows(&mut s, "SELECT COUNT(*) FROM t HAVING COUNT(*) > 100").is_empty());
    assert_eq!(
        rows(&mut s, "SELECT COUNT(*) FROM t HAVING COUNT(*) > 1"),
        vec![vec![int(6)]]
    );
}

#[test]
fn distinct_aggregates_and_distinct_rows() {
    let scratch = Scratch::new("distinct");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    assert_eq!(
        rows(
            &mut s,
            "SELECT COUNT(DISTINCT h), COUNT(DISTINCT v), SUM(DISTINCT v), AVG(DISTINCT v) FROM t"
        ),
        vec![vec![int(3), int(3), int(20), Value::Float64(20.0 / 3.0)]]
    );
    // NULL equals NULL for DISTINCT; the first occurrence of each row is kept.
    assert_eq!(
        rows(&mut s, "SELECT DISTINCT g FROM t"),
        vec![
            vec![Value::Int32(1)],
            vec![Value::Int32(2)],
            vec![Value::Null]
        ]
    );
    assert_eq!(
        rows(&mut s, "SELECT DISTINCT h FROM t ORDER BY h DESC"),
        vec![
            vec![text("c")],
            vec![text("b")],
            vec![text("a")],
            vec![Value::Null]
        ]
    );
    assert_eq!(
        rows(
            &mut s,
            "SELECT DISTINCT g, h FROM t ORDER BY 1, 2 LIMIT 2 OFFSET 1"
        ),
        vec![
            vec![Value::Null, text("a")],
            vec![Value::Int32(1), text("a")],
        ]
    );
    // DISTINCT over aggregated rows.
    assert_eq!(
        rows(
            &mut s,
            "SELECT DISTINCT COUNT(*) FROM t GROUP BY g ORDER BY 1"
        ),
        vec![vec![int(2)]]
    );
    // -0.0 and 0.0 are one value, and every NaN is one value.
    run(&mut s, "CREATE TABLE f (id BIGINT PRIMARY KEY, x DOUBLE)");
    run(
        &mut s,
        "INSERT INTO f VALUES (1, 0.0), (2, -0.0), (3, 0.0 / 0.0), (4, 0.0 / 0.0), (5, 1.0)",
    );
    assert_eq!(
        rows(&mut s, "SELECT COUNT(DISTINCT x) FROM f"),
        vec![vec![int(3)]]
    );
    assert_eq!(rows(&mut s, "SELECT DISTINCT x FROM f").len(), 3);
}

#[test]
fn sums_are_exact_and_overflow_is_an_error() {
    let scratch = Scratch::new("overflow");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE n (id BIGINT PRIMARY KEY, big BIGINT, small TINYINT, u UBIGINT, r REAL)",
    );
    run(
        &mut s,
        "INSERT INTO n VALUES (1, 9223372036854775807, 127, 18446744073709551615, 0.5), \
         (2, 1, 127, 0, 0.25), (3, -2, -128, 0, NULL)",
    );
    // The running total passes i64::MAX and comes back: exact, so no error.
    assert_eq!(
        rows(&mut s, "SELECT SUM(big), SUM(small), SUM(u) FROM n"),
        vec![vec![
            int(9_223_372_036_854_775_806),
            int(126),
            Value::UInt64(u64::MAX)
        ]]
    );
    assert_eq!(
        error(&mut s, "SELECT SUM(big) FROM n WHERE id < 3").kind(),
        ErrorKind::NumericOverflow
    );
    assert_eq!(
        error(&mut s, "SELECT SUM(u) + 1 FROM n").kind(),
        ErrorKind::NumericOverflow
    );
    run(&mut s, "UPDATE n SET u = 1 WHERE id = 2");
    assert_eq!(
        error(&mut s, "SELECT SUM(u) FROM n").kind(),
        ErrorKind::NumericOverflow
    );
    // REAL sums and averages come back as DOUBLE.
    assert_eq!(
        rows(&mut s, "SELECT SUM(r), AVG(r), MIN(r) FROM n"),
        vec![vec![
            Value::Float64(0.75),
            Value::Float64(0.375),
            Value::Float32(0.25)
        ]]
    );
    // Average of integers is exact before the division.
    assert_eq!(
        rows(&mut s, "SELECT AVG(big) FROM n WHERE id <> 3"),
        vec![vec![Value::Float64(9_223_372_036_854_775_808.0 / 2.0)]]
    );
}

#[test]
fn min_and_max_follow_order_by_order_for_every_type() {
    let scratch = Scratch::new("extremes");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE m (id BIGINT PRIMARY KEY, b BOOLEAN, y BLOB, t TEXT)",
    );
    run(
        &mut s,
        "INSERT INTO m VALUES (1, TRUE, X'0102', 'b'), (2, FALSE, X'01', 'ab'), \
         (3, NULL, X'ff', 'B'), (4, TRUE, NULL, NULL)",
    );
    assert_eq!(
        rows(
            &mut s,
            "SELECT MIN(b), MAX(b), MIN(y), MAX(y), MIN(t), MAX(t) FROM m"
        ),
        vec![vec![
            Value::Boolean(false),
            Value::Boolean(true),
            Value::Blob(vec![1]),
            Value::Blob(vec![0xff]),
            text("B"),
            text("b"),
        ]]
    );
}

#[test]
fn result_columns_have_aggregate_types() {
    let scratch = Scratch::new("types");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    let statement = s
        .prepare("SELECT g, COUNT(*) AS n, SUM(v), AVG(v), MIN(h) FROM t GROUP BY g")
        .unwrap();
    let columns: Vec<(&str, SqlType, bool)> = statement
        .result_columns()
        .iter()
        .map(|column| (column.name.as_str(), column.ty, column.nullable))
        .collect();
    assert_eq!(
        columns,
        vec![
            ("g", SqlType::Known(DataType::Int32), true),
            ("n", SqlType::Known(DataType::Int64), false),
            ("", SqlType::Known(DataType::Int64), true),
            ("", SqlType::Known(DataType::Float64), true),
            ("", SqlType::Known(DataType::Text), true),
        ]
    );
}

#[test]
fn group_by_names_items_and_having_takes_parameters() {
    let scratch = Scratch::new("forms");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    let by_alias = rows(
        &mut s,
        "SELECT g * 10 AS k, COUNT(*) FROM t GROUP BY k ORDER BY k",
    );
    let by_number = rows(
        &mut s,
        "SELECT g * 10, COUNT(*) FROM t GROUP BY 1 ORDER BY 1",
    );
    let by_expr = rows(
        &mut s,
        "SELECT g * 10, COUNT(*) FROM t GROUP BY g * 10 ORDER BY g * 10",
    );
    assert_eq!(by_alias, by_number);
    assert_eq!(by_alias, by_expr);
    assert_eq!(by_alias.len(), 3);
    // A grouped expression may build on group columns and aggregates.
    assert_eq!(
        rows(
            &mut s,
            "SELECT g + 1, SUM(v) * 2 - COUNT(*) FROM t WHERE g IS NOT NULL GROUP BY g ORDER BY 1"
        ),
        vec![
            vec![Value::Int32(2), int(18)],
            vec![Value::Int32(3), int(14)],
        ]
    );
    // ORDER BY an aggregate that is not selected.
    assert_eq!(
        rows(
            &mut s,
            "SELECT h FROM t GROUP BY h ORDER BY COUNT(*) DESC, h LIMIT 1"
        ),
        vec![vec![text("a")]]
    );
    let QueryResult::Select { rows: found, .. } = s
        .execute(
            "SELECT g FROM t GROUP BY g HAVING SUM(v) >= ? ORDER BY g",
            &[int(8)],
        )
        .unwrap()
    else {
        panic!("rows");
    };
    assert_eq!(
        found.into_vecs(),
        vec![vec![Value::Int32(1)], vec![Value::Int32(2)]]
    );
}

#[test]
fn the_binder_rejects_ungrouped_and_misplaced_aggregates() {
    let scratch = Scratch::new("errors");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    for (sql, kind) in [
        ("SELECT g, v FROM t GROUP BY g", ErrorKind::Semantic),
        ("SELECT v, COUNT(*) FROM t", ErrorKind::Semantic),
        ("SELECT * FROM t GROUP BY g", ErrorKind::Semantic),
        ("SELECT g FROM t HAVING v > 1", ErrorKind::Semantic),
        ("SELECT g FROM t GROUP BY g ORDER BY v", ErrorKind::Semantic),
        (
            "SELECT COUNT(*) FROM t WHERE COUNT(*) > 1",
            ErrorKind::Semantic,
        ),
        ("SELECT g FROM t GROUP BY COUNT(*)", ErrorKind::Semantic),
        (
            "SELECT COUNT(*) AS n FROM t GROUP BY n",
            ErrorKind::Semantic,
        ),
        ("SELECT SUM(COUNT(*)) FROM t", ErrorKind::Semantic),
        ("SELECT SUM(*) FROM t", ErrorKind::Semantic),
        ("SELECT COUNT(g, h) FROM t", ErrorKind::Semantic),
        ("SELECT COUNT() FROM t", ErrorKind::Semantic),
        ("SELECT SUM(h) FROM t", ErrorKind::TypeMismatch),
        ("SELECT AVG(h) FROM t", ErrorKind::TypeMismatch),
        ("SELECT lower(h) FROM t", ErrorKind::Unsupported),
        ("SELECT g FROM t GROUP BY 3", ErrorKind::Semantic),
        ("SELECT * FROM t GROUP BY 1", ErrorKind::Semantic),
        ("SELECT DISTINCT g FROM t ORDER BY h", ErrorKind::Semantic),
        ("UPDATE t SET v = COUNT(*)", ErrorKind::Semantic),
        ("DELETE FROM t WHERE MAX(v) > 1", ErrorKind::Semantic),
        (
            "INSERT INTO t VALUES (9, 1, 'z', COUNT(*), 1.0)",
            ErrorKind::Semantic,
        ),
    ] {
        assert_eq!(error(&mut s, sql).kind(), kind, "{sql}");
    }
}

/// `w(id, g, h, v)` with an index on `(g, h, v)`, so a covering scan of it feeds ordered
/// aggregation, and the same rows in `u` with no index, which aggregates through a hash table.
fn twins(session: &mut Session<'_>, count: i64) -> Vec<(Option<i32>, Option<String>, i64)> {
    for table in ["w", "u"] {
        run(
            session,
            &format!(
                "CREATE TABLE {table} (id BIGINT PRIMARY KEY, g INT, h TEXT, v BIGINT NOT NULL)"
            ),
        );
    }
    run(session, "CREATE INDEX w_ghv ON w (g, h, v)");
    let mut model = Vec::new();
    let mut values = Vec::new();
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    for id in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let g = (!state.is_multiple_of(9)).then_some((state % 13) as i32);
        let h = (!state.is_multiple_of(7)).then(|| format!("h{}", (state >> 8) % 5));
        let v = ((state >> 16) % 100) as i64 - 50;
        values.push(format!(
            "({id}, {}, {}, {v})",
            g.map_or("NULL".to_owned(), |g| g.to_string()),
            h.as_ref().map_or("NULL".to_owned(), |h| format!("'{h}'"))
        ));
        model.push((g, h, v));
        if values.len() == 500 {
            for table in ["w", "u"] {
                run(
                    session,
                    &format!("INSERT INTO {table} VALUES {}", values.join(", ")),
                );
            }
            values.clear();
        }
    }
    if !values.is_empty() {
        for table in ["w", "u"] {
            run(
                session,
                &format!("INSERT INTO {table} VALUES {}", values.join(", ")),
            );
        }
    }
    model
}

/// Per group: COUNT(*), COUNT(h), SUM(v), MIN(v), MAX(h), the distinct h values.
type ModelGroup = (i64, i64, i64, i64, Option<String>, Vec<String>);

#[test]
fn ordered_and_hash_aggregation_agree_with_the_model() {
    let scratch = Scratch::new("strategies");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let model = twins(&mut s, 3000);
    let sql = |table: &str| {
        format!(
            "SELECT g, COUNT(*), COUNT(h), SUM(v), MIN(v), MAX(h), COUNT(DISTINCT h) FROM {table} \
             GROUP BY g"
        )
    };
    let ordered_plan = explain(&mut s, &sql("w"));
    assert!(ordered_plan.contains("OrderedAggregate"), "{ordered_plan}");
    assert!(ordered_plan.contains("covering"), "{ordered_plan}");
    let hash_plan = explain(&mut s, &sql("u"));
    assert!(hash_plan.contains("HashAggregate"), "{hash_plan}");
    let mut ordered = rows(&mut s, &sql("w"));
    let mut hashed = rows(&mut s, &sql("u"));
    // Ordered groups come out in index order; hash groups in first-seen order.
    let key = |row: &Vec<Value>| format!("{:?}", row[0]);
    ordered.sort_by_key(key);
    hashed.sort_by_key(key);
    assert_eq!(ordered, hashed);

    let mut expected: BTreeMap<Option<i32>, ModelGroup> = BTreeMap::new();
    for (g, h, v) in &model {
        let entry = expected
            .entry(*g)
            .or_insert((0, 0, 0, i64::MAX, None, Vec::new()));
        entry.0 += 1;
        if let Some(h) = h {
            entry.1 += 1;
            if entry.4.as_ref().is_none_or(|best| h > best) {
                entry.4 = Some(h.clone());
            }
            if !entry.5.contains(h) {
                entry.5.push(h.clone());
            }
        }
        entry.2 += v;
        entry.3 = entry.3.min(*v);
    }
    let mut model_rows: Vec<Vec<Value>> = expected
        .into_iter()
        .map(|(g, (count, count_h, sum, min, max_h, distinct))| {
            vec![
                g.map_or(Value::Null, Value::Int32),
                int(count),
                int(count_h),
                int(sum),
                int(min),
                max_h.map_or(Value::Null, Value::Text),
                int(distinct.len() as i64),
            ]
        })
        .collect();
    model_rows.sort_by_key(key);
    assert_eq!(hashed, model_rows);

    // Two group columns, both strategies, ordered output.
    let two = |table: &str| {
        format!("SELECT h, g, SUM(v) FROM {table} WHERE g > 3 GROUP BY h, g ORDER BY g, h")
    };
    assert!(explain(&mut s, &two("w")).contains("OrderedAggregate"));
    assert_eq!(rows(&mut s, &two("w")), rows(&mut s, &two("u")));
    // DISTINCT through the index and through a hash set.
    let distinct = |table: &str| format!("SELECT DISTINCT g, h FROM {table} ORDER BY 1, 2");
    assert_eq!(rows(&mut s, &distinct("w")), rows(&mut s, &distinct("u")));
}

#[test]
fn hash_state_is_charged_to_the_budget_and_ordered_groups_are_not_held() {
    let scratch = Scratch::new("budget");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    run(
        &mut setup,
        "CREATE TABLE k (id BIGINT PRIMARY KEY, g BIGINT NOT NULL, v BIGINT NOT NULL)",
    );
    run(&mut setup, "CREATE INDEX k_g ON k (g)");
    for chunk in 0..20 {
        let values: Vec<String> = (0..500)
            .map(|i| {
                let id = chunk * 500 + i;
                format!("({id}, {}, {})", (id * 7919) % 10_007, id % 3)
            })
            .collect();
        run(
            &mut setup,
            &format!("INSERT INTO k VALUES {}", values.join(", ")),
        );
    }
    let limits = Limits {
        max_result_bytes: 256 << 10,
        ..Limits::DEFAULT
    };
    let mut s = Session::with_limits(&db, limits);
    // About 10,000 groups: the hash table does not fit in 256 KiB.
    let hash = "SELECT v + g, COUNT(*) FROM k GROUP BY v + g ORDER BY 2 DESC LIMIT 1";
    assert!(explain(&mut s, hash).contains("HashAggregate"));
    assert_eq!(error(&mut s, hash).kind(), ErrorKind::LimitExceeded);
    // The same number of groups, read in group order, needs one group at a time.
    let ordered = "SELECT g, COUNT(*) FROM k GROUP BY g ORDER BY 2 DESC, 1 LIMIT 1";
    assert!(explain(&mut s, ordered).contains("OrderedAggregate"));
    assert_eq!(rows(&mut s, ordered).len(), 1);
    // DISTINCT holds every distinct row it has seen.
    assert_eq!(
        error(&mut s, "SELECT DISTINCT g, v FROM k LIMIT 20000").kind(),
        ErrorKind::LimitExceeded
    );
    assert_eq!(
        rows(&mut s, "SELECT DISTINCT v FROM k ORDER BY v"),
        vec![vec![int(0)], vec![int(1)], vec![int(2)]]
    );
}

#[test]
fn aggregate_row_visits_deliver_groups_and_stop_early() {
    let scratch = Scratch::new("visit");
    let db = scratch.database();
    let mut s = Session::new(&db);
    small(&mut s);
    let mut statement = s
        .prepare("SELECT h, COUNT(*) FROM t GROUP BY h ORDER BY h")
        .unwrap();
    let mut seen = Vec::new();
    let delivered = s
        .visit_prepared_ref(&mut statement, &[], 4096, |_, row| {
            seen.push((row[0].to_owned(), row[1].to_owned()));
            if seen.len() == 2 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
    assert_eq!(delivered, 2);
    assert_eq!(seen, vec![(Value::Null, int(1)), (text("a"), int(3))]);
    let _ = ValueRef::Null;
}

#[test]
fn min_and_max_values_are_charged_to_the_budget() {
    let scratch = Scratch::new("extreme");
    let db = scratch.database();
    let mut setup = Session::new(&db);
    run(
        &mut setup,
        "CREATE TABLE w (id BIGINT PRIMARY KEY, g BIGINT NOT NULL, body TEXT NOT NULL)",
    );
    // 200 groups of one 1,500-byte value each: 300 KB of kept values.
    for chunk in 0..10 {
        let values: Vec<String> = (0..20)
            .map(|i| {
                let id = chunk * 20 + i;
                format!("({id}, {id}, '{}')", "x".repeat(1_500))
            })
            .collect();
        run(
            &mut setup,
            &format!("INSERT INTO w VALUES {}", values.join(", ")),
        );
    }
    let limits = Limits {
        max_result_bytes: 64 << 10,
        ..Limits::DEFAULT
    };
    let mut s = Session::with_limits(&db, limits);
    for function in ["MIN", "MAX"] {
        let sql = format!("SELECT g, {function}(body) FROM w GROUP BY g");
        assert!(explain(&mut s, &sql).contains("HashAggregate"));
        let mut statement = s.prepare(&sql).unwrap();
        let visited = s.visit_prepared_ref(&mut statement, &[], 4 << 10, |_, _| {
            ControlFlow::Continue(())
        });
        assert_eq!(
            visited.unwrap_err().kind(),
            ErrorKind::LimitExceeded,
            "{function}"
        );
    }
    // One group's values fit, and replacing the kept value releases the old one.
    let mut statement = s
        .prepare("SELECT MAX(body), MIN(body) FROM w WHERE g < 20")
        .unwrap();
    let delivered = s
        .visit_prepared_ref(&mut statement, &[], 4 << 10, |_, _| {
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(delivered, 1);
}

#[test]
fn group_by_prefers_an_input_column_over_an_alias_of_the_same_name() {
    let scratch = Scratch::new("group-alias-column");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE g (id BIGINT PRIMARY KEY, v BIGINT)");
    run(
        &mut s,
        "INSERT INTO g VALUES (1, 1), (2, 11), (3, 2), (4, 12)",
    );
    // `v` is a column of `g`, so it groups by the column (four groups), as SQLite does, and
    // not by the select item `v % 10` (two groups).
    let grouped = rows(
        &mut s,
        "SELECT v % 10 AS v, COUNT(*) FROM g GROUP BY v ORDER BY 1, 2",
    );
    assert_eq!(grouped.len(), 4, "{grouped:?}");
    // An alias that is not a column still names its item.
    let by_alias = rows(
        &mut s,
        "SELECT v % 10 AS d, COUNT(*) FROM g GROUP BY d ORDER BY d",
    );
    assert_eq!(by_alias, [vec![int(1), int(2)], vec![int(2), int(2)]]);
}

#[test]
fn aggregates_that_differ_only_in_the_sign_of_zero_stay_apart() {
    let scratch = Scratch::new("signed-zero");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE z (id BIGINT PRIMARY KEY, v DOUBLE)");
    run(&mut s, "INSERT INTO z VALUES (1, 1.0), (2, 2.0)");
    // `v * -0.0` is -0.0 and `v * 0.0` is 0.0 for every row, so the two aggregates must not
    // share one accumulator.
    let row = rows(&mut s, "SELECT SUM(v), MAX(v * -0.0), MAX(v * 0.0) FROM z");
    assert_eq!(row.len(), 1);
    match (&row[0][1], &row[0][2]) {
        (Value::Float64(negative), Value::Float64(positive)) => {
            assert!(negative.is_sign_negative(), "{row:?}");
            assert!(positive.is_sign_positive(), "{row:?}");
        }
        other => panic!("{other:?}"),
    }
}
