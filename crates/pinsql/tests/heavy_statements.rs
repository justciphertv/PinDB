// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statements that once took far more stack, memory or time than their size warranted, or than
//! the statement's limits allowed.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::RelationalDatabase,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-heavy-{name}-{}", std::process::id()));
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
    session.execute(sql, &[]).unwrap_or_else(|error| {
        let start: String = sql.chars().take(200).collect();
        panic!("{start}: {error}")
    })
}

fn count(session: &mut Session<'_>, sql: &str) -> usize {
    match run(session, sql) {
        QueryResult::Select { rows, .. } => rows.into_vecs().len(),
        other => panic!("{sql}: expected rows, got {other:?}"),
    }
}

/// `leaf` joined into a balanced AND tree of `2^depth` copies.
fn balanced_and(leaf: &str, depth: u32) -> String {
    if depth == 0 {
        return leaf.into();
    }
    let half = balanced_and(leaf, depth - 1);
    format!("({half} AND {half})")
}

/// `conditions` joined into a balanced AND tree, which the parser's depth limit allows.
fn all_of(conditions: &[String]) -> String {
    match conditions {
        [one] => one.clone(),
        _ => {
            let (left, right) = conditions.split_at(conditions.len() / 2);
            format!("({} AND {})", all_of(left), all_of(right))
        }
    }
}

/// Runs `work` on a thread with a 256 KiB stack, as a small embedding program might.
fn on_small_stack<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(256 << 10)
            .spawn_scoped(scope, work)
            .unwrap()
            .join()
            .unwrap()
    })
}

#[test]
fn many_having_conditions_do_not_overflow_the_stack() {
    let scratch = Scratch::new("having");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY, g BIGINT)");
    run(&mut s, "INSERT INTO t VALUES (1, 1), (2, 1), (3, 2)");
    // 4,096 conditions: half move into WHERE, half stay in HAVING.
    let sql = format!(
        "SELECT g FROM t GROUP BY g HAVING {}",
        balanced_and("(g = 1 AND count(*) > 0)", 11)
    );
    let found = on_small_stack(|| {
        let mut s = Session::new(&db);
        count(&mut s, &sql)
    });
    assert_eq!(found, 1);
}

#[test]
fn many_conditions_over_analyzed_tables_do_not_overflow_the_stack() {
    let scratch = Scratch::new("where");
    let db = scratch.database();
    let mut s = Session::new(&db);
    for name in ["a", "b", "c", "d", "e", "f"] {
        run(
            &mut s,
            &format!("CREATE TABLE {name} (id BIGINT PRIMARY KEY)"),
        );
        run(&mut s, &format!("INSERT INTO {name} VALUES (1), (2)"));
    }
    run(&mut s, "ANALYZE");
    let sql = format!(
        "SELECT a.id FROM a JOIN b ON b.id = a.id JOIN c ON c.id = b.id JOIN d ON d.id = c.id \
         JOIN e ON e.id = d.id JOIN f ON f.id = e.id WHERE {}",
        balanced_and("(a.id >= 0 AND f.id < 10)", 11)
    );
    let found = on_small_stack(|| {
        let mut s = Session::new(&db);
        count(&mut s, &sql)
    });
    assert_eq!(found, 2);
}

#[test]
fn many_linked_comparisons_plan_quickly() {
    let scratch = Scratch::new("linked");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let columns: Vec<String> = (0..8).map(|i| format!("c{i} BIGINT")).collect();
    for name in ["a", "b", "c"] {
        run(
            &mut s,
            &format!(
                "CREATE TABLE {name} (id BIGINT PRIMARY KEY, {})",
                columns.join(", ")
            ),
        );
        run(
            &mut s,
            &format!("INSERT INTO {name} VALUES (1, 1, 1, 1, 1, 1, 1, 1, 1)"),
        );
    }
    // Every column of the three tables is linked, and each of 1,500 comparisons with a constant
    // could be copied to all 24 of them.
    let mut conditions = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            conditions.push(format!("a.c{i} = b.c{j}"));
            conditions.push(format!("b.c{i} = c.c{j}"));
        }
    }
    for i in 0..1_500 {
        conditions.push(format!("a.c{} < {}", i % 8, 1000 + i));
    }
    let sql = format!(
        "SELECT a.id FROM a JOIN b ON b.id = a.id JOIN c ON c.id = b.id WHERE {}",
        all_of(&conditions)
    );
    let started = std::time::Instant::now();
    assert_eq!(count(&mut s, &sql), 1);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(2), "{elapsed:?}");
}

/// `id` added to itself in a balanced tree of `2^depth` terms.
fn balanced_sum(depth: u32) -> String {
    if depth == 0 {
        return "id".into();
    }
    let half = balanced_sum(depth - 1);
    format!("({half} + {half})")
}

#[test]
fn repeated_order_by_and_group_by_numbers_are_bound_once() {
    let scratch = Scratch::new("repeated");
    let db = scratch.database();
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY)");
    run(&mut s, "INSERT INTO t VALUES (1), (2), (3)");
    // A 1,024-term item named 3,000 times. Copying it for each name took about 1 GB.
    let item = balanced_sum(10);
    let repeats = vec!["1"; 3_000].join(", ");
    for sql in [
        format!("SELECT {item} FROM t ORDER BY {repeats}"),
        format!("SELECT {item} FROM t GROUP BY {repeats} ORDER BY 1 DESC, 1"),
    ] {
        let started = std::time::Instant::now();
        assert_eq!(count(&mut s, &sql), 3);
        let elapsed = started.elapsed();
        assert!(
            elapsed < std::time::Duration::from_millis(500),
            "{elapsed:?}"
        );
    }
    let sql = format!("SELECT {item} FROM t GROUP BY {repeats} ORDER BY 1 DESC, 1");
    match run(&mut s, &sql) {
        QueryResult::Select { rows, .. } => {
            let first = rows.into_vecs().remove(0);
            assert_eq!(first, vec![pincore::relational::Value::Int64(3 * 1_024)]);
        }
        other => panic!("{other:?}"),
    }
}

fn fill(session: &mut Session<'_>, table: &str, from: i64, to: i64) {
    let ids: Vec<i64> = (from..to).collect();
    for chunk in ids.chunks(200) {
        let values: Vec<String> = chunk.iter().map(|id| format!("({id}, {id})")).collect();
        run(
            session,
            &format!("INSERT INTO {table} VALUES {}", values.join(", ")),
        );
    }
}

#[test]
fn a_join_analyzed_nearly_empty_does_not_pair_unlinked_tables() {
    let scratch = Scratch::new("tiny");
    let db = scratch.database();
    let mut s = Session::new(&db);
    for name in ["a", "b", "c"] {
        run(
            &mut s,
            &format!("CREATE TABLE {name} (id BIGINT PRIMARY KEY, x BIGINT)"),
        );
        fill(&mut s, name, 0, 1);
    }
    run(&mut s, "ANALYZE");
    for name in ["a", "b", "c"] {
        fill(&mut s, name, 1, 15_000);
    }
    // a and c are linked only through b. Pairing them first, as tables of one row, reads
    // 225 million pairs.
    let sql = "SELECT a.id FROM a JOIN b ON b.x = a.x JOIN c ON c.x = b.x";
    let started = std::time::Instant::now();
    assert_eq!(count(&mut s, sql), 15_000);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(2), "{elapsed:?}");
    let plan: Vec<String> = match run(&mut s, &format!("EXPLAIN {sql}")) {
        QueryResult::Select { rows, .. } => rows
            .into_vecs()
            .into_iter()
            .map(|row| format!("{:?}", row[0]))
            .collect(),
        other => panic!("{other:?}"),
    };
    let plan = plan.join("\n");
    assert!(!plan.contains("Nested loop"), "{plan}");
}

#[test]
fn a_greedy_join_order_does_not_pair_unlinked_tables() {
    let scratch = Scratch::new("greedy");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let names = ["a", "b", "c", "d", "e", "f"];
    for name in names {
        run(
            &mut s,
            &format!("CREATE TABLE {name} (id BIGINT PRIMARY KEY, x BIGINT)"),
        );
        fill(&mut s, name, 0, 1);
    }
    run(&mut s, "ANALYZE");
    for name in names {
        fill(&mut s, name, 1, 4_000);
    }
    // Six tables are ordered greedily. Each is linked only to its neighbours.
    let sql = "SELECT a.id FROM a JOIN b ON b.x = a.x JOIN c ON c.x = b.x JOIN d ON d.x = c.x \
               JOIN e ON e.x = d.x JOIN f ON f.x = e.x";
    let started = std::time::Instant::now();
    assert_eq!(count(&mut s, sql), 4_000);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(2), "{elapsed:?}");
}

/// The largest statements the default limits allow: a join of 64 tables, and a sum of 127
/// terms, the deepest expression.
fn deepest_statements(s: &mut Session<'_>) -> Vec<String> {
    run(
        s,
        "CREATE TABLE z (id BIGINT PRIMARY KEY, v BIGINT NOT NULL)",
    );
    run(s, "INSERT INTO z VALUES (1, 1)");
    let mut join = String::from("SELECT t0.id FROM z t0");
    for table in 1..64 {
        join.push_str(&format!(
            " JOIN z t{table} ON t{table}.id = t{}.id",
            table - 1
        ));
    }
    let sum = format!("SELECT {} FROM z", vec!["v"; 127].join(" + "));
    vec![join, sum]
}

/// The thread stack each build needs for the deepest statements: 1 MiB in a release build
/// (the stack of a thread the program starts may be smaller than the 2 MiB a Rust thread
/// gets), 4 MiB in a debug build, whose frames are several times larger.
#[test]
fn the_deepest_statements_fit_the_documented_stack() {
    let scratch = Scratch::new("deepest");
    let db = scratch.database();
    let mut s = Session::new(&db);
    let statements = deepest_statements(&mut s);
    let stack = if cfg!(debug_assertions) {
        4 << 20
    } else {
        1 << 20
    };
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(stack)
            .spawn_scoped(scope, || {
                let mut s = Session::new(&db);
                for sql in &statements {
                    assert_eq!(count(&mut s, sql), 1);
                }
            })
            .unwrap()
            .join()
            .unwrap();
    });
}
