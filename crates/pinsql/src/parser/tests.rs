// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use crate::ErrorKind;
use crate::ast::{
    Assignment, BinaryOp, CreateTable, Delete, DropTable, Expr, ExprKind, Insert, Literal, Select,
    SelectItem, Statement, TypeName, UnaryOp, Update,
};

/// Stack size for the deep-nesting tests. Small enough that unbounded recursion overflows.
const SMALL_STACK: usize = 256 * 1024;

fn big_limits() -> Limits {
    Limits {
        max_sql_bytes: 1 << 22,
        max_tokens: 1 << 20,
        ..Limits::DEFAULT
    }
}

fn parse_ok(sql: &str) -> ParsedStatement {
    parse(sql, &Limits::DEFAULT).unwrap_or_else(|e| panic!("{sql:?} failed: {e}"))
}

fn one(sql: &str) -> Statement {
    parse_ok(sql).statement
}

fn parse_err(sql: &str) -> Error {
    match parse(sql, &Limits::DEFAULT) {
        Ok(parsed) => panic!(
            "{sql:?} parsed to {:?}, expected an error",
            parsed.statement
        ),
        Err(error) => error,
    }
}

fn slice(sql: &str, span: Span) -> &str {
    span.slice(sql)
        .unwrap_or_else(|| panic!("span {span:?} is not valid for {sql:?}"))
}

fn create(sql: &str) -> CreateTable {
    match one(sql) {
        Statement::CreateTable(create) => create,
        other => panic!("{sql:?} is not CREATE TABLE: {other:?}"),
    }
}

fn select(sql: &str) -> Select {
    match one(sql) {
        Statement::Select(select) => *select,
        other => panic!("{sql:?} is not SELECT: {other:?}"),
    }
}

/// The expression in `SELECT <e> FROM t`.
fn expr_of(e: &str) -> Expr {
    let sql = format!("SELECT {e} FROM t");
    match select(&sql).items.into_iter().next() {
        Some(SelectItem::Expr { expr, .. }) => expr,
        other => panic!("{sql:?} has no expression item: {other:?}"),
    }
}

/// The filter in `SELECT a FROM t WHERE <e>`.
fn filter_of(e: &str) -> Expr {
    let sql = format!("SELECT a FROM t WHERE {e}");
    select(&sql)
        .filter
        .unwrap_or_else(|| panic!("{sql:?} has no filter"))
}

/// A compact tree rendering for shape assertions. Unary and binary nodes are parenthesized,
/// nested expressions appear as `(paren ...)`, and parameters as `?N`.
fn show(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Literal(literal) => match literal {
            Literal::Integer(n) => n.to_string(),
            Literal::Decimal(text) => text.clone(),
            Literal::String(text) => format!("'{text}'"),
            Literal::Blob(bytes) => format!("blob{}", bytes.len()),
            Literal::Boolean(value) => value.to_string(),
            Literal::Null => "NULL".to_owned(),
        },
        ExprKind::Parameter(index) => format!("?{index}"),
        ExprKind::Column { table, column } => match table {
            Some(table) => format!("{}.{}", table.name, column.name),
            None => column.name.clone(),
        },
        ExprKind::Unary { op, operand } => {
            let name = match op {
                UnaryOp::Not => "NOT",
                UnaryOp::Neg => "neg",
                UnaryOp::Plus => "pos",
            };
            format!("({name} {})", show(operand))
        }
        ExprKind::Binary { op, left, right } => {
            let name = match op {
                BinaryOp::Or => "OR",
                BinaryOp::And => "AND",
                BinaryOp::Eq => "=",
                BinaryOp::NotEq => "<>",
                BinaryOp::Lt => "<",
                BinaryOp::LtEq => "<=",
                BinaryOp::Gt => ">",
                BinaryOp::GtEq => ">=",
                BinaryOp::Concat => "||",
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Rem => "%",
            };
            format!("({name} {} {})", show(left), show(right))
        }
        ExprKind::IsNull { operand, negated } => {
            let not = if *negated { " NOT" } else { "" };
            format!("(IS{not} NULL {})", show(operand))
        }
        ExprKind::Nested(inner) => format!("(paren {})", show(inner)),
        ExprKind::Function {
            name,
            args,
            star,
            distinct,
        } => {
            let args: Vec<String> = args.iter().map(show).collect();
            format!(
                "{}({}{}{})",
                name.name,
                if *distinct { "DISTINCT " } else { "" },
                if *star { "*" } else { "" },
                args.join(", ")
            )
        }
    }
}

/// The rendering of the expression in `SELECT <e> FROM t`.
fn shape(e: &str) -> String {
    show(&expr_of(e))
}

/// The rendering of the expression in `SELECT a FROM t WHERE <e>`.
fn filter_show(e: &str) -> String {
    show(&filter_of(e))
}

fn assert_syntax(sql: &str) {
    let error = parse_err(sql);
    assert_eq!(
        error.kind(),
        ErrorKind::Syntax,
        "{sql:?}: {}",
        error.message()
    );
}

/// Asserts that `sql` is rejected as unsupported. The message must name `construct`, and the
/// span must cover exactly `text`.
fn assert_unsupported(sql: &str, construct: &str, text: &str) {
    let error = parse_err(sql);
    assert_eq!(
        error.kind(),
        ErrorKind::Unsupported,
        "{sql:?}: {}",
        error.message()
    );
    assert!(
        error.message().contains(construct),
        "{sql:?}: message {:?} should name {construct:?}",
        error.message()
    );
    let span = error
        .span()
        .unwrap_or_else(|| panic!("{sql:?}: unsupported error has no span"));
    assert_eq!(slice(sql, span), text, "{sql:?}: wrong span");
}

fn assert_limit(sql: &str, limits: &Limits) {
    match parse(sql, limits) {
        Ok(parsed) => panic!("parsed to {:?}, expected a limit error", parsed.statement),
        Err(error) => assert_eq!(
            error.kind(),
            ErrorKind::LimitExceeded,
            "{}",
            error.message()
        ),
    }
}

/// Runs `f` on a thread with a small stack. A stack overflow aborts the test process, so a
/// passing test shows the recursion stayed within the limits.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(f)
        .expect("spawn small-stack thread")
        .join()
        .expect("small-stack test panicked");
}

// ---------------------------------------------------------------------------
// CREATE TABLE and DROP TABLE
// ---------------------------------------------------------------------------

#[test]
fn create_table_with_column_constraints() {
    let sql = "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT NOT NULL, note TEXT NULL)";
    let create = create(sql);
    assert!(!create.if_not_exists);
    assert_eq!(create.table.name.name, "users");
    assert!(create.table.schema.is_none());
    assert_eq!(create.primary_key, None);
    let [id, name, note] = create.columns.as_slice() else {
        panic!("three columns expected");
    };
    assert_eq!(id.name.name, "id");
    assert!(id.primary_key);
    assert_eq!(id.not_null, None);
    assert_eq!(name.not_null, Some(true));
    assert_eq!(note.not_null, Some(false));
    assert_eq!(slice(sql, id.span), "id BIGINT PRIMARY KEY");
    assert_eq!(slice(sql, name.span), "name TEXT NOT NULL");
    assert_eq!(slice(sql, create.span), sql);
}

#[test]
fn create_table_if_not_exists_and_schema_qualified_name() {
    let sql = "create table if not exists Main.Things (k int primary key)";
    let create = create(sql);
    assert!(create.if_not_exists);
    assert_eq!(
        create.table.schema.as_ref().map(|s| s.name.as_str()),
        Some("main")
    );
    assert_eq!(create.table.name.name, "things");
    assert_eq!(slice(sql, create.table.span), "Main.Things");
}

#[test]
fn every_type_name_and_synonym_maps() {
    let cases = [
        ("BOOLEAN", TypeName::Boolean),
        ("TINYINT", TypeName::TinyInt),
        ("SMALLINT", TypeName::SmallInt),
        ("INT", TypeName::Integer),
        ("INTEGER", TypeName::Integer),
        ("BIGINT", TypeName::BigInt),
        ("UBIGINT", TypeName::UBigInt),
        ("REAL", TypeName::Real),
        ("FLOAT", TypeName::Real),
        ("DOUBLE", TypeName::Double),
        ("DOUBLE PRECISION", TypeName::Double),
        ("TEXT", TypeName::Text),
        ("VARCHAR", TypeName::Text),
        ("BLOB", TypeName::Blob),
        ("BYTEA", TypeName::Blob),
    ];
    for (sql_type, expected) in cases {
        let sql = format!("CREATE TABLE t (c {sql_type} PRIMARY KEY)");
        let create = create(&sql);
        let column = &create.columns[0];
        assert_eq!(column.type_name, expected, "{sql_type}");
        assert_eq!(
            slice(&sql, column.type_span),
            sql_type,
            "span of {sql_type}"
        );
    }
}

#[test]
fn varchar_without_length_is_accepted() {
    let create = create("CREATE TABLE t (a VARCHAR PRIMARY KEY)");
    assert_eq!(create.columns[0].type_name, TypeName::Text);
}

#[test]
fn column_defaults_accept_signed_literals() {
    let sql = "CREATE TABLE t (a BIGINT PRIMARY KEY DEFAULT -5, b TEXT DEFAULT 'it''s', \
               c DOUBLE DEFAULT +1.5, d BOOLEAN DEFAULT TRUE, e BLOB DEFAULT X'0aFF', \
               f UBIGINT DEFAULT 18446744073709551615, g INT DEFAULT NULL)";
    let create = create(sql);
    let defaults: Vec<&Expr> = create
        .columns
        .iter()
        .map(|c| c.default.as_ref().expect("default present"))
        .collect();
    assert_eq!(show(defaults[0]), "(neg 5)");
    assert_eq!(slice(sql, defaults[0].span), "-5");
    assert_eq!(show(defaults[1]), "'it's'");
    assert_eq!(show(defaults[2]), "(pos 1.5)");
    assert_eq!(show(defaults[3]), "true");
    assert_eq!(show(defaults[4]), "blob2");
    assert_eq!(show(defaults[5]), "18446744073709551615");
    assert_eq!(show(defaults[6]), "NULL");
    assert!(create.columns[1..].iter().all(|c| !c.primary_key));
}

#[test]
fn default_rejects_non_constants_and_double_signs() {
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT a)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT ?)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT -)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT - -1)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT (1))");
}

#[test]
fn table_level_primary_key() {
    let sql = "CREATE TABLE t (a INT, b INT, c TEXT, PRIMARY KEY (a, b))";
    let create = create(sql);
    assert_eq!(create.columns.len(), 3);
    assert!(create.columns.iter().all(|c| !c.primary_key));
    let key: Vec<&str> = create
        .primary_key
        .as_ref()
        .expect("table key")
        .iter()
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(key, ["a", "b"]);
}

#[test]
fn key_rules_are_enforced() {
    let no_key = parse_err("CREATE TABLE t (a INT)");
    assert_eq!(no_key.kind(), ErrorKind::Semantic);
    assert!(no_key.message().contains("no PRIMARY KEY"));

    let both = parse_err("CREATE TABLE t (a INT PRIMARY KEY, b INT, PRIMARY KEY (b))");
    assert_eq!(both.kind(), ErrorKind::Semantic);
    assert!(both.message().contains("both"));

    let two_columns = parse_err("CREATE TABLE t (a INT PRIMARY KEY, b INT PRIMARY KEY)");
    assert_eq!(two_columns.kind(), ErrorKind::Semantic);

    let two_tables = parse_err("CREATE TABLE t (a INT, b INT, PRIMARY KEY (a), PRIMARY KEY (b))");
    assert_eq!(two_tables.kind(), ErrorKind::Semantic);

    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY PRIMARY KEY)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY, PRIMARY KEY ())");
}

#[test]
fn column_constraint_duplicates_are_errors() {
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY NOT NULL NOT NULL)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY NULL NOT NULL)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY DEFAULT 1 DEFAULT 2)");
}

#[test]
fn create_table_element_errors() {
    assert_syntax("CREATE TABLE t ()");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY");
    assert_syntax("CREATE TABLE t (a PRIMARY KEY)");
    assert_syntax("CREATE TABLE t (a INT PRIMARY KEY, )");
    assert_syntax("CREATE TABLE t (a FLOATY PRIMARY KEY)");
    // A reserved word is not a column name, but a quoted identifier may be any name.
    assert_syntax("CREATE TABLE t (key INT PRIMARY KEY)");
    let create = create("CREATE TABLE t (\"key\" INT PRIMARY KEY)");
    assert_eq!(create.columns[0].name.name, "key");
}

#[test]
fn unsupported_column_types_and_constraints() {
    assert_unsupported(
        "CREATE TABLE t (a DECIMAL PRIMARY KEY)",
        "DECIMAL",
        "DECIMAL",
    );
    assert_unsupported(
        "CREATE TABLE t (a numeric(10, 2) PRIMARY KEY)",
        "NUMERIC",
        "numeric",
    );
    assert_unsupported(
        "CREATE TABLE t (a VARCHAR(10) PRIMARY KEY)",
        "VARCHAR(n)",
        "VARCHAR(10)",
    );
    // UNIQUE, CHECK and REFERENCES are supported; the referential actions and
    // deferred checking they could carry are not.
    assert_unsupported(
        "CREATE TABLE t (a INT PRIMARY KEY, b INT REFERENCES u (c) ON DELETE CASCADE)",
        "CASCADE",
        "CASCADE",
    );
    assert_unsupported(
        "CREATE TABLE t (a INT PRIMARY KEY, b INT REFERENCES u (c) ON DELETE SET NULL)",
        "SET NULL",
        "SET NULL",
    );
    assert_unsupported(
        "CREATE TABLE t (a INT PRIMARY KEY, b INT REFERENCES u (c) DEFERRABLE)",
        "deferred",
        "DEFERRABLE",
    );
}

#[test]
fn drop_table_forms() {
    let sql = "DROP TABLE t";
    let Statement::DropTable(DropTable {
        if_exists, table, ..
    }) = one(sql)
    else {
        panic!("DROP TABLE expected");
    };
    assert!(!if_exists);
    assert_eq!(table.name.name, "t");

    let sql = "drop table if exists S.Users;";
    let Statement::DropTable(drop) = one(sql) else {
        panic!("DROP TABLE expected");
    };
    assert!(drop.if_exists);
    assert_eq!(
        drop.table.schema.as_ref().map(|s| s.name.as_str()),
        Some("s")
    );
    assert_eq!(drop.table.name.name, "users");
    assert_eq!(slice(sql, drop.span), "drop table if exists S.Users");
}

#[test]
fn drop_table_requires_a_table_name() {
    assert_syntax("DROP TABLE");
    assert_syntax("DROP TABLE IF t");
    assert_syntax("DROP TABLE IF EXISTS");
}

// ---------------------------------------------------------------------------
// INSERT, SELECT, UPDATE, DELETE
// ---------------------------------------------------------------------------

#[test]
fn insert_forms() {
    let sql = "INSERT INTO t VALUES (1, 'a'), (2, NULL)";
    let Statement::Insert(Insert {
        columns,
        rows,
        table,
        ..
    }) = one(sql)
    else {
        panic!("INSERT expected");
    };
    assert!(columns.is_none());
    assert_eq!(table.name.name, "t");
    assert_eq!(rows.len(), 2);
    assert_eq!(show(&rows[0][0]), "1");
    assert_eq!(show(&rows[1][1]), "NULL");

    let sql = "INSERT INTO s.t (a, \"B\") VALUES (?, ?)";
    let parsed = parse_ok(sql);
    assert_eq!(parsed.parameter_count, 2);
    let Statement::Insert(insert) = parsed.statement else {
        panic!("INSERT expected");
    };
    let names: Vec<&str> = insert
        .columns
        .as_ref()
        .expect("column list")
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["a", "B"]);
    assert_eq!(show(&insert.rows[0][0]), "?0");
    assert_eq!(show(&insert.rows[0][1]), "?1");
    assert_eq!(slice(sql, insert.span), sql);
}

#[test]
fn insert_errors() {
    assert_syntax("INSERT INTO t () VALUES (1)");
    assert_syntax("INSERT INTO t VALUES ()");
    assert_syntax("INSERT INTO t (a) VALUES 1");
    assert_syntax("INSERT t VALUES (1)");
    assert_syntax("INSERT INTO t VALUES (1),");
    assert_unsupported(
        "INSERT INTO t SELECT * FROM u",
        "INSERT ... SELECT",
        "SELECT",
    );
    assert_unsupported(
        "INSERT INTO t VALUES (1) ON CONFLICT DO NOTHING",
        "ON",
        "ON",
    );
}

#[test]
fn select_items_and_aliases() {
    let select = select("SELECT * FROM t");
    assert!(matches!(
        select.items.as_slice(),
        [SelectItem::Wildcard { .. }]
    ));
    assert!(select.filter.is_none());
    assert!(select.limit.is_none() && select.offset.is_none());

    let sql = "SELECT a, b + 1 AS total, c \"Quoted Alias\", d e FROM t";
    let select = self::select(sql);
    assert_eq!(select.items.len(), 4);
    let aliases: Vec<Option<&str>> = select
        .items
        .iter()
        .map(|item| match item {
            SelectItem::Expr { alias, .. } => alias.as_ref().map(|a| a.name.as_str()),
            SelectItem::Wildcard { .. } => panic!("no wildcard expected"),
        })
        .collect();
    assert_eq!(
        aliases,
        [None, Some("total"), Some("Quoted Alias"), Some("e")]
    );
    assert_eq!(select.from.name.name, "t");
}

#[test]
fn select_distinct_group_by_having_and_function_calls() {
    let sql = "SELECT DISTINCT a, count(*), Sum(DISTINCT b + 1), max(c) total FROM t \
               WHERE a > 0 GROUP BY a, 2 HAVING count(*) > 1 ORDER BY a";
    let select = select(sql);
    assert!(select.distinct);
    let items: Vec<String> = select
        .items
        .iter()
        .map(|item| match item {
            SelectItem::Expr { expr, .. } => show(expr),
            SelectItem::Wildcard { .. } => "*".to_owned(),
        })
        .collect();
    assert_eq!(items, ["a", "count(*)", "sum(DISTINCT (+ b 1))", "max(c)"]);
    let groups: Vec<String> = select.group_by.iter().map(show).collect();
    assert_eq!(groups, ["a", "2"]);
    assert_eq!(
        show(select.having.as_ref().expect("having")),
        "(> count(*) 1)"
    );
    assert_eq!(select.order_by.len(), 1);
    let SelectItem::Expr { expr, .. } = &select.items[1] else {
        panic!("expression item");
    };
    assert_eq!(slice(sql, expr.span), "count(*)");

    let all = self::select("SELECT ALL a FROM t");
    assert!(!all.distinct);
    // Calls nest, take several arguments and keep their spans; the binder decides which exist.
    let call = expr_of("f(a, g(b, 1), (2))");
    assert_eq!(show(&call), "f(a, g(b, 1), (paren 2))");
    assert_eq!(show(&expr_of("f()")), "f()");
    assert_eq!(parse_err("SELECT f(a FROM t").kind(), ErrorKind::Syntax);
    assert_eq!(parse_err("SELECT f(a,) FROM t").kind(), ErrorKind::Syntax);
    assert_eq!(
        parse_err("SELECT a FROM t GROUP a").kind(),
        ErrorKind::Syntax
    );
}

#[test]
fn select_order_by() {
    let sql = "SELECT a, b FROM t WHERE a > 1 ORDER BY a DESC, 2, b + 1 ASC NULLS LAST, \
               c NULLS FIRST LIMIT 3";
    let select = select(sql);
    let items: Vec<(String, bool, Option<bool>)> = select
        .order_by
        .iter()
        .map(|item| (show(&item.expr), item.descending, item.nulls_first))
        .collect();
    assert_eq!(
        items,
        [
            ("a".to_owned(), true, None),
            ("2".to_owned(), false, None),
            ("(+ b 1)".to_owned(), false, Some(false)),
            ("c".to_owned(), false, Some(true)),
        ]
    );
    assert_eq!(slice(sql, select.order_by[2].span), "b + 1 ASC NULLS LAST");
    assert_eq!(show(select.limit.as_ref().expect("limit")), "3");
    assert!(self::select("SELECT a FROM t").order_by.is_empty());

    assert_eq!(
        parse_err("SELECT a FROM t ORDER a").kind(),
        ErrorKind::Syntax
    );
    assert_eq!(
        parse_err("SELECT a FROM t ORDER BY").kind(),
        ErrorKind::Syntax
    );
    assert_eq!(
        parse_err("SELECT a FROM t ORDER BY a NULLS").kind(),
        ErrorKind::Syntax
    );
    assert_eq!(
        parse_err("SELECT a FROM t LIMIT 1 ORDER BY a").kind(),
        ErrorKind::Unsupported
    );
}

#[test]
fn select_where_limit_offset() {
    let sql = "SELECT a FROM t WHERE a = 1 LIMIT 10 OFFSET 20";
    let select = select(sql);
    assert_eq!(show(select.filter.as_ref().expect("filter")), "(= a 1)");
    assert_eq!(show(select.limit.as_ref().expect("limit")), "10");
    assert_eq!(show(select.offset.as_ref().expect("offset")), "20");
    assert_eq!(slice(sql, select.span), sql);

    let select = self::select("SELECT a FROM t LIMIT ? OFFSET ?");
    assert_eq!(show(select.limit.as_ref().expect("limit")), "?0");
    assert_eq!(show(select.offset.as_ref().expect("offset")), "?1");
}

#[test]
fn limit_and_offset_take_integers_or_parameters() {
    assert_syntax("SELECT a FROM t LIMIT -1");
    assert_syntax("SELECT a FROM t LIMIT a");
    assert_syntax("SELECT a FROM t LIMIT 1 + 1");
    assert_syntax("SELECT a FROM t LIMIT 1.5");
    assert_syntax("SELECT a FROM t LIMIT 1 OFFSET 'x'");
    assert_syntax("SELECT a FROM t OFFSET 1");
}

#[test]
fn select_requires_from_and_rejects_bad_lists() {
    assert_syntax("SELECT 1");
    assert_syntax("SELECT *, a FROM t");
    assert_syntax("SELECT a, FROM t");
    assert_syntax("SELECT FROM t");
    assert_syntax("SELECT a FROM");
    assert_syntax("SELECT a FROM t WHERE");
}

#[test]
fn update_forms() {
    let sql = "UPDATE t SET a = 1, b = b + 2 WHERE c IS NULL";
    let Statement::Update(Update {
        assignments,
        filter,
        table,
        span,
    }) = one(sql)
    else {
        panic!("UPDATE expected");
    };
    assert_eq!(table.name.name, "t");
    assert_eq!(assignments.len(), 2);
    let Assignment {
        column,
        value,
        span: assignment_span,
    } = &assignments[1];
    assert_eq!(column.name, "b");
    assert_eq!(show(value), "(+ b 2)");
    assert_eq!(slice(sql, *assignment_span), "b = b + 2");
    assert_eq!(show(filter.as_ref().expect("filter")), "(IS NULL c)");
    assert_eq!(slice(sql, span), sql);

    let Statement::Update(update) = one("UPDATE s.t SET a = ?") else {
        panic!("UPDATE expected");
    };
    assert!(update.filter.is_none());
    assert_eq!(
        update.table.schema.as_ref().map(|s| s.name.as_str()),
        Some("s")
    );
}

#[test]
fn update_errors() {
    assert_syntax("UPDATE t SET");
    assert_syntax("UPDATE t SET a 1");
    assert_syntax("UPDATE t SET t.a = 1");
    assert_syntax("UPDATE t a = 1");
    assert_unsupported("UPDATE t SET a = 1 ORDER BY a", "ORDER BY", "ORDER");
}

#[test]
fn delete_forms() {
    let sql = "DELETE FROM t WHERE a < 5";
    let Statement::Delete(Delete { filter, table, .. }) = one(sql) else {
        panic!("DELETE expected");
    };
    assert_eq!(table.name.name, "t");
    assert_eq!(show(filter.as_ref().expect("filter")), "(< a 5)");

    let Statement::Delete(delete) = one("DELETE FROM t") else {
        panic!("DELETE expected");
    };
    assert!(delete.filter.is_none());
    assert_syntax("DELETE t WHERE a = 1");
    assert_syntax("DELETE FROM");
}

// ---------------------------------------------------------------------------
// Transactions
// ---------------------------------------------------------------------------

#[test]
fn begin_commit_forms() {
    assert!(matches!(one("BEGIN"), Statement::Begin { .. }));
    assert!(matches!(one("BEGIN TRANSACTION"), Statement::Begin { .. }));
    assert!(matches!(one("begin work"), Statement::Begin { .. }));
    assert!(matches!(one("COMMIT"), Statement::Commit { .. }));
    assert!(matches!(
        one("COMMIT TRANSACTION"),
        Statement::Commit { .. }
    ));
    assert!(matches!(one("commit work;"), Statement::Commit { .. }));
    assert_syntax("BEGIN TRANSACTION TRANSACTION");
}

#[test]
fn rollback_forms() {
    for sql in ["ROLLBACK", "ROLLBACK TRANSACTION", "ROLLBACK WORK"] {
        let Statement::Rollback { savepoint, .. } = one(sql) else {
            panic!("{sql:?} is not ROLLBACK");
        };
        assert!(savepoint.is_none(), "{sql:?}");
    }
    for sql in [
        "ROLLBACK TO sp",
        "ROLLBACK TO SAVEPOINT sp",
        "ROLLBACK TRANSACTION TO SAVEPOINT sp",
        "rollback work to savepoint SP",
    ] {
        let Statement::Rollback { savepoint, .. } = one(sql) else {
            panic!("{sql:?} is not ROLLBACK");
        };
        let name = savepoint.unwrap_or_else(|| panic!("{sql:?} has no savepoint"));
        assert_eq!(name.name, "sp", "{sql:?}");
    }
}

#[test]
fn savepoint_and_release_forms() {
    let sql = "SAVEPOINT Step1";
    let Statement::Savepoint { name, span } = one(sql) else {
        panic!("SAVEPOINT expected");
    };
    assert_eq!(name.name, "step1");
    assert_eq!(slice(sql, name.span), "Step1");
    assert_eq!(slice(sql, span), sql);

    let Statement::Release { name, .. } = one("RELEASE step1") else {
        panic!("RELEASE expected");
    };
    assert_eq!(name.name, "step1");
    let Statement::Release { name, .. } = one("RELEASE SAVEPOINT \"Step 1\"") else {
        panic!("RELEASE expected");
    };
    assert_eq!(name.name, "Step 1");

    assert_syntax("SAVEPOINT");
    assert_syntax("RELEASE SAVEPOINT");
    assert_syntax("ROLLBACK TO");
}

// ---------------------------------------------------------------------------
// Unsupported constructs
// ---------------------------------------------------------------------------

#[test]
fn unsupported_query_clauses() {
    assert_unsupported("SELECT a FROM t RIGHT JOIN u ON t.a = u.a", "JOIN", "RIGHT");
    assert_unsupported("SELECT a FROM t FULL JOIN u ON t.a = u.a", "JOIN", "FULL");
    assert_unsupported("SELECT a FROM t NATURAL JOIN u", "JOIN", "NATURAL");
    assert_unsupported("SELECT a FROM t JOIN u USING (a)", "USING", "USING");
    assert_unsupported("SELECT a FROM t, u", "comma join", ",");
    assert_unsupported("SELECT a FROM t UNION SELECT b FROM u", "UNION", "UNION");
    assert_unsupported(
        "SELECT a FROM t INTERSECT SELECT b FROM u",
        "INTERSECT",
        "INTERSECT",
    );
    assert_unsupported("SELECT a FROM t EXCEPT SELECT b FROM u", "EXCEPT", "EXCEPT");
    assert_unsupported("SELECT 1 UNION SELECT 2 FROM t", "UNION", "UNION");
    assert_unsupported(
        "WITH x AS (SELECT 1 FROM t) SELECT a FROM x",
        "WITH",
        "WITH",
    );
    assert_unsupported("SELECT a FROM t RETURNING a", "RETURNING", "RETURNING");
    assert_unsupported("UPDATE t SET a = 1 RETURNING a", "RETURNING", "RETURNING");
}

#[test]
fn unsupported_expressions() {
    assert_unsupported("SELECT a FROM t WHERE a IN (1, 2)", "IN", "IN");
    assert_unsupported("SELECT a FROM t WHERE a NOT IN (1, 2)", "NOT IN", "NOT");
    assert_unsupported(
        "SELECT a FROM t WHERE a BETWEEN 1 AND 2",
        "BETWEEN",
        "BETWEEN",
    );
    assert_unsupported(
        "SELECT a FROM t WHERE a NOT BETWEEN 1 AND 2",
        "NOT BETWEEN",
        "NOT",
    );
    assert_unsupported("SELECT a FROM t WHERE a LIKE 'x%'", "LIKE", "LIKE");
    assert_unsupported("SELECT a FROM t WHERE a NOT LIKE 'x%'", "NOT LIKE", "NOT");
    assert_unsupported("SELECT CAST(a AS INT) FROM t", "CAST", "CAST");
    assert_unsupported("SELECT (SELECT 1 FROM t) FROM t", "subquery", "SELECT");
    assert_unsupported("SELECT a FROM (SELECT 1 FROM t)", "subquery", "(");
    assert_unsupported("SELECT EXISTS (SELECT 1 FROM t) FROM t", "EXISTS", "EXISTS");
    assert_unsupported("SELECT a FROM t WHERE a IN (SELECT b FROM u)", "IN", "IN");
}

#[test]
fn unsupported_ddl_and_statements() {
    assert_unsupported("CREATE INDEX i ON t (a DESC)", "DESC index columns", "DESC");
    assert_unsupported(
        "CREATE VIEW v AS SELECT a FROM t",
        "CREATE VIEW",
        "CREATE VIEW",
    );
    assert_unsupported("DROP VIEW v", "DROP VIEW", "DROP VIEW");
    assert_unsupported("ALTER TABLE t ADD COLUMN c INT", "ALTER TABLE", "ALTER");
    assert_unsupported("alter table t drop column c", "ALTER TABLE", "alter");
}

#[test]
fn unknown_statements_are_syntax_errors() {
    assert_syntax("");
    assert_syntax("   ");
    assert_syntax("VACUUM");
    assert_syntax("PRAGMA x");
    assert_syntax("SELECT");
    assert_syntax("CREATE TEMP TABLE t (a INT PRIMARY KEY)");
}

// ---------------------------------------------------------------------------
// Trailing input, empty input and scripts
// ---------------------------------------------------------------------------

#[test]
fn trailing_input_is_an_error() {
    assert_syntax("SELECT a FROM t AS");
    assert_syntax("SELECT a FROM t;;");
    assert_syntax("SELECT a FROM t; SELECT b FROM u");
    assert_syntax("BEGIN; COMMIT");
    assert_syntax("SELECT a FROM t )");
    assert_syntax("SELECT a FROM t SELECT b FROM u");
    assert_syntax("SELECT a FROM t x y");
}

#[test]
fn empty_input_is_an_error_at_the_end() {
    for sql in ["", "  \n\t", "-- only a comment", "/* block */", ";", " ; "] {
        let error = parse_err(sql);
        assert_eq!(error.kind(), ErrorKind::Syntax, "{sql:?}");
    }
    let sql = "-- only a comment";
    let error = parse_err(sql);
    let end = sql.len() as u32;
    assert_eq!(error.span(), Some(Span::new(end, end)));
}

#[test]
fn script_splits_statements_and_skips_empty_ones() {
    let statements = parse_script(
        ";; SELECT a FROM t; ; BEGIN; COMMIT;\n DELETE FROM t WHERE a = ?;;",
        &Limits::DEFAULT,
    )
    .expect("script parses");
    assert_eq!(statements.len(), 4);
    assert!(matches!(statements[0].statement, Statement::Select(_)));
    assert!(matches!(statements[1].statement, Statement::Begin { .. }));
    assert!(matches!(statements[2].statement, Statement::Commit { .. }));
    assert!(matches!(statements[3].statement, Statement::Delete(_)));
    assert_eq!(statements[3].parameter_count, 1);
}

#[test]
fn script_without_statements_is_empty() {
    assert!(
        parse_script("", &Limits::DEFAULT)
            .expect("empty")
            .is_empty()
    );
    assert!(
        parse_script(";;  ;", &Limits::DEFAULT)
            .expect("empty")
            .is_empty()
    );
    assert!(
        parse_script("-- nothing", &Limits::DEFAULT)
            .expect("empty")
            .is_empty()
    );
}

#[test]
fn script_error_reports_the_bad_statement() {
    let error = parse_script("SELECT a FROM t; SELECT FROM u", &Limits::DEFAULT)
        .expect_err("second statement is bad");
    assert_eq!(error.kind(), ErrorKind::Syntax);
    let sql = "SELECT a FROM t; SELECT FROM u";
    assert_eq!(slice(sql, error.span().expect("span")), "FROM");
}

#[test]
fn script_requires_semicolons_between_statements() {
    let error = parse_script("SELECT a FROM t SELECT b FROM u", &Limits::DEFAULT)
        .expect_err("needs a separator");
    assert_eq!(error.kind(), ErrorKind::Syntax);
}

// ---------------------------------------------------------------------------
// Expressions: precedence and associativity
// ---------------------------------------------------------------------------

#[test]
fn multiplication_binds_tighter_than_addition() {
    assert_eq!(shape("a + b * c"), "(+ a (* b c))");
    assert_eq!(shape("a * b + c"), "(+ (* a b) c)");
}

#[test]
fn subtraction_and_division_are_left_associative() {
    assert_eq!(shape("a - b - c"), "(- (- a b) c)");
    assert_eq!(shape("a / b / c"), "(/ (/ a b) c)");
    assert_eq!(shape("a * b % c / d"), "(/ (% (* a b) c) d)");
}

#[test]
fn not_binds_looser_than_comparison() {
    assert_eq!(shape("NOT a = b"), "(NOT (= a b))");
    assert_eq!(filter_show("NOT a = b AND c"), "(AND (NOT (= a b)) c)");
    assert_eq!(shape("NOT NOT a"), "(NOT (NOT a))");
}

#[test]
fn or_is_looser_than_and() {
    assert_eq!(shape("a OR b AND c"), "(OR a (AND b c))");
    assert_eq!(shape("a AND b OR c"), "(OR (AND a b) c)");
    assert_eq!(shape("a OR b OR c"), "(OR (OR a b) c)");
}

#[test]
fn concatenation_is_between_comparison_and_addition() {
    assert_eq!(shape("a || b + c"), "(|| a (+ b c))");
    assert_eq!(shape("a + b || c"), "(|| (+ a b) c)");
    assert_eq!(shape("a || b || c"), "(|| (|| a b) c)");
    assert_eq!(filter_show("a || b = c"), "(= (|| a b) c)");
}

#[test]
fn unary_operators_bind_tighter_than_multiplication() {
    assert_eq!(shape("-a * b"), "(* (neg a) b)");
    assert_eq!(shape("- -a"), "(neg (neg a))");
    assert_eq!(shape("+a + -b"), "(+ (pos a) (neg b))");
    assert_eq!(shape("-(a)"), "(neg (paren a))");
}

#[test]
fn is_null_postfix_binds_at_comparison_level() {
    assert_eq!(
        filter_show("x IS NOT NULL AND y"),
        "(AND (IS NOT NULL x) y)"
    );
    assert_eq!(filter_show("x IS NULL"), "(IS NULL x)");
    assert_eq!(filter_show("NOT x IS NULL"), "(NOT (IS NULL x))");
    assert_eq!(filter_show("a + 1 IS NULL"), "(IS NULL (+ a 1))");
    assert_eq!(filter_show("a || b IS NULL"), "(IS NULL (|| a b))");
    assert_eq!(
        filter_show("a IS NULL OR b < c"),
        "(OR (IS NULL a) (< b c))"
    );
}

#[test]
fn comparisons_are_non_associative() {
    for sql in [
        "SELECT a FROM t WHERE a < b < c",
        "SELECT a FROM t WHERE a = b = c",
        "SELECT a FROM t WHERE a = b <> c",
        "SELECT a FROM t WHERE a = b IS NULL",
        "SELECT a FROM t WHERE a IS NULL IS NULL",
        "SELECT a FROM t WHERE a IS NULL = b",
    ] {
        let error = parse_err(sql);
        assert_eq!(error.kind(), ErrorKind::Syntax, "{sql:?}");
        assert!(
            error.message().contains("chained"),
            "{sql:?}: {}",
            error.message()
        );
    }
}

#[test]
fn parenthesized_comparisons_compose() {
    assert_eq!(filter_show("(a < b) < c"), "(< (paren (< a b)) c)");
    assert_eq!(filter_show("a < b AND b < c"), "(AND (< a b) (< b c))");
    assert_eq!(filter_show("a = b OR c = d"), "(OR (= a b) (= c d))");
}

#[test]
fn comparison_operators_and_spellings() {
    assert_eq!(shape("a <> b"), "(<> a b)");
    assert_eq!(shape("a != b"), "(<> a b)");
    assert_eq!(shape("a <= b"), "(<= a b)");
    assert_eq!(shape("a >= b"), "(>= a b)");
    assert_eq!(shape("a > b"), "(> a b)");
}

#[test]
fn parentheses_override_precedence() {
    assert_eq!(shape("(a + b) * c"), "(* (paren (+ a b)) c)");
    assert_eq!(shape("((a))"), "(paren (paren a))");
}

#[test]
fn long_left_chains_keep_left_associativity() {
    let terms: Vec<String> = (0..100).map(|i| format!("c{i}")).collect();
    let expr = expr_of(&terms.join(" + "));
    // Walk the left spine from the outermost node: each right operand is the next term.
    let mut node = &expr;
    for i in (1..100).rev() {
        let ExprKind::Binary { op, left, right } = &node.kind else {
            panic!("binary node expected at term {i}");
        };
        assert_eq!(*op, BinaryOp::Add);
        assert_eq!(show(right), format!("c{i}"));
        node = &**left;
    }
    assert_eq!(show(node), "c0");
}

#[test]
fn literal_forms() {
    assert_eq!(shape("1"), "1");
    assert_eq!(shape("18446744073709551615"), "18446744073709551615");
    assert_eq!(shape("1.5"), "1.5");
    assert_eq!(shape("1.5e10"), "1.5e10");
    assert_eq!(shape(".5"), ".5");
    assert_eq!(shape("2E-3"), "2E-3");
    assert_eq!(shape("'it''s'"), "'it's'");
    assert_eq!(shape("''"), "''");
    assert_eq!(shape("X'00ff'"), "blob2");
    assert_eq!(shape("x''"), "blob0");
    assert_eq!(shape("TRUE"), "true");
    assert_eq!(shape("false"), "false");
    assert_eq!(shape("NULL"), "NULL");
    assert_eq!(shape("- 9223372036854775808"), "(neg 9223372036854775808)");
}

#[test]
fn string_literals_unescape_and_span_lines() {
    let expr = expr_of("'it''s'");
    assert_eq!(
        expr.kind,
        ExprKind::Literal(Literal::String("it's".to_owned()))
    );
    let expr = expr_of("'line one\nline two'");
    assert_eq!(
        expr.kind,
        ExprKind::Literal(Literal::String("line one\nline two".to_owned()))
    );
    let expr = expr_of("'é ü'");
    assert_eq!(
        expr.kind,
        ExprKind::Literal(Literal::String("é ü".to_owned()))
    );
}

#[test]
fn numeric_boundaries() {
    let expr = expr_of("18446744073709551615");
    assert_eq!(expr.kind, ExprKind::Literal(Literal::Integer(u64::MAX)));

    // One past u64::MAX is a lexer error, not a wrapped value.
    let error = parse_err("SELECT 18446744073709551616 FROM t");
    assert_eq!(error.kind(), ErrorKind::MalformedLiteral);

    // The minimum i64 is a negated magnitude. The binder folds the sign.
    let expr = expr_of("-9223372036854775808");
    let ExprKind::Unary { op, operand } = expr.kind else {
        panic!("unary expected");
    };
    assert_eq!(op, UnaryOp::Neg);
    assert_eq!(
        operand.kind,
        ExprKind::Literal(Literal::Integer(9_223_372_036_854_775_808))
    );
}

#[test]
fn reversed_decimal_pairs_are_rejected() {
    assert_syntax("SELECT 1..2 FROM t");
    assert_syntax("SELECT a FROM t WHERE 1..2 = a");
}

#[test]
fn identifiers_fold_case_and_quoted_names_are_exact() {
    assert_eq!(shape("MiXeD"), "mixed");
    assert_eq!(shape("\"MiXeD\""), "MiXeD");
    assert_eq!(shape("\"a\"\"b\""), "a\"b");
    assert_eq!(shape("T.Col"), "t.col");
    assert_eq!(shape("\"S\".\"C\""), "S.C");
    assert_eq!(shape("\"select\""), "select");
}

#[test]
fn column_references_are_at_most_two_part() {
    assert_syntax("SELECT a.b.c FROM t");
    assert_syntax("SELECT a. FROM t");
    assert_syntax("SELECT t.* FROM t");
}

#[test]
fn keywords_are_not_column_names() {
    assert_syntax("SELECT select FROM t");
    assert_syntax("SELECT a FROM select");
    assert_syntax("SELECT a FROM t WHERE null.x = 1");
}

#[test]
fn is_is_followed_by_null_or_not_null() {
    assert_syntax("SELECT a FROM t WHERE a IS TRUE");
    assert_syntax("SELECT a FROM t WHERE a IS NOT");
    assert_syntax("SELECT a FROM t WHERE a IS");
}

#[test]
fn expression_errors_are_syntax_errors() {
    assert_syntax("SELECT (1 FROM t");
    assert_syntax("SELECT () FROM t");
    assert_syntax("SELECT 1 + FROM t");
    assert_syntax("SELECT * 2 FROM t");
    assert_syntax("SELECT a b c FROM t");
    assert_syntax("SELECT NOT FROM t");
}

// ---------------------------------------------------------------------------
// Parameters
// ---------------------------------------------------------------------------

#[test]
fn positional_parameters_number_left_to_right() {
    let parsed = parse_ok("SELECT ?, ? FROM t WHERE a = ?");
    assert_eq!(parsed.parameter_count, 3);
    let Statement::Select(select) = parsed.statement else {
        panic!("SELECT expected");
    };
    let rendered: Vec<String> = select
        .items
        .iter()
        .map(|item| match item {
            SelectItem::Expr { expr, .. } => show(expr),
            SelectItem::Wildcard { .. } => panic!("no wildcard"),
        })
        .collect();
    assert_eq!(rendered, ["?0", "?1"]);
    assert_eq!(show(select.filter.as_ref().expect("filter")), "(= a ?2)");
}

#[test]
fn numbered_parameters_map_to_zero_based_indexes() {
    let sql = "SELECT $2, $1 FROM t";
    let parsed = parse_ok(sql);
    assert_eq!(parsed.parameter_count, 2);
    let Statement::Select(select) = parsed.statement else {
        panic!("SELECT expected");
    };
    let SelectItem::Expr { expr: first, .. } = &select.items[0] else {
        panic!("expression expected");
    };
    let SelectItem::Expr { expr: second, .. } = &select.items[1] else {
        panic!("expression expected");
    };
    assert_eq!(show(first), "?1");
    assert_eq!(show(second), "?0");
    assert_eq!(slice(sql, first.span), "$2");

    // The count is the largest number, even when lower numbers are unused.
    assert_eq!(parse_ok("SELECT $3 FROM t").parameter_count, 3);
    assert_eq!(parse_ok("SELECT a FROM t").parameter_count, 0);
}

#[test]
fn parameters_in_every_clause() {
    assert_eq!(
        parse_ok("INSERT INTO t VALUES (?, ?), (?, ?)").parameter_count,
        4
    );
    assert_eq!(
        parse_ok("UPDATE t SET a = ?, b = ? WHERE c = ?").parameter_count,
        3
    );
    assert_eq!(parse_ok("DELETE FROM t WHERE a = ?").parameter_count, 1);
    assert_eq!(
        parse_ok("SELECT a FROM t LIMIT ? OFFSET ?").parameter_count,
        2
    );
}

#[test]
fn parameters_are_numbered_per_statement_in_a_script() {
    let statements = parse_script(
        "SELECT ?, ? FROM t; SELECT $1 FROM t; SELECT ? FROM t",
        &Limits::DEFAULT,
    )
    .expect("script parses");
    let counts: Vec<u32> = statements.iter().map(|s| s.parameter_count).collect();
    assert_eq!(counts, [2, 1, 1]);
    let Statement::Select(third) = &statements[2].statement else {
        panic!("SELECT expected");
    };
    let SelectItem::Expr { expr, .. } = &third.items[0] else {
        panic!("expression expected");
    };
    assert_eq!(show(expr), "?0");
}

#[test]
fn mixing_positional_and_numbered_parameters_is_an_error() {
    assert_syntax("SELECT ?, $1 FROM t");
    assert_syntax("SELECT $1, ? FROM t");
    assert_syntax("INSERT INTO t VALUES (?, $2)");
    let sql = "SELECT $1 FROM t WHERE a = ?";
    let error = parse_err(sql);
    assert_eq!(slice(sql, error.span().expect("span")), "?");
}

#[test]
fn parameter_limit_is_enforced() {
    let limits = Limits {
        max_parameters: 2,
        ..Limits::DEFAULT
    };
    assert!(parse("SELECT ?, ? FROM t", &limits).is_ok());
    assert_limit("SELECT ?, ?, ? FROM t", &limits);
    assert!(parse("SELECT $2 FROM t", &limits).is_ok());
    // `$3` is outside `1..=max_parameters`, which the lexer rejects.
    let error = parse("SELECT $3 FROM t", &limits).expect_err("out of range");
    assert_eq!(error.kind(), ErrorKind::MalformedLiteral);

    let placeholders = vec!["?"; 1025].join(", ");
    assert_limit(&format!("SELECT {placeholders} FROM t"), &Limits::DEFAULT);
    let placeholders = vec!["?"; 1024].join(", ");
    assert_eq!(
        parse_ok(&format!("SELECT {placeholders} FROM t")).parameter_count,
        1024
    );
}

// ---------------------------------------------------------------------------
// List and row limits
// ---------------------------------------------------------------------------

#[test]
fn list_limits_are_enforced() {
    let limits = Limits {
        max_list_items: 2,
        max_insert_rows: 2,
        ..Limits::DEFAULT
    };
    assert!(parse("SELECT a, b FROM t", &limits).is_ok());
    assert_limit("SELECT a, b, c FROM t", &limits);
    assert_limit("UPDATE t SET a = 1, b = 2, c = 3", &limits);
    assert_limit("INSERT INTO t (a, b, c) VALUES (1, 2, 3)", &limits);
    assert_limit("INSERT INTO t VALUES (1, 2, 3)", &limits);
    assert_limit("INSERT INTO t VALUES (1), (2), (3)", &limits);
    assert_limit(
        "CREATE TABLE t (a INT, b INT, c INT, PRIMARY KEY (a))",
        &limits,
    );
    assert!(parse("INSERT INTO t VALUES (1), (2)", &limits).is_ok());
}

// ---------------------------------------------------------------------------
// Depth limits and deep input
// ---------------------------------------------------------------------------

#[test]
fn nesting_depth_boundary_is_exact() {
    on_small_stack(|| {
        let limits = Limits::DEFAULT;
        // 127 parentheses around a literal is 128 levels: the limit.
        let ok = format!("SELECT {}1{} FROM t", "(".repeat(127), ")".repeat(127));
        assert!(parse(&ok, &limits).is_ok());
        let too_deep = format!("SELECT {}1{} FROM t", "(".repeat(128), ")".repeat(128));
        assert_limit(&too_deep, &limits);

        let ok = format!("SELECT {}a FROM t", "NOT ".repeat(127));
        assert!(parse(&ok, &limits).is_ok());
        assert_limit(&format!("SELECT {}a FROM t", "NOT ".repeat(128)), &limits);

        let ok = format!("SELECT {}a FROM t", "- ".repeat(127));
        assert!(parse(&ok, &limits).is_ok());
        assert_limit(&format!("SELECT {}a FROM t", "- ".repeat(128)), &limits);
    });
}

#[test]
fn left_chain_length_limit_is_the_depth_limit() {
    on_small_stack(|| {
        // A chain of n terms has tree height n, so 128 terms is the limit.
        let chain = |n: usize| format!("SELECT {} FROM t", vec!["1"; n].join(" + "));
        assert!(parse(&chain(128), &Limits::DEFAULT).is_ok());
        assert_limit(&chain(129), &Limits::DEFAULT);
    });
}

#[test]
fn deep_input_is_a_controlled_error_on_a_small_stack() {
    on_small_stack(|| {
        let limits = big_limits();
        let n = 100_000;

        let parens = format!("SELECT {}1{} FROM t", "(".repeat(n), ")".repeat(n));
        assert_limit(&parens, &limits);
        let unclosed = format!("SELECT {}1 FROM t", "(".repeat(n));
        assert_limit(&unclosed, &limits);

        // Written with spaces: `--` would start a line comment.
        let negatives = format!("SELECT {}1 FROM t", "- ".repeat(n));
        assert_limit(&negatives, &limits);
        let mixed = format!("SELECT {}1 FROM t", "-(".repeat(n / 2));
        assert_limit(&mixed, &limits);

        let nots = format!("SELECT {}a FROM t", "NOT ".repeat(n));
        assert_limit(&nots, &limits);
        let filter = format!("SELECT a FROM t WHERE {}a", "NOT ".repeat(n));
        assert_limit(&filter, &limits);

        // A left chain is iterative in the parser, but its tree would be n levels deep.
        let chain = format!("SELECT {} FROM t", vec!["1"; n].join("+"));
        assert_limit(&chain, &limits);

        // A right-nested chain recurses through the depth counter.
        let right = format!(
            "SELECT {}1{} FROM t",
            "1+(".repeat(n / 4),
            ")".repeat(n / 4)
        );
        assert_limit(&right, &limits);

        // Deep input in a script is also bounded.
        let script = format!("SELECT 1 FROM t; SELECT {}1 FROM t", "(".repeat(n));
        assert!(parse_script(&script, &limits).is_err());
    });
}

#[test]
fn deep_error_after_nesting_drops_the_partial_tree_safely() {
    on_small_stack(|| {
        // The parser builds a deep partial tree, then fails. The error path must drop it.
        let sql = format!("SELECT {}1 + FROM t", "-".repeat(120));
        assert_syntax_or_limit(&sql);
        let sql = format!("SELECT {}1 FROM", "(".repeat(100));
        assert_syntax_or_limit(&sql);
    });
}

fn assert_syntax_or_limit(sql: &str) {
    let error = parse(sql, &Limits::DEFAULT).expect_err("input is invalid");
    assert!(
        matches!(error.kind(), ErrorKind::Syntax | ErrorKind::LimitExceeded),
        "{sql:?}: {:?}",
        error.kind()
    );
}

// ---------------------------------------------------------------------------
// Spans
// ---------------------------------------------------------------------------

/// Asserts that every node's span is valid for `sql` and lies inside its parent's span.
fn check_expr_spans(sql: &str, expr: &Expr) {
    assert!(
        expr.span.slice(sql).is_some(),
        "span {:?} invalid in {sql:?}",
        expr.span
    );
    let within = |child: Span| child.start >= expr.span.start && child.end <= expr.span.end;
    match &expr.kind {
        ExprKind::Unary { operand, .. } | ExprKind::IsNull { operand, .. } => {
            assert!(within(operand.span));
            check_expr_spans(sql, operand);
        }
        ExprKind::Binary { left, right, .. } => {
            assert!(within(left.span) && within(right.span));
            check_expr_spans(sql, left);
            check_expr_spans(sql, right);
        }
        ExprKind::Nested(inner) => {
            assert!(within(inner.span));
            check_expr_spans(sql, inner);
        }
        ExprKind::Function { args, .. } => {
            for arg in args {
                assert!(within(arg.span));
                check_expr_spans(sql, arg);
            }
        }
        ExprKind::Literal(_) | ExprKind::Parameter(_) | ExprKind::Column { .. } => {}
    }
}

#[test]
fn expression_spans_cover_exactly_their_source() {
    let cases = [
        "a + b * c",
        "-a * b",
        "NOT a = b",
        "x IS NOT NULL",
        "(a + b)",
        "t.c",
        "'it''s'",
        "?",
        "$2",
        "X'0A'",
        "1.5e3",
        "\"Quoted\".\"Col\"",
        "- - a",
    ];
    for source in cases {
        let sql = format!("SELECT {source} FROM t");
        let Statement::Select(select) = one(&sql) else {
            panic!("SELECT expected");
        };
        let SelectItem::Expr { expr, .. } = &select.items[0] else {
            panic!("expression expected");
        };
        assert_eq!(slice(&sql, expr.span), source, "span of {source:?}");
        check_expr_spans(&sql, expr);
    }
}

#[test]
fn binary_spans_are_left_start_to_right_end() {
    let sql = "SELECT a + b * c FROM t";
    let Statement::Select(select) = one(sql) else {
        panic!("SELECT expected");
    };
    let SelectItem::Expr { expr, .. } = &select.items[0] else {
        panic!("expression expected");
    };
    let ExprKind::Binary { left, right, .. } = &expr.kind else {
        panic!("binary expected");
    };
    assert_eq!(slice(sql, left.span), "a");
    assert_eq!(slice(sql, right.span), "b * c");
    assert_eq!(slice(sql, expr.span), "a + b * c");
}

#[test]
fn postfix_and_nested_spans() {
    let sql = "SELECT a FROM t WHERE (x) IS NOT NULL";
    let select = select(sql);
    let filter = select.filter.expect("filter");
    assert_eq!(slice(sql, filter.span), "(x) IS NOT NULL");
    let ExprKind::IsNull { operand, .. } = &filter.kind else {
        panic!("IS NULL expected");
    };
    assert_eq!(slice(sql, operand.span), "(x)");
}

#[test]
fn statement_spans_exclude_the_semicolon_and_comments() {
    let cases = [
        "SELECT a FROM t",
        "INSERT INTO t VALUES (1)",
        "UPDATE t SET a = 1",
        "DELETE FROM t",
        "CREATE TABLE t (a INT PRIMARY KEY)",
        "DROP TABLE IF EXISTS t",
        "BEGIN WORK",
        "COMMIT",
        "ROLLBACK TO SAVEPOINT s",
        "SAVEPOINT s",
        "RELEASE s",
    ];
    for body in cases {
        let sql = format!("-- lead\n  {body} /* trail */ ;");
        let parsed = parse_ok(&sql);
        assert_eq!(slice(&sql, parsed.statement.span()), body, "{sql:?}");
    }
}

#[test]
fn identifier_spans_include_quotes() {
    let sql = "CREATE TABLE \"T 1\" (\"C\" INT PRIMARY KEY)";
    let create = create(sql);
    assert_eq!(create.table.name.name, "T 1");
    assert_eq!(slice(sql, create.table.name.span), "\"T 1\"");
    assert_eq!(slice(sql, create.columns[0].name.span), "\"C\"");
}

// ---------------------------------------------------------------------------
// Property test: token soup and random bytes
// ---------------------------------------------------------------------------

/// A small deterministic PRNG (xorshift64), so the property tests need no `rand` crate.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const FRAGMENTS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "INSERT",
    "INTO",
    "VALUES",
    "UPDATE",
    "SET",
    "DELETE",
    "CREATE",
    "DROP",
    "TABLE",
    "IF",
    "NOT",
    "EXISTS",
    "PRIMARY",
    "KEY",
    "DEFAULT",
    "NULL",
    "IS",
    "AND",
    "OR",
    "LIMIT",
    "OFFSET",
    "AS",
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
    "TO",
    "SAVEPOINT",
    "RELEASE",
    "WORK",
    "TRANSACTION",
    "INT",
    "BIGINT",
    "TEXT",
    "DOUBLE",
    "PRECISION",
    "VARCHAR",
    "DECIMAL",
    "JOIN",
    "GROUP",
    "BY",
    "ORDER",
    "UNION",
    "WITH",
    "IN",
    "BETWEEN",
    "LIKE",
    "CAST",
    "DISTINCT",
    "a",
    "b",
    "t",
    "\"q\"",
    "\"\"",
    "1",
    "0",
    "18446744073709551616",
    "1.5",
    ".5",
    "1..2",
    "'x'",
    "''",
    "'it''s'",
    "X'00'",
    "X'0'",
    "?",
    "$1",
    "$2",
    "$0",
    "$",
    "(",
    ")",
    ",",
    ";",
    ".",
    "+",
    "-",
    "*",
    "/",
    "%",
    "=",
    "<",
    "<=",
    "<>",
    "!=",
    ">",
    ">=",
    "||",
    "|",
    "!",
    "--c\n",
    "/* c */",
    "/*",
    "\u{e9}",
    "\u{1F600}",
    "_",
    "é",
    "\t",
    "\n",
];

/// Checks one input through both entry points: no panic, and every error span or statement span
/// is valid for the source (in bounds and on character boundaries).
fn check_input(sql: &str) {
    let limits = Limits::DEFAULT;
    match parse_script(sql, &limits) {
        Ok(statements) => {
            for statement in statements {
                assert_valid_span(sql, statement.statement.span());
            }
        }
        Err(error) => {
            if let Some(span) = error.span() {
                assert_valid_span(sql, span);
            }
        }
    }
    match parse(sql, &limits) {
        Ok(parsed) => assert_valid_span(sql, parsed.statement.span()),
        Err(error) => {
            if let Some(span) = error.span() {
                assert_valid_span(sql, span);
            }
        }
    }
}

fn assert_valid_span(sql: &str, span: Span) {
    assert!(span.start <= span.end, "{span:?} is inverted in {sql:?}");
    assert!(
        span.slice(sql).is_some(),
        "{span:?} is out of bounds or not on character boundaries in {sql:?}"
    );
}

#[test]
fn random_token_soup_never_panics_and_spans_stay_in_bounds() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..2000 {
        let count = rng.below(40);
        let mut sql = String::new();
        for _ in 0..count {
            sql.push_str(FRAGMENTS[rng.below(FRAGMENTS.len())]);
            if rng.below(4) != 0 {
                sql.push(' ');
            }
        }
        check_input(&sql);
    }
}

#[test]
fn random_bytes_never_panic_and_spans_stay_in_bounds() {
    let mut rng = Rng(0xD1B5_4A32_D192_ED03);
    for _ in 0..1000 {
        let len = rng.below(64);
        let bytes: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let sql = String::from_utf8_lossy(&bytes).into_owned();
        check_input(&sql);
    }
}

#[test]
fn tokens_are_consumed_so_loops_terminate_on_repeated_separators() {
    // Each input is a single pathological shape. Reaching the assertion at all shows termination.
    for sql in [
        ";;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;",
        ",,,,,,,,,,,,,,,,,,,,,,,,,,,",
        "SELECT ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((",
        "CREATE TABLE t (,,,,,,,,,,,)",
        "INSERT INTO t VALUES (1),,,,(2)",
        "SELECT a FROM t WHERE a = = = =",
    ] {
        check_input(sql);
        assert!(parse_script(sql, &Limits::DEFAULT).is_err() || sql.starts_with(';'));
    }
}

#[test]
fn create_and_drop_index() {
    let Statement::CreateIndex(create) =
        one("create unique index if not exists by_email on app.users (email asc, id)")
    else {
        panic!("not CREATE INDEX");
    };
    assert!(create.unique && create.if_not_exists);
    assert_eq!(create.name.name, "by_email");
    assert_eq!(create.table.schema.as_ref().unwrap().name, "app");
    assert_eq!(create.table.name.name, "users");
    let columns: Vec<_> = create.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["email", "id"]);

    let Statement::CreateIndex(create) = one("CREATE INDEX i ON t (a)") else {
        panic!("not CREATE INDEX");
    };
    assert!(!create.unique && !create.if_not_exists && create.table.schema.is_none());

    let Statement::DropIndex(drop) = one("DROP INDEX IF EXISTS app.i") else {
        panic!("not DROP INDEX");
    };
    assert!(drop.if_exists);
    assert_eq!(drop.name.name.name, "i");

    assert_syntax("CREATE INDEX i t (a)");
    assert_syntax("CREATE INDEX i ON t ()");
    assert_syntax("CREATE UNIQUE TABLE t (a INT PRIMARY KEY)");
    assert_syntax("CREATE INDEX ON t (a)");
}

#[test]
fn explain_wraps_dml_only() {
    let parsed = parse("EXPLAIN SELECT a FROM t WHERE a = $1", &Limits::DEFAULT).unwrap();
    assert_eq!(parsed.parameter_count, 1);
    let Statement::Explain {
        statement, span, ..
    } = &parsed.statement
    else {
        panic!("{:?}", parsed.statement);
    };
    assert!(matches!(statement.as_ref(), Statement::Select(_)));
    assert_eq!(span.start, 0);
    for sql in [
        "explain insert into t values (1)",
        "EXPLAIN UPDATE t SET a = 1",
        "EXPLAIN DELETE FROM t",
    ] {
        assert!(matches!(
            parse(sql, &Limits::DEFAULT).unwrap().statement,
            Statement::Explain { .. }
        ));
    }
    for (sql, expected) in [
        ("EXPLAIN COSTS SELECT a FROM t", ExplainMode::Costs),
        ("explain costs delete from t", ExplainMode::Costs),
        (
            "EXPLAIN ANALYZE SELECT a FROM t WHERE a = $1",
            ExplainMode::Analyze,
        ),
        ("EXPLAIN SELECT a FROM t", ExplainMode::Plan),
    ] {
        let Statement::Explain { mode, .. } = parse(sql, &Limits::DEFAULT).unwrap().statement
        else {
            panic!("{sql}");
        };
        assert_eq!(mode, expected, "{sql}");
    }
    for sql in [
        "EXPLAIN COMMIT",
        "EXPLAIN EXPLAIN SELECT a FROM t",
        "EXPLAIN QUERY PLAN SELECT a FROM t",
        "EXPLAIN ANALYZE INSERT INTO t VALUES (1)",
        "EXPLAIN ANALYZE UPDATE t SET a = 1",
        "EXPLAIN COSTS ANALYZE SELECT a FROM t",
        "EXPLAIN ANALYZE ANALYZE",
    ] {
        let error = parse(sql, &Limits::DEFAULT).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported, "{sql}");
    }
}
