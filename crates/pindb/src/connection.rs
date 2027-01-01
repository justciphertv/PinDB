// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{
    cell::{RefCell, RefMut},
    ops::{ControlFlow, Deref},
    sync::Arc,
};

use pinsql::{CancelToken, PlanNode, PreparedStatement, QueryResult, Session, ast};

use crate::{
    Column, Error, ErrorKind, FromValue, OwnedRow, Params, Result, RowRef, Rows, database::Inner,
};

/// The bytes of values one row may hold during [`Statement::for_each`].
const VISIT_ROW_BYTES: usize = 1 << 20;

/// A connection: runs statements, one at a time, on a [`Database`](crate::Database).
///
/// `Send` but not `Sync`: move it to another thread, but do not share it. Each thread that
/// runs statements at the same time needs its own connection. Without
/// [`Connection::transaction`], every statement commits on its own.
pub struct Connection {
    session: RefCell<Session<'static>>,
    cancel: CancelToken,
    // Last: the files stay open until the session (and any transaction it holds) is gone.
    _database: Arc<Inner>,
}

/// Cancels the statement running on a [`Connection`] from any thread.
///
/// After [`CancelHandle::cancel`] the running statement and every later one fail with
/// [`ErrorKind::Cancelled`] until [`CancelHandle::reset`]; `COMMIT` and `ROLLBACK` still run.
/// A cancelled statement leaves no changes.
#[derive(Clone, Debug)]
pub struct CancelHandle(CancelToken);

impl CancelHandle {
    /// Stops the running statement and refuses later ones until [`CancelHandle::reset`].
    pub fn cancel(&self) {
        self.0.cancel();
    }

    /// Lets statements run again.
    pub fn reset(&self) {
        self.0.reset();
    }

    /// Whether [`CancelHandle::cancel`] was called since the last reset.
    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connection")
            .field("in_transaction", &self.in_transaction())
            .finish_non_exhaustive()
    }
}

impl Connection {
    pub(crate) fn new(database: Arc<Inner>) -> Self {
        let mut session = Session::owning(database.db().clone(), database.limits());
        let cancel = CancelToken::new();
        session.set_cancel_token(Some(cancel.clone()));
        Self {
            session: RefCell::new(session),
            cancel,
            _database: database,
        }
    }

    #[inline]
    fn session(&self) -> Result<RefMut<'_, Session<'static>>> {
        self.session.try_borrow_mut().map_err(|_| {
            Error::new(
                ErrorKind::Misuse,
                "the connection is already running a statement (called from inside for_each?)",
            )
        })
    }

    /// Runs one statement and returns how many rows it inserted, updated or deleted (the row
    /// count for a `SELECT`, 0 for other statements).
    pub fn execute(&self, sql: &str, params: impl Params) -> Result<u64> {
        params.with_values(|values| match self.session()?.execute(sql, values) {
            Ok(result) => Ok(affected(&result)),
            Err(error) => Err(error.into()),
        })
    }

    /// Runs a `;`-separated script of statements without parameters, in order. It stops at the
    /// first error; statements before it keep their effects unless the script is inside a
    /// transaction. A syntax error anywhere runs nothing.
    pub fn execute_batch(&self, script: &str) -> Result<()> {
        self.session()?.execute_script(script)?;
        Ok(())
    }

    /// Runs a `SELECT` (or `EXPLAIN`) and returns its rows. Any other statement fails with
    /// [`ErrorKind::Misuse`] and is not run.
    pub fn query(&self, sql: &str, params: impl Params) -> Result<Rows> {
        let result = params.with_values(|values| {
            self.session()?
                .execute_if(sql, values, returns_rows)
                .map_err(Error::from)
        })?;
        match result {
            Some(result) => into_rows(result),
            None => Err(not_a_query()),
        }
    }

    /// The first column of the first row a query returns, converted:
    /// `conn.query_one::<i64>("SELECT COUNT(*) FROM t", params![])`. No row fails with
    /// [`ErrorKind::NotFound`].
    pub fn query_one<T: FromValue>(&self, sql: &str, params: impl Params) -> Result<T> {
        let rows = self.query(sql, params)?;
        let row = rows
            .get(0)
            .ok_or_else(|| Error::new(ErrorKind::NotFound, "the query returned no rows"))?;
        row.get(0)
    }

    /// The first row a query returns, if any.
    pub fn query_row(&self, sql: &str, params: impl Params) -> Result<Option<OwnedRow>> {
        let rows = self.query(sql, params)?;
        Ok(rows.get(0).map(|row| row.to_owned()))
    }

    /// Parses and plans `sql` once, for running many times with [`Statement`].
    pub fn prepare(&self, sql: &str) -> Result<Statement<'_>> {
        let prepared = self.session()?.prepare(sql)?;
        Ok(Statement {
            connection: self,
            prepared,
        })
    }

    /// Starts a transaction. Statements run through it (it derefs to the connection) commit
    /// together at [`Transaction::commit`]; dropping it without committing rolls them back.
    /// A second transaction on the same connection fails with [`ErrorKind::Misuse`].
    pub fn transaction(&self) -> Result<Transaction<'_>> {
        let mut session = self.session()?;
        if session.in_transaction() {
            return Err(Error::new(
                ErrorKind::Misuse,
                "the connection already has a transaction open",
            ));
        }
        session.execute("BEGIN", &[])?;
        Ok(Transaction {
            connection: self,
            open: true,
        })
    }

    /// Whether a transaction is open on this connection.
    pub fn in_transaction(&self) -> bool {
        self.session
            .try_borrow()
            .is_ok_and(|session| session.in_transaction())
    }

    /// A handle that cancels this connection's statements from another thread.
    pub fn cancel_handle(&self) -> CancelHandle {
        CancelHandle(self.cancel.clone())
    }
}

/// An open transaction on a [`Connection`]. Run statements through it as through the
/// connection; [`Transaction::commit`] makes them durable together, and dropping the
/// transaction, or [`Transaction::rollback`], discards them.
#[must_use = "a transaction rolls back when dropped; call commit to keep its changes"]
pub struct Transaction<'c> {
    connection: &'c Connection,
    open: bool,
}

impl std::fmt::Debug for Transaction<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transaction")
            .field("open", &self.open)
            .finish()
    }
}

impl std::fmt::Debug for Statement<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Statement")
            .field("columns", &self.prepared.result_columns())
            .finish_non_exhaustive()
    }
}

impl Transaction<'_> {
    /// Commits every change made in the transaction. When it returns `Ok`, they are durable.
    /// If it fails with [`ErrorKind::CommitUnknown`], the commit may or may not have happened:
    /// reopen the database and check.
    pub fn commit(mut self) -> Result<()> {
        self.open = false;
        self.connection.session()?.execute("COMMIT", &[])?;
        Ok(())
    }

    /// Discards every change made in the transaction.
    pub fn rollback(mut self) -> Result<()> {
        self.open = false;
        self.connection.session()?.execute("ROLLBACK", &[])?;
        Ok(())
    }
}

impl Deref for Transaction<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.connection
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if self.open
            && let Ok(mut session) = self.connection.session.try_borrow_mut()
            && session.in_transaction()
        {
            let _ = session.execute("ROLLBACK", &[]);
        }
    }
}

/// A prepared statement on a [`Connection`]: parsed and planned once, checked against the
/// schema before each run and planned again if the schema changed compatibly.
pub struct Statement<'c> {
    connection: &'c Connection,
    prepared: PreparedStatement,
}

impl Statement<'_> {
    /// Runs the statement and returns how many rows it changed (the row count for a `SELECT`).
    pub fn execute(&mut self, params: impl Params) -> Result<u64> {
        let connection = self.connection;
        let prepared = &mut self.prepared;
        params.with_values(|values| {
            match connection.session()?.execute_prepared(prepared, values) {
                Ok(result) => Ok(affected(&result)),
                Err(error) => Err(error.into()),
            }
        })
    }

    /// Runs a `SELECT` and returns its rows. Any other statement fails with
    /// [`ErrorKind::Misuse`] and is not run.
    pub fn query(&mut self, params: impl Params) -> Result<Rows> {
        if !plans_rows(&self.prepared) {
            return Err(not_a_query());
        }
        let connection = self.connection;
        let prepared = &mut self.prepared;
        params.with_values(|values| {
            match connection.session()?.execute_prepared(prepared, values) {
                Ok(QueryResult::Select { columns, rows }) => Ok(Rows::new(columns, rows)),
                Ok(_) => Err(not_a_query()),
                Err(error) => Err(error.into()),
            }
        })
    }

    /// Runs a `SELECT` and calls `visit` with each row as it is read, without collecting them;
    /// return [`ControlFlow::Break`] to stop early. Returns the number of rows visited. Other
    /// calls on the same connection fail with [`ErrorKind::Misuse`] while `visit` runs.
    pub fn for_each(
        &mut self,
        params: impl Params,
        mut visit: impl FnMut(RowRef<'_>) -> ControlFlow<()>,
    ) -> Result<u64> {
        if !plans_rows(&self.prepared) {
            return Err(not_a_query());
        }
        let connection = self.connection;
        let prepared = &mut self.prepared;
        params.with_values(|values| {
            let mut session = connection.session()?;
            session
                .visit_prepared_ref(prepared, values, VISIT_ROW_BYTES, |columns, values| {
                    visit(RowRef { columns, values })
                })
                .map_err(Error::from)
        })
    }

    /// The columns a `SELECT` returns (none for other statements).
    pub fn columns(&self) -> &[Column] {
        self.prepared.result_columns()
    }

    /// How many `?` parameters the statement takes.
    pub fn parameter_count(&self) -> usize {
        self.prepared.parameter_types().len()
    }
}

#[inline]
fn affected(result: &QueryResult) -> u64 {
    match result {
        QueryResult::Affected(count) => *count,
        QueryResult::Select { rows, .. } => rows.iter().len() as u64,
        _ => 0,
    }
}

fn into_rows(result: QueryResult) -> Result<Rows> {
    match result {
        QueryResult::Select { columns, rows } => Ok(Rows::new(columns, rows)),
        _ => Err(not_a_query()),
    }
}

fn not_a_query() -> Error {
    Error::new(
        ErrorKind::Misuse,
        "query needs a SELECT or EXPLAIN; use execute for other statements",
    )
}

fn returns_rows(statement: &ast::Statement) -> bool {
    matches!(
        statement,
        ast::Statement::Select(_) | ast::Statement::Explain { .. }
    )
}

#[inline]
fn plans_rows(prepared: &PreparedStatement) -> bool {
    matches!(
        prepared.plan().root,
        PlanNode::Project { .. }
            | PlanNode::Limit { .. }
            | PlanNode::Sort { .. }
            | PlanNode::Distinct { .. }
            | PlanNode::Explain { .. }
    )
}
