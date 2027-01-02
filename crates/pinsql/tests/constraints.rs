// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! UNIQUE, CHECK and FOREIGN KEY constraints through PinSQL.

use std::path::PathBuf;

use pincore::{
    database::TransactionConfig,
    relational::{Error as EngineError, RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("pinsql-constraints-{name}-{}", std::process::id()));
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
            database_id: [11; 16],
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

fn fail(session: &mut Session<'_>, sql: &str) -> pinsql::Error {
    match session.execute(sql, &[]) {
        Ok(result) => panic!("{sql} unexpectedly succeeded: {result:?}"),
        Err(error) => error,
    }
}

fn engine(error: &pinsql::Error) -> &EngineError {
    error
        .engine_error()
        .unwrap_or_else(|| panic!("not an engine error: {error}"))
}

fn count(session: &mut Session<'_>, sql: &str) -> usize {
    match run(session, sql) {
        QueryResult::Select { rows, .. } => rows.len(),
        other => panic!("{sql}: {other:?}"),
    }
}

#[test]
fn constraint_syntax_and_contextual_words() {
    let scratch = Scratch::new("syntax");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE p (id BIGINT PRIMARY KEY, check INT, constraint TEXT)",
    );
    // Column-level, named, and table-level forms. Contextual words remain usable as names.
    run(
        &mut s,
        "CREATE TABLE c (
            id BIGINT PRIMARY KEY,
            pid BIGINT REFERENCES p ON DELETE NO ACTION ON UPDATE RESTRICT,
            code TEXT UNIQUE,
            qty INT CONSTRAINT qty_positive CHECK (qty > 0),
            foreign INT,
            references TEXT,
            CONSTRAINT pair UNIQUE (code, qty),
            CHECK (qty < 1000 OR code IS NOT NULL),
            FOREIGN KEY (pid) REFERENCES p (id) MATCH SIMPLE
        )",
    );
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "c").unwrap();
    let definition = table.definition();
    let checks: Vec<_> = definition
        .checks()
        .iter()
        .map(|c| c.name().to_owned())
        .collect();
    assert_eq!(checks, ["qty_positive", "c_check"]);
    let keys: Vec<_> = definition
        .foreign_keys()
        .iter()
        .map(|f| f.name().to_owned())
        .collect();
    assert_eq!(keys, ["c_pid_fkey", "c_pid_fkey1"]);
    for name in ["c_code_key", "pair"] {
        assert!(definition.index(name).unwrap().is_constraint());
    }
    drop(table);
    drop(read);

    let rejected = [
        ("ON DELETE CASCADE", ErrorKind::Unsupported),
        ("ON UPDATE SET NULL", ErrorKind::Unsupported),
        ("ON DELETE SET DEFAULT", ErrorKind::Unsupported),
        ("DEFERRABLE", ErrorKind::Unsupported),
        ("MATCH FULL", ErrorKind::Unsupported),
        ("ON DELETE RESTRICT ON DELETE NO ACTION", ErrorKind::Syntax),
    ];
    for (suffix, kind) in rejected {
        let sql =
            format!("CREATE TABLE bad (id BIGINT PRIMARY KEY, pid BIGINT REFERENCES p {suffix})");
        assert_eq!(fail(&mut s, &sql).kind(), kind, "{sql}");
    }
    let invalid = [
        // Only the primary key can be referenced.
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT REFERENCES p (check))",
            ErrorKind::Unsupported,
        ),
        // Types must match the referenced key exactly.
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, pid INT REFERENCES p)",
            ErrorKind::TypeMismatch,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, pid BIGINT REFERENCES missing)",
            ErrorKind::UnknownTable,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT CHECK (x + 1))",
            ErrorKind::TypeMismatch,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT CHECK (y > 0))",
            ErrorKind::UnknownColumn,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT CHECK (x > $1))",
            ErrorKind::Semantic,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x REAL UNIQUE)",
            ErrorKind::Semantic,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT, UNIQUE (x, x))",
            ErrorKind::Semantic,
        ),
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT, CONSTRAINT k UNIQUE (x), CONSTRAINT k CHECK (x > 0))",
            ErrorKind::Semantic,
        ),
        (
            "CREATE TABLE bad (id BIGINT CONSTRAINT pk PRIMARY KEY)",
            ErrorKind::Unsupported,
        ),
        (
            "CREATE TABLE bad (CONSTRAINT pk PRIMARY KEY (id), id BIGINT)",
            ErrorKind::Unsupported,
        ),
        // The index named after a UNIQUE constraint must not already exist.
        (
            "CREATE TABLE bad (id BIGINT PRIMARY KEY, x INT CONSTRAINT c_code_key UNIQUE)",
            ErrorKind::Semantic,
        ),
    ];
    for (sql, kind) in invalid {
        let error = s.execute(sql, &[]).map(|_| ()).unwrap_err();
        assert_eq!(error.kind(), kind, "{sql}: {error}");
    }
    assert!(
        db.begin_read()
            .unwrap()
            .open_table("public", "bad")
            .is_err()
    );
}

#[test]
fn constraints_are_enforced_by_sql_statements() {
    let scratch = Scratch::new("enforce");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE p (id BIGINT PRIMARY KEY, name TEXT NOT NULL DEFAULT 'none')",
    );
    run(
        &mut s,
        "CREATE TABLE c (id BIGINT PRIMARY KEY, pid BIGINT REFERENCES p, code TEXT UNIQUE, \
         qty INT NOT NULL DEFAULT 1 CHECK (qty > 0))",
    );
    run(&mut s, "INSERT INTO p (id) VALUES (1), (2)");
    // DEFAULT and NOT NULL.
    run(&mut s, "INSERT INTO c (id, pid) VALUES (1, 1)");
    assert_eq!(count(&mut s, "SELECT id FROM c WHERE qty = 1"), 1);
    // A literal NULL is rejected when binding, a NULL parameter before execution.
    assert_eq!(
        fail(&mut s, "INSERT INTO c (id, qty) VALUES (2, NULL)").kind(),
        ErrorKind::Semantic
    );
    let error = s
        .execute("INSERT INTO c (id, qty) VALUES (2, $1)", &[Value::Null])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter, "{error}");
    // CHECK, on insert and update.
    assert!(matches!(
        engine(&fail(&mut s, "INSERT INTO c (id, qty) VALUES (2, 0)")),
        EngineError::CheckViolation(name) if name == "c_qty_check"
    ));
    assert!(matches!(
        engine(&fail(&mut s, "UPDATE c SET qty = qty - 5")),
        EngineError::CheckViolation(_)
    ));
    // UNIQUE: repeated NULLs are allowed.
    run(
        &mut s,
        "INSERT INTO c (id, code) VALUES (3, 'a'), (4, NULL), (5, NULL)",
    );
    assert!(matches!(
        engine(&fail(&mut s, "INSERT INTO c (id, code) VALUES (6, 'a')")),
        EngineError::UniqueViolation(name) if name == "c_code_key"
    ));
    // FOREIGN KEY, both sides.
    assert!(matches!(
        engine(&fail(&mut s, "INSERT INTO c (id, pid) VALUES (7, 9)")),
        EngineError::ForeignKeyViolation(name) if name == "c_pid_fkey"
    ));
    assert!(matches!(
        engine(&fail(&mut s, "DELETE FROM p WHERE id = 1")),
        EngineError::ForeignKeyViolation(_)
    ));
    assert!(matches!(
        engine(&fail(&mut s, "UPDATE p SET id = 10 WHERE id = 1")),
        EngineError::ForeignKeyViolation(_)
    ));
    run(&mut s, "UPDATE p SET name = 'kept' WHERE id = 1");
    run(&mut s, "DELETE FROM p WHERE id = 2");
    // A failed statement inside a transaction leaves the transaction usable.
    run(&mut s, "BEGIN");
    run(&mut s, "INSERT INTO p (id) VALUES (3)");
    fail(&mut s, "INSERT INTO c (id, pid, qty) VALUES (8, 3, -1)");
    run(&mut s, "INSERT INTO c (id, pid) VALUES (8, 3)");
    fail(&mut s, "DELETE FROM p WHERE id = 3");
    run(&mut s, "COMMIT");
    assert_eq!(count(&mut s, "SELECT id FROM c WHERE pid = 3"), 1);
    // Prepared statements are checked on every execution.
    let mut insert = s
        .prepare("INSERT INTO c (id, pid, qty) VALUES ($1, $2, $3)")
        .unwrap();
    s.execute_prepared(
        &mut insert,
        &[Value::Int64(20), Value::Int64(1), Value::Int32(5)],
    )
    .unwrap();
    let error = s
        .execute_prepared(
            &mut insert,
            &[Value::Int64(21), Value::Int64(99), Value::Int32(5)],
        )
        .unwrap_err();
    assert!(matches!(
        engine(&error),
        EngineError::ForeignKeyViolation(_)
    ));
    let error = s
        .execute_prepared(
            &mut insert,
            &[Value::Int64(21), Value::Int64(1), Value::Int32(0)],
        )
        .unwrap_err();
    assert!(matches!(engine(&error), EngineError::CheckViolation(_)));
    // Constraint indexes cannot be dropped, and a referenced table cannot be dropped.
    assert!(matches!(
        engine(&fail(&mut s, "DROP INDEX c_code_key")),
        EngineError::InvalidDefinition(_)
    ));
    assert!(matches!(
        engine(&fail(&mut s, "DROP TABLE p")),
        EngineError::ForeignKeyViolation(_)
    ));
    run(&mut s, "DROP TABLE c");
    run(&mut s, "DROP TABLE p");
}

#[test]
fn constraint_index_backs_queries() {
    let scratch = Scratch::new("plan");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(&mut s, "CREATE TABLE p (id BIGINT PRIMARY KEY)");
    run(
        &mut s,
        "CREATE TABLE c (id BIGINT PRIMARY KEY, pid BIGINT REFERENCES p, code TEXT UNIQUE)",
    );
    let plan = |s: &mut Session<'_>, sql: &str| match run(s, sql) {
        QueryResult::Select { rows, .. } => rows
            .iter()
            .map(|row| format!("{:?}", row.get(0).unwrap().to_owned()))
            .collect::<Vec<_>>()
            .join("\n"),
        other => panic!("{other:?}"),
    };
    assert!(
        plan(&mut s, "EXPLAIN SELECT id FROM c WHERE code = 'x'")
            .contains("UniqueIndex c_code_key")
    );
    assert!(plan(&mut s, "EXPLAIN SELECT id FROM c WHERE pid = 1").contains("Index c_pid_fkey"));
}

/// Deterministic generator of CHECK expressions over `a INT, b BIGINT, t TEXT` (all nullable).
struct Gen(u64);

impl Gen {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }

    fn int(&mut self, depth: u32) -> String {
        if depth == 0 {
            return ["a", "b", "0", "1", "7", "-3", "2147483647"][self.next(7) as usize].to_owned();
        }
        match self.next(8) {
            0 => format!("-({})", self.int(depth - 1)),
            1..=5 => {
                let op = ["+", "-", "*", "/", "%"][self.next(5) as usize];
                format!("({} {op} {})", self.int(depth - 1), self.int(depth - 1))
            }
            _ => self.int(0),
        }
    }

    fn text(&mut self, depth: u32) -> String {
        if depth == 0 || self.next(2) == 0 {
            return ["t", "''", "'a'", "'zz'"][self.next(4) as usize].to_owned();
        }
        format!("({} || {})", self.text(depth - 1), self.text(depth - 1))
    }

    fn boolean(&mut self, depth: u32) -> String {
        let cmp = ["=", "<>", "<", "<=", ">", ">="][self.next(6) as usize];
        if depth == 0 {
            return format!("{} {cmp} {}", self.int(1), self.int(1));
        }
        match self.next(7) {
            0 => format!(
                "({} AND {})",
                self.boolean(depth - 1),
                self.boolean(depth - 1)
            ),
            1 => format!(
                "({} OR {})",
                self.boolean(depth - 1),
                self.boolean(depth - 1)
            ),
            2 => format!("NOT ({})", self.boolean(depth - 1)),
            3 => format!("{} IS NOT NULL", self.int(1)),
            4 => format!("{} {cmp} {}", self.text(1), self.text(1)),
            _ => format!("{} {cmp} {}", self.int(depth), self.int(depth)),
        }
    }
}

/// The class of an outcome, comparable across the engine's CHECK evaluator and PinSQL's.
#[derive(Debug, PartialEq)]
enum Outcome {
    Pass,
    Reject,
    DivisionByZero,
    Overflow,
}

/// Every generated CHECK accepts or rejects a row exactly when PinSQL evaluates the same
/// expression on that row to non-FALSE or FALSE, and fails with the same error class.
#[test]
fn engine_check_evaluation_matches_pinsql() {
    let scratch = Scratch::new("differential");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    let rows: Vec<String> = {
        let a = ["NULL", "0", "1", "-1", "7", "2147483647", "-2147483648"];
        let b = ["NULL", "0", "3", "-5", "9223372036854775807"];
        let t = ["NULL", "''", "'a'", "'zz'"];
        let mut rows = Vec::new();
        for (i, a) in a.iter().enumerate() {
            for (j, b) in b.iter().enumerate() {
                rows.push(format!("{a}, {b}, {}", t[(i + j) % t.len()]));
            }
        }
        rows
    };
    let mut generator = Gen(0x5eed);
    let (mut expressions, mut compared, mut rejected) = (0, 0, 0);
    while expressions < 150 {
        let expr = generator.boolean(2);
        run(&mut s, "BEGIN");
        let created = s.execute(
            &format!(
                "CREATE TABLE k (id BIGINT PRIMARY KEY, a INT, b BIGINT, t TEXT, CHECK ({expr}))"
            ),
            &[],
        );
        if let Err(error) = created {
            // Some generated expressions do not bind (for example, mixed signedness).
            assert!(
                matches!(
                    error.kind(),
                    ErrorKind::TypeMismatch | ErrorKind::NumericOverflow | ErrorKind::Semantic
                ),
                "{expr}: {error}"
            );
            run(&mut s, "ROLLBACK");
            continue;
        }
        expressions += 1;
        run(
            &mut s,
            "CREATE TABLE u (id BIGINT PRIMARY KEY, a INT, b BIGINT, t TEXT)",
        );
        for (id, row) in rows.iter().enumerate() {
            run(&mut s, &format!("INSERT INTO u VALUES ({id}, {row})"));
            let expected = match s.execute(&format!("SELECT {expr} FROM u WHERE id = {id}"), &[]) {
                Ok(QueryResult::Select { rows, .. }) => {
                    match rows.get(0).unwrap().get(0).unwrap().to_owned() {
                        Value::Boolean(false) => Outcome::Reject,
                        _ => Outcome::Pass,
                    }
                }
                Ok(other) => panic!("{other:?}"),
                Err(error) => match error.kind() {
                    ErrorKind::DivisionByZero => Outcome::DivisionByZero,
                    ErrorKind::NumericOverflow => Outcome::Overflow,
                    _ => panic!("{expr} on ({row}): {error}"),
                },
            };
            let actual = match s.execute(&format!("INSERT INTO k VALUES ({id}, {row})"), &[]) {
                Ok(_) => Outcome::Pass,
                Err(error) => match error.engine_error() {
                    Some(EngineError::CheckViolation(_)) => Outcome::Reject,
                    Some(EngineError::DivisionByZero) => Outcome::DivisionByZero,
                    Some(EngineError::IntegerOverflow) => Outcome::Overflow,
                    _ => panic!("{expr} on ({row}): {error}"),
                },
            };
            assert_eq!(actual, expected, "CHECK ({expr}) on ({row})");
            compared += 1;
            rejected += usize::from(actual != Outcome::Pass);
        }
        run(&mut s, "ROLLBACK");
    }
    // The generator must exercise both outcomes.
    assert!(
        rejected > compared / 10 && rejected < compared,
        "{rejected} of {compared}"
    );
}

/// Outcome classes compared between PinSQL and the typed relational API.
#[derive(Debug, PartialEq, Eq)]
enum ApiOutcome {
    Ok,
    NotNull,
    Unique,
    Check,
    ForeignKey,
    DuplicateKey,
    Other(String),
}

fn engine_outcome(error: &EngineError) -> ApiOutcome {
    match error {
        EngineError::NullRequired => ApiOutcome::NotNull,
        EngineError::UniqueViolation(_) => ApiOutcome::Unique,
        EngineError::CheckViolation(_) => ApiOutcome::Check,
        EngineError::ForeignKeyViolation(_) => ApiOutcome::ForeignKey,
        EngineError::DuplicateKey => ApiOutcome::DuplicateKey,
        other => ApiOutcome::Other(format!("{other:?}")),
    }
}

fn sql_outcome(result: Result<QueryResult, pinsql::Error>) -> ApiOutcome {
    match result {
        Ok(_) => ApiOutcome::Ok,
        // PinSQL rejects a NULL parameter for a NOT NULL column before the engine sees it.
        Err(error) if error.kind() == ErrorKind::Parameter => ApiOutcome::NotNull,
        Err(error) => match error.engine_error() {
            Some(engine) => engine_outcome(engine),
            None => ApiOutcome::Other(error.to_string()),
        },
    }
}

const PARITY_SCHEMA: [&str; 2] = [
    "CREATE TABLE p (id BIGINT PRIMARY KEY, name TEXT NOT NULL DEFAULT 'none')",
    "CREATE TABLE c (id BIGINT PRIMARY KEY, pid BIGINT REFERENCES p, code TEXT UNIQUE, \
     qty INT NOT NULL DEFAULT 1 CHECK (qty > 0))",
];

fn opt_i64(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::Int64)
}

/// The same random statement stream through PinSQL on one database and through the typed
/// relational API on another must produce the same outcome for every statement and the same
/// final rows: both front ends share one constraint implementation.
#[test]
fn sql_and_typed_api_enforce_identical_constraints() {
    let (sql_dir, typed_dir) = (Scratch::new("parity-sql"), Scratch::new("parity-typed"));
    let (sql_db, typed_db) = (database(&sql_dir), database(&typed_dir));
    let mut s = Session::new(&sql_db);
    let mut t = Session::new(&typed_db);
    for ddl in PARITY_SCHEMA {
        run(&mut s, ddl);
        run(&mut t, ddl);
    }
    drop(t);
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for step in 0..800 {
        let id = next(8) as i64;
        let pid = (next(6) != 0).then(|| next(6) as i64);
        let code = (next(3) == 0).then(|| format!("k{}", next(4)));
        let qty = match next(8) {
            0 => None,
            1 => Some(0),
            n => Some(n as i32),
        };
        let name = (next(6) != 0).then(|| format!("n{id}"));
        let op = next(6);
        let (sql, params): (&str, Vec<Value>) = match op {
            0 => (
                "INSERT INTO p (id, name) VALUES ($1, $2)",
                vec![
                    Value::Int64(id),
                    name.clone().map_or(Value::Null, Value::Text),
                ],
            ),
            1 => ("DELETE FROM p WHERE id = $1", vec![Value::Int64(id)]),
            2 => (
                "UPDATE p SET id = $2 WHERE id = $1",
                vec![Value::Int64(id), Value::Int64(next(8) as i64)],
            ),
            3 => (
                "INSERT INTO c (id, pid, code, qty) VALUES ($1, $2, $3, $4)",
                vec![
                    Value::Int64(id),
                    opt_i64(pid),
                    code.clone().map_or(Value::Null, Value::Text),
                    qty.map_or(Value::Null, Value::Int32),
                ],
            ),
            4 => (
                "UPDATE c SET pid = $2, qty = $3 WHERE id = $1",
                vec![
                    Value::Int64(id),
                    opt_i64(pid),
                    qty.map_or(Value::Null, Value::Int32),
                ],
            ),
            _ => ("DELETE FROM c WHERE id = $1", vec![Value::Int64(id)]),
        };
        let expected = sql_outcome(s.execute(sql, &params));
        let mut actual = typed_apply(&typed_db, op, &params);
        // PinSQL types parameters statically: a NULL bound to a NOT NULL assignment fails
        // even when the UPDATE matches no row. The typed API only validates rows it writes.
        if op == 4 && params[2] == Value::Null && actual == ApiOutcome::Ok {
            actual = ApiOutcome::NotNull;
        }
        assert_eq!(actual, expected, "step {step}: {sql} {params:?}");
        *seen.entry(format!("{expected:?}")).or_default() += 1;
    }
    // Every constraint class was exercised.
    for class in [
        "Ok",
        "NotNull",
        "Unique",
        "Check",
        "ForeignKey",
        "DuplicateKey",
    ] {
        assert!(
            seen.get(class).copied().unwrap_or(0) > 5,
            "{class}: {seen:?}"
        );
    }
    // Same final rows.
    let mut t = Session::new(&typed_db);
    for query in ["SELECT * FROM p", "SELECT * FROM c"] {
        let (QueryResult::Select { rows: a, .. }, QueryResult::Select { rows: b, .. }) =
            (run(&mut s, query), run(&mut t, query))
        else {
            panic!("not a select");
        };
        assert_eq!(a.into_vecs(), b.into_vecs(), "{query}");
    }
}

fn refs(values: &[Value]) -> Vec<pincore::relational::ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

/// Applies one parity operation through the typed API, in its own transaction.
fn typed_apply(db: &RelationalDatabase, op: u64, params: &[Value]) -> ApiOutcome {
    let mut tx = db.begin_write().unwrap();
    match typed_op(&mut tx, op, params) {
        Ok(()) => {
            tx.commit().unwrap();
            ApiOutcome::Ok
        }
        Err(error) => engine_outcome(&error),
    }
}

fn typed_op(
    tx: &mut pincore::relational::RelationalWrite<'_>,
    op: u64,
    params: &[Value],
) -> Result<(), EngineError> {
    let key = [params[0].as_ref()];
    match op {
        0 => tx.open_table("public", "p")?.insert(&refs(params)),
        1 => tx.open_table("public", "p")?.delete(&key).map(drop),
        2 => {
            let mut table = tx.open_table("public", "p")?;
            match table.get(&key)? {
                Some(mut row) => {
                    row[0] = params[1].clone();
                    table.update(&key, &refs(&row))
                }
                None => Ok(()),
            }
        }
        3 => tx.open_table("public", "c")?.insert(&refs(params)),
        4 => {
            let mut table = tx.open_table("public", "c")?;
            match table.get(&key)? {
                Some(mut row) => {
                    row[1] = params[1].clone();
                    row[3] = params[2].clone();
                    table.update(&key, &refs(&row))
                }
                None => Ok(()),
            }
        }
        _ => tx.open_table("public", "c")?.delete(&key).map(drop),
    }
}

/// Two SQL sessions inside BEGIN: a child insert and the delete of its parent cannot both
/// commit, in either commit order, and a rolled-back child does not block the delete.
#[test]
fn concurrent_sql_sessions_cannot_orphan_children() {
    for child_first in [true, false] {
        let scratch = Scratch::new(if child_first { "conc-a" } else { "conc-b" });
        let db = database(&scratch);
        let mut a = Session::new(&db);
        let mut b = Session::new(&db);
        for ddl in PARITY_SCHEMA {
            run(&mut a, ddl);
        }
        run(&mut a, "INSERT INTO p (id) VALUES (1), (2)");
        run(&mut a, "BEGIN");
        run(&mut b, "BEGIN");
        run(&mut a, "INSERT INTO c (id, pid) VALUES (1, 1)");
        run(&mut b, "DELETE FROM p WHERE id = 1");
        let (first, second) = if child_first {
            (&mut a, &mut b)
        } else {
            (&mut b, &mut a)
        };
        run(first, "COMMIT");
        let error = fail(second, "COMMIT");
        assert!(
            matches!(
                engine(&error),
                EngineError::Storage(pincore::database::DatabaseError::Conflict)
            ),
            "{error}"
        );
        // Exactly one side survived, and no child is orphaned.
        let parents = count(&mut a, "SELECT id FROM p WHERE id = 1");
        let children = count(&mut a, "SELECT id FROM c WHERE pid = 1");
        assert_eq!(parents + children, if child_first { 2 } else { 0 });
        // A child update that moves away from parent 2, rolled back, leaves 2 deletable
        // only when nothing references it.
        run(&mut a, "BEGIN");
        run(&mut a, "INSERT INTO c (id, pid) VALUES (5, 2)");
        run(&mut a, "ROLLBACK");
        run(&mut b, "DELETE FROM p WHERE id = 2");
    }
}

/// DEFAULT and NOT NULL through both front ends.
#[test]
fn defaults_and_not_null_through_sql_and_typed_api() {
    use pincore::relational::ValueRef;
    let scratch = Scratch::new("defaults");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    run(
        &mut s,
        "CREATE TABLE d (id BIGINT PRIMARY KEY, a INT NOT NULL DEFAULT 7, b TEXT DEFAULT 'x', \
         c TEXT, e BIGINT NOT NULL DEFAULT -3)",
    );
    // SQL: omitted columns take their default, or NULL when nullable without one, in any
    // position, not only trailing.
    run(&mut s, "INSERT INTO d (id, c) VALUES (1, 'given')");
    run(&mut s, "INSERT INTO d (e, id) VALUES (9, 2)");
    let QueryResult::Select { rows, .. } = run(&mut s, "SELECT * FROM d") else {
        panic!()
    };
    let rows = rows.into_vecs();
    assert_eq!(
        rows[0],
        vec![
            Value::Int64(1),
            Value::Int32(7),
            Value::Text("x".into()),
            Value::Text("given".into()),
            Value::Int64(-3)
        ]
    );
    assert_eq!(
        rows[1][1..],
        [
            Value::Int32(7),
            Value::Text("x".into()),
            Value::Null,
            Value::Int64(9)
        ]
    );
    // An explicit NULL is not replaced by the default.
    run(&mut s, "INSERT INTO d (id, b) VALUES (3, NULL)");
    assert_eq!(
        count(&mut s, "SELECT id FROM d WHERE id = 3 AND b IS NULL"),
        1
    );
    // NOT NULL: literal NULL at bind time, NULL parameter before execution, computed NULL
    // never arises (no NULL-producing expressions on NOT NULL columns pass the binder).
    assert_eq!(
        fail(&mut s, "UPDATE d SET a = NULL").kind(),
        ErrorKind::Semantic
    );
    let error = s
        .execute("UPDATE d SET e = $1 WHERE id = 1", &[Value::Null])
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Parameter);
    // Typed API: a NULL for a NOT NULL column is NullRequired; omitted trailing columns
    // take their default.
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "d").unwrap();
    assert!(matches!(
        table.insert(&[
            ValueRef::Int64(4),
            ValueRef::Null,
            ValueRef::Null,
            ValueRef::Null,
            ValueRef::Int64(1)
        ]),
        Err(EngineError::NullRequired)
    ));
    table.insert(&[ValueRef::Int64(5)]).unwrap();
    assert_eq!(
        table.get(&[ValueRef::Int64(5)]).unwrap().unwrap(),
        vec![
            Value::Int64(5),
            Value::Int32(7),
            Value::Text("x".into()),
            Value::Null,
            Value::Int64(-3)
        ]
    );
    tx.commit().unwrap();
    // A DEFAULT that violates the column is rejected when the table is created.
    fail(
        &mut s,
        "CREATE TABLE bad (id BIGINT PRIMARY KEY, a INT NOT NULL DEFAULT NULL)",
    );
    fail(
        &mut s,
        "CREATE TABLE bad (id BIGINT PRIMARY KEY, a INT DEFAULT 'text')",
    );
}

/// Generated names keep their numbering, and naming thousands of constraints takes time in
/// proportion to their number.
#[test]
fn generated_constraint_names_are_numbered_in_linear_time() {
    let scratch = Scratch::new("names");
    let db = database(&scratch);
    let mut s = Session::new(&db);
    // An explicit name in the way of a generated one is skipped.
    run(
        &mut s,
        "CREATE TABLE c (id BIGINT PRIMARY KEY, qty INT, CHECK (qty > 0), \
         CONSTRAINT c_check1 CHECK (qty < 9), CHECK (qty <> 3), CHECK (qty <> 4))",
    );
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "c").unwrap();
    let checks: Vec<_> = table
        .definition()
        .checks()
        .iter()
        .map(|c| c.name().to_owned())
        .collect();
    assert_eq!(checks, ["c_check", "c_check1", "c_check2", "c_check3"]);
    drop(table);
    drop(read);

    let sql = format!(
        "CREATE TABLE d (id BIGINT PRIMARY KEY, qty INT, {})",
        vec!["CHECK (qty > 0)"; 4_000].join(", ")
    );
    let started = std::time::Instant::now();
    s.prepare(&sql).unwrap();
    // A quadratic search over 4,000 names took over a minute in a debug build.
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

#[test]
fn self_referencing_delete_does_not_depend_on_row_order() {
    // Each table chains 1 <- 2 <- 3 (row 2 refers to 1, row 3 to 2). References are checked
    // once the statement has removed its rows, so the order the plan visits them in (key order,
    // or the reverse through the index) never decides the outcome.
    for (index, action) in [
        (false, "NO ACTION"),
        (true, "NO ACTION"),
        (false, "RESTRICT"),
        (true, "RESTRICT"),
    ] {
        let scratch = Scratch::new(&format!("self-delete-{index}-{}", action.replace(' ', "-")));
        let db = database(&scratch);
        let mut s = Session::new(&db);
        run(
            &mut s,
            &format!(
                "CREATE TABLE t (id BIGINT PRIMARY KEY, parent BIGINT REFERENCES t ON DELETE {action}, rank BIGINT)"
            ),
        );
        if index {
            run(&mut s, "CREATE INDEX t_rank ON t (rank)");
        }
        run(
            &mut s,
            "INSERT INTO t VALUES (1, NULL, 30), (2, 1, 20), (3, 2, 10)",
        );
        let scan = if index { "rank > 0" } else { "id > 0" };

        // Removing a parent while its child stays is refused, and changes nothing.
        let error = fail(&mut s, &format!("DELETE FROM t WHERE {scan} AND id < 3"));
        assert!(
            matches!(engine(&error), EngineError::ForeignKeyViolation(_)),
            "{action}, index {index}: {error}"
        );
        assert_eq!(count(&mut s, "SELECT id FROM t"), 3);

        // Removing every row at once leaves nothing referenced.
        assert!(
            matches!(
                run(&mut s, &format!("DELETE FROM t WHERE {scan}")),
                QueryResult::Affected(3)
            ),
            "{action}, index {index}"
        );
        assert_eq!(count(&mut s, "SELECT id FROM t"), 0);
    }
}
