// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::cmp::Ordering;

use pincore::relational::{DataType, Value};

use super::*;
use crate::ast::BinaryOp;
use crate::binder::{BoundExprKind, Catalog, MemoryCatalog, ParameterSlot, bind};
use crate::{Limits, parse};

fn create(catalog: &mut MemoryCatalog, sql: &str) {
    let parsed = parse(sql, &Limits::DEFAULT).unwrap();
    let bound = bind(&parsed, catalog).unwrap();
    let BoundStatementKind::CreateTable(create) = bound.kind else {
        panic!("{sql} is not a CREATE TABLE");
    };
    let create = *create;
    catalog
        .create_table(&create.schema, &create.name, create.definition)
        .unwrap();
}

fn catalog() -> MemoryCatalog {
    let mut catalog = MemoryCatalog::new();
    create(
        &mut catalog,
        "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT NOT NULL, age INT, \
         active BOOLEAN NOT NULL DEFAULT TRUE)",
    );
    create(
        &mut catalog,
        "CREATE TABLE events (tenant BIGINT NOT NULL, day INT NOT NULL, seq BIGINT NOT NULL, \
         payload TEXT, PRIMARY KEY (tenant, day, seq))",
    );
    create(
        &mut catalog,
        "CREATE TABLE small (k SMALLINT PRIMARY KEY, v BIGINT)",
    );
    catalog
}

fn plan_of(catalog: &mut MemoryCatalog, sql: &str) -> LogicalPlan {
    let parsed = parse(sql, &Limits::DEFAULT).unwrap_or_else(|e| panic!("{sql}: {e}"));
    let bound = bind(&parsed, catalog).unwrap_or_else(|e| panic!("{sql}: {e}"));
    plan(bound)
}

fn tree(catalog: &mut MemoryCatalog, sql: &str) -> String {
    plan_of(catalog, sql).to_string()
}

/// Joins lines the way `Display` ends each one.
fn lines(parts: &[&str]) -> String {
    parts.iter().map(|part| format!("{part}\n")).collect()
}

/// The access path of the single scan under the plan's operators, and the residual predicates
/// of the filter directly above that scan (empty when there is none).
fn scan_of(plan: &LogicalPlan) -> (&AccessPath, &[BoundExpr]) {
    let mut node = &plan.root;
    let mut residual: &[BoundExpr] = &[];
    loop {
        match node {
            PlanNode::Project { input, .. }
            | PlanNode::Limit { input, .. }
            | PlanNode::Update { input, .. }
            | PlanNode::Delete { input, .. } => node = input.as_ref(),
            PlanNode::Filter { input, predicates } => {
                residual = predicates.as_slice();
                node = input.as_ref();
            }
            PlanNode::Scan { access, .. } => return (access, residual),
            other => panic!("no scan under {other:?}"),
        }
    }
}

// ---- Access paths: Display -----------------------------------------------------------------

#[test]
fn point_lookup_on_a_single_key_with_a_literal() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id, name FROM users WHERE id = 7"),
        lines(&[
            "Project [id, name]",
            "  Scan public.users PointLookup [id: 7]"
        ])
    );
}

#[test]
fn point_lookup_accepts_the_flipped_operand_order_and_a_parameter() {
    let mut c = catalog();
    let plan = plan_of(&mut c, "SELECT id FROM users WHERE ? = id");
    assert_eq!(
        plan.to_string(),
        lines(&["Project [id]", "  Scan public.users PointLookup [id: $1]"])
    );
    let (access, residual) = scan_of(&plan);
    assert!(residual.is_empty());
    let AccessPath::PointLookup { key } = access else {
        panic!("expected a point lookup, got {access:?}");
    };
    assert!(matches!(key[0].kind, BoundExprKind::Parameter(0)));
}

#[test]
fn composite_point_lookup_uses_key_order_not_clause_order() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT payload FROM events WHERE seq = 3 AND day = ? AND tenant = 1"
        ),
        lines(&[
            "Project [payload]",
            "  Scan public.events PointLookup [tenant: 1, day: $1, seq: 3]",
        ])
    );
}

#[test]
fn parenthesized_and_nested_conjuncts_are_flattened() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT payload FROM events WHERE (tenant = 1 AND (day = 2 AND seq = 3))"
        ),
        lines(&[
            "Project [payload]",
            "  Scan public.events PointLookup [tenant: 1, day: 2, seq: 3]",
        ])
    );
}

#[test]
fn point_lookup_keeps_non_key_conjuncts_as_a_residual_filter() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE tenant = 1 AND day = 2 AND seq = 3 AND payload = 'x'"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (payload = 'x')",
            "    Scan public.events PointLookup [tenant: 1, day: 2, seq: 3]",
        ])
    );
}

#[test]
fn point_lookup_with_a_second_equality_on_a_key_column_keeps_it_as_residual() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id = 1 AND id = 2"),
        lines(&[
            "Project [id]",
            "  Filter (id = 2)",
            "    Scan public.users PointLookup [id: 1]",
        ])
    );
}

#[test]
fn prefix_equality_on_a_composite_key() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = 1"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events PrefixRange [tenant: 1]",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE day = 2 AND tenant = 1"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events PrefixRange [tenant: 1, day: 2]",
        ])
    );
}

#[test]
fn prefix_equality_with_a_non_key_predicate() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE tenant = 1 AND payload IS NULL"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (payload IS NULL)",
            "    Scan public.events PrefixRange [tenant: 1]",
        ])
    );
}

#[test]
fn each_range_operator_on_a_single_key() {
    let cases = [
        ("id > 1", "Range lower>[id: 1] upper=unbounded"),
        ("id >= 1", "Range lower>=[id: 1] upper=unbounded"),
        ("id < 9", "Range lower=unbounded upper<[id: 9]"),
        ("id <= 9", "Range lower=unbounded upper<=[id: 9]"),
        ("9 > id", "Range lower=unbounded upper<[id: 9]"),
        ("9 >= id", "Range lower=unbounded upper<=[id: 9]"),
        ("id >= 1 AND id < 9", "Range lower>=[id: 1] upper<[id: 9]"),
    ];
    let mut c = catalog();
    for (predicate, access) in cases {
        let sql = format!("SELECT id FROM users WHERE {predicate}");
        assert_eq!(
            tree(&mut c, &sql),
            lines(&["Project [id]", &format!("  Scan public.users {access}")]),
            "{sql}"
        );
    }
}

#[test]
fn several_literal_bounds_on_one_column_use_the_tightest() {
    let cases = [
        (
            "id > 10 AND id > 100",
            "Range lower>[id: 100] upper=unbounded",
            None::<&str>,
        ),
        (
            "id > 100 AND id > 10",
            "Range lower>[id: 100] upper=unbounded",
            None,
        ),
        (
            "id >= 10 AND id > 10",
            "Range lower>[id: 10] upper=unbounded",
            None,
        ),
        (
            "id > 10 AND id >= 10",
            "Range lower>[id: 10] upper=unbounded",
            None,
        ),
        (
            "id < 50 AND id <= 9",
            "Range lower=unbounded upper<=[id: 9]",
            None,
        ),
        (
            "id <= 9 AND id < 9",
            "Range lower=unbounded upper<[id: 9]",
            None,
        ),
        (
            "id >= 1 AND id > 5 AND id < 50 AND id <= 20",
            "Range lower>[id: 5] upper<=[id: 20]",
            None,
        ),
        // An empty range stays a range; the scan finds nothing.
        (
            "id >= 100 AND id < 50",
            "Range lower>=[id: 100] upper<[id: 50]",
            None,
        ),
        // A parameter's value is unknown when planning: both bounds are consumed and the
        // executor uses the tighter one.
        (
            "id > $1 AND id > 100",
            "Range lower>[id: $1] lower>100 upper=unbounded",
            None,
        ),
    ];
    let mut c = catalog();
    for (predicate, access, residual) in cases {
        let sql = format!("SELECT id FROM users WHERE {predicate}");
        let expected = match residual {
            None => lines(&["Project [id]", &format!("  Scan public.users {access}")]),
            Some(filter) => lines(&[
                "Project [id]",
                &format!("  Filter {filter}"),
                &format!("    Scan public.users {access}"),
            ]),
        };
        assert_eq!(tree(&mut c, &sql), expected, "{sql}");
    }
}

#[test]
fn range_on_the_key_column_after_an_equality_prefix() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE tenant = 1 AND day > 2 AND day <= 5"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events Range lower>[tenant: 1, day: 2] upper<=[tenant: 1, day: 5]",
        ])
    );
    // A missing upper bound falls back to the end of the prefix group.
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = 1 AND day > 2"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events Range lower>[tenant: 1, day: 2] upper<=[tenant: 1]",
        ])
    );
    // A missing lower bound starts at the beginning of the prefix group.
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = 1 AND day < 5"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events Range lower>=[tenant: 1] upper<[tenant: 1, day: 5]",
        ])
    );
}

#[test]
fn tightest_literal_bound_after_a_prefix_and_parameter_alternatives() {
    let mut c = catalog();
    // Both bounds are literals: the tighter one is the range and the other is implied.
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE tenant = 1 AND day > 2 AND day > 3"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events Range lower>[tenant: 1, day: 3] upper<=[tenant: 1]",
        ])
    );
    // A parameter bound cannot be compared at plan time: the first bound is the range and
    // the other an alternative for its last element, chosen between at execution.
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE tenant = 1 AND day > $1 AND day > 3"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Scan public.events Range lower>[tenant: 1, day: $1] lower>3 upper<=[tenant: 1]",
        ])
    );
}

#[test]
fn residual_predicates_keep_their_clause_order() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT * FROM events WHERE payload = 'x' AND day = 1 AND payload IS NULL"
        ),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (payload = 'x') AND (day = 1) AND (payload IS NULL)",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn a_range_on_a_later_key_column_without_its_prefix_is_a_full_scan() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE day > 2"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (day > 2)",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn or_not_and_is_null_fall_back_to_a_full_scan() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id = 1 OR id = 2"),
        lines(&[
            "Project [id]",
            "  Filter ((id = 1) OR (id = 2))",
            "    Scan public.users FullScan",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE NOT (id = 1)"),
        lines(&[
            "Project [id]",
            "  Filter NOT (id = 1)",
            "    Scan public.users FullScan",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id IS NULL"),
        lines(&[
            "Project [id]",
            "  Filter (id IS NULL)",
            "    Scan public.users FullScan",
        ])
    );
}

#[test]
fn not_equal_on_a_key_is_not_a_bound() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id <> 1"),
        lines(&[
            "Project [id]",
            "  Filter (id <> 1)",
            "    Scan public.users FullScan",
        ])
    );
}

#[test]
fn non_key_predicates_scan_everything() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE age > 3"),
        lines(&[
            "Project [id]",
            "  Filter (age > 3)",
            "    Scan public.users FullScan",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT id FROM users"),
        lines(&["Project [id]", "  Scan public.users FullScan"])
    );
}

#[test]
fn comparisons_with_null_never_produce_a_bound() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id = NULL"),
        lines(&[
            "Project [id]",
            "  Filter (id = NULL)",
            "    Scan public.users FullScan",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT id FROM users WHERE id = 5 AND id < NULL"),
        lines(&[
            "Project [id]",
            "  Filter (id < NULL)",
            "    Scan public.users PointLookup [id: 5]",
        ])
    );
}

#[test]
fn comparisons_between_columns_are_residual() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE day = tenant"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (day = tenant)",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn a_mixed_width_value_is_not_a_key_bound() {
    // `day + 1` is INT and `tenant` is BIGINT. The binder does not widen the integer
    // comparison, so the value is not usable as a key without a conversion.
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = day + 1"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (tenant = (day + 1))",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn a_widened_value_with_a_column_reference_is_residual() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = day + seq"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (tenant = (widen<BIGINT>(day) + seq))",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn constant_arithmetic_is_left_in_the_filter() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT * FROM events WHERE tenant = 1 + 2"),
        lines(&[
            "Project [tenant, day, seq, payload]",
            "  Filter (tenant = (1 + 2))",
            "    Scan public.events FullScan",
        ])
    );
}

#[test]
fn narrow_key_types_take_literal_bounds() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "SELECT v FROM small WHERE k = 5"),
        lines(&["Project [v]", "  Scan public.small PointLookup [k: 5]"])
    );
}

#[test]
fn projections_name_aliases_and_expressions() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT id AS pk, age + 1 AS next FROM users WHERE id = 1"
        ),
        lines(&[
            "Project [id AS pk, (age + 1) AS next]",
            "  Scan public.users PointLookup [id: 1]",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT age + 1 FROM users WHERE id = 1"),
        lines(&[
            "Project [(age + 1)]",
            "  Scan public.users PointLookup [id: 1]",
        ])
    );
}

// ---- Limit, Offset, DML ----------------------------------------------------------------------

#[test]
fn limit_and_offset_sit_above_the_projection() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "SELECT id FROM users WHERE id > 1 LIMIT 10 OFFSET 2"
        ),
        lines(&[
            "Limit count=10 offset=2",
            "  Project [id]",
            "    Scan public.users Range lower>[id: 1] upper=unbounded",
        ])
    );
    assert_eq!(
        tree(&mut c, "SELECT id FROM users LIMIT 5 OFFSET 3"),
        lines(&[
            "Limit count=5 offset=3",
            "  Project [id]",
            "    Scan public.users FullScan"
        ])
    );
}

#[test]
fn limit_parameter_is_planned_as_uint64() {
    let mut c = catalog();
    let plan = plan_of(&mut c, "SELECT id FROM users LIMIT ?");
    assert_eq!(
        plan.to_string(),
        lines(&[
            "Limit count=$1",
            "  Project [id]",
            "    Scan public.users FullScan"
        ])
    );
    assert_eq!(
        plan.parameters,
        vec![ParameterSlot {
            index: 0,
            data_type: DataType::UInt64,
        }]
    );
}

#[test]
fn update_uses_the_same_access_paths_and_keeps_its_residual() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "UPDATE users SET age = 3 WHERE id = ?"),
        lines(&[
            "Update public.users set [age = 3]",
            "  Scan public.users PointLookup [id: $1]",
        ])
    );
    assert_eq!(
        tree(
            &mut c,
            "UPDATE users SET active = FALSE WHERE id >= 10 AND name = 'x'"
        ),
        lines(&[
            "Update public.users set [active = FALSE]",
            "  Filter (name = 'x')",
            "    Scan public.users Range lower>=[id: 10] upper=unbounded",
        ])
    );
}

#[test]
fn delete_uses_the_same_access_paths_and_keeps_its_residual() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "DELETE FROM events WHERE tenant = 1 AND payload = 'x'"
        ),
        lines(&[
            "Delete public.events",
            "  Filter (payload = 'x')",
            "    Scan public.events PrefixRange [tenant: 1]",
        ])
    );
    assert_eq!(
        tree(&mut c, "DELETE FROM users"),
        lines(&["Delete public.users", "  Scan public.users FullScan"])
    );
}

#[test]
fn insert_rows_are_in_table_order_with_defaults_filled() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "INSERT INTO users (name, id) VALUES ('ann', 1), (?, 2)"
        ),
        lines(&[
            "Insert public.users rows=2",
            "  row (1, 'ann', NULL, TRUE)",
            "  row (2, $1, NULL, TRUE)",
        ])
    );
}

// ---- DDL and transaction control --------------------------------------------------------------

#[test]
fn create_table_describes_columns_and_key() {
    let mut c = catalog();
    assert_eq!(
        tree(
            &mut c,
            "CREATE TABLE t2 (id BIGINT PRIMARY KEY, label TEXT NOT NULL DEFAULT 'x', n INT)"
        ),
        lines(&[
            "CreateTable public.t2 if_not_exists=false already_exists=false \
             columns=[id BIGINT NOT NULL, label TEXT NOT NULL DEFAULT 'x', n INT] \
             primary_key=[id]",
        ])
    );
    let existing = tree(
        &mut c,
        "CREATE TABLE IF NOT EXISTS users (id BIGINT PRIMARY KEY)",
    );
    assert!(existing.contains("already_exists=true"), "{existing}");
}

#[test]
fn drop_table_reports_whether_the_table_existed() {
    let mut c = catalog();
    assert_eq!(
        tree(&mut c, "DROP TABLE users"),
        lines(&["DropTable public.users if_exists=false existed=true"])
    );
    assert_eq!(
        tree(&mut c, "DROP TABLE IF EXISTS nope"),
        lines(&["DropTable public.nope if_exists=true existed=false"])
    );
}

#[test]
fn transaction_control_passes_through() {
    let mut c = catalog();
    let cases = [
        ("BEGIN", "Begin"),
        ("BEGIN TRANSACTION", "Begin"),
        ("COMMIT", "Commit"),
        ("ROLLBACK", "Rollback"),
        ("SAVEPOINT s1", "Savepoint s1"),
        ("RELEASE s1", "Release s1"),
        ("RELEASE SAVEPOINT s1", "Release s1"),
        ("ROLLBACK TO s1", "RollbackTo s1"),
        ("ROLLBACK TO SAVEPOINT s1", "RollbackTo s1"),
    ];
    for (sql, expected) in cases {
        assert_eq!(tree(&mut c, sql), lines(&[expected]), "{sql}");
    }
    assert_eq!(
        plan_of(&mut c, "ROLLBACK TO s1").root,
        PlanNode::Transaction(TransactionControl::RollbackTo {
            name: "s1".to_owned()
        })
    );
}

// ---- Dependencies and parameters --------------------------------------------------------------

#[test]
fn plans_carry_dependencies_and_parameter_slots() {
    let mut c = catalog();
    let parsed = parse(
        "SELECT id FROM users WHERE id = ? AND name = ?",
        &Limits::DEFAULT,
    )
    .unwrap();
    let bound = bind(&parsed, &mut c).unwrap();
    let expected_dependencies = bound.dependencies.clone();
    let logical = plan(bound);

    let stamp = c.table("public", "users").unwrap().unwrap().stamp;
    assert_eq!(logical.dependencies, vec![stamp]);
    assert_eq!(logical.dependencies, expected_dependencies);
    assert_eq!(
        logical.parameters,
        vec![
            ParameterSlot {
                index: 0,
                data_type: DataType::Int64,
            },
            ParameterSlot {
                index: 1,
                data_type: DataType::Text,
            },
        ]
    );
}

#[test]
fn dml_and_ddl_plans_carry_the_table_stamp() {
    let mut c = catalog();
    let stamp = c.table("public", "users").unwrap().unwrap().stamp;
    for sql in [
        "UPDATE users SET age = 1 WHERE id = 2",
        "DELETE FROM users WHERE id = 1",
        "DROP TABLE users",
    ] {
        let logical = plan_of(&mut c, sql);
        assert_eq!(logical.dependencies, vec![stamp.clone()], "{sql}");
    }
}

// ---- Property test: access path plus residual selects the same rows ----------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rng(u64);

impl Rng {
    /// xorshift64: a fixed seed gives the same clauses on every run and platform.
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

/// Columns of the property table `p (a BIGINT, b TEXT, c INT, PRIMARY KEY (a, b, c), n BIGINT,
/// f BOOLEAN)`. The key columns are `a`, `b` and `c`; `n` and `f` are nullable.
#[derive(Clone, Copy, Debug)]
enum Col {
    A,
    B,
    C,
    N,
    F,
}

const COLUMNS: [Col; 5] = [Col::A, Col::B, Col::C, Col::N, Col::F];
const KEY_COLUMNS: [Col; 3] = [Col::A, Col::B, Col::C];

impl Col {
    fn name(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::N => "n",
            Self::F => "f",
        }
    }

    /// SQL literals of this column's type, each with the value it denotes.
    fn literals(self) -> Vec<(&'static str, Value)> {
        match self {
            Self::A | Self::N => vec![
                ("-1", Value::Int64(-1)),
                ("0", Value::Int64(0)),
                ("1", Value::Int64(1)),
                ("2", Value::Int64(2)),
            ],
            Self::C => vec![
                ("0", Value::Int32(0)),
                ("1", Value::Int32(1)),
                ("2", Value::Int32(2)),
            ],
            Self::B => vec![
                ("''", Value::Text(String::new())),
                ("'a'", Value::Text("a".to_owned())),
                ("'ab'", Value::Text("ab".to_owned())),
                ("'b'", Value::Text("b".to_owned())),
            ],
            Self::F => vec![
                ("TRUE", Value::Boolean(true)),
                ("FALSE", Value::Boolean(false)),
            ],
        }
    }

    /// Columns whose values may be compared with this one without a type error.
    fn compatible(self) -> &'static [Col] {
        match self {
            Self::A | Self::C | Self::N => &[Col::A, Col::C, Col::N],
            Self::B => &[Col::B],
            Self::F => &[Col::F],
        }
    }
}

const OPS: [&str; 6] = ["=", "<>", "<", "<=", ">", ">="];

/// Writes random WHERE clauses and the parameter values they use, in text order.
struct Generator {
    rng: Rng,
    params: Vec<Value>,
}

impl Generator {
    fn any_column(&mut self) -> Col {
        COLUMNS[self.rng.below(COLUMNS.len())]
    }

    fn key_column(&mut self) -> Col {
        KEY_COLUMNS[self.rng.below(KEY_COLUMNS.len())]
    }

    fn op(&mut self, equality_bias: bool) -> &'static str {
        if equality_bias && self.rng.below(2) == 0 {
            "="
        } else {
            OPS[self.rng.below(OPS.len())]
        }
    }

    /// A literal, a parameter, or NULL, of the column's type.
    fn operand(&mut self, col: Col, out: &mut String) {
        match self.rng.below(10) {
            0 => out.push_str("NULL"),
            1..=4 => {
                let literals = col.literals();
                let value = if self.rng.below(5) == 0 {
                    Value::Null
                } else {
                    literals[self.rng.below(literals.len())].1.clone()
                };
                out.push('?');
                self.params.push(value);
            }
            _ => {
                let literals = col.literals();
                out.push_str(literals[self.rng.below(literals.len())].0);
            }
        }
    }

    /// `col op operand`, or `operand op col` for the flipped form.
    fn comparison(&mut self, col: Col, equality_bias: bool, out: &mut String) {
        let op = self.op(equality_bias);
        if self.rng.below(3) == 0 {
            self.operand(col, out);
            out.push_str(&format!(" {op} {}", col.name()));
        } else {
            out.push_str(col.name());
            out.push_str(&format!(" {op} "));
            self.operand(col, out);
        }
    }

    fn atom(&mut self, out: &mut String) {
        let col = self.any_column();
        match self.rng.below(12) {
            0..=4 => self.comparison(col, true, out),
            5 => {
                out.push_str(&format!("NOT ({} = ", col.name()));
                self.operand(col, out);
                out.push(')');
            }
            6 => out.push_str(&format!(
                "{} IS {}NULL",
                col.name(),
                if self.rng.below(2) == 0 { "NOT " } else { "" }
            )),
            7 | 8 => {
                let compatible = col.compatible();
                let other = compatible[self.rng.below(compatible.len())];
                let op = self.op(false);
                out.push_str(&format!("{} {op} {}", col.name(), other.name()));
            }
            _ => out.push_str(["TRUE", "FALSE", "NULL"][self.rng.below(3)]),
        }
    }

    fn expression(&mut self, depth: u32, out: &mut String) {
        if depth == 0 || self.rng.below(3) == 0 {
            self.atom(out);
            return;
        }
        match self.rng.below(4) {
            0 | 1 => {
                let joiner = if self.rng.below(2) == 0 {
                    " AND "
                } else {
                    " OR "
                };
                out.push('(');
                self.expression(depth - 1, out);
                out.push_str(joiner);
                self.expression(depth - 1, out);
                out.push(')');
            }
            2 => {
                out.push_str("NOT (");
                self.expression(depth - 1, out);
                out.push(')');
            }
            _ => {
                out.push('(');
                self.expression(depth - 1, out);
                out.push(')');
            }
        }
    }

    /// A conjunction weighted toward key comparisons, so that every access path occurs.
    fn key_conjunction(&mut self, out: &mut String) {
        let count = 1 + self.rng.below(4);
        for index in 0..count {
            if index > 0 {
                out.push_str(" AND ");
            }
            match self.rng.below(10) {
                0..=6 => {
                    let col = self.key_column();
                    self.comparison(col, true, out);
                }
                7 => {
                    let col = if self.rng.below(2) == 0 {
                        Col::N
                    } else {
                        Col::F
                    };
                    self.comparison(col, false, out);
                }
                8 => {
                    out.push('(');
                    let first = self.key_column();
                    self.comparison(first, true, out);
                    out.push_str(" OR ");
                    let second = self.key_column();
                    self.comparison(second, true, out);
                    out.push(')');
                }
                _ => {
                    out.push_str("NOT (");
                    let col = self.key_column();
                    self.comparison(col, true, out);
                    out.push(')');
                }
            }
        }
    }

    /// A WHERE clause, or none.
    fn where_clause(&mut self) -> Option<String> {
        if self.rng.below(12) == 0 {
            return None;
        }
        let mut out = String::new();
        if self.rng.below(2) == 0 {
            self.expression(3, &mut out);
        } else {
            self.key_conjunction(&mut out);
        }
        Some(out)
    }
}

/// The property table's rows, in primary-key order: 48 rows over every key combination.
fn property_rows() -> Vec<Vec<Value>> {
    let mut rows = Vec::new();
    let mut index = 0_i64;
    for a in [-1_i64, 0, 1, 2] {
        for b in ["", "a", "ab", "b"] {
            for c in [0_i32, 1, 2] {
                let n = if index % 3 == 0 {
                    Value::Null
                } else {
                    Value::Int64(index % 4 - 1)
                };
                let f = match index % 4 {
                    0 => Value::Null,
                    1 => Value::Boolean(true),
                    _ => Value::Boolean(false),
                };
                rows.push(vec![
                    Value::Int64(a),
                    Value::Text(b.to_owned()),
                    Value::Int32(c),
                    n,
                    f,
                ]);
                index += 1;
            }
        }
    }
    rows
}

fn compare(a: &Value, b: &Value) -> Ordering {
    fn integer(value: &Value) -> i128 {
        match value {
            Value::Int8(n) => i128::from(*n),
            Value::Int16(n) => i128::from(*n),
            Value::Int32(n) => i128::from(*n),
            Value::Int64(n) => i128::from(*n),
            Value::UInt64(n) => i128::from(*n),
            other => panic!("not an integer: {other:?}"),
        }
    }
    match (a, b) {
        (Value::Text(x), Value::Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Value::Boolean(x), Value::Boolean(y)) => x.cmp(y),
        _ => integer(a).cmp(&integer(b)),
    }
}

fn compare_tuple(a: &[Value], b: &[Value]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        match compare(x, y) {
            Ordering::Equal => continue,
            other => return other,
        }
    }
    Ordering::Equal
}

/// Evaluates a predicate over one row with SQL three-valued logic.
fn evaluate(expr: &BoundExpr, row: &[Value], params: &[Value]) -> Value {
    match &expr.kind {
        BoundExprKind::Literal(value) => value.clone(),
        BoundExprKind::Parameter(index) => params[*index as usize].clone(),
        BoundExprKind::Column(position) => row[*position].clone(),
        BoundExprKind::Widen(inner) => evaluate(inner, row, params),
        BoundExprKind::Not(inner) => match evaluate(inner, row, params) {
            Value::Boolean(value) => Value::Boolean(!value),
            Value::Null => Value::Null,
            other => panic!("NOT of {other:?}"),
        },
        BoundExprKind::IsNull { operand, negated } => {
            let is_null = matches!(evaluate(operand, row, params), Value::Null);
            Value::Boolean(is_null != *negated)
        }
        BoundExprKind::Binary { op, left, right } => {
            let (a, b) = (evaluate(left, row, params), evaluate(right, row, params));
            match op {
                BinaryOp::And => match (a, b) {
                    (Value::Boolean(false), _) | (_, Value::Boolean(false)) => {
                        Value::Boolean(false)
                    }
                    (Value::Boolean(true), Value::Boolean(true)) => Value::Boolean(true),
                    _ => Value::Null,
                },
                BinaryOp::Or => match (a, b) {
                    (Value::Boolean(true), _) | (_, Value::Boolean(true)) => Value::Boolean(true),
                    (Value::Boolean(false), Value::Boolean(false)) => Value::Boolean(false),
                    _ => Value::Null,
                },
                _ => {
                    if matches!(a, Value::Null) || matches!(b, Value::Null) {
                        return Value::Null;
                    }
                    let ordering = compare(&a, &b);
                    Value::Boolean(match op {
                        BinaryOp::Eq => ordering == Ordering::Equal,
                        BinaryOp::NotEq => ordering != Ordering::Equal,
                        BinaryOp::Lt => ordering == Ordering::Less,
                        BinaryOp::LtEq => ordering != Ordering::Greater,
                        BinaryOp::Gt => ordering == Ordering::Greater,
                        BinaryOp::GtEq => ordering != Ordering::Less,
                        other => panic!("unexpected operator {other:?}"),
                    })
                }
            }
        }
        other => panic!("the generator does not produce {other:?}"),
    }
}

/// The key tuple of an access-path bound, or `None` when any value is NULL: a NULL key matches
/// no rows, as the plan documentation requires.
fn key_values(exprs: &[BoundExpr], params: &[Value]) -> Option<Vec<Value>> {
    let values: Vec<Value> = exprs
        .iter()
        .map(|expr| evaluate(expr, &[], params))
        .collect();
    (!values.iter().any(|value| matches!(value, Value::Null))).then_some(values)
}

/// Whether a key satisfies one end of a range, under pincore's prefix-bound semantics.
fn within(key: &[Value], bound: &(Vec<Value>, bool), lower: bool) -> bool {
    let ordering = compare_tuple(&key[..bound.0.len()], &bound.0);
    match (lower, bound.1) {
        (true, true) => ordering != Ordering::Less,
        (true, false) => ordering == Ordering::Greater,
        (false, true) => ordering != Ordering::Greater,
        (false, false) => ordering == Ordering::Less,
    }
}

/// The rows whose leading key columns equal `values`.
fn with_prefix(rows: &[Vec<Value>], values: &[Value]) -> Vec<usize> {
    (0..rows.len())
        .filter(|&i| compare_tuple(&rows[i][..values.len()], values) == Ordering::Equal)
        .collect()
}

/// The row indices an access path selects, in ascending order.
fn selected_by(rows: &[Vec<Value>], access: &AccessPath, params: &[Value]) -> Vec<usize> {
    match access {
        AccessPath::FullScan => (0..rows.len()).collect(),
        AccessPath::PointLookup { key: prefix } | AccessPath::PrefixRange { prefix } => {
            match key_values(prefix, params) {
                Some(values) => with_prefix(rows, &values),
                None => Vec::new(),
            }
        }
        AccessPath::Range { lower, upper } => {
            // Every bound on a side, the chosen one and its parameter alternatives (which
            // replace the last tuple element), is enforced: that is what consuming them means.
            let resolve = |bound: &Option<KeyBound>| match bound {
                None => Some(Vec::new()),
                Some(bound) => {
                    let values = key_values(&bound.values, params)?;
                    let mut all = vec![(values.clone(), bound.inclusive)];
                    for (expr, inclusive) in &bound.alternatives {
                        let mut tuple = values.clone();
                        *tuple.last_mut()? =
                            key_values(std::slice::from_ref(expr), params)?.pop()?;
                        all.push((tuple, *inclusive));
                    }
                    Some(all)
                }
            };
            // A NULL bound compares unknown with every key, so nothing is selected.
            let (Some(lower), Some(upper)) = (resolve(lower), resolve(upper)) else {
                return Vec::new();
            };
            (0..rows.len())
                .filter(|&i| {
                    lower.iter().all(|bound| within(&rows[i], bound, true))
                        && upper.iter().all(|bound| within(&rows[i], bound, false))
                })
                .collect()
        }
        AccessPath::Index {
            index,
            equal,
            lower,
            upper,
            ..
        } => {
            // Equality and bounds never match NULL: neither a NULL argument nor a NULL column.
            let Some(equal) = key_values(equal, params) else {
                return Vec::new();
            };
            let resolve = |bound: &Option<IndexBound>| match bound {
                None => Some(Vec::new()),
                Some(bound) => std::iter::once((&bound.value, bound.inclusive))
                    .chain(
                        bound
                            .alternatives
                            .iter()
                            .map(|(value, inclusive)| (value, *inclusive)),
                    )
                    .map(|(value, inclusive)| {
                        key_values(std::slice::from_ref(value), params).map(|v| (v, inclusive))
                    })
                    .collect::<Option<Vec<_>>>(),
            };
            let (Some(lower), Some(upper)) = (resolve(lower), resolve(upper)) else {
                return Vec::new();
            };
            let ranged = !lower.is_empty() || !upper.is_empty();
            (0..rows.len())
                .filter(|&i| {
                    let row = &rows[i];
                    let prefix_matches =
                        index.columns.iter().zip(&equal).all(|(&column, value)| {
                            !matches!(row[column], Value::Null)
                                && compare(&row[column], value) == Ordering::Equal
                        });
                    if !prefix_matches {
                        return false;
                    }
                    if !ranged {
                        return true;
                    }
                    let next = &row[index.columns[equal.len()]];
                    !matches!(next, Value::Null)
                        && lower
                            .iter()
                            .all(|bound| within(std::slice::from_ref(next), bound, true))
                        && upper
                            .iter()
                            .all(|bound| within(std::slice::from_ref(next), bound, false))
                })
                .collect()
        }
    }
}

#[test]
fn access_path_plus_residual_selects_the_same_rows_as_the_predicate() {
    let seen = access_path_property(&[], 0x9E37_79B9_7F4A_7C15);
    assert_eq!(seen[4], 0, "no index paths without indexes");
}

#[test]
fn index_access_path_plus_residual_selects_the_same_rows_as_the_predicate() {
    // `n` is nullable, so the NULL rules of index entries are exercised.
    let indexes: &[(&str, &[usize], bool)] = &[
        ("by_c", &[2], false),
        ("by_b_a", &[1, 0], false),
        ("by_n", &[3], false),
        ("by_c_b_a", &[2, 1, 0], true),
    ];
    let seen = access_path_property(indexes, 0x0DDB_A11C_AFE5_EED5);
    assert!(seen[4] > 0, "index paths seen: {seen:?}");
}

/// Plans generated WHERE clauses over the property table, with `indexes` on it, and checks
/// that the rows the access path selects, filtered by the residual, are exactly the rows the
/// whole predicate selects. Returns how often each access path kind was chosen: point, prefix,
/// range, full scan, index.
fn access_path_property(indexes: &[(&str, &[usize], bool)], seed: u64) -> [usize; 5] {
    const CASES: usize = 4_000;
    let mut c = MemoryCatalog::new();
    create(
        &mut c,
        "CREATE TABLE p (a BIGINT NOT NULL, b TEXT NOT NULL, c INT NOT NULL, n BIGINT, \
         f BOOLEAN, PRIMARY KEY (a, b, c))",
    );
    for (name, columns, unique) in indexes {
        c.create_index("public", "p", name, columns, *unique)
            .unwrap();
    }
    let rows = property_rows();
    let mut generator = Generator {
        rng: Rng(seed),
        params: Vec::new(),
    };
    let mut seen = [0_usize; 5];
    let mut residual_cases = 0_usize;

    for _ in 0..CASES {
        generator.params.clear();
        let mut sql = String::from("SELECT a, b, c, n, f FROM p");
        if let Some(clause) = generator.where_clause() {
            sql.push_str(" WHERE ");
            sql.push_str(&clause);
        }
        let parsed = parse(&sql, &Limits::DEFAULT).unwrap_or_else(|e| panic!("{sql}: {e}"));
        let bound = bind(&parsed, &mut c).unwrap_or_else(|e| panic!("{sql}: {e}"));
        let BoundStatementKind::Select(select) = &bound.kind else {
            panic!("{sql} is not a SELECT");
        };
        let original = select.filter.clone();
        let params = generator.params.clone();
        assert_eq!(params.len(), bound.parameters.len(), "{sql}");

        let logical = plan(bound);
        let rendered = logical.to_string();
        assert!(rendered.contains("Scan public.p"), "{sql}: {rendered}");

        let (access, residual) = scan_of(&logical);
        match access {
            AccessPath::PointLookup { .. } => seen[0] += 1,
            AccessPath::PrefixRange { .. } => seen[1] += 1,
            AccessPath::Range { .. } => seen[2] += 1,
            AccessPath::FullScan => seen[3] += 1,
            AccessPath::Index { .. } => seen[4] += 1,
        }
        if !residual.is_empty() {
            residual_cases += 1;
        }

        let expected: Vec<usize> = match &original {
            None => (0..rows.len()).collect(),
            Some(predicate) => (0..rows.len())
                .filter(|&i| evaluate(predicate, &rows[i], &params) == Value::Boolean(true))
                .collect(),
        };
        let actual: Vec<usize> = selected_by(&rows, access, &params)
            .into_iter()
            .filter(|&i| {
                residual
                    .iter()
                    .all(|predicate| evaluate(predicate, &rows[i], &params) == Value::Boolean(true))
            })
            .collect();
        assert_eq!(actual, expected, "{sql} with {params:?}\n{rendered}");
    }

    assert!(
        seen[..4].iter().all(|&count| count > 0),
        "access paths seen: {seen:?}"
    );
    assert!(residual_cases > 0);
    seen
}

// ---- Secondary indexes ---------------------------------------------------------------------

/// `users` and `events` with secondary indexes:
/// * `users`: `by_name (name)` unique, `by_age (age)`, `by_age_name (age, name)`.
/// * `events`: `by_payload (payload)`.
fn indexed() -> MemoryCatalog {
    let mut c = catalog();
    c.create_index("public", "users", "by_name", &[1], true)
        .unwrap();
    c.create_index("public", "users", "by_age", &[2], false)
        .unwrap();
    c.create_index("public", "users", "by_age_name", &[2, 1], false)
        .unwrap();
    c.create_index("public", "events", "by_payload", &[3], false)
        .unwrap();
    c
}

fn access_text(c: &mut MemoryCatalog, sql: &str) -> String {
    let plan = plan_of(c, sql);
    tree(c, sql)
        .lines()
        .find(|line| line.trim_start().starts_with("Scan "))
        .unwrap_or_else(|| panic!("no scan in {plan:?}"))
        .trim()
        // These tests check path choice; covering is tested in tests/index_query.rs.
        .trim_end_matches(" covering")
        .to_owned()
}

#[test]
fn unique_index_equality_is_a_single_row_lookup() {
    let mut c = indexed();
    let plan = plan_of(&mut c, "SELECT id FROM users WHERE name = $1");
    let (access, residual) = scan_of(&plan);
    assert!(access.is_unique_lookup());
    assert!(residual.is_empty());
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE name = $1"),
        "Scan public.users UniqueIndex by_name [name: $1]"
    );
}

#[test]
fn longest_equality_prefix_wins_and_the_rest_is_residual() {
    let mut c = indexed();
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE age = 3"),
        "Scan public.users Index by_age [age: 3]",
        "the narrower of two equally good indexes"
    );
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE age = 3 AND name > 'm'"),
        "Scan public.users Index by_age_name [age: 3] name>'m'"
    );
    // A unique equality beats a composite prefix plus range.
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE age = 3 AND name = 'x'"),
        "Scan public.users UniqueIndex by_name [name: 'x']"
    );
    let plan = plan_of(
        &mut c,
        "SELECT id FROM users WHERE age = 3 AND name = 'x' AND active",
    );
    let (_, residual) = scan_of(&plan);
    assert_eq!(residual.len(), 2, "age = 3 and active stay as residual");
}

#[test]
fn index_ranges_take_one_lower_and_one_upper_bound() {
    let mut c = indexed();
    assert_eq!(
        access_text(
            &mut c,
            "SELECT id FROM users WHERE age >= $1 AND age < $2 AND age > 0"
        ),
        "Scan public.users Index by_age [] age>=$1 age>0 age<$2"
    );
    let plan = plan_of(
        &mut c,
        "SELECT id FROM users WHERE age >= $1 AND age < $2 AND age > 0",
    );
    assert_eq!(scan_of(&plan).1.len(), 0, "every bound is consumed");
}

#[test]
fn primary_key_paths_beat_equal_index_paths() {
    let mut c = indexed();
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE id = 1 AND name = 'x'"),
        "Scan public.users PointLookup [id: 1]"
    );
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE id > 1 AND age > 3"),
        "Scan public.users Range lower>[id: 1] upper=unbounded"
    );
    // An index equality beats a primary-key range.
    assert_eq!(
        access_text(&mut c, "SELECT id FROM users WHERE id > 1 AND age = 3"),
        "Scan public.users Index by_age [age: 3]"
    );
    assert_eq!(
        access_text(
            &mut c,
            "SELECT seq FROM events WHERE tenant = 1 AND payload = 'p'"
        ),
        "Scan public.events PrefixRange [tenant: 1]"
    );
}

#[test]
fn unusable_predicates_fall_back_to_a_full_scan() {
    let mut c = indexed();
    for sql in [
        "SELECT id FROM users WHERE age IS NULL",
        "SELECT id FROM users WHERE age <> 3",
        "SELECT id FROM users WHERE age = 3 OR age = 4",
        "SELECT id FROM users WHERE age + 1 = 3",
        "SELECT id FROM users WHERE age = NULL",
        "SELECT id FROM users WHERE name = name",
    ] {
        assert_eq!(
            access_text(&mut c, sql),
            "Scan public.users FullScan",
            "{sql}"
        );
    }
}

#[test]
fn update_and_delete_read_through_indexes() {
    let mut c = indexed();
    assert_eq!(
        access_text(&mut c, "UPDATE users SET age = age + 1 WHERE age = 3"),
        "Scan public.users Index by_age [age: 3]"
    );
    assert_eq!(
        access_text(&mut c, "DELETE FROM users WHERE name = 'x'"),
        "Scan public.users UniqueIndex by_name [name: 'x']"
    );
}

#[test]
fn index_choice_does_not_depend_on_creation_order() {
    let mut a = catalog();
    a.create_index("public", "users", "first", &[2], false)
        .unwrap();
    a.create_index("public", "users", "second", &[2], false)
        .unwrap();
    assert_eq!(
        access_text(&mut a, "SELECT id FROM users WHERE age = 1"),
        "Scan public.users Index first [age: 1]",
        "ties go to the oldest index"
    );
    let mut b = catalog();
    b.create_index("public", "users", "wide", &[2, 1], false)
        .unwrap();
    b.create_index("public", "users", "narrow", &[2], false)
        .unwrap();
    assert_eq!(
        access_text(&mut b, "SELECT id FROM users WHERE age = 1"),
        "Scan public.users Index narrow [age: 1]"
    );
}
