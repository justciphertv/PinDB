// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Ordinary queries that once returned wrong rows or the wrong order without an error: a WHERE
//! condition dropped from a join, a join's ORDER BY taken from its first table, and DISTINCT
//! sorted by another column after ANALYZE.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-wrong-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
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

fn ints(session: &mut Session<'_>, sql: &str) -> Vec<Vec<i64>> {
    match run(session, sql) {
        QueryResult::Select { rows, .. } => rows
            .into_vecs()
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|value| match value {
                        Value::Int64(value) => value,
                        other => panic!("{sql}: {other:?}"),
                    })
                    .collect()
            })
            .collect(),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

fn explain(session: &mut Session<'_>, sql: &str) -> String {
    match run(session, &format!("EXPLAIN {sql}")) {
        QueryResult::Select { rows, .. } => rows
            .into_vecs()
            .into_iter()
            .map(|row| format!("{:?}", row[0]))
            .collect::<Vec<_>>()
            .join("\n"),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

/// `users(id, name)`, `tasks(id, owner, due)` and `notes(id, task, size)`: `tasks.due` and
/// `notes.size` are both the third column of their table. Tasks are inserted out of `due`
/// order.
fn fixture(session: &mut Session<'_>) {
    for sql in [
        "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT)",
        "CREATE TABLE tasks (id BIGINT PRIMARY KEY, owner BIGINT NOT NULL, due BIGINT NOT NULL)",
        "CREATE TABLE notes (id BIGINT PRIMARY KEY, task BIGINT NOT NULL, size BIGINT NOT NULL)",
        "INSERT INTO users VALUES (1, 'ann'), (2, 'bo')",
        "INSERT INTO tasks VALUES (1, 1, 300), (2, 1, 100), (3, 1, 200), (4, 2, 250)",
        "INSERT INTO notes VALUES (1, 1, 100), (2, 2, 200), (3, 3, 300)",
    ] {
        run(session, sql);
    }
}

/// Finding 33: a copied comparison made for one table was removed from another table whose
/// column sat at the same position, taking that table's own WHERE condition with it.
#[test]
fn a_where_condition_on_a_later_table_is_kept() {
    let scratch = Scratch::new("where");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    for analyze in [false, true] {
        if analyze {
            run(&mut session, "ANALYZE");
        }
        assert_eq!(
            ints(
                &mut session,
                "SELECT n.size FROM users u JOIN tasks t ON t.owner = u.id \
                 JOIN notes n ON n.size = t.due WHERE n.size > 150 ORDER BY n.size",
            ),
            vec![vec![200], vec![300]],
            "analyze {analyze}"
        );
        assert_eq!(
            ints(
                &mut session,
                "SELECT n.size FROM users u JOIN tasks t ON t.owner = u.id \
                 JOIN notes n ON n.size = t.due WHERE t.due < 250 ORDER BY n.size",
            ),
            vec![vec![100], vec![200]],
            "analyze {analyze}"
        );
    }
}

/// Finding 34: a first table read by key yields one row, which satisfies any order of its own
/// columns but not of a later table's.
#[test]
fn one_user_with_sorted_tasks() {
    let scratch = Scratch::new("order");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    for analyze in [false, true] {
        if analyze {
            run(&mut session, "ANALYZE");
        }
        assert_eq!(
            ints(
                &mut session,
                "SELECT t.due FROM users u JOIN tasks t ON t.owner = u.id \
                 WHERE u.id = 1 ORDER BY t.due",
            ),
            vec![vec![100], vec![200], vec![300]],
            "analyze {analyze}"
        );
        assert_eq!(
            ints(
                &mut session,
                "SELECT t.due FROM users u JOIN tasks t ON t.owner = u.id \
                 WHERE u.id = 1 ORDER BY t.due DESC LIMIT 2",
            ),
            vec![vec![300], vec![200]],
            "analyze {analyze}"
        );
        // The first table's own keys are still served by its path.
        assert_eq!(
            ints(
                &mut session,
                "SELECT u.id, t.id FROM users u JOIN tasks t ON t.owner = u.id ORDER BY u.id, t.id",
            ),
            vec![vec![1, 1], vec![1, 2], vec![1, 3], vec![2, 4]],
            "analyze {analyze}"
        );
    }
}

/// Finding 35: when the planner reorders the joined tables, DISTINCT's sort keys read the
/// projected row and must not be renumbered like input columns.
#[test]
fn distinct_sorted_after_analyze() {
    let scratch = Scratch::new("distinct");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE big (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, v BIGINT NOT NULL)",
    );
    run(
        &mut session,
        "CREATE TABLE small (k BIGINT PRIMARY KEY, label BIGINT NOT NULL, w BIGINT NOT NULL)",
    );
    run(&mut session, "CREATE INDEX big_k ON big (k)");
    let values: Vec<String> = (0..4000)
        .map(|id| format!("({id}, {}, {})", id % 400, 990 + id % 7))
        .collect();
    for chunk in values.chunks(200) {
        run(
            &mut session,
            &format!("INSERT INTO big VALUES {}", chunk.join(", ")),
        );
    }
    let values: Vec<String> = (0..400)
        .map(|k| format!("({k}, {}, {k})", k * 10))
        .collect();
    for chunk in values.chunks(200) {
        run(
            &mut session,
            &format!("INSERT INTO small VALUES {}", chunk.join(", ")),
        );
    }
    // A selective condition on the second table makes the planner read it first.
    let queries = [
        "SELECT DISTINCT b.v, s.label FROM big b JOIN small s ON s.k = b.k \
         WHERE s.label = 10 ORDER BY s.label, b.v LIMIT 5",
        "SELECT DISTINCT s.label, b.v FROM big b JOIN small s ON s.k = b.k \
         WHERE s.label <= 20 ORDER BY b.v DESC, s.label LIMIT 5",
    ];
    let before: Vec<_> = queries.iter().map(|sql| ints(&mut session, sql)).collect();
    assert_eq!(
        before[0],
        vec![
            vec![990, 10],
            vec![991, 10],
            vec![992, 10],
            vec![993, 10],
            vec![994, 10]
        ]
    );
    assert_eq!(
        before[1],
        vec![
            vec![0, 996],
            vec![10, 996],
            vec![20, 996],
            vec![0, 995],
            vec![10, 995]
        ]
    );
    run(&mut session, "ANALYZE");
    let plan = explain(&mut session, queries[0]);
    let small = plan.find("Scan public.small").unwrap();
    let big = plan.find("Scan public.big").unwrap();
    assert!(small < big, "the planner should read small first:\n{plan}");
    for (sql, expected) in queries.iter().zip(&before) {
        assert_eq!(&ints(&mut session, sql), expected, "{sql}");
    }
}

/// A guard such as `u.k > 0` keeps rows away from `10 / u.k` in a join, written in WHERE or in
/// ON and before or after the expression, before and after ANALYZE.
#[test]
fn a_guard_protects_a_division_in_a_join() {
    let scratch = Scratch::new("guard");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE u (id BIGINT PRIMARY KEY, k BIGINT NOT NULL)",
    );
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, uid BIGINT NOT NULL)",
    );
    run(
        &mut s,
        "INSERT INTO u VALUES (1, 0), (2, 5), (3, 2), (4, 0)",
    );
    run(
        &mut s,
        "INSERT INTO t VALUES (10, 1), (11, 2), (12, 3), (13, 4), (14, 2)",
    );
    let queries = [
        "SELECT t.id FROM t JOIN u ON u.id = t.uid WHERE u.k > 0 AND 10 / u.k > 1 ORDER BY t.id",
        "SELECT t.id FROM t JOIN u ON u.id = t.uid WHERE 10 / u.k > 1 AND u.k > 0 ORDER BY t.id",
        "SELECT t.id FROM t JOIN u ON u.id = t.uid AND u.k > 0 WHERE 10 / u.k > 1 ORDER BY t.id",
        "SELECT t.id FROM u JOIN t ON t.uid = u.id WHERE 10 / u.k > 1 AND u.k <> 0 ORDER BY t.id",
    ];
    for analyzed in [false, true] {
        if analyzed {
            run(&mut s, "ANALYZE");
        }
        for sql in queries {
            assert_eq!(
                ints(&mut s, sql),
                vec![vec![11], vec![12], vec![14]],
                "{sql}, analyzed: {analyzed}"
            );
        }
    }
}
