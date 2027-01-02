// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! End-to-end execution against a real `RelationalDatabase`: CRUD, access-path differential
//! testing, transactions, prepared statements, and the update and limit edge cases.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{Column, DataType, RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session, plan::AccessPath, plan::PlanNode};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-exec-{name}-{}", std::process::id()));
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

fn run_with(session: &mut Session<'_>, sql: &str, params: &[Value]) -> QueryResult {
    session
        .execute(sql, params)
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn fail(session: &mut Session<'_>, sql: &str) -> pinsql::Error {
    match session.execute(sql, &[]) {
        Ok(result) => panic!("{sql} unexpectedly succeeded: {result:?}"),
        Err(error) => error,
    }
}

fn rows(result: QueryResult) -> Vec<Vec<Value>> {
    match result {
        QueryResult::Select { rows, .. } => rows.into_vecs(),
        other => panic!("expected rows, got {other:?}"),
    }
}

fn affected(result: QueryResult) -> u64 {
    match result {
        QueryResult::Affected(count) => count,
        other => panic!("expected an affected count, got {other:?}"),
    }
}

fn int(value: &Value) -> i64 {
    match value {
        Value::Int64(v) => *v,
        other => panic!("expected BIGINT, got {other:?}"),
    }
}

fn ids(result: QueryResult) -> Vec<i64> {
    rows(result).iter().map(|row| int(&row[0])).collect()
}

fn is_engine_duplicate(error: &pinsql::Error) -> bool {
    matches!(
        error.engine_error(),
        Some(pincore::relational::Error::DuplicateKey)
    )
}

fn accounts(session: &mut Session<'_>) {
    run(
        session,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT, score INT NOT NULL DEFAULT 0)",
    );
}

#[test]
fn crud_round_trip_with_affected_counts() {
    let scratch = Scratch::new("crud");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);

    assert_eq!(
        affected(run(
            &mut s,
            "INSERT INTO accounts (id, name, score) VALUES (1, 'ann', 10), (2, 'bob', 20), (3, NULL, 30)"
        )),
        3
    );
    let all = rows(run(&mut s, "SELECT id, name, score FROM accounts"));
    assert_eq!(
        all,
        vec![
            vec![Value::Int64(1), Value::Text("ann".into()), Value::Int32(10)],
            vec![Value::Int64(2), Value::Text("bob".into()), Value::Int32(20)],
            vec![Value::Int64(3), Value::Null, Value::Int32(30)],
        ]
    );

    assert_eq!(
        affected(run(
            &mut s,
            "UPDATE accounts SET score = score + 1 WHERE id >= 2"
        )),
        2
    );
    assert_eq!(
        rows(run(&mut s, "SELECT score FROM accounts WHERE id = 2")),
        vec![vec![Value::Int32(21)]]
    );

    assert_eq!(
        affected(run(&mut s, "DELETE FROM accounts WHERE name IS NULL")),
        1
    );
    assert_eq!(
        affected(run(&mut s, "DELETE FROM accounts WHERE id = 99")),
        0
    );
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![1, 2]);
}

#[test]
fn defaults_fill_omitted_columns_and_projection_names_columns() {
    let scratch = Scratch::new("defaults");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(&mut s, "INSERT INTO accounts (id) VALUES (7)");
    let result = run(&mut s, "SELECT id AS k, score * 2 FROM accounts");
    match result {
        QueryResult::Select { columns, rows } => {
            assert_eq!(columns[0].name, "k");
            assert_eq!(columns[1].name, "");
            assert_eq!(rows, vec![vec![Value::Int64(7), Value::Int32(0)]]);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn not_null_and_primary_key_are_enforced() {
    let scratch = Scratch::new("constraints");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(&mut s, "INSERT INTO accounts (id, score) VALUES (1, 5)");

    // A NULL literal for a NOT NULL column is refused by the binder.
    assert_eq!(
        fail(&mut s, "INSERT INTO accounts (id, score) VALUES (2, NULL)").kind(),
        ErrorKind::Semantic
    );
    // A NULL parameter is refused before execution.
    let error = s
        .execute(
            "INSERT INTO accounts (id, score) VALUES (?, 1)",
            &[Value::Null],
        )
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);
    // A NULL parameter for the primary key is refused too.
    let error = s
        .execute("UPDATE accounts SET id = ? WHERE id = 1", &[Value::Null])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);

    let duplicate = fail(&mut s, "INSERT INTO accounts (id, score) VALUES (1, 9)");
    assert!(is_engine_duplicate(&duplicate), "{duplicate}");
    assert_eq!(duplicate.kind(), ErrorKind::Engine);
}

/// Seeds `pairs (k1 BIGINT, k2 TEXT, v BIGINT, PRIMARY KEY (k1, k2))`.
fn seed_pairs(s: &mut Session<'_>) {
    run(
        s,
        "CREATE TABLE pairs (k1 BIGINT, k2 TEXT, v BIGINT, PRIMARY KEY (k1, k2))",
    );
    let texts = ["", "a", "aa", "ab", "b", "ba"];
    let mut values = Vec::new();
    for k1 in -3_i64..=4 {
        for (index, k2) in texts.iter().enumerate() {
            let v = if (k1 + index as i64) % 4 == 0 {
                "NULL".to_owned()
            } else {
                (k1 * 3 + index as i64).to_string()
            };
            values.push(format!("({k1}, '{k2}', {v})"));
        }
    }
    run(
        s,
        &format!("INSERT INTO pairs VALUES {}", values.join(", ")),
    );
}

#[test]
fn composite_key_queries_return_expected_rows() {
    let scratch = Scratch::new("composite");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed_pairs(&mut s);

    assert_eq!(
        rows(run(
            &mut s,
            "SELECT k2 FROM pairs WHERE k1 = 1 AND k2 > 'a'"
        )),
        vec![
            vec![Value::Text("aa".into())],
            vec![Value::Text("ab".into())],
            vec![Value::Text("b".into())],
            vec![Value::Text("ba".into())],
        ]
    );
    assert_eq!(
        rows(run(
            &mut s,
            "SELECT k2 FROM pairs WHERE k1 = 1 AND k2 = 'ab'"
        ))
        .len(),
        1
    );
    assert_eq!(
        rows(run(&mut s, "SELECT k1 FROM pairs WHERE k1 > 2")).len(),
        12
    );
}

/// Generates random predicates over the composite key and the nullable value column. Each
/// predicate is built as SQL text and a parameter list in matching order.
struct Generator {
    state: u64,
}

impl Generator {
    fn next(&mut self) -> u64 {
        // xorshift64: fixed seed, no dependency.
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len() as u64) as usize]
    }

    fn op(&mut self) -> &'static str {
        const OPS: [&str; 6] = ["=", "<>", "<", "<=", ">", ">="];
        OPS[self.below(OPS.len() as u64) as usize]
    }

    /// An integer operand: a literal, a parameter, or a NULL parameter.
    fn int_operand(&mut self, sql: &mut String, params: &mut Vec<Value>) {
        match self.below(10) {
            0 => {
                sql.push_str("NULL");
            }
            1 | 2 => {
                sql.push('?');
                let value = match self.below(4) {
                    0 => Value::Int32(self.below(10) as i32 - 4),
                    1 => Value::Null,
                    _ => Value::Int64(self.below(10) as i64 - 4),
                };
                params.push(value);
            }
            _ => sql.push_str(&(self.below(10) as i64 - 4).to_string()),
        }
    }

    fn text_operand(&mut self, sql: &mut String, params: &mut Vec<Value>) {
        if self.below(5) == 0 {
            sql.push('?');
            let value = if self.below(6) == 0 {
                Value::Null
            } else {
                Value::Text(self.pick(&["", "a", "aa", "ab", "b", "ba", "c"]).to_owned())
            };
            params.push(value);
        } else {
            sql.push('\'');
            sql.push_str(self.pick(&["", "a", "aa", "ab", "b", "ba", "c"]));
            sql.push('\'');
        }
    }

    fn predicate(&mut self, depth: u32, sql: &mut String, params: &mut Vec<Value>) {
        let choice = if depth == 0 {
            self.below(6)
        } else {
            self.below(11)
        };
        match choice {
            0 => {
                sql.push_str("k1 ");
                sql.push_str(self.op());
                sql.push(' ');
                self.int_operand(sql, params);
            }
            1 => {
                self.int_operand(sql, params);
                sql.push(' ');
                sql.push_str(self.op());
                sql.push_str(" k1");
            }
            2 => {
                sql.push_str("k2 ");
                sql.push_str(self.op());
                sql.push(' ');
                self.text_operand(sql, params);
            }
            3 => {
                sql.push_str("v ");
                sql.push_str(self.op());
                sql.push(' ');
                self.int_operand(sql, params);
            }
            4 => {
                let column = self.pick(&["k1", "v"]);
                sql.push_str(column);
                sql.push_str(if self.below(2) == 0 {
                    " IS NULL"
                } else {
                    " IS NOT NULL"
                });
            }
            5 => {
                // Equalities and a range on the key, in various shapes.
                sql.push_str("k1 = ");
                self.int_operand(sql, params);
                sql.push_str(" AND k2 ");
                sql.push_str(self.op());
                sql.push(' ');
                self.text_operand(sql, params);
            }
            6 => {
                sql.push('(');
                self.predicate(depth - 1, sql, params);
                sql.push_str(") AND (");
                self.predicate(depth - 1, sql, params);
                sql.push(')');
            }
            7 => {
                sql.push('(');
                self.predicate(depth - 1, sql, params);
                sql.push_str(") OR (");
                self.predicate(depth - 1, sql, params);
                sql.push(')');
            }
            8 => {
                sql.push_str("NOT (");
                self.predicate(depth - 1, sql, params);
                sql.push(')');
            }
            9 => {
                // Leading-prefix ranges and bounds on the second key column.
                sql.push_str("k1 >= ");
                self.int_operand(sql, params);
                sql.push_str(" AND k1 < ");
                self.int_operand(sql, params);
                sql.push_str(" AND k2 ");
                sql.push_str(self.op());
                sql.push(' ');
                self.text_operand(sql, params);
            }
            _ => {
                sql.push_str("(k1 = ");
                self.int_operand(sql, params);
                sql.push_str(") AND (k2 = ");
                self.text_operand(sql, params);
                sql.push_str(") AND v IS NOT NULL");
            }
        }
    }
}

/// The access path of a planned `SELECT`, by kind.
fn access_kind(root: &PlanNode) -> &'static str {
    match root {
        PlanNode::Project { input, .. } | PlanNode::Limit { input, .. } => access_kind(input),
        PlanNode::Filter { input, .. } => access_kind(input),
        PlanNode::Scan { access, .. } => match &**access {
            AccessPath::PointLookup { .. } => "point",
            AccessPath::PrefixRange { .. } => "prefix",
            AccessPath::Range { .. } => "range",
            AccessPath::FullScan => "full",
            AccessPath::Index { .. } => "index",
            _ => "other",
        },
        _ => "none",
    }
}

#[test]
fn every_access_path_returns_the_same_rows_as_a_full_scan() {
    let scratch = Scratch::new("differential");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed_pairs(&mut s);

    let mut generator = Generator {
        state: 0x9E37_79B9_7F4A_7C15,
    };
    let mut kinds = std::collections::BTreeSet::new();
    let mut nonempty = 0;
    let queries = 3_000;
    for _ in 0..queries {
        let mut predicate = String::new();
        let mut params = Vec::new();
        generator.predicate(3, &mut predicate, &mut params);

        let planned = format!("SELECT k1, k2, v FROM pairs WHERE {predicate}");
        // `OR FALSE` is a top-level OR, so the planner cannot use any key conjunct: this query
        // is always a full scan with the predicate as its residual filter.
        let full = format!("SELECT k1, k2, v FROM pairs WHERE ({predicate}) OR FALSE");

        let mut prepared = s
            .prepare(&planned)
            .unwrap_or_else(|e| panic!("{planned}: {e}"));
        kinds.insert(access_kind(&prepared.plan().root));

        let via_path = rows(run_with(&mut s, &planned, &params));
        let via_scan = rows(run_with(&mut s, &full, &params));
        assert_eq!(via_path, via_scan, "{planned} with {params:?}");

        // The prepared path must agree with the unprepared path on the same parameters.
        let via_prepared = rows(s.execute_prepared(&mut prepared, &params).unwrap());
        assert_eq!(via_prepared, via_path, "prepared {planned}");
        if !via_path.is_empty() {
            nonempty += 1;
        }
    }

    for kind in ["point", "prefix", "range", "full"] {
        assert!(
            kinds.contains(kind),
            "generator never produced a {kind} access path"
        );
    }
    assert!(
        nonempty > queries / 4,
        "too few non-empty results: {nonempty}"
    );
}

#[test]
fn autocommit_statements_are_visible_to_other_sessions_immediately() {
    let scratch = Scratch::new("autocommit");
    let db = database(&scratch);
    let mut a = Session::new(&db);
    let mut b = Session::new(&db);
    accounts(&mut a);
    run(&mut a, "INSERT INTO accounts (id) VALUES (1)");
    assert_eq!(ids(run(&mut b, "SELECT id FROM accounts")), vec![1]);
    assert!(!a.in_transaction());
}

#[test]
fn begin_commit_publishes_and_rollback_discards() {
    let scratch = Scratch::new("begin-commit");
    let db = database(&scratch);
    let mut a = Session::new(&db);
    let mut b = Session::new(&db);
    accounts(&mut a);

    run(&mut a, "BEGIN");
    assert!(a.in_transaction());
    run(&mut a, "INSERT INTO accounts (id) VALUES (1)");
    assert_eq!(
        ids(run(&mut a, "SELECT id FROM accounts")),
        vec![1],
        "own writes"
    );
    assert!(
        ids(run(&mut b, "SELECT id FROM accounts")).is_empty(),
        "uncommitted"
    );
    run(&mut a, "COMMIT");
    assert!(!a.in_transaction());
    assert_eq!(ids(run(&mut b, "SELECT id FROM accounts")), vec![1]);

    run(&mut a, "BEGIN");
    run(&mut a, "INSERT INTO accounts (id) VALUES (2)");
    run(&mut a, "ROLLBACK");
    assert_eq!(ids(run(&mut b, "SELECT id FROM accounts")), vec![1]);
}

#[test]
fn a_transaction_does_not_see_commits_made_after_it_began() {
    let scratch = Scratch::new("snapshot");
    let db = database(&scratch);
    let mut a = Session::new(&db);
    let mut b = Session::new(&db);
    accounts(&mut a);
    run(&mut a, "INSERT INTO accounts (id) VALUES (1)");

    run(&mut a, "BEGIN");
    assert_eq!(ids(run(&mut a, "SELECT id FROM accounts")), vec![1]);
    run(&mut b, "INSERT INTO accounts (id) VALUES (2)");
    assert_eq!(
        ids(run(&mut a, "SELECT id FROM accounts")),
        vec![1],
        "snapshot taken at BEGIN"
    );
    run(&mut a, "COMMIT");
    assert_eq!(ids(run(&mut a, "SELECT id FROM accounts")), vec![1, 2]);
}

#[test]
fn a_failing_statement_inside_a_transaction_undoes_only_itself() {
    let scratch = Scratch::new("stmt-atomic");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);

    run(&mut s, "BEGIN");
    run(&mut s, "INSERT INTO accounts (id) VALUES (1)");
    let duplicate = fail(&mut s, "INSERT INTO accounts (id) VALUES (1)");
    assert!(is_engine_duplicate(&duplicate));
    assert!(s.in_transaction(), "the transaction stays usable");
    run(&mut s, "COMMIT");

    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![1]);
}

#[test]
fn a_multi_row_insert_that_fails_midway_leaves_no_rows() {
    let scratch = Scratch::new("multi-row");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(&mut s, "INSERT INTO accounts (id) VALUES (3)");

    // Inside a transaction: rows 1 and 2 are written before row 3 collides.
    run(&mut s, "BEGIN");
    let error = fail(
        &mut s,
        "INSERT INTO accounts (id) VALUES (1), (2), (3), (4)",
    );
    assert!(is_engine_duplicate(&error));
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![3]);
    run(&mut s, "COMMIT");
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![3]);

    // In autocommit the whole statement is one transaction.
    let error = fail(&mut s, "INSERT INTO accounts (id) VALUES (5), (6), (3)");
    assert!(is_engine_duplicate(&error));
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![3]);
}

#[test]
fn write_write_conflict_between_sessions_fails_one_commit() {
    let scratch = Scratch::new("conflict");
    let db = database(&scratch);
    let mut a = Session::new(&db);
    let mut b = Session::new(&db);
    accounts(&mut a);
    run(&mut a, "INSERT INTO accounts (id, score) VALUES (1, 0)");

    run(&mut a, "BEGIN");
    run(&mut b, "BEGIN");
    run(&mut a, "UPDATE accounts SET score = 1 WHERE id = 1");
    run(&mut b, "UPDATE accounts SET score = 2 WHERE id = 1");
    run(&mut a, "COMMIT");
    let error = b.execute("COMMIT", &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Engine, "{error}");
    assert!(!b.in_transaction(), "a failed commit ends the transaction");

    assert_eq!(
        rows(run(&mut a, "SELECT score FROM accounts WHERE id = 1")),
        vec![vec![Value::Int32(1)]]
    );
}

#[test]
fn ddl_inside_a_transaction_is_invisible_until_commit_and_rollback_undoes_it() {
    let scratch = Scratch::new("ddl");
    let db = database(&scratch);
    let mut a = Session::new(&db);
    let mut b = Session::new(&db);

    run(&mut a, "BEGIN");
    run(&mut a, "CREATE TABLE t2 (id BIGINT PRIMARY KEY)");
    run(&mut a, "INSERT INTO t2 (id) VALUES (1)");
    assert_eq!(
        b.execute("SELECT id FROM t2", &[]).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    run(&mut a, "ROLLBACK");
    assert_eq!(
        b.execute("SELECT id FROM t2", &[]).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );

    run(&mut a, "BEGIN");
    run(&mut a, "CREATE TABLE t2 (id BIGINT PRIMARY KEY)");
    run(&mut a, "COMMIT");
    assert!(ids(run(&mut b, "SELECT id FROM t2")).is_empty());

    run(&mut a, "BEGIN");
    run(&mut a, "DROP TABLE t2");
    assert_eq!(
        a.execute("SELECT id FROM t2", &[]).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    run(&mut a, "ROLLBACK");
    assert!(ids(run(&mut b, "SELECT id FROM t2")).is_empty());
}

#[test]
fn create_and_drop_if_exists_do_nothing_when_the_table_state_already_matches() {
    let scratch = Scratch::new("if-exists");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE IF NOT EXISTS t (id BIGINT PRIMARY KEY)",
    );
    run(
        &mut s,
        "CREATE TABLE IF NOT EXISTS t (id BIGINT PRIMARY KEY)",
    );
    run(&mut s, "DROP TABLE IF EXISTS missing");
    let error = fail(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY)");
    assert_eq!(error.kind(), ErrorKind::Semantic);
}

#[test]
fn transaction_control_state_errors() {
    let scratch = Scratch::new("tx-state");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    assert_eq!(
        s.execute("COMMIT", &[]).unwrap_err().kind(),
        ErrorKind::Transaction
    );
    assert_eq!(
        s.execute("ROLLBACK", &[]).unwrap_err().kind(),
        ErrorKind::Transaction
    );

    run(&mut s, "BEGIN");
    assert_eq!(
        s.execute("BEGIN", &[]).unwrap_err().kind(),
        ErrorKind::Transaction
    );
    assert!(
        s.in_transaction(),
        "a rejected BEGIN leaves the transaction open"
    );
    run(&mut s, "ROLLBACK");
    assert!(!s.in_transaction());
}

#[test]
fn savepoint_family_is_parsed_and_bound_but_not_executable() {
    let scratch = Scratch::new("savepoint");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);

    for sql in [
        "SAVEPOINT s1",
        "RELEASE SAVEPOINT s1",
        "ROLLBACK TO SAVEPOINT s1",
    ] {
        assert_eq!(
            s.execute(sql, &[]).unwrap_err().kind(),
            ErrorKind::Unsupported,
            "{sql}"
        );
    }
    run(&mut s, "BEGIN");
    assert_eq!(
        s.execute("SAVEPOINT s1", &[]).unwrap_err().kind(),
        ErrorKind::Unsupported
    );
    assert!(s.in_transaction(), "the transaction is unaffected");
    run(&mut s, "COMMIT");
}

#[test]
fn prepared_statements_are_reused_across_parameter_values() {
    let scratch = Scratch::new("prepared-reuse");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    for id in 0..50 {
        run(
            &mut s,
            &format!("INSERT INTO accounts (id, score) VALUES ({id}, {id})"),
        );
    }

    let mut lookup = s
        .prepare("SELECT id, score FROM accounts WHERE id = ?")
        .unwrap();
    for id in 0..60_i64 {
        let result = s
            .execute_prepared(&mut lookup, &[Value::Int64(id)])
            .unwrap();
        let found = rows(result);
        if id < 50 {
            assert_eq!(found, vec![vec![Value::Int64(id), Value::Int32(id as i32)]]);
        } else {
            assert!(found.is_empty());
        }
    }

    let mut range = s
        .prepare("SELECT id FROM accounts WHERE id >= ? AND id < ? LIMIT ? OFFSET ?")
        .unwrap();
    let got = rows(
        s.execute_prepared(
            &mut range,
            &[
                Value::Int64(10),
                Value::Int64(20),
                Value::UInt64(3),
                Value::UInt64(2),
            ],
        )
        .unwrap(),
    );
    assert_eq!(got.len(), 3);
    assert_eq!(int(&got[0][0]), 12);
}

#[test]
fn integer_parameters_of_another_width_convert_and_bad_values_are_refused() {
    let scratch = Scratch::new("param-widths");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(&mut s, "INSERT INTO accounts (id) VALUES (5)");

    let found = rows(
        s.execute("SELECT id FROM accounts WHERE id = ?", &[Value::Int32(5)])
            .unwrap(),
    );
    assert_eq!(found, vec![vec![Value::Int64(5)]]);

    let error = s
        .execute(
            "SELECT id FROM accounts WHERE id = ?",
            &[Value::Text("5".into())],
        )
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);

    let error = s
        .execute("SELECT id FROM accounts WHERE id = ?", &[])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);
}

#[test]
fn prepared_statement_detects_a_dropped_table() {
    let scratch = Scratch::new("prep-unknown");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    let mut stmt = s
        .prepare("SELECT id, score FROM accounts WHERE id = ?")
        .unwrap();
    run(&mut s, "DROP TABLE accounts");
    let error = s
        .execute_prepared(&mut stmt, &[Value::Int64(1)])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnknownTable);

    accounts(&mut s);
    run(&mut s, "INSERT INTO accounts (id, score) VALUES (1, 4)");
    assert_eq!(
        s.execute_prepared(&mut stmt, &[Value::Int64(1)])
            .unwrap_err()
            .kind(),
        ErrorKind::SchemaChanged
    );
    let mut fresh = s
        .prepare("SELECT id, score FROM accounts WHERE id = ?")
        .unwrap();
    assert_eq!(
        rows(s.execute_prepared(&mut fresh, &[Value::Int64(1)]).unwrap()),
        vec![vec![Value::Int64(1), Value::Int32(4)]]
    );
}

#[test]
fn prepared_statement_detects_a_changed_result_shape_outside_and_inside_a_transaction() {
    let scratch = Scratch::new("prep-changed");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    let mut star = s.prepare("SELECT * FROM accounts WHERE id = ?").unwrap();

    // A committed ADD COLUMN made by another writer, through pincore directly.
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("extra", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();
    let error = s
        .execute_prepared(&mut star, &[Value::Int64(1)])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::SchemaChanged, "{error}");

    // Inside a transaction: the same statement, after DROP and a different CREATE.
    let mut again = s.prepare("SELECT * FROM accounts WHERE id = ?").unwrap();
    run(&mut s, "BEGIN");
    run(&mut s, "DROP TABLE accounts");
    run(
        &mut s,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, other TEXT)",
    );
    let error = s
        .execute_prepared(&mut again, &[Value::Int64(1)])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::SchemaChanged);
    run(&mut s, "ROLLBACK");
    assert!(s.execute_prepared(&mut again, &[Value::Int64(1)]).is_ok());
}

#[test]
fn update_that_moves_primary_keys_and_refuses_collisions() {
    let scratch = Scratch::new("pk-move");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(
        &mut s,
        "INSERT INTO accounts (id, name) VALUES (1, 'one'), (2, 'two'), (9, 'nine')",
    );

    assert_eq!(
        affected(run(&mut s, "UPDATE accounts SET id = 5 WHERE id = 1")),
        1
    );
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![2, 5, 9]);
    assert_eq!(
        rows(run(&mut s, "SELECT name FROM accounts WHERE id = 5")),
        vec![vec![Value::Text("one".into())]]
    );

    // Moving onto an occupied key fails and the whole statement is undone.
    let error = fail(&mut s, "UPDATE accounts SET id = 9 WHERE id = 2");
    assert!(is_engine_duplicate(&error));
    assert_eq!(ids(run(&mut s, "SELECT id FROM accounts")), vec![2, 5, 9]);

    // Inside a transaction a failed move is also undone, and the transaction continues.
    run(&mut s, "BEGIN");
    run(&mut s, "UPDATE accounts SET name = 'x' WHERE id = 5");
    assert!(is_engine_duplicate(&fail(
        &mut s,
        "UPDATE accounts SET id = 2 WHERE id = 5"
    )));
    run(&mut s, "COMMIT");
    assert_eq!(
        rows(run(&mut s, "SELECT name FROM accounts WHERE id = 5")),
        vec![vec![Value::Text("x".into())]]
    );
}

#[test]
fn halloween_update_moves_each_selected_row_exactly_once() {
    let scratch = Scratch::new("halloween");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE seq (id BIGINT PRIMARY KEY, tag TEXT)");
    run(
        &mut s,
        "INSERT INTO seq (id, tag) VALUES (1, 'a'), (2, 'b'), (3, 'c'), (4, 'd'), (5, 'e')",
    );

    // Each selected row moves to a key past the rows still being scanned. A scan that saw its own
    // writes would move 11 again.
    assert_eq!(
        affected(run(&mut s, "UPDATE seq SET id = id + 10 WHERE id < 4")),
        3
    );
    assert_eq!(
        ids(run(&mut s, "SELECT id FROM seq")),
        vec![4, 5, 11, 12, 13]
    );
    assert_eq!(
        rows(run(&mut s, "SELECT tag FROM seq WHERE id = 12")),
        vec![vec![Value::Text("b".into())]]
    );
}

#[test]
fn consecutive_shift_collides_and_leaves_the_table_unchanged() {
    let scratch = Scratch::new("shift");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE seq (id BIGINT PRIMARY KEY)");
    run(
        &mut s,
        "INSERT INTO seq (id) VALUES (1), (2), (3), (4), (5)",
    );

    // Row 1 is processed first and its target (2) is still occupied by an unprocessed row, so the
    // statement fails. The row-at-a-time rule is documented in SQL_DIALECT.md.
    let error = fail(&mut s, "UPDATE seq SET id = id + 1");
    assert!(is_engine_duplicate(&error));
    assert_eq!(ids(run(&mut s, "SELECT id FROM seq")), vec![1, 2, 3, 4, 5]);
}

#[test]
fn update_reads_the_old_row_for_every_assignment() {
    let scratch = Scratch::new("old-row");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, a BIGINT, b BIGINT)",
    );
    run(&mut s, "INSERT INTO t (id, a, b) VALUES (1, 10, 20)");
    run(&mut s, "UPDATE t SET a = b, b = a WHERE id = 1");
    assert_eq!(
        rows(run(&mut s, "SELECT a, b FROM t")),
        vec![vec![Value::Int64(20), Value::Int64(10)]]
    );
}

#[test]
fn limit_and_offset_edges() {
    let scratch = Scratch::new("limit");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    accounts(&mut s);
    run(
        &mut s,
        "INSERT INTO accounts (id) VALUES (1), (2), (3), (4)",
    );

    assert!(ids(run(&mut s, "SELECT id FROM accounts LIMIT 0")).is_empty());
    assert_eq!(
        ids(run(&mut s, "SELECT id FROM accounts LIMIT 2")),
        vec![1, 2]
    );
    assert_eq!(
        ids(run(&mut s, "SELECT id FROM accounts LIMIT 100")),
        vec![1, 2, 3, 4]
    );
    assert_eq!(
        ids(run(&mut s, "SELECT id FROM accounts LIMIT 100 OFFSET 2")),
        vec![3, 4]
    );
    assert!(ids(run(&mut s, "SELECT id FROM accounts LIMIT 100 OFFSET 4")).is_empty());
    assert!(ids(run(&mut s, "SELECT id FROM accounts LIMIT 100 OFFSET 400")).is_empty());
    assert_eq!(
        ids(run(&mut s, "SELECT id FROM accounts LIMIT 1 OFFSET 1")),
        vec![2]
    );

    let max = "18446744073709551615";
    assert_eq!(
        ids(run(&mut s, &format!("SELECT id FROM accounts LIMIT {max}"))),
        vec![1, 2, 3, 4]
    );
    assert!(
        ids(run(
            &mut s,
            &format!("SELECT id FROM accounts LIMIT 100 OFFSET {max}")
        ))
        .is_empty()
    );

    let params = [Value::UInt64(u64::MAX), Value::UInt64(u64::MAX)];
    assert!(
        rows(run_with(
            &mut s,
            "SELECT id FROM accounts LIMIT ? OFFSET ?",
            &params
        ))
        .is_empty()
    );
    let params = [Value::UInt64(u64::MAX), Value::Int64(1)];
    assert_eq!(
        ids(run_with(
            &mut s,
            "SELECT id FROM accounts LIMIT ? OFFSET ?",
            &params
        )),
        vec![2, 3, 4]
    );

    // A NULL count is refused before execution.
    let error = s
        .execute("SELECT id FROM accounts LIMIT ?", &[Value::Null])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);
}

#[test]
fn runtime_arithmetic_errors_surface_from_expressions() {
    let scratch = Scratch::new("runtime-errors");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE t (id BIGINT PRIMARY KEY, v BIGINT)");
    run(&mut s, "INSERT INTO t (id, v) VALUES (1, 1)");

    assert_eq!(
        s.execute("SELECT v / 0 FROM t", &[]).unwrap_err().kind(),
        ErrorKind::DivisionByZero
    );
    let overflow = s
        .execute("UPDATE t SET v = v + 9223372036854775807", &[])
        .unwrap_err();
    assert_eq!(overflow.kind(), ErrorKind::NumericOverflow);
    // The failed update left no effect.
    assert_eq!(
        rows(run(&mut s, "SELECT v FROM t")),
        vec![vec![Value::Int64(1)]]
    );
    assert_eq!(
        rows(run(&mut s, "SELECT v % 2 FROM t WHERE id = 1")),
        vec![vec![Value::Int64(1)]]
    );
}

#[test]
fn point_and_prefix_lookups_on_an_empty_table_and_missing_keys() {
    let scratch = Scratch::new("empty");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    seed_pairs(&mut s);
    assert!(
        rows(run(
            &mut s,
            "SELECT k2 FROM pairs WHERE k1 = 100 AND k2 = 'a'"
        ))
        .is_empty()
    );
    assert!(rows(run(&mut s, "SELECT k2 FROM pairs WHERE k1 = 100")).is_empty());
    // A NULL key matches nothing, through either a point or a range.
    assert!(rows(run(&mut s, "SELECT k2 FROM pairs WHERE k1 = NULL")).is_empty());
    assert!(
        rows(run(
            &mut s,
            "SELECT k2 FROM pairs WHERE k1 > NULL AND k2 = 'a'"
        ))
        .is_empty()
    );
}

#[test]
fn dropping_a_session_rolls_back_its_open_transaction() {
    let scratch = Scratch::new("drop-session");
    let db = database(&scratch);
    {
        let mut a = Session::new(&db);
        accounts(&mut a);
        run(&mut a, "BEGIN");
        run(&mut a, "INSERT INTO accounts (id) VALUES (1)");
    }
    let mut b = Session::new(&db);
    assert!(ids(run(&mut b, "SELECT id FROM accounts")).is_empty());
}

#[test]
fn arithmetic_and_concatenation_in_projections() {
    let scratch = Scratch::new("projection");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, name TEXT, v BIGINT)",
    );
    run(&mut s, "INSERT INTO t (id, name, v) VALUES (-7, 'ab', 2)");
    assert_eq!(
        rows(run(
            &mut s,
            "SELECT id / 2, id % 2, name || 'c', v * v - 1, -id FROM t"
        )),
        vec![vec![
            Value::Int64(-3),
            Value::Int64(-1),
            Value::Text("abc".into()),
            Value::Int64(3),
            Value::Int64(7),
        ]]
    );
    assert_eq!(
        rows(run(&mut s, "SELECT v IS NULL, name IS NOT NULL FROM t")),
        vec![vec![Value::Boolean(false), Value::Boolean(true)]]
    );
}

#[test]
fn prepared_statement_outlives_session_and_reuses_plan_after_reopen() {
    let scratch = Scratch::new("prepared-lifecycle");

    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'kept')",
    );
    let mut prepared = session
        .prepare("SELECT name FROM accounts WHERE id = ?")
        .unwrap();
    let dropped_first = session.prepare("SELECT id FROM accounts").unwrap();
    drop(dropped_first);
    run(&mut session, "BEGIN");
    run(
        &mut session,
        "UPDATE accounts SET name = 'rolled back' WHERE id = 1",
    );
    drop(session);
    db.shutdown().unwrap();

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
    let reopened = RelationalDatabase::open(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        512,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut session = Session::new(&reopened);
    assert_eq!(
        rows(
            session
                .execute_prepared(&mut prepared, &[Value::Int64(1)])
                .unwrap()
        ),
        vec![vec![Value::Text("kept".into())]],
    );
    drop(session);
    reopened.shutdown().unwrap();
    drop(prepared);
}

#[test]
fn projected_point_lookup_matches_the_general_path() {
    let scratch = Scratch::new("point-projection");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'first'), (2, NULL)",
    );
    let query = "SELECT name AS owner, id, name FROM accounts WHERE id = ?";
    let general = format!("{query} AND TRUE");
    let mut point = session.prepare(query).unwrap();
    let mut scan = session.prepare(&general).unwrap();

    for value in [
        Value::Int64(1),
        Value::Int32(2),
        Value::Int64(3),
        Value::Null,
    ] {
        let params = [value];
        let expected = session.execute_prepared(&mut scan, &params).unwrap();
        assert_eq!(
            session.execute_prepared(&mut point, &params).unwrap(),
            expected
        );
        assert_eq!(session.execute(query, &params).unwrap(), expected);
    }
    let invalid = [Value::Text("1".into())];
    assert_eq!(
        session
            .execute_prepared(&mut point, &invalid)
            .unwrap_err()
            .kind(),
        session
            .execute_prepared(&mut scan, &invalid)
            .unwrap_err()
            .kind(),
    );
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn prepared_statement_cannot_access_a_different_database_with_matching_schema() {
    let first = Scratch::new("prepared-identity-first");
    let db = database(&first);
    let mut setup = Session::new(&db);
    accounts(&mut setup);
    let mut statement = setup
        .prepare("SELECT name FROM accounts WHERE id = ?")
        .unwrap();
    drop(setup);
    db.shutdown().unwrap();

    let second = Scratch::new("prepared-identity-second");
    let other = RelationalDatabase::create(
        second.0.join("tree.pin"),
        second.0.join("pages.pin"),
        512,
        WalStart {
            identity: WalIdentity {
                database_id: [10; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        },
        TransactionConfig::default(),
    )
    .unwrap();
    let mut session = Session::new(&other);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'different database')",
    );
    assert_eq!(
        session
            .execute_prepared(&mut statement, &[Value::Int64(1)])
            .unwrap_err()
            .kind(),
        ErrorKind::SchemaChanged,
    );
    drop(session);
    other.shutdown().unwrap();
}

#[test]
fn streaming_range_preserves_projection_filter_limit_and_offset() {
    use std::ops::ControlFlow;

    let scratch = Scratch::new("stream-range");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name, score) VALUES (1, 'a', 0), (2, 'b', 1), (3, 'c', 2), (4, 'd', 3)",
    );
    let sql = "SELECT name AS owner, score + 1 FROM accounts WHERE id >= ? AND score > 0 LIMIT 2 OFFSET 1";
    let params = [Value::Int64(1)];
    let expected = rows(session.execute(sql, &params).unwrap());
    let mut statement = session.prepare(sql).unwrap();
    let mut found = Vec::new();

    let counted = session
        .visit_prepared(&mut statement, &params, 1024, |columns, row| {
            assert_eq!(columns[0].name, "owner");
            found.push(row.to_vec());
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(counted, 2);
    assert_eq!(found, expected);
    assert_eq!(db.stats().unwrap().active_readers, 0);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn streaming_stop_releases_the_snapshot_before_later_rows_are_evaluated() {
    use std::ops::ControlFlow;

    let scratch = Scratch::new("stream-stop");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(&mut session, "INSERT INTO accounts (id) VALUES (1), (2)");
    let sql = "SELECT 10 / (id - 2) FROM accounts";
    let mut statement = session.prepare(sql).unwrap();
    let count = session
        .visit_prepared(&mut statement, &[], 1024, |_, row| {
            assert_eq!(row, [Value::Int64(-10)]);
            ControlFlow::Break(())
        })
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(db.stats().unwrap().active_readers, 0);

    let error = session
        .visit_prepared(&mut statement, &[], 1024, |_, _| ControlFlow::Continue(()))
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::DivisionByZero);
    assert_eq!(db.stats().unwrap().active_readers, 0);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn transactional_streams_see_writes_and_respect_the_write_key_budget() {
    use std::ops::ControlFlow;

    let scratch = Scratch::new("stream-small-write-budget");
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
    let db = RelationalDatabase::create(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        512,
        start,
        TransactionConfig {
            max_write_keys: 4,
            ..TransactionConfig::default()
        },
    )
    .unwrap();
    let mut session = Session::new(&db);
    accounts(&mut session);
    for id in 1..=8 {
        run(
            &mut session,
            &format!("INSERT INTO accounts (id) VALUES ({id})"),
        );
    }

    run(&mut session, "BEGIN");
    run(&mut session, "DELETE FROM accounts WHERE id = 2");
    run(&mut session, "INSERT INTO accounts (id) VALUES (9)");
    let query = "SELECT id FROM accounts WHERE id >= 2";
    let mut statement = session.prepare(query).unwrap();
    let mut selected = Vec::new();
    let count = session
        .visit_prepared(&mut statement, &[], 1024, |_, row| {
            selected.push(int(&row[0]));
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(count, 7);
    assert_eq!(selected, [3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(ids(run(&mut session, query)), selected);

    let mut independent = Session::new(&db);
    assert_eq!(ids(run(&mut independent, query)), [2, 3, 4, 5, 6, 7, 8]);
    run(&mut session, "ROLLBACK");
    assert_eq!(ids(run(&mut session, query)), [2, 3, 4, 5, 6, 7, 8]);
    drop(independent);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn streaming_budget_checks_concatenation_and_the_combined_row() {
    use std::{mem::size_of, ops::ControlFlow};

    let scratch = Scratch::new("stream-memory");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'abcd')",
    );
    let mut statement = session
        .prepare("SELECT name || name, name FROM accounts")
        .unwrap();
    for bytes in [size_of::<Value>() * 2 + 6, size_of::<Value>() * 2 + 10] {
        assert_eq!(
            session
                .visit_prepared(&mut statement, &[], bytes, |_, _| panic!(
                    "over-budget row delivered"
                ))
                .unwrap_err()
                .kind(),
            ErrorKind::LimitExceeded,
        );
    }
    assert_eq!(
        session
            .visit_prepared(
                &mut statement,
                &[],
                size_of::<Value>() * 2 + 12,
                |_, row| {
                    assert_eq!(
                        row,
                        [Value::Text("abcdabcd".into()), Value::Text("abcd".into())]
                    );
                    ControlFlow::Continue(())
                }
            )
            .unwrap(),
        1,
    );
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn owned_results_and_write_targets_respect_the_statement_budget() {
    use std::mem::size_of;

    let scratch = Scratch::new("result-budget");
    let db = database(&scratch);
    let mut setup = Session::new(&db);
    accounts(&mut setup);
    for id in 1..=20 {
        run(
            &mut setup,
            &format!("INSERT INTO accounts (id, name) VALUES ({id}, 'name{id:02}')"),
        );
    }
    drop(setup);

    // One `SELECT id` row costs a vector header plus one value slot.
    let row = size_of::<Vec<Value>>() + size_of::<Value>();
    let mut session = Session::with_limits(
        &db,
        pinsql::Limits {
            max_result_bytes: row * 5,
            ..pinsql::Limits::DEFAULT
        },
    );
    assert_eq!(
        fail(&mut session, "SELECT id FROM accounts").kind(),
        ErrorKind::LimitExceeded
    );
    // LIMIT stops the scan, so only the returned rows are held.
    assert_eq!(
        ids(run(
            &mut session,
            "SELECT id FROM accounts LIMIT 5 OFFSET 10"
        )),
        [11, 12, 13, 14, 15]
    );
    assert_eq!(
        ids(run(&mut session, "SELECT id FROM accounts WHERE id > 16")),
        [17, 18, 19, 20]
    );

    // DELETE collects whole target rows first; an over-budget statement writes nothing.
    assert_eq!(
        fail(&mut session, "DELETE FROM accounts WHERE id > 2").kind(),
        ErrorKind::LimitExceeded
    );
    run(&mut session, "BEGIN");
    assert_eq!(
        fail(&mut session, "UPDATE accounts SET name = 'x' WHERE id > 2").kind(),
        ErrorKind::LimitExceeded
    );
    assert_eq!(
        affected(run(&mut session, "DELETE FROM accounts WHERE id = 20")),
        1
    );
    run(&mut session, "COMMIT");

    let mut check = Session::new(&db);
    assert_eq!(
        ids(run(&mut check, "SELECT id FROM accounts")),
        (1..=19).collect::<Vec<_>>()
    );
    assert_eq!(
        rows(run(&mut check, "SELECT name FROM accounts WHERE id = 3")),
        [[Value::Text("name03".into())]]
    );
    drop(check);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn owned_select_limit_does_not_evaluate_rows_past_the_limit() {
    let scratch = Scratch::new("owned-limit");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, score) VALUES (1, 1), (2, 0)",
    );
    // Row 2 divides by zero. The fused pipeline stops after the first row, as row visits do.
    assert_eq!(
        rows(run(&mut session, "SELECT 10 / score FROM accounts LIMIT 1")),
        [[Value::Int32(10)]]
    );
    assert_eq!(
        fail(&mut session, "SELECT 10 / score FROM accounts").kind(),
        ErrorKind::DivisionByZero
    );
    drop(session);
    db.shutdown().unwrap();
}

fn visit_ref(
    session: &mut Session<'_>,
    sql: &str,
    params: &[Value],
    max_row_bytes: usize,
) -> pinsql::Result<Vec<Vec<Value>>> {
    let mut statement = session.prepare(sql)?;
    let mut found = Vec::new();
    session.visit_prepared_ref(&mut statement, params, max_row_bytes, |_, row| {
        found.push(row.iter().map(|value| ValueRef::to_owned(*value)).collect());
        std::ops::ControlFlow::Continue(())
    })?;
    Ok(found)
}

#[test]
fn borrowed_visits_match_owned_results_in_and_out_of_transactions() {
    let scratch = Scratch::new("stream-borrowed-parity");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name, score) VALUES (1, 'a', 0), (2, NULL, 1), (3, 'ccc', 2), (4, 'd', 3)",
    );
    let queries: [(&str, &[Value]); 6] = [
        ("SELECT * FROM accounts", &[]),
        (
            "SELECT name, id FROM accounts WHERE id >= ?",
            &[Value::Int64(2)],
        ),
        (
            "SELECT id, name || '!', score * 2 FROM accounts WHERE score > 0",
            &[],
        ),
        (
            "SELECT score, score, id FROM accounts LIMIT 2 OFFSET 1",
            &[],
        ),
        ("SELECT name FROM accounts WHERE id = 2", &[]),
        (
            "SELECT name = ?, id FROM accounts WHERE id = 3",
            &[Value::Text("p".into())],
        ),
    ];
    let check = |session: &mut Session<'_>| {
        for (sql, params) in queries {
            let expected = rows(session.execute(sql, params).unwrap());
            assert_eq!(
                visit_ref(session, sql, params, 1 << 16).unwrap(),
                expected,
                "{sql}"
            );
        }
    };
    check(&mut session);
    assert_eq!(db.stats().unwrap().active_readers, 0);

    run(&mut session, "BEGIN");
    run(&mut session, "DELETE FROM accounts WHERE id = 1");
    run(&mut session, "UPDATE accounts SET name = 'zz' WHERE id = 3");
    run(
        &mut session,
        "INSERT INTO accounts (id, name, score) VALUES (5, 'e', 9)",
    );
    check(&mut session);
    let mut other = Session::new(&db);
    assert_eq!(
        ids(run(&mut other, "SELECT id FROM accounts")),
        [1, 2, 3, 4]
    );
    run(&mut session, "ROLLBACK");
    check(&mut session);
    drop(other);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn borrowed_visits_enforce_the_row_budget_and_reject_non_select() {
    use std::mem::size_of;

    let scratch = Scratch::new("stream-borrowed-budget");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'abcd')",
    );
    let sql = "SELECT name || name, name FROM accounts";
    let error = visit_ref(&mut session, sql, &[], size_of::<Value>() * 2 + 10).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
    assert_eq!(
        visit_ref(&mut session, sql, &[], size_of::<Value>() * 2 + 12).unwrap(),
        [[Value::Text("abcdabcd".into()), Value::Text("abcd".into())]]
    );
    assert!(visit_ref(&mut session, "DELETE FROM accounts", &[], 1 << 16).is_err());
    assert_eq!(ids(run(&mut session, "SELECT id FROM accounts")), [1]);
    assert_eq!(db.stats().unwrap().active_readers, 0);
    drop(session);
    db.shutdown().unwrap();
}

#[test]
fn repeated_unprepared_binds_follow_schema_changes() {
    let scratch = Scratch::new("bind-memo");
    let db = database(&scratch);
    let mut session = Session::new(&db);
    accounts(&mut session);
    run(
        &mut session,
        "INSERT INTO accounts (id, name) VALUES (1, 'a')",
    );
    run(
        &mut session,
        "CREATE TABLE other (k BIGINT PRIMARY KEY, v TEXT)",
    );
    run(&mut session, "INSERT INTO other (k, v) VALUES (7, 'x')");
    for _ in 0..3 {
        assert_eq!(rows(run(&mut session, "SELECT * FROM accounts")).len(), 1);
        assert_eq!(rows(run(&mut session, "SELECT * FROM other"))[0].len(), 2);
    }
    let before = rows(run(&mut session, "SELECT * FROM accounts"))[0].len();
    run(&mut session, "DROP TABLE accounts");
    run(
        &mut session,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY)",
    );
    run(&mut session, "INSERT INTO accounts (id) VALUES (5)");
    assert_eq!(
        rows(run(&mut session, "SELECT * FROM accounts")),
        [[Value::Int64(5)]]
    );
    assert!(before > 1);
    assert_eq!(
        fail(&mut session, "SELECT name FROM accounts").kind(),
        ErrorKind::UnknownColumn
    );
    drop(session);
    db.shutdown().unwrap();
}

/// Projections wider than the small stack buffer (17-64 columns: the wide stack buffer) and
/// wider than both (spilled to the heap) return the same values as the stored row, through point
/// and range access, owned and borrowed, in a snapshot and inside an open transaction.
#[test]
fn wide_projections_match_stored_rows() {
    let scratch = Scratch::new("wide-projection");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    let columns: Vec<String> = (1..32)
        .map(|i| match i % 3 {
            0 => format!("c{i} TEXT"),
            1 => format!("c{i} BIGINT NULL"),
            _ => format!("c{i} BLOB"),
        })
        .collect();
    run(
        &mut s,
        &format!(
            "CREATE TABLE w (id BIGINT PRIMARY KEY, {})",
            columns.join(", ")
        ),
    );
    let value = |id: i64, i: usize| match i % 3 {
        0 => Value::Text(format!("t{id}-{i}")),
        1 if (id + i as i64) % 2 == 0 => Value::Null,
        1 => Value::Int64(id * 100 + i as i64),
        _ => Value::Blob(vec![id as u8, i as u8]),
    };
    let row = |id: i64| -> Vec<Value> {
        std::iter::once(Value::Int64(id))
            .chain((1..32).map(|i| value(id, i)))
            .collect()
    };
    let insert = |s: &mut Session<'_>, id: i64| {
        let names: Vec<String> = (1..32).map(|i| format!("c{i}")).collect();
        let marks: Vec<String> = (1..=32).map(|i| format!("${i}")).collect();
        s.execute(
            &format!(
                "INSERT INTO w (id, {}) VALUES ({})",
                names.join(", "),
                marks.join(", ")
            ),
            &row(id),
        )
        .unwrap();
    };
    for id in 0..20 {
        insert(&mut s, id);
    }
    for width in [1usize, 16, 17, 32, 64, 65, 80] {
        let picks: Vec<usize> = (0..width).map(|i| (i * 7) % 32).collect();
        let list = picks
            .iter()
            .map(|&c| {
                if c == 0 {
                    "id".to_owned()
                } else {
                    format!("c{c}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let expect =
            |id: i64| -> Vec<Value> { picks.iter().map(|&c| row(id)[c].clone()).collect() };
        for in_tx in [false, true] {
            if in_tx {
                run(&mut s, "BEGIN");
                insert(&mut s, 100);
            }
            let ids: Vec<i64> = if in_tx { vec![3, 100] } else { vec![3] };
            for &id in &ids {
                let mut point = s
                    .prepare(&format!("SELECT {list} FROM w WHERE id = $1"))
                    .unwrap();
                let QueryResult::Select { columns, rows } =
                    s.execute_prepared(&mut point, &[Value::Int64(id)]).unwrap()
                else {
                    panic!("rows expected");
                };
                assert_eq!(columns.len(), width);
                assert_eq!(rows, vec![expect(id)], "width {width} owned point {id}");
                let mut seen = Vec::new();
                s.visit_prepared_ref(&mut point, &[Value::Int64(id)], 1 << 20, |_, values| {
                    seen.push(
                        values
                            .iter()
                            .map(|v| ValueRef::to_owned(*v))
                            .collect::<Vec<Value>>(),
                    );
                    std::ops::ControlFlow::Continue(())
                })
                .unwrap();
                assert_eq!(seen, vec![expect(id)], "width {width} borrowed point {id}");
            }
            let mut missing = s
                .prepare(&format!("SELECT {list} FROM w WHERE id = $1"))
                .unwrap();
            let QueryResult::Select { rows, .. } = s
                .execute_prepared(&mut missing, &[Value::Int64(55)])
                .unwrap()
            else {
                panic!("rows expected");
            };
            assert!(rows.is_empty());
            let mut range = s
                .prepare(&format!("SELECT {list} FROM w WHERE id >= $1 AND id < $2"))
                .unwrap();
            let QueryResult::Select { rows, .. } = s
                .execute_prepared(&mut range, &[Value::Int64(5), Value::Int64(9)])
                .unwrap()
            else {
                panic!("rows expected");
            };
            assert_eq!(
                rows,
                (5..9).map(expect).collect::<Vec<_>>(),
                "width {width} range"
            );
            if in_tx {
                run(&mut s, "ROLLBACK");
            }
        }
    }
}

/// Result columns are shared with the prepared statement (`Arc<[ResultColumn]>`): executions
/// reuse one list, a result outlives its statement, a schema change produces a new list
/// without touching results already returned, and concurrent sessions each get correct rows.
#[test]
fn shared_result_columns_are_reused_outlive_statements_and_stay_correct_concurrently() {
    use std::sync::Arc;

    let scratch = Scratch::new("shared-columns");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE t (id BIGINT PRIMARY KEY, a TEXT, b BIGINT NULL)",
    );
    for id in 0..64i64 {
        s.execute(
            "INSERT INTO t (id, a, b) VALUES ($1, $2, $3)",
            &[
                Value::Int64(id),
                Value::Text(format!("a{id}")),
                Value::Int64(id * 3),
            ],
        )
        .unwrap();
    }
    let select = |s: &mut Session<'_>, stmt: &mut pinsql::PreparedStatement, id: i64| {
        let QueryResult::Select { columns, rows } =
            s.execute_prepared(stmt, &[Value::Int64(id)]).unwrap()
        else {
            panic!("rows expected");
        };
        (columns, rows)
    };
    let mut stmt = s.prepare("SELECT a, b FROM t WHERE id = $1").unwrap();
    let (first, rows1) = select(&mut s, &mut stmt, 5);
    let (second, rows2) = select(&mut s, &mut stmt, 6);
    assert!(
        Arc::ptr_eq(&first, &second),
        "executions share one column list"
    );
    assert_eq!(
        rows1,
        vec![vec![Value::Text("a5".into()), Value::Int64(15)]]
    );
    assert_eq!(
        rows2,
        vec![vec![Value::Text("a6".into()), Value::Int64(18)]]
    );

    // A schema change rebinds the statement to a new list; old results keep theirs.
    run(&mut s, "CREATE INDEX t_b ON t (b)");
    let (third, _) = select(&mut s, &mut stmt, 7);
    assert_eq!(third.len(), 2);
    drop(stmt);
    assert_eq!(first.len(), 2, "result columns outlive the statement");
    assert_eq!(
        Arc::strong_count(&first),
        2,
        "only the two results hold the old list"
    );
    drop(second);
    assert_eq!(Arc::strong_count(&first), 1);

    // Concurrent sessions, each reusing its own prepared statement, while a writer updates.
    std::thread::scope(|scope| {
        for worker in 0..4i64 {
            let db = &db;
            scope.spawn(move || {
                let mut s = Session::new(db);
                let mut stmt = s.prepare("SELECT id, a FROM t WHERE id = $1").unwrap();
                let mut list = None;
                for round in 0..200i64 {
                    let id = (worker * 17 + round) % 64;
                    let QueryResult::Select { columns, rows } =
                        s.execute_prepared(&mut stmt, &[Value::Int64(id)]).unwrap()
                    else {
                        panic!("rows expected");
                    };
                    assert_eq!(rows.len(), 1);
                    let row = rows.first().unwrap();
                    assert_eq!(row.get(0), Some(ValueRef::Int64(id)));
                    assert_eq!(row.get(1), Some(ValueRef::Text(&format!("a{id}"))));
                    if let Some(previous) = &list {
                        assert!(Arc::ptr_eq(previous, &columns));
                    }
                    list = Some(columns);
                }
            });
        }
        scope.spawn(|| {
            let mut w = Session::new(&db);
            for round in 0..100i64 {
                w.execute(
                    "UPDATE t SET b = $1 WHERE id = $2",
                    &[Value::Int64(round), Value::Int64(round % 64)],
                )
                .unwrap();
            }
        });
    });
}

#[test]
fn prepared_insert_reuses_parameters_across_borrowed_and_computed_rows() {
    let scratch = Scratch::new("borrowed-insert");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE notes (id BIGINT PRIMARY KEY, body TEXT)",
    );
    let mut insert = s
        .prepare("INSERT INTO notes VALUES ($1, $2), ($1 + 1, $2)")
        .unwrap();
    run(&mut s, "BEGIN");
    for (id, body) in [(1, Value::Text("a\\b".into())), (3, Value::Null)] {
        s.execute_prepared(&mut insert, &[Value::Int64(id), body])
            .unwrap();
    }
    run(&mut s, "COMMIT");
    let got = rows(run(&mut s, "SELECT id, body FROM notes"));
    assert_eq!(
        got,
        vec![
            vec![Value::Int64(1), Value::Text("a\\b".into())],
            vec![Value::Int64(2), Value::Text("a\\b".into())],
            vec![Value::Int64(3), Value::Null],
            vec![Value::Int64(4), Value::Null],
        ]
    );
}

#[test]
fn projected_text_is_charged_per_output_column_at_the_exact_limit() {
    let scratch = Scratch::new("projection-budget");
    let db = database(&scratch);
    let mut setup = Session::new(&db);
    accounts(&mut setup);
    run(
        &mut setup,
        "INSERT INTO accounts (id, name) VALUES (1, 'abc'), (2, 'xy')",
    );
    for sql in [
        "SELECT name, name FROM accounts",
        "SELECT name, name, id + 1 FROM accounts",
    ] {
        let expected = rows(run(&mut setup, sql));
        let budget = 2 * (size_of::<Vec<Value>>() + expected[0].len() * size_of::<Value>()) + 10;
        let limited = |bytes| {
            Session::with_limits(
                &db,
                pinsql::Limits {
                    max_result_bytes: bytes,
                    ..pinsql::Limits::DEFAULT
                },
            )
        };
        assert_eq!(rows(run(&mut limited(budget), sql)), expected);
        assert_eq!(
            fail(&mut limited(budget - 1), sql).kind(),
            ErrorKind::LimitExceeded
        );
    }
}
