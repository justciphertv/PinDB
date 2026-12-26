// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! SQL fuzz targets for PinSQL: lexer, parser, binder, planner and executor.
//!
//! Each target returns normally on a clean `Err`. A panic, a failed invariant, a hang or an
//! over-limit allocation is a finding. `sql_exec` keeps its database in a per-process scratch
//! directory under the run's `--out` directory and recreates it periodically.

use std::{
    cell::RefCell,
    fs,
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};

use pincore::{
    database::TransactionConfig,
    relational::{Column, DataType, RelationalDatabase, TableDefinition, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{
    Limits, MemoryCatalog, Session, bind, lexer::tokenize_bytes, parse_script, plan::plan,
};

use crate::sql_corpus;

/// Tight limits: fuzz inputs are at most a few KiB, so these still reach every limit check.
const LIMITS: Limits = Limits {
    max_sql_bytes: 64 * 1024,
    max_tokens: 4_096,
    max_expression_depth: 64,
    max_parameters: 64,
    max_list_items: 256,
    max_insert_rows: 64,
    max_result_bytes: 1 << 20,
    result_cache_thread_bytes: 0,
    result_cache_process_bytes: 0,
    spill_threshold_bytes: usize::MAX,
    max_spill_bytes: 0,
};

/// Statements executed per input. Longer scripts are cut off.
const MAX_STATEMENTS: usize = 32;
/// Recreate the exec database after this many cases.
const RESET_EVERY: u64 = 256;
/// One case in this many runs in autocommit and persists. The rest run inside a `BEGIN` that is
/// rolled back, so the common path does not wait on a durable commit.
const AUTOCOMMIT_EVERY: u64 = 10;

/// SQL targets, in the order `--target all` runs them.
#[allow(clippy::type_complexity)]
pub const TARGETS: &[(&str, fn(&[u8]))] = &[
    ("sql_lex", lex),
    ("sql_parse", parse),
    ("sql_bind", bind_target),
    ("sql_plan", plan_target),
    ("sql_exec", exec),
];

pub fn is_sql(name: &str) -> bool {
    name.starts_with("sql_")
}

/// The seed inputs for every SQL target: the valid corpus followed by the hostile corpus.
pub fn seeds() -> Vec<Vec<u8>> {
    let mut all = sql_corpus::valid();
    all.extend(sql_corpus::hostile());
    all
}

static SCRATCH_ROOT: OnceLock<PathBuf> = OnceLock::new();
static EXEC_PHASE: AtomicU8 = AtomicU8::new(0);

#[repr(u8)]
enum ExecPhase {
    Scheduled,
    Parse,
    Close,
    Remove,
    Directory,
    Create,
    Seed,
    Begin,
    Execute,
    Rollback,
}

impl ExecPhase {
    fn enter(self) {
        EXEC_PHASE.store(self as u8, Ordering::Relaxed);
    }
}

pub(crate) fn schedule_exec_case() {
    ExecPhase::Scheduled.enter();
}

pub(crate) fn exec_phase() -> &'static str {
    match EXEC_PHASE.load(Ordering::Relaxed) {
        n if n == ExecPhase::Scheduled as u8 => "scheduled",
        n if n == ExecPhase::Parse as u8 => "lex and parse",
        n if n == ExecPhase::Close as u8 => "close previous database",
        n if n == ExecPhase::Remove as u8 => "remove previous database files",
        n if n == ExecPhase::Directory as u8 => "prepare fixture directory",
        n if n == ExecPhase::Create as u8 => "create and bootstrap fixture database",
        n if n == ExecPhase::Seed as u8 => "commit fixture table definitions",
        n if n == ExecPhase::Begin as u8 => "begin transaction",
        n if n == ExecPhase::Execute as u8 => "run input statements",
        n if n == ExecPhase::Rollback as u8 => "drop session",
        _ => "unknown",
    }
}

/// Sets the directory under which `sql_exec` creates its database. First call wins.
pub fn set_scratch_root(root: PathBuf) {
    let _ = SCRATCH_ROOT.set(root);
}

fn text_of(input: &[u8]) -> std::borrow::Cow<'_, str> {
    match std::str::from_utf8(input) {
        Ok(text) => std::borrow::Cow::Borrowed(text),
        Err(_) => String::from_utf8_lossy(input),
    }
}

fn lex(input: &[u8]) {
    // Arbitrary bytes. Spans must stay in bounds and in order.
    if let Ok(tokens) = tokenize_bytes(input, &LIMITS) {
        let mut previous_end = 0;
        for token in &tokens {
            assert!(
                token.span.start >= previous_end && token.span.end > token.span.start,
                "token spans out of order"
            );
            assert!(
                token.span.end as usize <= input.len(),
                "token span past the input"
            );
            previous_end = token.span.end;
        }
    }
}

fn parse(input: &[u8]) {
    let text = text_of(input);
    let _ = parse_script(&text, &LIMITS);
}

/// The fixed catalog that `sql_bind` and `sql_plan` bind against.
fn catalog() -> MemoryCatalog {
    let mut catalog = MemoryCatalog::new();
    catalog.create_schema("s").expect("fixed schema");
    let definitions = [
        (
            "public",
            "accounts",
            vec![
                Column::new("id", DataType::Int64),
                Column::new("name", DataType::Text).nullable(),
                Column::new("balance", DataType::Int64).with_default(Value::Int64(0)),
            ],
            vec![0],
        ),
        (
            "public",
            "ledger",
            vec![
                Column::new("day", DataType::Int32),
                Column::new("seq", DataType::Int64),
                Column::new("memo", DataType::Text).nullable(),
                Column::new("amount", DataType::Int64),
            ],
            vec![0, 1],
        ),
        (
            "public",
            "types_all",
            vec![
                Column::new("k", DataType::Int64),
                Column::new("b", DataType::Boolean),
                Column::new("t", DataType::Int8).nullable(),
                Column::new("s", DataType::Int16).nullable(),
                Column::new("i", DataType::Int32).nullable(),
                Column::new("u", DataType::UInt64).nullable(),
                Column::new("r", DataType::Float32).nullable(),
                Column::new("d", DataType::Float64).nullable(),
                Column::new("x", DataType::Text).nullable(),
                Column::new("y", DataType::Blob).nullable(),
            ],
            vec![0],
        ),
        (
            "s",
            "t",
            vec![
                Column::new("a", DataType::Int64),
                Column::new("b", DataType::Blob).nullable(),
            ],
            vec![0],
        ),
    ];
    for (schema, name, columns, primary) in definitions {
        let definition = TableDefinition::new(columns, primary).expect("fixed table");
        catalog
            .create_table(schema, name, definition)
            .expect("fixed table");
    }
    catalog
}

fn bind_target(input: &[u8]) {
    let text = text_of(input);
    let Ok(statements) = parse_script(&text, &LIMITS) else {
        return;
    };
    for statement in statements.iter().take(MAX_STATEMENTS) {
        let mut catalog = catalog();
        let _ = bind(statement, &mut catalog);
    }
}

fn plan_target(input: &[u8]) {
    let text = text_of(input);
    let Ok(statements) = parse_script(&text, &LIMITS) else {
        return;
    };
    for statement in statements.iter().take(MAX_STATEMENTS) {
        let mut catalog = catalog();
        if let Ok(bound) = bind(statement, &mut catalog) {
            let _ = plan(bound);
        }
    }
}

/// Parameter values passed to every statement. Statements that use other numbers or types fail
/// their parameter checks, which is also a path worth exercising.
fn params() -> [Value; 3] {
    [
        Value::Int64(1),
        Value::Text("a".to_owned()),
        Value::Int64(0),
    ]
}

struct ExecState {
    generation: u64,
    /// Cases run in this generation. The database is recreated when it reaches `RESET_EVERY`.
    cases: u64,
    directory: PathBuf,
    db: RelationalDatabase,
}

thread_local! {
    static EXEC: RefCell<Option<ExecState>> = const { RefCell::new(None) };
}

impl ExecState {
    fn close(self) -> Result<(), String> {
        ExecPhase::Close.enter();
        self.db.shutdown().map_err(|error| error.to_string())?;
        ExecPhase::Remove.enter();
        fs::remove_dir_all(&self.directory)
            .map_err(|error| format!("{}: {error}", self.directory.display()))
    }
}

pub(crate) fn finish_exec() -> Result<(), String> {
    EXEC.with(|cell| {
        if let Some(state) = cell.take() {
            let parent = state
                .directory
                .parent()
                .expect("generation directory")
                .to_owned();
            state.close()?;
            fs::remove_dir(&parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        Ok(())
    })
}

fn scratch_root() -> PathBuf {
    SCRATCH_ROOT
        .get()
        .cloned()
        .unwrap_or_else(std::env::temp_dir)
}

/// Creates a fresh database generation with the fixed tables used by `sql_exec`.
fn open_generation(generation: u64) -> Result<(PathBuf, RelationalDatabase), String> {
    let directory = scratch_root()
        .join(format!("sql-exec-{}", std::process::id()))
        .join(format!("gen-{generation}"));
    ExecPhase::Directory.enter();
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    let start = WalStart {
        identity: WalIdentity {
            database_id: [0x5a; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    ExecPhase::Create.enter();
    let db = RelationalDatabase::create(
        directory.join("tree.pin"),
        directory.join("pages.pin"),
        512,
        start,
        TransactionConfig::default(),
    )
    .map_err(|error| error.to_string())?;
    {
        ExecPhase::Seed.enter();
        let mut session = Session::with_limits(&db, LIMITS);
        for ddl in [
            "CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT, balance BIGINT NOT NULL DEFAULT 0)",
            "CREATE TABLE ledger (day INT NOT NULL, seq BIGINT, memo TEXT, amount BIGINT NOT NULL, PRIMARY KEY (day, seq))",
        ] {
            session
                .execute(ddl, &[])
                .map_err(|error| format!("fixture DDL: {error}"))?;
        }
    }
    Ok((directory, db))
}

fn exec(input: &[u8]) {
    ExecPhase::Parse.enter();
    let text = text_of(input);
    let Ok(statements) = parse_script(&text, &LIMITS) else {
        return;
    };
    EXEC.with(|cell| {
        let mut slot = cell.borrow_mut();
        let fresh = slot.as_ref().is_none_or(|state| state.cases >= RESET_EVERY);
        if fresh {
            let generation = slot.as_ref().map_or(0, |state| state.generation + 1);
            if let Some(old) = slot.take() {
                old.close()
                    .unwrap_or_else(|error| panic!("sql_exec database teardown: {error}"));
            }
            let (directory, db) = match open_generation(generation) {
                Ok(opened) => opened,
                Err(message) => panic!("sql_exec could not create its database: {message}"),
            };
            *slot = Some(ExecState {
                generation,
                cases: 0,
                directory,
                db,
            });
        }
        let state = slot.as_mut().expect("state was just created");
        state.cases += 1;
        let transactional = state.cases % AUTOCOMMIT_EVERY != 0;
        let mut session = Session::with_limits(&state.db, LIMITS);
        ExecPhase::Begin.enter();
        if transactional {
            let _ = session.execute("BEGIN", &[]);
        }
        ExecPhase::Execute.enter();
        let values = params();
        for statement in statements.iter().take(MAX_STATEMENTS) {
            if let Some(sql) = statement.statement.span().slice(&text) {
                let _ = session.execute(sql, &values);
            }
        }
        // Dropping the session rolls back an open transaction.
        ExecPhase::Rollback.enter();
        drop(session);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pinsql::ErrorKind;

    #[test]
    fn saved_select_reaches_parameter_check_after_generation_rollover() {
        let input = format!(
            "SELECT id FROM accounts WHERE id > ? AND ? <= id--{}",
            " 1".repeat(2_700)
        );
        let (directory, db) = open_generation(0).unwrap();
        let old_directory = directory.clone();
        EXEC.with(|cell| {
            cell.replace(Some(ExecState {
                generation: 0,
                cases: RESET_EVERY,
                directory,
                db,
            }));
        });

        exec(input.as_bytes());
        assert!(!old_directory.exists());
        EXEC.with(|cell| {
            let state = cell.borrow();
            let state = state.as_ref().unwrap();
            assert_eq!((state.generation, state.cases), (1, 1));
            let mut session = Session::with_limits(&state.db, LIMITS);
            assert_eq!(
                session.execute(&input, &params()).unwrap_err().kind(),
                ErrorKind::Parameter,
            );
        });
        finish_exec().unwrap();
        assert!(!old_directory.parent().unwrap().exists());
    }
}
