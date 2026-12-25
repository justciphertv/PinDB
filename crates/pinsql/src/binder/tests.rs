// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use pincore::relational::{Column, DataType, Value};

use super::*;
use crate::{ErrorKind, Limits, parse};

fn bind_sql(catalog: &mut MemoryCatalog, sql: &str) -> crate::Result<BoundStatement> {
    let parsed = parse(sql, &Limits::DEFAULT)?;
    bind(&parsed, catalog)
}

fn ok(catalog: &mut MemoryCatalog, sql: &str) -> BoundStatement {
    bind_sql(catalog, sql).unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn err(catalog: &mut MemoryCatalog, sql: &str) -> crate::Error {
    match bind_sql(catalog, sql) {
        Ok(bound) => panic!("{sql} bound unexpectedly: {:?}", bound.kind),
        Err(error) => error,
    }
}

/// Asserts the error kind and the exact span of the first occurrence of `needle`.
#[track_caller]
fn expect_at(catalog: &mut MemoryCatalog, sql: &str, kind: ErrorKind, needle: &str) {
    let error = err(catalog, sql);
    assert_eq!(error.kind(), kind, "{sql}: {}", error.message());
    assert_eq!(
        error.span(),
        Some(span_of(sql, needle)),
        "{sql}: span for {needle:?}: {}",
        error.message()
    );
}

/// The span of the last occurrence of `needle` (for the second use of a repeated name).
#[track_caller]
fn span_of(sql: &str, needle: &str) -> Span {
    let start = sql
        .find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in {sql:?}"));
    Span::new(start as u32, (start + needle.len()) as u32)
}

#[track_caller]
fn last_span_of(sql: &str, needle: &str) -> Span {
    let start = sql
        .rfind(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in {sql:?}"));
    Span::new(start as u32, (start + needle.len()) as u32)
}

#[track_caller]
fn expect_last_at(catalog: &mut MemoryCatalog, sql: &str, kind: ErrorKind, needle: &str) {
    let error = err(catalog, sql);
    assert_eq!(error.kind(), kind, "{sql}: {}", error.message());
    assert_eq!(
        error.span(),
        Some(last_span_of(sql, needle)),
        "{sql}: span for {needle:?}: {}",
        error.message()
    );
}

/// Binds and executes a `CREATE TABLE` against the catalog, returning the new table id.
fn create(catalog: &mut MemoryCatalog, sql: &str) -> ObjectId {
    let bound = ok(catalog, sql);
    let BoundStatementKind::CreateTable(create) = bound.kind else {
        panic!("{sql} is not a CREATE TABLE");
    };
    let create = *create;
    catalog
        .create_table(&create.schema, &create.name, create.definition)
        .unwrap()
}

fn fixture() -> MemoryCatalog {
    let mut catalog = MemoryCatalog::new();
    create(
        &mut catalog,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT NOT NULL, balance BIGINT, \
         active BOOLEAN NOT NULL DEFAULT TRUE, tiny TINYINT, small SMALLINT, mid INT, \
         big UBIGINT, ratio REAL, score DOUBLE, data BLOB)",
    );
    create(
        &mut catalog,
        "CREATE TABLE ints (pk UBIGINT PRIMARY KEY, t TINYINT, s SMALLINT, i INT, b BIGINT, \
         u UBIGINT)",
    );
    catalog
}

fn select_of(statement: &BoundStatement) -> &BoundSelect {
    match &statement.kind {
        BoundStatementKind::Select(select) => select,
        other => panic!("not a SELECT: {other:?}"),
    }
}

fn insert_of(statement: &BoundStatement) -> &BoundInsert {
    match &statement.kind {
        BoundStatementKind::Insert(insert) => insert,
        other => panic!("not an INSERT: {other:?}"),
    }
}

fn filter_of(statement: &BoundStatement) -> &BoundExpr {
    let filter = match &statement.kind {
        BoundStatementKind::Select(select) => select.filter.as_ref(),
        BoundStatementKind::Update(update) => update.filter.as_ref(),
        BoundStatementKind::Delete(delete) => delete.filter.as_ref(),
        other => panic!("no filter in {other:?}"),
    };
    filter.expect("statement has no WHERE")
}

fn param_types(statement: &BoundStatement) -> Vec<DataType> {
    statement.parameters.iter().map(|p| p.data_type).collect()
}

/// The literal value of a bound expression.
fn literal(expr: &BoundExpr) -> &Value {
    match &expr.kind {
        BoundExprKind::Literal(value) => value,
        other => panic!("not a literal: {other:?}"),
    }
}

fn expr_type(expr: &BoundExpr) -> DataType {
    match expr.ty {
        SqlType::Known(data_type) => data_type,
        SqlType::Null => panic!("untyped NULL"),
    }
}

/// The value written for `column` in the single row of an `INSERT` into `ints`.
fn ints_value(sql: &str, column: &str) -> Value {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, sql);
    let insert = insert_of(&statement);
    let position = insert.table.column_position(column).unwrap();
    literal(&insert.rows[0][position]).clone()
}

// Names and identifiers

#[test]
fn unquoted_identifiers_are_folded() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT ID, Name FROM ACCOUNTS");
    let select = select_of(&statement);
    assert_eq!(&*select.table.name, "accounts");
    let names: Vec<_> = select.projection.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["id", "name"]);
}

#[test]
fn quoted_identifiers_keep_their_bytes() {
    let mut catalog = fixture();
    ok(&mut catalog, r#"SELECT * FROM "accounts""#);
    expect_at(
        &mut catalog,
        r#"SELECT * FROM "Accounts""#,
        ErrorKind::Semantic,
        r#""Accounts""#,
    );
    expect_at(
        &mut catalog,
        r#"SELECT * FROM "my table""#,
        ErrorKind::Semantic,
        r#""my table""#,
    );
}

#[test]
fn quoted_keyword_is_a_valid_name() {
    let mut catalog = MemoryCatalog::new();
    create(
        &mut catalog,
        r#"CREATE TABLE "select" (k BIGINT PRIMARY KEY)"#,
    );
    let statement = ok(&mut catalog, r#"SELECT k FROM "select""#);
    assert_eq!(&*select_of(&statement).table.name, "select");
}

#[test]
fn unknown_table_and_schema_report_the_name() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT * FROM nope",
        ErrorKind::UnknownTable,
        "nope",
    );
    let error = err(&mut catalog, "SELECT * FROM app.accounts");
    assert_eq!(error.kind(), ErrorKind::UnknownTable);
    assert!(
        error.message().contains("schema `app`"),
        "{}",
        error.message()
    );
}

#[test]
fn public_schema_is_the_default() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM public.accounts");
    assert_eq!(&*select_of(&statement).table.schema, "public");
}

#[test]
fn qualifier_must_name_the_from_table() {
    let mut catalog = fixture();
    ok(&mut catalog, "SELECT accounts.id FROM accounts");
    expect_at(
        &mut catalog,
        "SELECT other.id FROM accounts",
        ErrorKind::UnknownTable,
        "other",
    );
}

#[test]
fn unknown_column_points_at_the_column() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT nope FROM accounts",
        ErrorKind::UnknownColumn,
        "nope",
    );
}

#[test]
fn column_references_are_rejected_in_values() {
    let mut catalog = fixture();
    expect_last_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (id, 'x')",
        ErrorKind::UnknownColumn,
        "id",
    );
}

// SELECT

#[test]
fn star_expands_to_every_column_in_order() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT * FROM accounts");
    let select = select_of(&statement);
    let names: Vec<_> = select.projection.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "id", "name", "balance", "active", "tiny", "small", "mid", "big", "ratio", "score",
            "data"
        ]
    );
    assert_eq!(select.projection[1].expr.kind, BoundExprKind::Column(1));
    assert!(!select.projection[1].expr.nullable);
    assert!(select.projection[2].expr.nullable);
}

#[test]
fn alias_names_the_output_column() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id + 1 AS next, id FROM accounts");
    let select = select_of(&statement);
    assert_eq!(select.projection[0].name, "next");
    assert_eq!(select.projection[1].name, "id");
}

#[test]
fn where_must_be_boolean() {
    let mut catalog = fixture();
    ok(&mut catalog, "SELECT id FROM accounts WHERE active");
    expect_last_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE id",
        ErrorKind::TypeMismatch,
        "id",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE 1",
        ErrorKind::TypeMismatch,
        "1",
    );
}

#[test]
fn where_null_is_allowed() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE NULL");
    let filter = filter_of(&statement);
    assert_eq!(expr_type(filter), DataType::Boolean);
    assert!(filter.nullable);
}

#[test]
fn limit_and_offset_are_uint64() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts LIMIT 10 OFFSET 2");
    let select = select_of(&statement);
    assert_eq!(expr_type(select.limit.as_ref().unwrap()), DataType::UInt64);
    assert_eq!(literal(select.offset.as_ref().unwrap()), &Value::UInt64(2));

    let statement = ok(&mut catalog, "SELECT id FROM accounts LIMIT ? OFFSET ?");
    assert_eq!(
        param_types(&statement),
        [DataType::UInt64, DataType::UInt64]
    );
}

#[test]
fn negative_or_text_limit_is_rejected() {
    let mut catalog = fixture();
    // The parser rejects a signed LIMIT before binding.
    assert!(bind_sql(&mut catalog, "SELECT id FROM accounts LIMIT -1").is_err());
    // The parser accepts only literals and parameters here; other forms never reach the binder.
    assert!(bind_sql(&mut catalog, "SELECT id FROM accounts LIMIT id").is_err());
    assert!(bind_sql(&mut catalog, "SELECT id FROM accounts LIMIT 1 + 1").is_err());
}

#[test]
fn bare_null_projection_has_no_type() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT NULL FROM accounts",
        ErrorKind::Semantic,
        "NULL",
    );
    let statement = ok(&mut catalog, "SELECT NULL IS NULL FROM accounts");
    assert_eq!(select_of(&statement).projection.len(), 1);
}

#[test]
fn bare_integer_projection_defaults_to_int64() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT 1, 18446744073709551615 FROM accounts");
    let select = select_of(&statement);
    assert_eq!(expr_type(&select.projection[0].expr), DataType::Int64);
    assert_eq!(expr_type(&select.projection[1].expr), DataType::UInt64);
}

// Expressions: comparison, logic, NULL

#[test]
fn comparison_parameter_takes_the_column_type() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE name = ?");
    assert_eq!(param_types(&statement), [DataType::Text]);
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE ? = balance");
    assert_eq!(param_types(&statement), [DataType::Int64]);
}

#[test]
fn parameter_numbering_follows_the_dollar_index() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE id = $2 AND name = $1",
    );
    assert_eq!(
        statement.parameters,
        [
            ParameterSlot {
                index: 0,
                data_type: DataType::Text
            },
            ParameterSlot {
                index: 1,
                data_type: DataType::Int64
            },
        ]
    );
}

#[test]
fn parameter_used_twice_must_agree() {
    let mut catalog = fixture();
    ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE id = $1 AND id = $1",
    );
    expect_last_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE id = $1 AND name = $1",
        ErrorKind::TypeMismatch,
        "name = $1",
    );
}

#[test]
fn uninferable_parameters_are_errors() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT ? FROM accounts",
        ErrorKind::Semantic,
        "?",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE ? = ?",
        ErrorKind::Semantic,
        "?",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE ? = NULL",
        ErrorKind::Semantic,
        "?",
    );
    // A parameter that no position types is caught after binding, at the statement span.
    let error = err(&mut catalog, "SELECT id FROM accounts WHERE id = $2");
    assert_eq!(error.kind(), ErrorKind::Semantic);
    assert!(
        error.message().contains("parameter 1"),
        "{}",
        error.message()
    );
}

#[test]
fn parameter_in_select_list_is_typed_by_where() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT $1 FROM accounts WHERE id = $1");
    assert_eq!(param_types(&statement), [DataType::Int64]);
}

#[test]
fn null_comparison_needs_a_typed_side() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE NULL = NULL",
        ErrorKind::Semantic,
        "NULL",
    );
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE id = NULL");
    assert!(filter_of(&statement).nullable);
}

#[test]
fn comparison_requires_compatible_types() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE name = 1",
        ErrorKind::TypeMismatch,
        "1",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE id = 'x'",
        ErrorKind::TypeMismatch,
        "id = 'x'",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE score = id",
        ErrorKind::TypeMismatch,
        "score = id",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE id = 1.5",
        ErrorKind::TypeMismatch,
        "1.5",
    );
}

#[test]
fn comparison_allows_integers_of_any_width() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE tiny = big");
    assert_eq!(expr_type(filter_of(&statement)), DataType::Boolean);
}

#[test]
fn integer_literal_becomes_a_float_only_when_exact() {
    let mut catalog = fixture();
    ok(&mut catalog, "SELECT id FROM accounts WHERE score = 1");
    ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE ratio = 16777216",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE ratio = 16777217",
        ErrorKind::NumericOverflow,
        "16777217",
    );
}

#[test]
fn decimal_literals_are_floats_only() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE ratio = 1.1");
    assert_eq!(expr_type(filter_of(&statement)), DataType::Boolean);
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE ratio = 1e39",
        ErrorKind::NumericOverflow,
        "1e39",
    );
}

#[test]
fn float_widths_compare_after_widening() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "SELECT ratio FROM accounts WHERE ratio < score",
    );
    let filter = filter_of(&statement);
    let BoundExprKind::Binary { right, .. } = &filter.kind else {
        panic!("not a comparison");
    };
    assert!(matches!(right.kind, BoundExprKind::Column(9)));
    let BoundExprKind::Binary { left, .. } = &filter.kind else {
        unreachable!()
    };
    assert!(matches!(left.kind, BoundExprKind::Widen(_)));
}

#[test]
fn boolean_operators_need_boolean_operands() {
    let mut catalog = fixture();
    ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE active AND NOT active OR active = TRUE",
    );
    expect_last_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE id AND active",
        ErrorKind::TypeMismatch,
        "id",
    );
    expect_last_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE NOT id",
        ErrorKind::TypeMismatch,
        "id",
    );
}

#[test]
fn three_valued_nullability_is_tracked() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE balance > 0");
    assert!(filter_of(&statement).nullable);
    let statement = ok(&mut catalog, "SELECT id FROM accounts WHERE id > 0");
    assert!(!filter_of(&statement).nullable);
    let statement = ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE balance IS NULL",
    );
    let filter = filter_of(&statement);
    assert_eq!(expr_type(filter), DataType::Boolean);
    assert!(!filter.nullable);
    let statement = ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE name IS NOT NULL",
    );
    assert!(matches!(
        filter_of(&statement).kind,
        BoundExprKind::IsNull { negated: true, .. }
    ));
}

#[test]
fn is_null_on_a_bare_parameter_is_uninferable() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE ? IS NULL",
        ErrorKind::Semantic,
        "?",
    );
}

// Arithmetic, concatenation, negation

#[test]
fn arithmetic_on_one_type_keeps_it() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT id + 1 FROM accounts");
    let expr = &select_of(&statement).projection[0].expr;
    assert_eq!(expr_type(expr), DataType::Int64);
    assert!(!expr.nullable);
    let statement = ok(&mut catalog, "SELECT balance % 7 FROM accounts");
    let expr = &select_of(&statement).projection[0].expr;
    assert!(
        expr.nullable,
        "a nullable operand makes the result nullable"
    );
}

#[test]
fn literal_adapts_to_the_other_integer_type_or_fails() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT tiny + 100 FROM accounts");
    let BoundExprKind::Binary { right, .. } = &select_of(&statement).projection[0].expr.kind else {
        panic!("not arithmetic");
    };
    assert_eq!(literal(right), &Value::Int8(100));
    expect_at(
        &mut catalog,
        "SELECT tiny + 1000 FROM accounts",
        ErrorKind::NumericOverflow,
        "1000",
    );
}

#[test]
fn signed_integers_widen_to_the_wider_type() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT tiny + id FROM accounts");
    let expr = &select_of(&statement).projection[0].expr;
    assert_eq!(expr_type(expr), DataType::Int64);
    let BoundExprKind::Binary { left, .. } = &expr.kind else {
        panic!("not arithmetic");
    };
    assert!(matches!(left.kind, BoundExprKind::Widen(_)));
    assert_eq!(expr_type(left), DataType::Int64);
}

#[test]
fn unsigned_and_signed_or_float_do_not_mix() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "SELECT big + id FROM accounts",
        ErrorKind::TypeMismatch,
        "big + id",
    );
    expect_at(
        &mut catalog,
        "SELECT id + score FROM accounts",
        ErrorKind::TypeMismatch,
        "id + score",
    );
    expect_at(
        &mut catalog,
        "SELECT name + 1 FROM accounts",
        ErrorKind::TypeMismatch,
        "1",
    );
}

#[test]
fn float_arithmetic_widens_real_to_double() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT ratio * score FROM accounts");
    assert_eq!(
        expr_type(&select_of(&statement).projection[0].expr),
        DataType::Float64
    );
    let statement = ok(&mut catalog, "SELECT score / 2 FROM accounts");
    assert_eq!(
        expr_type(&select_of(&statement).projection[0].expr),
        DataType::Float64
    );
}

#[test]
fn parameter_in_arithmetic_takes_the_other_operand_type() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE balance + ? > 0",
    );
    assert_eq!(param_types(&statement), [DataType::Int64]);
}

#[test]
fn negation_is_checked_for_signed_and_float_types() {
    let mut catalog = fixture();
    ok(&mut catalog, "SELECT -id, -score FROM accounts");
    expect_at(
        &mut catalog,
        "SELECT -big FROM accounts",
        ErrorKind::TypeMismatch,
        "-big",
    );
}

#[test]
fn concatenation_needs_two_text_or_two_blob() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "SELECT name || 'x', data || X'00' FROM accounts",
    );
    let select = select_of(&statement);
    assert_eq!(expr_type(&select.projection[0].expr), DataType::Text);
    assert_eq!(expr_type(&select.projection[1].expr), DataType::Blob);
    expect_at(
        &mut catalog,
        "SELECT name || id FROM accounts",
        ErrorKind::TypeMismatch,
        "name || id",
    );
    expect_at(
        &mut catalog,
        "SELECT name || data FROM accounts",
        ErrorKind::TypeMismatch,
        "name || data",
    );
}

#[test]
fn boolean_and_blob_literals_have_their_types() {
    let mut catalog = fixture();
    ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE data = X'00ff' AND active = FALSE",
    );
    expect_at(
        &mut catalog,
        "SELECT id FROM accounts WHERE name = TRUE",
        ErrorKind::TypeMismatch,
        "name = TRUE",
    );
}

// Integer literal boundaries

#[test]
fn integer_literal_boundaries_in_insert() {
    let cases: &[(&str, &str, Option<Value>)] = &[
        ("t", "-128", Some(Value::Int8(-128))),
        ("t", "127", Some(Value::Int8(127))),
        ("t", "-129", None),
        ("t", "128", None),
        ("s", "-32768", Some(Value::Int16(-32768))),
        ("s", "32767", Some(Value::Int16(32767))),
        ("s", "-32769", None),
        ("s", "32768", None),
        ("i", "-2147483648", Some(Value::Int32(i32::MIN))),
        ("i", "2147483647", Some(Value::Int32(i32::MAX))),
        ("i", "-2147483649", None),
        ("i", "2147483648", None),
        ("b", "-9223372036854775808", Some(Value::Int64(i64::MIN))),
        ("b", "9223372036854775807", Some(Value::Int64(i64::MAX))),
        ("b", "-9223372036854775809", None),
        ("b", "9223372036854775808", None),
        ("u", "0", Some(Value::UInt64(0))),
        ("u", "18446744073709551615", Some(Value::UInt64(u64::MAX))),
        ("u", "-1", None),
    ];
    let mut catalog = fixture();
    for (column, literal_text, expected) in cases {
        let sql = format!("INSERT INTO ints (pk, {column}) VALUES (0, {literal_text})");
        match expected {
            Some(value) => assert_eq!(&ints_value(&sql, column), value, "{sql}"),
            None => {
                let error = err(&mut catalog, &sql);
                assert_eq!(error.kind(), ErrorKind::NumericOverflow, "{sql}");
                assert_eq!(error.span(), Some(span_of(&sql, literal_text)), "{sql}");
            }
        }
    }
}

#[test]
fn insert_parameters_follow_column_positions() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "INSERT INTO ints (pk, t) VALUES (?, ?)");
    assert_eq!(param_types(&statement), [DataType::UInt64, DataType::Int8]);
}

// INSERT

#[test]
fn insert_omitted_columns_take_defaults_or_null() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (1, 'a')",
    );
    let insert = insert_of(&statement);
    let row = &insert.rows[0];
    assert_eq!(row.len(), 11);
    assert_eq!(literal(&row[0]), &Value::Int64(1));
    assert_eq!(literal(&row[1]), &Value::Text("a".into()));
    assert_eq!(literal(&row[2]), &Value::Null);
    assert_eq!(literal(&row[3]), &Value::Boolean(true));
    assert!(row[2].nullable);
    assert!(!row[3].nullable);
}

#[test]
fn insert_without_column_list_uses_table_order() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "INSERT INTO accounts VALUES (1, 'a', 2, FALSE, 1, 2, 3, 4, 1.5, 2.5, X'00')",
    );
    let row = &insert_of(&statement).rows[0];
    assert_eq!(literal(&row[2]), &Value::Int64(2));
    assert_eq!(literal(&row[7]), &Value::UInt64(4));
    assert_eq!(literal(&row[8]), &Value::Float32(1.5));
    assert_eq!(literal(&row[9]), &Value::Float64(2.5));
    assert_eq!(literal(&row[10]), &Value::Blob(vec![0]));
}

#[test]
fn insert_arity_and_column_list_errors() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (1)",
        ErrorKind::Semantic,
        "1",
    );
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (nope) VALUES (1)",
        ErrorKind::UnknownColumn,
        "nope",
    );
    expect_last_at(
        &mut catalog,
        "INSERT INTO accounts (id, id) VALUES (1, 2)",
        ErrorKind::Semantic,
        "id",
    );
}

#[test]
fn insert_omitted_not_null_without_default_is_an_error() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id) VALUES (1)",
        ErrorKind::Semantic,
        "accounts",
    );
}

#[test]
fn insert_literal_null_into_not_null_or_key_is_an_error() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (1, NULL)",
        ErrorKind::Semantic,
        "NULL",
    );
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (NULL, 'a')",
        ErrorKind::Semantic,
        "NULL",
    );
    ok(
        &mut catalog,
        "INSERT INTO accounts (id, name, balance) VALUES (1, 'a', NULL)",
    );
}

#[test]
fn insert_values_are_converted_to_column_types() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (1.0, 'a')",
        ErrorKind::TypeMismatch,
        "1.0",
    );
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES ('1', 'a')",
        ErrorKind::TypeMismatch,
        "'1'",
    );
    expect_at(
        &mut catalog,
        "INSERT INTO accounts (id, name, tiny) VALUES (1, 'a', 300)",
        ErrorKind::NumericOverflow,
        "300",
    );
}

#[test]
fn insert_parameters_take_column_types() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (?, ?)",
    );
    assert_eq!(param_types(&statement), [DataType::Int64, DataType::Text]);
}

#[test]
fn insert_rejects_column_default_from_another_type() {
    let mut catalog = MemoryCatalog::new();
    let sql = "CREATE TABLE t (k BIGINT PRIMARY KEY, v INT DEFAULT 'x')";
    expect_at(&mut catalog, sql, ErrorKind::TypeMismatch, "'x'");
}

// UPDATE and DELETE

#[test]
fn update_checks_assignments() {
    let mut catalog = fixture();
    ok(
        &mut catalog,
        "UPDATE accounts SET name = 'x', balance = balance + 1 WHERE id = 1",
    );
    expect_at(
        &mut catalog,
        "UPDATE accounts SET id = 'x'",
        ErrorKind::TypeMismatch,
        "'x'",
    );
    expect_at(
        &mut catalog,
        "UPDATE accounts SET nope = 1",
        ErrorKind::UnknownColumn,
        "nope",
    );
    expect_last_at(
        &mut catalog,
        "UPDATE accounts SET name = 'a', name = 'b'",
        ErrorKind::Semantic,
        "name",
    );
    expect_at(
        &mut catalog,
        "UPDATE accounts SET name = NULL",
        ErrorKind::Semantic,
        "NULL",
    );
}

#[test]
fn update_may_change_the_primary_key() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "UPDATE accounts SET id = id + 1 WHERE id = 1");
    let BoundStatementKind::Update(update) = &statement.kind else {
        panic!("not an update");
    };
    assert_eq!(update.assignments[0].position, 0);
}

#[test]
fn update_and_delete_where_must_be_boolean() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "UPDATE accounts SET name = 'x' WHERE id",
        ErrorKind::TypeMismatch,
        "id",
    );
    expect_at(
        &mut catalog,
        "DELETE FROM accounts WHERE 1",
        ErrorKind::TypeMismatch,
        "1",
    );
    ok(&mut catalog, "DELETE FROM accounts WHERE id = ?");
}

#[test]
fn update_parameters_take_column_types() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "UPDATE accounts SET name = ? WHERE id = ?");
    assert_eq!(param_types(&statement), [DataType::Text, DataType::Int64]);
}

#[test]
fn delete_on_unknown_table_is_an_error() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "DELETE FROM missing WHERE id = 1",
        ErrorKind::UnknownTable,
        "missing",
    );
}

// CREATE TABLE

#[test]
fn create_table_maps_types_and_nullability() {
    let mut catalog = MemoryCatalog::new();
    let statement = ok(
        &mut catalog,
        "CREATE TABLE t (k BIGINT PRIMARY KEY, a BOOLEAN, b TINYINT, c SMALLINT, d INT, \
         e INTEGER, f UBIGINT, g REAL, h FLOAT, i DOUBLE, j TEXT, k2 VARCHAR, l BLOB, m BYTEA, \
         n DOUBLE PRECISION NOT NULL)",
    );
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    let definition = &create.definition;
    let types: Vec<DataType> = definition.columns().iter().map(Column::data_type).collect();
    assert_eq!(
        types,
        [
            DataType::Int64,
            DataType::Boolean,
            DataType::Int8,
            DataType::Int16,
            DataType::Int32,
            DataType::Int32,
            DataType::UInt64,
            DataType::Float32,
            DataType::Float32,
            DataType::Float64,
            DataType::Text,
            DataType::Text,
            DataType::Blob,
            DataType::Blob,
            DataType::Float64,
        ]
    );
    assert!(!definition.columns()[0].is_nullable(), "key is NOT NULL");
    assert!(
        definition.columns()[1].is_nullable(),
        "columns are nullable by default"
    );
    assert!(!definition.columns()[14].is_nullable());
    assert_eq!(definition.primary_key(), [0]);
}

#[test]
fn create_table_rejects_bad_keys() {
    let mut catalog = MemoryCatalog::new();
    expect_at(
        &mut catalog,
        "CREATE TABLE t (a INT, b INT)",
        ErrorKind::Semantic,
        "t",
    );
    expect_last_at(
        &mut catalog,
        "CREATE TABLE t (a INT PRIMARY KEY, b INT PRIMARY KEY)",
        ErrorKind::Semantic,
        "b INT PRIMARY KEY",
    );
    expect_last_at(
        &mut catalog,
        "CREATE TABLE t (a INT PRIMARY KEY, PRIMARY KEY (a))",
        ErrorKind::Semantic,
        "PRIMARY KEY (a)",
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE t (a DOUBLE PRIMARY KEY)",
        ErrorKind::Semantic,
        "DOUBLE",
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE t (a INT PRIMARY KEY NULL)",
        ErrorKind::Semantic,
        "a INT PRIMARY KEY NULL",
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE t (a INT, PRIMARY KEY (nope))",
        ErrorKind::UnknownColumn,
        "nope",
    );
    expect_last_at(
        &mut catalog,
        "CREATE TABLE t (a INT, PRIMARY KEY (a, a))",
        ErrorKind::Semantic,
        "a",
    );
}

#[test]
fn table_level_primary_key_is_nullable_checked() {
    let mut catalog = MemoryCatalog::new();
    let statement = ok(
        &mut catalog,
        "CREATE TABLE t (a INT, b BIGINT, PRIMARY KEY (b, a))",
    );
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    assert_eq!(create.definition.primary_key(), [1, 0]);
    assert!(!create.definition.columns()[0].is_nullable());
}

#[test]
fn create_table_rejects_duplicate_and_invalid_columns() {
    let mut catalog = MemoryCatalog::new();
    expect_last_at(
        &mut catalog,
        "CREATE TABLE t (a INT PRIMARY KEY, a TEXT)",
        ErrorKind::Semantic,
        "a",
    );
    expect_at(
        &mut catalog,
        r#"CREATE TABLE t ("Bad" INT PRIMARY KEY)"#,
        ErrorKind::Semantic,
        r#""Bad""#,
    );
    expect_at(
        &mut catalog,
        r#"CREATE TABLE "My Table" (a INT PRIMARY KEY)"#,
        ErrorKind::Semantic,
        r#""My Table""#,
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE pin_t (a INT PRIMARY KEY)",
        ErrorKind::Semantic,
        "pin_t",
    );
}

#[test]
fn create_table_defaults_are_constants_in_range() {
    let mut catalog = MemoryCatalog::new();
    let statement = ok(
        &mut catalog,
        "CREATE TABLE t (k BIGINT PRIMARY KEY, a TINYINT DEFAULT -128, b REAL DEFAULT 1.5, c TEXT DEFAULT 'x')",
    );
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    let columns = create.definition.columns();
    assert_eq!(
        columns[1].default_value(),
        Some(pincore::relational::ValueRef::Int8(-128))
    );
    assert_eq!(
        columns[2].default_value(),
        Some(pincore::relational::ValueRef::Float32(1.5))
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE t2 (k BIGINT PRIMARY KEY, a TINYINT DEFAULT 300)",
        ErrorKind::NumericOverflow,
        "300",
    );
    expect_last_at(
        &mut catalog,
        "CREATE TABLE t3 (k BIGINT PRIMARY KEY, a TEXT NOT NULL DEFAULT NULL)",
        ErrorKind::Semantic,
        "NULL",
    );
    expect_at(
        &mut catalog,
        "CREATE TABLE t4 (k BIGINT PRIMARY KEY, a TEXT DEFAULT 1)",
        ErrorKind::TypeMismatch,
        "1",
    );
}

#[test]
fn create_table_if_not_exists_records_the_existing_table() {
    let mut catalog = fixture();
    let existing = catalog.table("public", "accounts").unwrap().unwrap();
    let statement = ok(
        &mut catalog,
        "CREATE TABLE IF NOT EXISTS accounts (id BIGINT PRIMARY KEY)",
    );
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    assert!(create.if_not_exists);
    assert!(create.already_exists);
    assert_eq!(
        statement.dependencies,
        std::slice::from_ref(&existing.stamp)
    );

    let statement = ok(
        &mut catalog,
        "CREATE TABLE IF NOT EXISTS fresh (id BIGINT PRIMARY KEY)",
    );
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    assert!(!create.already_exists);
    assert!(statement.dependencies.is_empty());
}

#[test]
fn create_table_existing_without_if_not_exists_is_an_error() {
    let mut catalog = fixture();
    expect_at(
        &mut catalog,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY)",
        ErrorKind::Semantic,
        "accounts",
    );
}

#[test]
fn create_table_needs_an_existing_schema() {
    let mut catalog = MemoryCatalog::new();
    expect_at(
        &mut catalog,
        "CREATE TABLE app.t (k BIGINT PRIMARY KEY)",
        ErrorKind::UnknownTable,
        "app.t",
    );
    catalog.create_schema("app").unwrap();
    let statement = ok(&mut catalog, "CREATE TABLE app.t (k BIGINT PRIMARY KEY)");
    let BoundStatementKind::CreateTable(create) = &statement.kind else {
        panic!("not a create");
    };
    assert_eq!((create.schema.as_str(), create.name.as_str()), ("app", "t"));
}

// DROP TABLE

#[test]
fn drop_table_resolves_or_reports_missing() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "DROP TABLE accounts");
    let BoundStatementKind::DropTable(drop) = &statement.kind else {
        panic!("not a drop");
    };
    assert!(drop.existed);
    assert_eq!(statement.dependencies.len(), 1);

    expect_at(
        &mut catalog,
        "DROP TABLE nope",
        ErrorKind::UnknownTable,
        "nope",
    );

    let statement = ok(&mut catalog, "DROP TABLE IF EXISTS nope");
    let BoundStatementKind::DropTable(drop) = &statement.kind else {
        panic!("not a drop");
    };
    assert!(!drop.existed);
    assert!(drop.if_exists);
    assert!(statement.dependencies.is_empty());
}

// Transactions

#[test]
fn transaction_statements_pass_through() {
    let mut catalog = fixture();
    let cases = [
        ("BEGIN", BoundStatementKind::Begin),
        ("BEGIN TRANSACTION", BoundStatementKind::Begin),
        ("COMMIT", BoundStatementKind::Commit),
        ("ROLLBACK", BoundStatementKind::Rollback { savepoint: None }),
        (
            "ROLLBACK TO SAVEPOINT s1",
            BoundStatementKind::Rollback {
                savepoint: Some("s1".into()),
            },
        ),
        (
            "SAVEPOINT s1",
            BoundStatementKind::Savepoint { name: "s1".into() },
        ),
        (
            "RELEASE s1",
            BoundStatementKind::Release { name: "s1".into() },
        ),
    ];
    for (sql, kind) in cases {
        let statement = ok(&mut catalog, sql);
        assert_eq!(statement.kind, kind, "{sql}");
        assert!(statement.dependencies.is_empty(), "{sql}");
        assert!(statement.parameters.is_empty(), "{sql}");
    }
}

// Schema stamps

#[test]
fn stamp_is_stable_for_an_unchanged_table() {
    let mut catalog = fixture();
    let first = ok(&mut catalog, "SELECT id FROM accounts");
    let second = ok(&mut catalog, "SELECT id FROM accounts");
    assert_eq!(first.dependencies, second.dependencies);
    assert_eq!(first.dependencies.len(), 1);
}

#[test]
fn stamp_changes_on_rename() {
    let mut catalog = fixture();
    let before = ok(&mut catalog, "SELECT id FROM accounts").dependencies[0].clone();
    catalog
        .rename_table("public", "accounts", "ledger")
        .unwrap();
    let after = ok(&mut catalog, "SELECT id FROM ledger").dependencies[0].clone();
    assert_eq!(before.table_id(), after.table_id(), "rename keeps the id");
    assert_ne!(before, after);
    assert!(bind_sql(&mut catalog, "SELECT id FROM accounts").is_err());
}

#[test]
fn stamp_changes_on_added_column() {
    let mut catalog = fixture();
    let before = ok(&mut catalog, "SELECT id FROM accounts").dependencies[0].clone();
    catalog
        .add_column(
            "public",
            "accounts",
            Column::new("note", DataType::Text).nullable(),
        )
        .unwrap();
    let after = ok(&mut catalog, "SELECT id FROM accounts").dependencies[0].clone();
    assert_eq!(before.table_id(), after.table_id());
    assert_ne!(before, after);
}

#[test]
fn stamp_changes_on_drop_and_recreate() {
    let mut catalog = fixture();
    let before = ok(&mut catalog, "SELECT id FROM accounts").dependencies[0].clone();
    catalog.drop_table("public", "accounts").unwrap();
    create(
        &mut catalog,
        "CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT NOT NULL, balance BIGINT, \
         active BOOLEAN NOT NULL DEFAULT TRUE, tiny TINYINT, small SMALLINT, mid INT, \
         big UBIGINT, ratio REAL, score DOUBLE, data BLOB)",
    );
    let after = ok(&mut catalog, "SELECT id FROM accounts").dependencies[0].clone();
    assert_ne!(before.table_id(), after.table_id());
    assert_ne!(before, after);
}

#[test]
fn stamp_covers_nullability_and_defaults() {
    let mut a = MemoryCatalog::new();
    let mut b = MemoryCatalog::new();
    create(&mut a, "CREATE TABLE t (k BIGINT PRIMARY KEY, v INT)");
    create(
        &mut b,
        "CREATE TABLE t (k BIGINT PRIMARY KEY, v INT NOT NULL)",
    );
    let stamp_a = ok(&mut a, "SELECT k FROM t").dependencies[0].clone();
    let stamp_b = ok(&mut b, "SELECT k FROM t").dependencies[0].clone();
    assert_ne!(stamp_a.fingerprint(), stamp_b.fingerprint());
}

#[test]
fn dependencies_list_each_table_once() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "INSERT INTO accounts (id, name) VALUES (1, 'a')",
    );
    assert_eq!(statement.dependencies.len(), 1);
    let statement = ok(&mut catalog, "UPDATE accounts SET name = 'b' WHERE id = 1");
    assert_eq!(statement.dependencies.len(), 1);
}

// Parameters and statement shape

#[test]
fn parameter_slots_follow_the_statement_order() {
    let mut catalog = fixture();
    let statement = ok(
        &mut catalog,
        "SELECT id FROM accounts WHERE name = ? AND tiny > ?",
    );
    assert_eq!(
        statement.parameters,
        [
            ParameterSlot {
                index: 0,
                data_type: DataType::Text
            },
            ParameterSlot {
                index: 1,
                data_type: DataType::Int8
            },
        ]
    );
}

#[test]
fn select_binds_the_table_and_column_positions() {
    let mut catalog = fixture();
    let statement = ok(&mut catalog, "SELECT score FROM accounts WHERE big = 3");
    let select = select_of(&statement);
    assert_eq!(select.projection[0].expr.kind, BoundExprKind::Column(9));
    assert_eq!(expr_type(&select.projection[0].expr), DataType::Float64);
    assert_eq!(*select.table.primary_key, [0]);
}
