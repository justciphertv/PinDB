// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `WHERE` conjuncts that the executor checks without the general evaluator (a column against a
//! constant, `IS [NOT] NULL`) give the same rows and errors as the general evaluator. Wrapping a
//! conjunct in `NOT NOT (...)` keeps its meaning and sends it through the general path, so each
//! query is compared with its wrapped twin, on the fused scan, the operator tree, a join's right
//! side, borrowed visits and inside a transaction.

use std::ops::ControlFlow;
use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-filter-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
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

fn result(
    session: &mut Session<'_>,
    sql: &str,
    params: &[Value],
) -> Result<Vec<Vec<Value>>, ErrorKind> {
    match session.execute(sql, params) {
        Ok(QueryResult::Select { rows, .. }) => Ok(rows.into_vecs()),
        Ok(other) => panic!("{sql}: expected rows, got {other:?}"),
        Err(error) => Err(error.kind()),
    }
}

fn visit_ref(
    session: &mut Session<'_>,
    sql: &str,
    params: &[Value],
    max_row_bytes: usize,
) -> Result<Vec<Vec<Value>>, ErrorKind> {
    let mut statement = session.prepare(sql).map_err(|error| error.kind())?;
    let mut found = Vec::new();
    session
        .visit_prepared_ref(&mut statement, params, max_row_bytes, |_, row| {
            found.push(row.iter().map(|value| ValueRef::to_owned(*value)).collect());
            ControlFlow::Continue(())
        })
        .map_err(|error| error.kind())?;
    Ok(found)
}

fn fixture(session: &mut Session<'_>) {
    run(
        session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, small TINYINT, mid INT, big BIGINT, u UBIGINT, \
         name TEXT, data BLOB, ok BOOLEAN, x DOUBLE)",
    );
    run(
        session,
        "CREATE TABLE r (code BIGINT PRIMARY KEY, label TEXT NOT NULL)",
    );
    run(
        session,
        "INSERT INTO r VALUES (0, 'zero'), (1, 'one'), (2, 'two'), (3, 'three')",
    );
    let mut values = Vec::new();
    for id in 0..120i64 {
        let n = id * 37 % 101;
        let opt = |text: String| if id % 7 == 3 { "NULL".to_owned() } else { text };
        values.push(format!(
            "({id}, {}, {}, {}, {}, {}, {}, {}, {})",
            opt(format!("{}", n % 50 - 25)),
            opt(format!("{}", n * 1000 - 50_000)),
            opt(format!("{}", n * 10_000_000_000 - 500_000_000_000)),
            opt(format!("{}", n * 3)),
            opt(format!("'n{:03}'", n % 17)),
            opt(format!("X'{:02x}{:02x}'", n % 5, n % 3)),
            opt(if n % 2 == 0 {
                "TRUE".into()
            } else {
                "FALSE".into()
            }),
            opt(format!("{}.5", n % 9 - 4)),
        ));
    }
    run(
        session,
        &format!("INSERT INTO t VALUES {}", values.join(", ")),
    );
}

const CONJUNCTS: &[&str] = &[
    "small < 0",
    "small >= -3",
    "0 > small",
    "small = 7",
    "small <> 7",
    "mid <= 10000",
    "-1000 < mid",
    "big > 0",
    "big = 10000000000",
    "u >= 150",
    "u < 9",
    "150 <= u",
    "name = 'n003'",
    "name > 'n010'",
    "'n005' >= name",
    "name <> 'n000'",
    "data = X'0102'",
    "data < X'02'",
    "ok = TRUE",
    "x > 0.5",
    "small IS NULL",
    "name IS NOT NULL",
    "small = NULL",
    "id >= 100",
    "small < mid",
    "mid = big",
];

#[test]
fn fast_conjuncts_match_the_general_evaluator() {
    let scratch = Scratch::new("parity");
    let db = scratch.database();
    let mut s = Session::new(&db);
    fixture(&mut s);
    let mut checked = 0;
    for (index, first) in CONJUNCTS.iter().enumerate() {
        let second = CONJUNCTS[(index * 7 + 3) % CONJUNCTS.len()];
        for filter in [first.to_string(), format!("{first} AND {second}")] {
            let wrapped = filter
                .split(" AND ")
                .map(|conjunct| format!("NOT NOT ({conjunct})"))
                .collect::<Vec<_>>()
                .join(" AND ");
            for (shape, sql) in [
                ("fused", "SELECT id, name FROM t WHERE {} ORDER BY id"),
                (
                    "sorted",
                    "SELECT id, name FROM t WHERE {} ORDER BY name, id",
                ),
                (
                    "grouped",
                    "SELECT ok, COUNT(*) FROM t WHERE {} GROUP BY ok ORDER BY ok",
                ),
                (
                    "joined",
                    "SELECT r.code, t.id FROM r JOIN t ON t.id = r.code * 10 AND {} ORDER BY r.code",
                ),
            ] {
                let fast = sql.replace("{}", &filter);
                let general = sql.replace("{}", &wrapped);
                let expected = result(&mut s, &general, &[]);
                assert!(expected.is_ok(), "{shape}: {general}: {expected:?}");
                assert_eq!(result(&mut s, &fast, &[]), expected, "{shape}: {fast}");
                checked += 1;
            }
        }
    }
    assert!(checked > 100);
}

#[test]
fn parameters_widths_and_transactions_agree() {
    let scratch = Scratch::new("params");
    let db = scratch.database();
    let mut s = Session::new(&db);
    fixture(&mut s);
    let cases: &[(&str, &[Value])] = &[
        ("small < ?", &[Value::Int64(-2)]),
        ("? <= small", &[Value::Int8(3)]),
        ("mid > ?", &[Value::Int32(20_000)]),
        ("big <= ?", &[Value::Int64(0)]),
        ("u = ?", &[Value::UInt64(150)]),
        ("name >= ?", &[Value::Text("n008".into())]),
        ("data = ?", &[Value::Blob(vec![1, 2])]),
        ("small = ?", &[Value::Null]),
    ];
    for inside in [false, true] {
        if inside {
            run(&mut s, "BEGIN");
            run(&mut s, "UPDATE t SET name = 'n999' WHERE id < 40");
        }
        for (filter, params) in cases {
            let fast = format!("SELECT id FROM t WHERE {filter} ORDER BY id");
            let general = format!("SELECT id FROM t WHERE NOT NOT ({filter}) ORDER BY id");
            let expected = result(&mut s, &general, params);
            assert!(expected.is_ok(), "{general}: {expected:?}");
            assert_eq!(result(&mut s, &fast, params), expected, "{fast}");
            let fast_rows = visit_ref(&mut s, &fast, params, 4096);
            assert_eq!(
                fast_rows,
                visit_ref(&mut s, &general, params, 4096),
                "{fast}"
            );
        }
        if inside {
            run(&mut s, "ROLLBACK");
        }
    }
}

#[test]
fn oversized_values_fail_the_same_way() {
    let scratch = Scratch::new("limits");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE w (id BIGINT PRIMARY KEY, body TEXT)");
    run(
        &mut s,
        &format!("INSERT INTO w VALUES (1, '{}'), (2, NULL)", "z".repeat(64)),
    );
    // A borrowed visit with an 8-byte value limit reads a 64-byte value in WHERE: an error on
    // both paths, for a comparison and for IS NULL alike.
    for filter in ["body = 'a'", "body IS NULL", "body IS NOT NULL"] {
        let fast = format!("SELECT id FROM w WHERE {filter}");
        let general = format!("SELECT id FROM w WHERE NOT NOT ({filter})");
        let expected = visit_ref(&mut s, &general, &[], 8);
        assert_eq!(expected, Err(ErrorKind::LimitExceeded), "{general}");
        assert_eq!(visit_ref(&mut s, &fast, &[], 8), expected, "{fast}");
        assert_eq!(
            visit_ref(&mut s, &fast, &[], 4096),
            visit_ref(&mut s, &general, &[], 4096),
            "{fast}"
        );
    }
}
