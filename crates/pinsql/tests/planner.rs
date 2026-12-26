// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statistics and the cost-based planner (Phase 14E to 14H): `ANALYZE`, plan choices that
//! follow the statistics, plan independence (every plan returns the same rows), and the
//! `EXPLAIN` output.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-planner-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn database(&self) -> RelationalDatabase {
        let start = WalStart {
            identity: WalIdentity {
                database_id: [8; 16],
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
            16_384,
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

/// Inserts `count` rows produced by `row` in transactions of 500.
fn fill(session: &mut Session<'_>, table: &str, count: i64, row: impl Fn(i64) -> String) {
    let mut id = 0;
    while id < count {
        run(session, "BEGIN");
        let end = (id + 500).min(count);
        for n in id..end {
            run(session, &format!("INSERT INTO {table} VALUES ({})", row(n)));
        }
        run(session, "COMMIT");
        id = end;
    }
}

#[test]
fn analyze_parses_runs_and_is_refused_inside_begin() {
    let scratch = Scratch::new("analyze");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, kind BIGINT NOT NULL, note TEXT)",
    );
    run(&mut session, "CREATE INDEX t_kind ON t (kind)");
    fill(&mut session, "t", 2_000, |n| {
        format!("{n}, {}, NULL", n % 4)
    });
    assert_eq!(run(&mut session, "ANALYZE t"), QueryResult::Ddl);
    assert_eq!(run(&mut session, "ANALYZE public.t;"), QueryResult::Ddl);
    assert_eq!(run(&mut session, "ANALYZE"), QueryResult::Ddl);

    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "t").unwrap();
    let stats = read.statistics(table.definition()).unwrap();
    assert_eq!(stats.rows(), 2_000);
    assert_eq!(stats.column(1).unwrap().distinct(), 4);
    assert_eq!(stats.column(2).unwrap().nulls(), 2_000);
    drop(table);
    drop(read);

    let error = session.execute("ANALYZE missing", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnknownTable);
    run(&mut session, "BEGIN");
    let error = session.execute("ANALYZE t", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Transaction);
    run(&mut session, "ROLLBACK");
    assert!(
        explain(&mut session, "SELECT id FROM t WHERE id = 1")
            .lines()
            .count()
            > 0
    );
}

#[test]
fn analyze_stops_when_cancelled() {
    let scratch = Scratch::new("cancel");
    let db = scratch.database();
    let mut session = Session::new(&db);
    run(
        &mut session,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, v BIGINT)",
    );
    fill(&mut session, "t", 5_000, |n| format!("{n}, {n}"));
    let token = pinsql::CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    token.cancel();
    let error = session.execute("ANALYZE t", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
}

/// `t(id, a, b, e, pad)`: 4,000 rows; `a` has 400 values (index `t_a`), `b` 4 (index `t_b`).
/// `u(id, tid, w)`: 1,000 rows referring to `t` (index `u_tid`). `v(id, label)`: 20 rows.
fn fixture(session: &mut Session<'_>) {
    for sql in [
        "CREATE TABLE t (id BIGINT PRIMARY KEY, a BIGINT NOT NULL, b BIGINT NOT NULL, \
         e BIGINT NOT NULL, pad TEXT NOT NULL)",
        "CREATE INDEX t_b ON t (b)",
        "CREATE INDEX t_a ON t (a)",
        "CREATE TABLE u (id BIGINT PRIMARY KEY, tid BIGINT NOT NULL, w BIGINT NOT NULL)",
        "CREATE INDEX u_tid ON u (tid)",
        "CREATE TABLE v (id BIGINT PRIMARY KEY, label TEXT NOT NULL)",
    ] {
        run(session, sql);
    }
    let mix = |n: i64| ((n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20) as i64;
    fill(session, "t", 4_000, |n| {
        let h = mix(n);
        format!(
            "{n}, {}, {}, {}, 'pad-{n}'",
            h % 400,
            (h >> 12) % 4,
            (h >> 24) % 20
        )
    });
    fill(session, "u", 1_000, |n| {
        let h = mix(n + 77);
        format!("{n}, {}, {}", h % 4_000, (h >> 16) % 10)
    });
    fill(session, "v", 20, |n| format!("{n}, 'label-{n}'"));
}

/// Rows of `sql` as a sorted list, for comparing plans whose row order may differ.
fn sorted_rows(session: &mut Session<'_>, sql: &str) -> Vec<Vec<Value>> {
    let mut rows = rows(session, sql);
    rows.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
    rows
}

#[test]
fn plans_follow_the_statistics() {
    let scratch = Scratch::new("choices");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let unselective = "SELECT SUM(e) FROM t WHERE a >= 10 AND a < 390";
    let pk_range = "SELECT SUM(e) FROM t WHERE b = 1 AND id < 40";
    let reordered = "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid WHERE t.a = 5";
    let hashed = "SELECT SUM(t.e) FROM t JOIN v ON v.id = t.e";
    // Without statistics: the fixed rules.
    assert!(explain(&mut session, unselective).contains("Index t_a"));
    assert!(explain(&mut session, pk_range).contains("Index t_b"));
    assert!(explain(&mut session, reordered).starts_with("Project"));
    let before: Vec<_> = [unselective, pk_range, reordered, hashed]
        .iter()
        .map(|sql| rows(&mut session, sql))
        .collect();

    run(&mut session, "ANALYZE");
    // A range over most of the index reads every row twice: the full scan is cheaper.
    assert!(
        explain(&mut session, unselective).contains("Scan public.t FullScan"),
        "{}",
        explain(&mut session, unselective)
    );
    // Forty rows by primary key beat a thousand index entries.
    let plan = explain(&mut session, pk_range);
    assert!(plan.contains("Scan public.t Range"), "{plan}");
    // The selective table goes first, through its index; `u` is probed per row.
    let plan = explain(&mut session, reordered);
    let t = plan.find("Scan public.t").unwrap();
    let u = plan.find("Scan public.u").unwrap();
    assert!(t < u, "{plan}");
    assert!(plan.contains("Index t_a"), "{plan}");
    // Probing `v` by primary key for every row of `t` costs more than hashing its 20 rows.
    let plan = explain(&mut session, hashed);
    assert!(plan.contains("Join hash"), "{plan}");
    let after: Vec<_> = [unselective, pk_range, reordered, hashed]
        .iter()
        .map(|sql| rows(&mut session, sql))
        .collect();
    assert_eq!(before, after);
}

#[test]
fn every_alternative_returns_the_same_rows() {
    let scratch = Scratch::new("alternatives");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    run(&mut session, "ANALYZE");
    let queries = [
        "SELECT id, e FROM t WHERE b = 2 AND a < 50",
        "SELECT id FROM t WHERE a = 7 ORDER BY id LIMIT 3",
        "SELECT a, COUNT(*), SUM(e) FROM t WHERE b <> 1 GROUP BY a",
        "SELECT DISTINCT b FROM t WHERE e < 3",
        "SELECT t.id, u.id FROM u JOIN t ON t.id = u.tid WHERE u.w = 3",
        "SELECT t.id, v.label FROM t JOIN v ON v.id = t.e JOIN u ON u.tid = t.id \
         WHERE t.b = 0",
        "SELECT v.id, COUNT(u.id) FROM v JOIN t ON t.e = v.id JOIN u ON u.tid = t.id \
         GROUP BY v.id",
        "SELECT t.id, u.id FROM t CROSS JOIN u WHERE u.id < 3 AND t.id < 3",
        "SELECT v.id, t.id FROM v LEFT JOIN t ON t.e = v.id AND t.a = 1",
    ];
    for sql in queries {
        let mut statement = session.prepare(sql).unwrap();
        let alternatives = {
            let mut read = db.begin_read().unwrap();
            statement.plan_alternatives(&mut read).unwrap()
        };
        assert!(!alternatives.is_empty());
        let expected = {
            let QueryResult::Select { rows, .. } =
                session.execute_prepared(&mut statement, &[]).unwrap()
            else {
                panic!("{sql}");
            };
            let mut rows = rows.into_vecs();
            rows.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
            rows
        };
        for alternative in alternatives {
            let mut forced = session.prepare(sql).unwrap();
            forced.use_plan_root(alternative.root);
            let QueryResult::Select { rows, .. } =
                session.execute_prepared(&mut forced, &[]).unwrap()
            else {
                panic!("{sql}");
            };
            let mut rows = rows.into_vecs();
            rows.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
            assert_eq!(rows, expected, "{sql}: plan {}", alternative.label);
        }
    }
}

#[test]
fn reordered_joins_keep_columns_and_order_by() {
    let scratch = Scratch::new("reorder");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let sql = "SELECT u.id, t.pad, t.a, u.w FROM u JOIN t ON t.id = u.tid \
               WHERE t.a < 20 ORDER BY t.a DESC, u.id LIMIT 30";
    let before = rows(&mut session, sql);
    let star = "SELECT * FROM u JOIN t ON t.id = u.tid JOIN v ON v.id = t.e WHERE t.a = 3";
    let star_before = sorted_rows(&mut session, star);
    run(&mut session, "ANALYZE");
    assert_eq!(rows(&mut session, sql), before);
    assert_eq!(sorted_rows(&mut session, star), star_before);
    let QueryResult::Select { columns, .. } = run(&mut session, star) else {
        panic!("select");
    };
    let names: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        ["id", "tid", "w", "id", "a", "b", "e", "pad", "id", "label"]
    );
}

#[test]
fn left_joins_keep_their_order() {
    let scratch = Scratch::new("left");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    run(&mut session, "ANALYZE");
    let plan = explain(
        &mut session,
        "SELECT v.id, t.id FROM v LEFT JOIN t ON t.e = v.id WHERE v.id < 3",
    );
    let v = plan.find("Scan public.v").unwrap();
    let t = plan.find("Scan public.t").unwrap();
    assert!(v < t, "{plan}");
    assert!(plan.contains("LeftJoin"), "{plan}");
}

#[test]
fn many_table_joins_are_ordered_greedily() {
    let scratch = Scratch::new("greedy");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let sql = "SELECT COUNT(*), SUM(t1.e + t2.e) FROM u \
               JOIN t t1 ON t1.id = u.tid \
               JOIN v v1 ON v1.id = t1.e \
               JOIN t t2 ON t2.id = u.id \
               JOIN v v2 ON v2.id = t2.e \
               JOIN u u2 ON u2.id = u.id \
               WHERE v1.id < 5";
    let before = rows(&mut session, sql);
    run(&mut session, "ANALYZE");
    assert_eq!(rows(&mut session, sql), before);
}

#[test]
fn stale_statistics_change_plans_not_results() {
    let scratch = Scratch::new("stale");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    run(&mut session, "ANALYZE");
    for low in (0..390).step_by(30) {
        run(
            &mut session,
            &format!(
                "DELETE FROM t WHERE a >= {low} AND a < {}",
                (low + 30).min(390)
            ),
        );
    }
    run(&mut session, "BEGIN");
    for n in 0..400 {
        run(
            &mut session,
            &format!("INSERT INTO t VALUES ({}, 5, 1, 2, 'new')", 10_000 + n),
        );
    }
    run(&mut session, "COMMIT");
    let checks = [
        ("SELECT COUNT(*) FROM t WHERE a = 5", 400),
        ("SELECT COUNT(*) FROM t WHERE b = 1 AND a = 5", 400),
        (
            "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid WHERE t.a = 5",
            0,
        ),
    ];
    for (sql, expected) in checks {
        assert_eq!(
            rows(&mut session, sql),
            vec![vec![Value::Int64(expected)]],
            "{sql}"
        );
    }
    let prepared = session.prepare("SELECT COUNT(*) FROM t").unwrap();
    let alternatives = prepared
        .plan_alternatives(&mut db.begin_read().unwrap())
        .unwrap();
    assert!(alternatives.len() > 1);
}

#[test]
fn covering_reads_apply_under_joins_and_aggregates() {
    let scratch = Scratch::new("covering");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let joined = "SELECT u.id, t.id FROM u JOIN t ON t.a = u.w ORDER BY u.id, t.id";
    let grouped = "SELECT COUNT(*), SUM(t.id) FROM u JOIN t ON t.a = u.tid";
    let before = (rows(&mut session, joined), rows(&mut session, grouped));
    for analyzed in [false, true] {
        if analyzed {
            run(&mut session, "ANALYZE");
        }
        // The index on t(a) holds a and the primary key: everything read from t.
        for sql in [joined, grouped] {
            let plan = explain(&mut session, sql);
            let line = plan
                .lines()
                .find(|line| line.contains("Scan public.t"))
                .unwrap();
            // With statistics the planner may prefer another path; any read of t_a covers.
            assert!(
                (analyzed || line.contains("Index t_a"))
                    && (!line.contains("Index t_a") || line.ends_with("covering")),
                "analyzed {analyzed}: {plan}"
            );
        }
        assert_eq!(
            (rows(&mut session, joined), rows(&mut session, grouped)),
            before
        );
    }
}

#[test]
fn order_by_over_the_first_table_needs_no_sort_after_a_join() {
    let scratch = Scratch::new("join-order");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let sql = "SELECT u.id, t.pad FROM u JOIN t ON t.id = u.tid ORDER BY u.id LIMIT 7";
    let plan = explain(&mut session, sql);
    assert!(!plan.contains("Sort") && !plan.contains("TopK"), "{plan}");
    let expected: Vec<Vec<Value>> = {
        let all = rows(
            &mut session,
            "SELECT u.id, t.pad FROM u JOIN t ON t.id = u.tid",
        );
        let mut all = all;
        all.sort_by_key(|row| match row[0] {
            Value::Int64(id) => id,
            _ => 0,
        });
        all.truncate(7);
        all
    };
    assert_eq!(rows(&mut session, sql), expected);
    // A key over the second table still sorts.
    let plan = explain(
        &mut session,
        "SELECT u.id, t.pad FROM u JOIN t ON t.id = u.tid ORDER BY t.pad LIMIT 7",
    );
    assert!(plan.contains("TopK"), "{plan}");
}

#[test]
fn comparisons_flow_across_join_equalities() {
    let scratch = Scratch::new("transitive");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let sql = "SELECT u.id, t.e FROM u JOIN t ON t.id = u.tid WHERE u.tid = 1234";
    let plan = explain(&mut session, sql);
    assert!(plan.contains("PointLookup [id: 1234]"), "{plan}");
    let left = "SELECT u.id, t.e FROM u LEFT JOIN t ON t.id = u.tid WHERE u.tid = 1234";
    let plan = explain(&mut session, left);
    // A LEFT JOIN's right table gets nothing copied from the left side's WHERE.
    assert!(plan.contains("LeftJoin"), "{plan}");
    let model: Vec<Vec<Value>> = {
        let all = rows(
            &mut session,
            "SELECT u.id, t.e, u.tid FROM u JOIN t ON t.id = u.tid",
        );
        all.into_iter()
            .filter(|row| row[2] == Value::Int64(1234))
            .map(|row| row[..2].to_vec())
            .collect()
    };
    assert_eq!(sorted_rows(&mut session, sql), {
        let mut model = model;
        model.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
        model
    });
    for sql in [sql, left] {
        let before = sorted_rows(&mut session, sql);
        run(&mut session, "ANALYZE");
        assert_eq!(sorted_rows(&mut session, sql), before, "{sql}");
    }
}

#[test]
fn having_on_a_group_column_filters_rows_first() {
    let scratch = Scratch::new("having");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let sql = "SELECT b, COUNT(*), SUM(e) FROM t GROUP BY b HAVING b = 1 AND COUNT(*) > 10";
    let plan = explain(&mut session, sql);
    assert!(plan.contains("Index t_b [b: 1]"), "{plan}");
    // The aggregate's own condition stays above the aggregation.
    assert!(
        plan.lines()
            .any(|l| l.trim_start().starts_with("Filter") && l.contains("COUNT(*) > 10")),
        "{plan}"
    );
    let all = rows(&mut session, "SELECT b, COUNT(*), SUM(e) FROM t GROUP BY b");
    let expected: Vec<Vec<Value>> = all
        .into_iter()
        .filter(|row| row[0] == Value::Int64(1))
        .collect();
    assert_eq!(rows(&mut session, sql), expected);
    // A computed comparison stays in HAVING, where it cannot fail on rows WHERE would drop.
    let plan = explain(
        &mut session,
        "SELECT b, COUNT(*) FROM t WHERE b <> 0 GROUP BY b HAVING 6 / b > 2",
    );
    assert!(
        plan.lines()
            .any(|l| l.trim_start().starts_with("Filter") && l.contains("6 / b")),
        "{plan}"
    );
    assert_eq!(
        rows(
            &mut session,
            "SELECT b, COUNT(*) FROM t WHERE b <> 0 GROUP BY b HAVING 6 / b > 2 ORDER BY b"
        )
        .len(),
        2
    );
}

/// The figure after `name=` in `text`, such as `rows` in `(rows=12 cost=3.1us)`.
fn figure(text: &str, name: &str) -> Option<u64> {
    let start = text.find(&format!("{name}="))? + name.len() + 1;
    let digits: String = text[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// The `actual` part of a line of `EXPLAIN ANALYZE`.
fn actual(line: &str) -> &str {
    line.split("; actual")
        .nth(1)
        .unwrap_or_else(|| panic!("{line}"))
}

fn count(session: &mut Session<'_>, sql: &str) -> u64 {
    rows(session, sql).len() as u64
}

#[test]
fn explain_costs_shows_estimates_and_the_plans_not_chosen() {
    let scratch = Scratch::new("costs");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let join = "SELECT t.id, u.w FROM t JOIN u ON u.tid = t.id WHERE t.a = 7";
    let shape = |line: &str| {
        let (_, note) = line.rsplit_once("  (").unwrap_or_else(|| panic!("{line}"));
        assert!(note.starts_with("rows="), "{line}");
        assert!(note.contains(" cost=") && note.ends_with(')'), "{line}");
    };

    // Without statistics the estimates use defaults, and a line says so.
    let text = explain(&mut session, &format!("COSTS {join}"));
    let lines: Vec<&str> = text.lines().collect();
    let plain = explain(&mut session, join);
    assert_eq!(lines.len(), plain.lines().count() + 1, "{text}");
    for (line, plain) in lines.iter().zip(plain.lines()) {
        shape(line);
        assert!(line.starts_with(plain), "{line} / {plain}");
    }
    assert!(
        lines[lines.len() - 1].starts_with("Statistics: none for public.t, public.u"),
        "{text}"
    );
    // The index join's right side is estimated per left row.
    assert!(text.contains("per loop"), "{text}");

    run(&mut session, "ANALYZE");
    let text = explain(&mut session, &format!("COSTS {join}"));
    assert!(!text.contains("Statistics:"), "{text}");
    let rejected: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("Rejected: "))
        .collect();
    assert!(
        rejected.iter().any(|line| line.contains("join order u, t")),
        "{text}"
    );
    let plan_lines = text.lines().count() - rejected.len();
    assert_eq!(plan_lines, explain(&mut session, join).lines().count());
    for line in text.lines() {
        shape(line);
    }
    // A single-table read names the access paths it did not take.
    let text = explain(&mut session, "COSTS SELECT b, count(*) FROM t GROUP BY b");
    assert!(text.contains("Rejected: t Index t_b"), "{text}");
    // A write is explained too, and nothing is written.
    let text = explain(&mut session, "COSTS DELETE FROM t WHERE a = 3");
    assert!(text.starts_with("Delete public.t  (rows="), "{text}");
    assert_eq!(count(&mut session, "SELECT id FROM t"), 4_000);
}

#[test]
fn explain_analyze_reports_what_each_operator_did() {
    let scratch = Scratch::new("analyze-explain");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    run(&mut session, "ANALYZE");

    // The fused pipeline: rows per node, one time for the pipeline.
    let sql = "SELECT id FROM t WHERE a = 5 AND e >= 10";
    let expected = count(&mut session, sql);
    let text = explain(&mut session, &format!("ANALYZE {sql}"));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(figure(actual(lines[0]), "rows"), Some(expected), "{text}");
    assert!(figure(actual(lines[0]), "time").is_some(), "{text}");
    assert!(
        lines[1..lines.len() - 1]
            .iter()
            .all(|line| line.ends_with("time counted above)"))
    );
    let scan = lines[lines.len() - 2];
    assert_eq!(
        figure(actual(scan), "read"),
        Some(count(&mut session, "SELECT id FROM t WHERE a = 5")),
        "{text}"
    );
    assert_eq!(
        lines[lines.len() - 1].split(',').next(),
        Some(&*format!("Execution: {expected} rows"))
    );

    // Aggregation through the operator tree: a time and the memory held per operator.
    let text = explain(&mut session, "ANALYZE SELECT b, count(*) FROM t GROUP BY b");
    let aggregate = text
        .lines()
        .find(|line| line.contains("Aggregate"))
        .unwrap();
    assert_eq!(figure(actual(aggregate), "rows"), Some(4), "{text}");
    assert!(actual(aggregate).contains("time="), "{text}");
    let scan = text.lines().find(|line| line.contains("Scan")).unwrap();
    assert_eq!(figure(actual(scan), "read"), Some(4_000), "{text}");

    // An index join probes its right side once per left row; a top-k holds rows.
    let text = explain(
        &mut session,
        "ANALYZE SELECT t.id FROM t JOIN v ON v.id = t.e WHERE t.a = 9",
    );
    let left = count(&mut session, "SELECT id FROM t WHERE a = 9");
    if text.contains("index_nested_loop") {
        let right = text
            .lines()
            .find(|line| line.contains("Scan public.v"))
            .unwrap();
        assert_eq!(figure(actual(right), "loops"), Some(left), "{text}");
    }
    let text = explain(
        &mut session,
        "ANALYZE SELECT id FROM t ORDER BY e, id LIMIT 3",
    );
    let top = text.lines().find(|line| line.contains("TopK")).unwrap();
    assert!(actual(top).contains("memory="), "{text}");
    assert_eq!(figure(actual(top), "rows"), Some(3), "{text}");

    // It runs the statement, so it needs its parameters, and it sees the open transaction.
    let error = session
        .execute("EXPLAIN ANALYZE SELECT id FROM t WHERE a = $1", &[])
        .unwrap_err();
    assert!(error.to_string().contains("parameter"), "{error}");
    let text = rows(
        &mut session,
        "EXPLAIN ANALYZE SELECT id FROM v WHERE id >= 0",
    );
    assert!(format!("{text:?}").contains("Execution: 20 rows"));
    run(&mut session, "BEGIN");
    run(&mut session, "INSERT INTO v VALUES (100, 'new')");
    let text = explain(&mut session, "ANALYZE SELECT id FROM v WHERE id >= 0");
    assert!(text.contains("Execution: 21 rows"), "{text}");
    run(&mut session, "ROLLBACK");

    // A cancelled session stops it like any statement.
    let token = pinsql::CancelToken::new();
    session.set_cancel_token(Some(token.clone()));
    token.cancel();
    let error = session
        .execute("EXPLAIN ANALYZE SELECT id FROM t", &[])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Cancelled);
}

#[test]
fn explain_analyze_counts_the_rows_the_statement_returns() {
    let scratch = Scratch::new("analyze-counts");
    let db = scratch.database();
    let mut session = Session::new(&db);
    fixture(&mut session);
    let queries = [
        "SELECT id FROM t WHERE a = 5",
        "SELECT id FROM t WHERE a < 40 AND e = 3 LIMIT 7 OFFSET 2",
        "SELECT id FROM t WHERE id >= 100 AND id < 132",
        "SELECT b, count(*) FROM t GROUP BY b HAVING count(*) > 1",
        "SELECT DISTINCT e FROM t WHERE b = 2",
        "SELECT id FROM t ORDER BY e DESC, id LIMIT 11",
        "SELECT t.id, u.w FROM t JOIN u ON u.tid = t.id WHERE t.a < 30",
        "SELECT t.id, v.label FROM t LEFT JOIN v ON v.id = t.e WHERE t.b = 1",
        "SELECT t.id FROM t JOIN u ON u.tid = t.id JOIN v ON v.id = t.e WHERE u.w = 4",
        "SELECT u.w, count(*) FROM u JOIN t ON t.id = u.tid GROUP BY u.w",
    ];
    for analyzed in [false, true] {
        if analyzed {
            run(&mut session, "ANALYZE");
        }
        for sql in queries {
            let expected = count(&mut session, sql);
            let text = explain(&mut session, &format!("ANALYZE {sql}"));
            let last = text.lines().last().unwrap();
            assert!(
                last.starts_with(&format!("Execution: {expected} rows,")),
                "{sql}\n{text}"
            );
            let root = text.lines().next().unwrap();
            assert_eq!(
                figure(actual(root), "rows"),
                Some(expected),
                "{sql}\n{text}"
            );
            assert_eq!(
                text.lines().count(),
                explain(&mut session, sql).lines().count() + 1,
                "{sql}\n{text}"
            );
        }
    }
}
