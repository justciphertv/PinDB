// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use pincore::relational::{Column, DataType, TableDefinition, Value};

use super::{Revalidation, parse_calls, prepare};
use crate::binder::{MemoryCatalog, ObjectId, ParameterSlot};
use crate::{ErrorKind, Limits, PreparedStatement};

fn accounts_definition() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text).nullable(),
            Column::new("score", DataType::Int32),
        ],
        vec![0],
    )
    .unwrap()
}

/// `accounts`, `ints` (one column per integer width) and `mixed` (other scalar types).
fn catalog() -> MemoryCatalog {
    let mut cat = MemoryCatalog::new();
    cat.create_table("public", "accounts", accounts_definition())
        .unwrap();
    let ints = TableDefinition::new(
        vec![
            Column::new("k", DataType::Int64),
            Column::new("t", DataType::Int8),
            Column::new("s", DataType::Int16),
            Column::new("i", DataType::Int32),
            Column::new("b", DataType::Int64),
            Column::new("u", DataType::UInt64),
        ],
        vec![0],
    )
    .unwrap();
    cat.create_table("public", "ints", ints).unwrap();
    let mixed = TableDefinition::new(
        vec![
            Column::new("k", DataType::Int64),
            Column::new("d", DataType::Float64),
            Column::new("r", DataType::Float32),
            Column::new("flag", DataType::Boolean),
            Column::new("payload", DataType::Blob),
            Column::new("txt", DataType::Text).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    cat.create_table("public", "mixed", mixed).unwrap();
    cat
}

fn prep(cat: &mut MemoryCatalog, sql: &str) -> PreparedStatement {
    prepare(sql, &Limits::DEFAULT, cat).unwrap_or_else(|e| panic!("{sql}: {e}"))
}

fn kind_of(result: crate::Result<()>) -> ErrorKind {
    result.expect_err("expected an error").kind()
}

fn slot(index: u32, data_type: DataType) -> ParameterSlot {
    ParameterSlot { index, data_type }
}

#[test]
fn parse_happens_once_across_reuse_and_rebinding() {
    let mut cat = catalog();
    let start = parse_calls();
    let mut stmt = prep(&mut cat, "SELECT name FROM accounts WHERE id = ?");
    for id in 0..50 {
        stmt.check_parameters(&[Value::Int64(id)]).unwrap();
        let plan = stmt.validated_plan(&mut cat).unwrap();
        assert_eq!(plan.parameters, vec![slot(0, DataType::Int64)]);
        stmt.invalidate();
    }
    assert_eq!(parse_calls() - start, 1);
}

#[test]
fn reuse_with_different_values_and_parameter_slots() {
    let mut cat = catalog();
    let stmt = prep(
        &mut cat,
        "SELECT id, name FROM accounts WHERE score > ? AND id = ?",
    );
    assert_eq!(
        stmt.parameter_types(),
        &[slot(0, DataType::Int32), slot(1, DataType::Int64)]
    );
    assert_eq!(stmt.parameter_nullability(), &[true, true]);
    for (score, id) in [(0, 1), (-5, 2), (i32::MAX, i64::MIN)] {
        stmt.check_parameters(&[Value::Int32(score), Value::Int64(id)])
            .unwrap();
    }
    assert_eq!(stmt.result_columns().len(), 2);
    assert_eq!(stmt.result_columns()[0].name, "id");
    assert_eq!(stmt.result_columns()[1].name, "name");
    assert!(stmt.result_columns()[1].nullable);
}

#[test]
fn parameter_count_is_exact() {
    let mut cat = catalog();
    let stmt = prep(&mut cat, "SELECT id FROM accounts WHERE id = ?");
    assert_eq!(kind_of(stmt.check_parameters(&[])), ErrorKind::Parameter);
    assert_eq!(
        kind_of(stmt.check_parameters(&[Value::Int64(1), Value::Int64(2)])),
        ErrorKind::Parameter
    );

    let none = prep(&mut cat, "SELECT id FROM accounts");
    none.check_parameters(&[]).unwrap();
    assert_eq!(
        kind_of(none.check_parameters(&[Value::Null])),
        ErrorKind::Parameter
    );
}

#[test]
fn no_implicit_text_or_number_conversion() {
    let mut cat = catalog();
    let by_id = prep(&mut cat, "SELECT id FROM accounts WHERE id = ?");
    assert_eq!(
        kind_of(by_id.check_parameters(&[Value::Text("1".into())])),
        ErrorKind::Parameter
    );
    let by_name = prep(&mut cat, "SELECT id FROM accounts WHERE name = ?");
    assert_eq!(
        kind_of(by_name.check_parameters(&[Value::Int64(1)])),
        ErrorKind::Parameter
    );
    // Floats are never converted to integers, nor integers to floats.
    let by_double = prep(&mut cat, "SELECT k FROM mixed WHERE d = ?");
    assert_eq!(
        kind_of(by_double.check_parameters(&[Value::Int64(1)])),
        ErrorKind::Parameter
    );
    assert_eq!(
        kind_of(by_double.check_parameters(&[Value::Float32(1.5)])),
        ErrorKind::Parameter
    );
    by_double.check_parameters(&[Value::Float64(1.5)]).unwrap();
    by_double
        .check_parameters(&[Value::Float64(f64::NAN)])
        .unwrap();
    let by_real = prep(&mut cat, "SELECT k FROM mixed WHERE r = ?");
    assert_eq!(
        kind_of(by_real.check_parameters(&[Value::Float64(1.5)])),
        ErrorKind::Parameter
    );
    by_real.check_parameters(&[Value::Float32(1.5)]).unwrap();
    let by_flag = prep(&mut cat, "SELECT k FROM mixed WHERE flag = ?");
    assert_eq!(
        kind_of(by_flag.check_parameters(&[Value::Int64(1)])),
        ErrorKind::Parameter
    );
    by_flag.check_parameters(&[Value::Boolean(false)]).unwrap();
}

#[test]
fn text_and_blob_boundaries() {
    let mut cat = catalog();
    let text = prep(&mut cat, "SELECT k FROM mixed WHERE txt = ?");
    text.check_parameters(&[Value::Text(String::new())])
        .unwrap();
    assert_eq!(
        kind_of(text.check_parameters(&[Value::Blob(Vec::new())])),
        ErrorKind::Parameter
    );

    let blob = prep(&mut cat, "SELECT k FROM mixed WHERE payload = ?");
    blob.check_parameters(&[Value::Blob(Vec::new())]).unwrap();
    assert_eq!(
        kind_of(blob.check_parameters(&[Value::Text(String::new())])),
        ErrorKind::Parameter
    );
}

/// Each row: (statement with one parameter, value, accepted?). The statement's slot is the
/// column's type.
fn integer_cases() -> Vec<(&'static str, Value, Option<ErrorKind>)> {
    use ErrorKind::{NumericOverflow, Parameter};
    vec![
        // TINYINT (Int8)
        ("SELECT k FROM ints WHERE t = ?", Value::Int8(i8::MIN), None),
        ("SELECT k FROM ints WHERE t = ?", Value::Int8(i8::MAX), None),
        (
            "SELECT k FROM ints WHERE t = ?",
            Value::Int16(128),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE t = ?",
            Value::Int16(-129),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE t = ?",
            Value::Int64(i64::MIN),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE t = ?",
            Value::UInt64(u64::MAX),
            Some(NumericOverflow),
        ),
        ("SELECT k FROM ints WHERE t = ?", Value::Int32(5), None),
        // SMALLINT (Int16)
        (
            "SELECT k FROM ints WHERE s = ?",
            Value::Int16(i16::MIN),
            None,
        ),
        (
            "SELECT k FROM ints WHERE s = ?",
            Value::Int16(i16::MAX),
            None,
        ),
        (
            "SELECT k FROM ints WHERE s = ?",
            Value::Int32(i32::from(i16::MAX) + 1),
            Some(NumericOverflow),
        ),
        ("SELECT k FROM ints WHERE s = ?", Value::Int8(i8::MIN), None),
        // INT (Int32)
        (
            "SELECT k FROM ints WHERE i = ?",
            Value::Int32(i32::MIN),
            None,
        ),
        (
            "SELECT k FROM ints WHERE i = ?",
            Value::Int32(i32::MAX),
            None,
        ),
        (
            "SELECT k FROM ints WHERE i = ?",
            Value::Int64(i64::from(i32::MAX) + 1),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE i = ?",
            Value::Int64(i64::from(i32::MIN) - 1),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE i = ?",
            Value::UInt64(u64::from(u32::MAX)),
            Some(NumericOverflow),
        ),
        ("SELECT k FROM ints WHERE i = ?", Value::UInt64(7), None),
        // BIGINT (Int64)
        (
            "SELECT k FROM ints WHERE b = ?",
            Value::Int64(i64::MIN),
            None,
        ),
        (
            "SELECT k FROM ints WHERE b = ?",
            Value::Int64(i64::MAX),
            None,
        ),
        (
            "SELECT k FROM ints WHERE b = ?",
            Value::UInt64(u64::MAX),
            Some(NumericOverflow),
        ),
        (
            "SELECT k FROM ints WHERE b = ?",
            Value::UInt64(i64::MAX as u64),
            None,
        ),
        (
            "SELECT k FROM ints WHERE b = ?",
            Value::Int32(i32::MIN),
            None,
        ),
        // UBIGINT (UInt64)
        ("SELECT k FROM ints WHERE u = ?", Value::UInt64(0), None),
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::UInt64(u64::MAX),
            None,
        ),
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::Int64(-1),
            Some(NumericOverflow),
        ),
        ("SELECT k FROM ints WHERE u = ?", Value::Int64(0), None),
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::Int64(i64::MAX),
            None,
        ),
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::Int8(-1),
            Some(NumericOverflow),
        ),
        // A non-integer value for an integer slot is a type error, not an overflow.
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::Float64(1.0),
            Some(Parameter),
        ),
        (
            "SELECT k FROM ints WHERE u = ?",
            Value::Boolean(true),
            Some(Parameter),
        ),
    ]
}

#[test]
fn integer_width_rules() {
    for (sql, value, expected) in integer_cases() {
        let mut cat = catalog();
        let stmt = prep(&mut cat, sql);
        let result = stmt.check_parameters(std::slice::from_ref(&value));
        match expected {
            None => result.unwrap_or_else(|e| panic!("{sql} with {value:?}: {e}")),
            Some(kind) => assert_eq!(kind_of(result), kind, "{sql} with {value:?}"),
        }
    }
}

#[test]
fn null_allowed_only_where_the_slot_permits_it() {
    let mut cat = catalog();
    // Primary key and NOT NULL columns refuse NULL written by INSERT.
    let insert = prep(
        &mut cat,
        "INSERT INTO accounts (id, name, score) VALUES (?, ?, ?)",
    );
    assert_eq!(insert.parameter_nullability(), &[false, true, false]);
    insert
        .check_parameters(&[Value::Int64(1), Value::Null, Value::Int32(0)])
        .unwrap();
    assert_eq!(
        kind_of(insert.check_parameters(&[Value::Null, Value::Null, Value::Int32(0)])),
        ErrorKind::Parameter
    );
    assert_eq!(
        kind_of(insert.check_parameters(&[Value::Int64(1), Value::Null, Value::Null])),
        ErrorKind::Parameter
    );

    // A NOT NULL column refuses NULL in UPDATE; a comparison in WHERE accepts it.
    let update = prep(&mut cat, "UPDATE accounts SET score = ? WHERE id = ?");
    assert_eq!(update.parameter_nullability(), &[false, true]);
    update
        .check_parameters(&[Value::Int32(1), Value::Null])
        .unwrap();
    assert_eq!(
        kind_of(update.check_parameters(&[Value::Null, Value::Int64(1)])),
        ErrorKind::Parameter
    );

    // One parameter used as a NOT NULL write and as a comparison refuses NULL everywhere.
    let both = prep(&mut cat, "UPDATE accounts SET score = $1 WHERE score = $1");
    assert_eq!(both.parameter_types(), &[slot(0, DataType::Int32)]);
    assert_eq!(both.parameter_nullability(), &[false]);

    // LIMIT and OFFSET counts refuse NULL.
    let limit = prep(&mut cat, "SELECT id FROM accounts LIMIT ? OFFSET ?");
    assert_eq!(
        limit.parameter_types(),
        &[slot(0, DataType::UInt64), slot(1, DataType::UInt64)]
    );
    assert_eq!(limit.parameter_nullability(), &[false, false]);
    assert_eq!(
        kind_of(limit.check_parameters(&[Value::Null, Value::UInt64(0)])),
        ErrorKind::Parameter
    );
    limit
        .check_parameters(&[Value::Int64(10), Value::UInt64(0)])
        .unwrap();
    assert_eq!(
        kind_of(limit.check_parameters(&[Value::Int64(-1), Value::UInt64(0)])),
        ErrorKind::NumericOverflow
    );

    // A comparison with NULL is allowed: it matches no rows.
    let compare = prep(&mut cat, "SELECT id FROM accounts WHERE id = ?");
    compare.check_parameters(&[Value::Null]).unwrap();
}

#[test]
fn unbindable_and_malformed_sql_is_an_error_not_a_panic() {
    let mut cat = catalog();
    let inputs = [
        "",
        ";",
        "SELEC 1",
        "SELECT",
        "SELECT * FROM",
        "SELECT * FROM accounts WHERE id = ? AND",
        "SELECT ? FROM accounts",
        "SELECT id FROM accounts WHERE ? = ?",
        "SELECT id FROM nowhere",
        "SELECT nope FROM accounts",
        "INSERT INTO accounts VALUES (1)",
        "INSERT INTO accounts (id) VALUES ('x')",
        "SELECT id FROM accounts WHERE 'unterminated",
        "CREATE TABLE t (x DECIMAL)",
        "SELECT id FROM accounts LIMIT -1",
        "\u{0}\u{1}\u{2}",
    ];
    for sql in inputs {
        let result = prepare(sql, &Limits::DEFAULT, &mut cat);
        assert!(result.is_err(), "expected an error for {sql:?}");
    }
    let deep = format!(
        "SELECT {}1{} FROM accounts",
        "(".repeat(500),
        ")".repeat(500)
    );
    assert_eq!(
        prepare(&deep, &Limits::DEFAULT, &mut cat)
            .unwrap_err()
            .kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn parameter_limit_is_enforced_at_prepare() {
    let mut cat = catalog();
    let limits = Limits {
        max_parameters: 1,
        ..Limits::DEFAULT
    };
    let sql = "SELECT id FROM accounts WHERE id = ? AND score = ?";
    assert_eq!(
        prepare(sql, &limits, &mut cat).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn unchanged_catalog_is_unchanged() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id FROM accounts WHERE id = ?");
    for _ in 0..3 {
        assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
    }
}

#[test]
fn add_column_changes_select_star_shape() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT * FROM accounts WHERE id = ?");
    cat.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    let error = stmt.revalidate(&mut cat).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::SchemaChanged);
    // A failed revalidation keeps the old plan and fails again, rather than running it.
    assert_eq!(
        stmt.validated_plan(&mut cat).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
    assert_eq!(stmt.result_columns().len(), 3);
}

#[test]
fn add_column_keeps_explicit_select_list_plan() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id, name FROM accounts WHERE id = ?");
    let old_stamp = stmt.dependencies()[0].clone();
    cat.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
    // Same table identity, new column set: the stamp changed, the shape did not.
    let new_stamp = &stmt.dependencies()[0];
    assert_eq!(new_stamp.table_id(), old_stamp.table_id());
    assert_ne!(new_stamp, &old_stamp);
    assert_eq!(stmt.result_columns().len(), 2);
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
}

#[test]
fn add_column_breaks_positional_insert() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "INSERT INTO accounts VALUES (?, ?, ?)");
    cat.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    assert_eq!(
        stmt.revalidate(&mut cat).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
}

#[test]
fn drop_table_is_an_error_not_a_stale_plan() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id FROM accounts WHERE id = ?");
    cat.drop_table("public", "accounts").unwrap();
    assert_eq!(
        stmt.revalidate(&mut cat).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    assert_eq!(
        stmt.validated_plan(&mut cat).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    // Once the table is back with the same definition, the statement works again.
    cat.create_table("public", "accounts", accounts_definition())
        .unwrap();
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
}

#[test]
fn drop_and_recreate_is_detected_by_object_id() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id, name FROM accounts WHERE id = ?");
    let old_id: ObjectId = stmt.dependencies()[0].table_id();
    cat.drop_table("public", "accounts").unwrap();
    let new_id = cat
        .create_table("public", "accounts", accounts_definition())
        .unwrap();
    assert_ne!(new_id, old_id);
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
    assert_eq!(stmt.dependencies()[0].table_id(), new_id);
}

#[test]
fn recreate_with_different_parameter_type_is_schema_changed() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id FROM accounts WHERE score = ?");
    cat.drop_table("public", "accounts").unwrap();
    let wider = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text).nullable(),
            Column::new("score", DataType::Int64),
        ],
        vec![0],
    )
    .unwrap();
    cat.create_table("public", "accounts", wider).unwrap();
    assert_eq!(
        stmt.revalidate(&mut cat).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
    assert_eq!(stmt.parameter_types(), &[slot(0, DataType::Int32)]);
}

#[test]
fn rename_away_and_back() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id FROM accounts");
    cat.rename_table("public", "accounts", "ledger").unwrap();
    assert_eq!(
        stmt.revalidate(&mut cat).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    // Renaming back restores the same id, name and definition, so the old stamp matches again.
    cat.rename_table("public", "ledger", "accounts").unwrap();
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
}

#[test]
fn invalidate_forces_a_rebind_that_reproduces_the_plan() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id, name FROM accounts WHERE id = ?");
    let before = stmt.plan().clone();
    stmt.invalidate();
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
    assert_eq!(stmt.plan(), &before);
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
}

#[test]
fn invalidate_with_a_failing_rebind_keeps_failing() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "SELECT id FROM accounts");
    cat.drop_table("public", "accounts").unwrap();
    stmt.invalidate();
    assert_eq!(
        stmt.validated_plan(&mut cat).unwrap_err().kind(),
        ErrorKind::UnknownTable
    );
    // The forced flag is still pending, so the next attempt also rebinds (and fails) rather than
    // trusting the guards.
    cat.create_table("public", "accounts", accounts_definition())
        .unwrap();
    assert!(stmt.validated_plan(&mut cat).is_ok());
}

#[test]
fn transaction_control_has_no_dependencies() {
    let mut cat = catalog();
    let mut begin = prep(&mut cat, "BEGIN");
    let mut rollback = prep(&mut cat, "ROLLBACK TO SAVEPOINT sp");
    assert!(begin.dependencies().is_empty());
    assert!(rollback.parameter_types().is_empty());
    cat.drop_table("public", "accounts").unwrap();
    assert_eq!(begin.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
    assert_eq!(
        rollback.revalidate(&mut cat).unwrap(),
        Revalidation::Unchanged
    );
    begin.check_parameters(&[]).unwrap();
}

#[test]
fn create_table_if_not_exists_follows_existence() {
    let mut cat = catalog();
    let mut stmt = prep(
        &mut cat,
        "CREATE TABLE IF NOT EXISTS ledger (id BIGINT PRIMARY KEY, amount INT)",
    );
    // Absent at prepare time: the plan creates the table.
    assert!(stmt.dependencies().is_empty());
    cat.create_table(
        "public",
        "ledger",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("amount", DataType::Int32).nullable(),
            ],
            vec![0],
        )
        .unwrap(),
    )
    .unwrap();
    // Present now: the plan must not create again. The stored plan is rebound, and the rebound
    // plan is stable.
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
    let present = stmt.plan().clone();
    assert_eq!(stmt.dependencies().len(), 1);
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Unchanged);
    assert_eq!(stmt.plan(), &present);
}

#[test]
fn create_table_without_if_not_exists_fails_once_the_name_exists() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "CREATE TABLE ledger (id BIGINT PRIMARY KEY)");
    cat.create_table(
        "public",
        "ledger",
        TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap(),
    )
    .unwrap();
    assert_eq!(
        stmt.revalidate(&mut cat).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
}

#[test]
fn drop_if_exists_follows_existence() {
    let mut cat = catalog();
    let mut stmt = prep(&mut cat, "DROP TABLE IF EXISTS accounts");
    assert_eq!(stmt.dependencies().len(), 1);
    cat.drop_table("public", "accounts").unwrap();
    assert_eq!(stmt.revalidate(&mut cat).unwrap(), Revalidation::Rebound);
    assert!(stmt.dependencies().is_empty());
}

#[test]
fn a_plan_bound_to_one_catalog_is_never_run_on_another_without_rebinding() {
    // Two catalogs with the same table name but different definitions.
    let mut first = catalog();
    let mut second = MemoryCatalog::new();
    second
        .create_table(
            "public",
            "accounts",
            TableDefinition::new(
                vec![
                    Column::new("id", DataType::Int64),
                    Column::new("score", DataType::Int64),
                ],
                vec![0],
            )
            .unwrap(),
        )
        .unwrap();
    let mut stmt = prep(&mut first, "SELECT id, score FROM accounts WHERE id = ?");
    // The second catalog has the same column names but a wider `score`, so the result shape
    // changes. The rebind is refused and the stored plan is not handed out.
    assert_eq!(
        stmt.validated_plan(&mut second).unwrap_err().kind(),
        ErrorKind::SchemaChanged
    );
}
