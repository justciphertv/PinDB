// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statement execution: [`Session`] runs SQL against a [`RelationalDatabase`].
//!
//! Every statement is prepared (or revalidated) against the catalog of the transaction it runs in,
//! checked against its parameter values, and then interpreted over the relational API. See
//! `docs/SQL_ARCHITECTURE.md` (execution) and `docs/SQL_SEMANTICS.md` (statements and
//! transactions).
//!
//! * Outside `BEGIN`, a read runs on a `RelationalRead` snapshot. A write or DDL statement runs in
//!   its own `RelationalWrite` and commits before the call returns.
//! * `BEGIN` opens one `RelationalWrite` that the session holds until `COMMIT` or `ROLLBACK`.
//!   Each statement inside it runs in a `pincore` savepoint, so a failing statement leaves no
//!   partial effects.
//! * Isolation is snapshot isolation. Nothing here provides serializability.

mod aggregate;
mod chunk_cache;
mod context;
mod dml;
mod eval;
mod explain;
mod filter;
mod join;
mod ops;
#[cfg(test)]
mod ops_tests;
mod order;
mod point;
mod profile;
mod rows;
mod run;
mod spill;
mod store;
mod stream;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::ops::ControlFlow;
use std::sync::Arc;

use pincore::relational::{IndexState, RelationalDatabase, RelationalWrite, Value, ValueRef};

pub use chunk_cache::{MAX_THREAD_CHUNKS, result_cache_retained_bytes, trim_result_cache};
pub use context::{CANCEL_CHECK_ROWS, CancelToken};
pub use rows::{IntoIter as RowsIntoIter, Iter as RowsIter, RowValues, RowView, Rows};
pub use spill::{set_spill_directory, spill_directory};

use crate::ast::{ExplainMode, Statement};
use crate::binder::Catalog;
use crate::exec::store::Store;
use crate::plan::{PlanNode, TransactionControl};
use crate::prepared::{PreparedStatement, ResultColumn, prepare_parsed};
use crate::{Error, ErrorKind, Limits, Result, parse};

/// The outcome of one statement.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum QueryResult {
    /// A `SELECT`: its output columns and its rows, in primary-key order. The rows are stored
    /// contiguously; see [`Rows`].
    Select {
        /// Shared with the prepared statement that produced the result: one allocation per
        /// statement, not per execution. It reads as a slice (`columns[0].name`, `.len()`).
        columns: Arc<[ResultColumn]>,
        rows: Rows,
    },
    /// An `INSERT`, `UPDATE` or `DELETE`: the number of rows written, removed or matched.
    /// `UPDATE` counts every row its predicate selected, including rows whose values did not
    /// change.
    Affected(u64),
    /// `CREATE TABLE` or `DROP TABLE`. `IF [NOT] EXISTS` that did nothing also returns this.
    Ddl,
    /// `BEGIN`, `COMMIT` or `ROLLBACK`.
    Transaction,
}

/// A connection-like handle on one [`RelationalDatabase`].
///
/// Without `BEGIN` every statement is its own transaction (autocommit). `BEGIN` holds one write
/// transaction until `COMMIT` or `ROLLBACK`. Dropping the session rolls back an open transaction.
pub struct Session<'db> {
    limits: Limits,
    explicit: Option<RelationalWrite<'static>>,
    cancel: Option<CancelToken>,
    // Last, so an open transaction is dropped (rolled back) before an owned handle.
    db: Cow<'db, RelationalDatabase>,
}

impl<'db> Session<'db> {
    /// A session with [`Limits::DEFAULT`] and autocommit.
    pub fn new(db: &'db RelationalDatabase) -> Self {
        Self::with_limits(db, Limits::DEFAULT)
    }

    pub fn with_limits(db: &'db RelationalDatabase, limits: Limits) -> Self {
        Self::from_cow(Cow::Borrowed(db), limits)
    }

    fn from_cow(db: Cow<'db, RelationalDatabase>, limits: Limits) -> Self {
        Self {
            limits,
            explicit: None,
            cancel: None,
            db,
        }
    }

    /// The database this session runs on.
    pub fn database(&self) -> &RelationalDatabase {
        &self.db
    }

    /// The limits this session parses and runs with.
    pub fn limits(&self) -> Limits {
        self.limits
    }
}

impl Session<'static> {
    /// A session that owns its own handle on `db` (a cheap clone of a shared database), so it
    /// borrows nothing and can be stored or sent to another thread. Otherwise the same as
    /// [`Session::with_limits`].
    pub fn owning(db: RelationalDatabase, limits: Limits) -> Self {
        Self::from_cow(Cow::Owned(db), limits)
    }
}

impl<'db> Session<'db> {
    /// Watches `token` while statements run: once it is cancelled, the running statement and
    /// every later one except `COMMIT` and `ROLLBACK` fail with [`ErrorKind::Cancelled`] until the
    /// token is reset. `None` stops watching. A cancelled write statement leaves no effects; a
    /// cancelled statement inside `BEGIN` leaves the transaction open, as any failed statement
    /// does, and `COMMIT` or `ROLLBACK` can still end it.
    pub fn set_cancel_token(&mut self, token: Option<CancelToken>) {
        self.cancel = token;
    }

    /// Fails with [`ErrorKind::Cancelled`] when the watched token is cancelled.
    fn refuse_if_cancelled(&self) -> Result<()> {
        match &self.cancel {
            Some(token) if token.is_cancelled() => Err(context::cancelled()),
            _ => Ok(()),
        }
    }

    /// The token this session watches, if any.
    pub fn cancel_token(&self) -> Option<&CancelToken> {
        self.cancel.as_ref()
    }

    /// Whether a `BEGIN` transaction is open.
    pub fn in_transaction(&self) -> bool {
        self.explicit.is_some()
    }

    /// Parses and binds `sql` against the catalog of the transaction a later execution would use:
    /// the open `BEGIN` transaction, or else a fresh read snapshot. The result is revalidated on
    /// each execution.
    pub fn prepare(&mut self, sql: &str) -> Result<PreparedStatement> {
        let parsed = parse(sql, &self.limits)?;
        if let Some(tx) = self.explicit.as_mut() {
            return prepare_parsed(parsed, &mut *tx);
        }
        let mut read = self.db.begin_read()?;
        prepare_parsed(parsed, &mut read)
    }

    /// Prepares and runs `sql` once. Parameter values are checked against the statement.
    pub fn execute(&mut self, sql: &str, params: &[Value]) -> Result<QueryResult> {
        let parsed = parse(sql, &self.limits)?;
        self.execute_parsed(parsed, params)
    }

    /// As [`Self::execute`], but parses `sql` first and runs it only when `accept` returns
    /// true for the parsed statement; otherwise returns `Ok(None)` and changes nothing. Lets a
    /// caller refuse a kind of statement (for example a write where rows were expected) without
    /// parsing the text twice.
    pub fn execute_if(
        &mut self,
        sql: &str,
        params: &[Value],
        accept: impl FnOnce(&Statement) -> bool,
    ) -> Result<Option<QueryResult>> {
        let parsed = parse(sql, &self.limits)?;
        if !accept(&parsed.statement) {
            return Ok(None);
        }
        self.execute_parsed(parsed, params).map(Some)
    }

    /// Runs a `;`-separated script without parameters, one statement after another, and stops
    /// at the first error. Statements before it keep their effects (each is its own
    /// transaction unless the script opened one with `BEGIN`). The whole script is parsed
    /// before the first statement runs, so a syntax error anywhere runs nothing.
    pub fn execute_script(&mut self, script: &str) -> Result<()> {
        for parsed in crate::parse_script(script, &self.limits)? {
            self.execute_parsed(parsed, &[])?;
        }
        Ok(())
    }

    fn execute_parsed(
        &mut self,
        parsed: crate::ast::ParsedStatement,
        params: &[Value],
    ) -> Result<QueryResult> {
        if self.explicit.is_none() && matches!(parsed.statement, Statement::Select(_)) {
            self.refuse_if_cancelled()?;
            let mut read = self.db.begin_read()?;
            let statement = prepare_parsed(parsed, &mut read)?;
            if let Some(result) = point::select(&read, &statement, params, &self.limits)? {
                return Ok(result);
            }
            statement.check_parameters(params)?;
            return run::select(
                &mut read,
                &statement.plan().root,
                statement.shared_columns(),
                params,
                &self.limits,
                self.cancel.as_ref(),
            );
        }
        let mut stmt = if let Some(tx) = self.explicit.as_mut() {
            prepare_parsed(parsed, &mut *tx)?
        } else {
            let mut read = self.db.begin_read()?;
            prepare_parsed(parsed, &mut read)?
        };
        self.execute_prepared(&mut stmt, params)
    }

    /// Runs a prepared statement. The statement is revalidated against the transaction it runs in
    /// (`SchemaChanged` or `UnknownTable` if the schema moved), then its parameters are checked.
    pub fn execute_prepared(
        &mut self,
        stmt: &mut PreparedStatement,
        params: &[Value],
    ) -> Result<QueryResult> {
        // COMMIT and ROLLBACK still run, so a cancelled session can end its transaction; every
        // other statement is refused before it starts.
        if !matches!(
            stmt.plan().root,
            PlanNode::Transaction(TransactionControl::Commit | TransactionControl::Rollback)
        ) {
            self.refuse_if_cancelled()?;
        }
        if let PlanNode::Transaction(control) = &stmt.plan().root {
            let control = control.clone();
            stmt.check_parameters(params)?;
            return self.control(control);
        }
        if matches!(stmt.plan().root, PlanNode::Explain { .. }) {
            return self.explain(stmt, params);
        }
        if matches!(stmt.plan().root, PlanNode::Analyze { .. }) {
            return self.analyze(stmt, params);
        }
        let select = is_select(&stmt.plan().root);
        let limits = self.limits;
        let cancel = self.cancel.as_ref();

        if let Some(tx) = self.explicit.as_mut() {
            stmt.validated_plan(&mut *tx)?;
            stmt.check_parameters(params)?;
            let root = &stmt.plan().root;
            let columns = stmt.shared_columns();
            return if select {
                run::select(&mut *tx, root, columns, params, &limits, cancel)
            } else {
                in_savepoint(tx, |inner| {
                    run::write(inner, root, columns, params, &limits, cancel)
                })
            };
        }

        if select {
            let mut read = self.db.begin_read()?;
            if let Some(result) = point::select(&read, stmt, params, &limits)? {
                return Ok(result);
            }
            stmt.validated_plan(&mut read)?;
            stmt.check_parameters(params)?;
            return run::select(
                &mut read,
                &stmt.plan().root,
                stmt.shared_columns(),
                params,
                &limits,
                cancel,
            );
        }
        if matches!(stmt.plan().root, PlanNode::CreateIndex(_)) {
            return self.create_index_in_steps(stmt, params);
        }
        let mut tx = self.db.begin_write()?;
        stmt.validated_plan(&mut tx)?;
        stmt.check_parameters(params)?;
        let result = run::write(
            &mut tx,
            &stmt.plan().root,
            stmt.shared_columns(),
            params,
            &limits,
            cancel,
        )?;
        tx.commit()?;
        Ok(result)
    }

    /// Runs `ANALYZE`: gathers statistics for the named table, or for every table, each from a
    /// fresh read snapshot, and keeps them in the database handle for later plans. Nothing is
    /// written to the database, so it is refused inside `BEGIN`, where it would look
    /// transactional. Statistics change which plan runs, never the rows a statement returns.
    fn analyze(&mut self, stmt: &mut PreparedStatement, params: &[Value]) -> Result<QueryResult> {
        if self.explicit.is_some() {
            return Err(Error::new(
                ErrorKind::Transaction,
                "ANALYZE cannot run inside a transaction",
            ));
        }
        {
            let mut read = self.db.begin_read()?;
            stmt.validated_plan(&mut read)?;
        }
        stmt.check_parameters(params)?;
        let PlanNode::Analyze { table } = &stmt.plan().root else {
            return Err(Error::new(
                ErrorKind::Semantic,
                "internal error: not an ANALYZE",
            ));
        };
        let tables = match table {
            Some(table) => vec![(table.schema.to_string(), table.name.to_string())],
            None => {
                let read = self.db.begin_read()?;
                let mut schemas = Vec::new();
                read.visit_schemas(|name, _| {
                    schemas.push(name.to_owned());
                    Ok(())
                })?;
                let mut tables = Vec::new();
                for schema in schemas {
                    read.visit_tables(&schema, |name, _| {
                        tables.push((schema.clone(), name.to_owned()));
                        Ok(())
                    })?;
                }
                tables
            }
        };
        let cancel = self.cancel.clone();
        let cancelled = move || cancel.as_ref().is_some_and(CancelToken::is_cancelled);
        for (schema, name) in tables {
            // Checked between tables too: each of many small tables finishes too soon to look.
            if cancelled() {
                return Err(context::cancelled());
            }
            match self.db.analyze(&schema, &name, &cancelled) {
                // Dropped since the list was read: nothing to gather.
                Err(pincore::relational::Error::NotFound) => {}
                result => {
                    result?;
                }
            }
        }
        Ok(QueryResult::Ddl)
    }

    /// Runs an `EXPLAIN`: replans the inner statement against the snapshot it would run in (the
    /// open transaction, or a fresh read snapshot) and returns its plan, one row per line.
    /// `EXPLAIN` and `EXPLAIN COSTS` do not execute the inner statement, and parameter values
    /// are optional; when given they are checked as for the statement itself. `EXPLAIN ANALYZE`
    /// runs the inner `SELECT` in the same snapshot, discarding its rows, so it needs them.
    fn explain(&mut self, stmt: &mut PreparedStatement, params: &[Value]) -> Result<QueryResult> {
        let (limits, cancel) = (self.limits, self.cancel.as_ref());
        let text = if let Some(tx) = self.explicit.as_mut() {
            explain_text(tx, stmt, params, &limits, cancel)?
        } else {
            let mut read = self.db.begin_read()?;
            explain_text(&mut read, stmt, params, &limits, cancel)?
        };
        let mut rows = Rows::with_limits(1, &self.limits);
        for line in text.lines() {
            rows.try_push(std::iter::once(ValueRef::Text(line)))
                .map_err(|_| Error::new(ErrorKind::LimitExceeded, "EXPLAIN output too large"))?;
        }
        Ok(QueryResult::Select {
            columns: Arc::clone(stmt.shared_columns()),
            rows,
        })
    }

    /// Runs a prepared `SELECT` through the operator tree and discards its rows, with or without
    /// the `EXPLAIN ANALYZE` measurements; returns the row count. For benchmarks of what
    /// measuring costs.
    #[doc(hidden)]
    pub fn run_discarding(
        &mut self,
        statement: &mut PreparedStatement,
        params: &[Value],
        profiled: bool,
    ) -> Result<u64> {
        require_select(statement)?;
        let (limits, cancel) = (self.limits, self.cancel.as_ref());
        if let Some(tx) = self.explicit.as_mut() {
            statement.validated_plan(&mut *tx)?;
            statement.check_parameters(params)?;
            return run::discard(
                tx,
                &statement.plan().root,
                params,
                &limits,
                cancel,
                profiled,
            );
        }
        let mut read = self.db.begin_read()?;
        statement.validated_plan(&mut read)?;
        statement.check_parameters(params)?;
        run::discard(
            &mut read,
            &statement.plan().root,
            params,
            &limits,
            cancel,
            profiled,
        )
    }

    /// Visits a prepared SELECT in primary-key order without collecting its result.
    ///
    /// The callback can stop early with `ControlFlow::Break`. Each row is copied into one owned
    /// buffer that is reused for the next row; use [`Session::visit_prepared_ref`] to read the
    /// values without copying them. A partial result may already have been delivered when a
    /// later row fails. The byte limit bounds projected row values and individual expression
    /// payloads.
    pub fn visit_prepared(
        &mut self,
        statement: &mut PreparedStatement,
        params: &[Value],
        max_row_bytes: usize,
        mut visit: impl FnMut(&[ResultColumn], &[Value]) -> ControlFlow<()>,
    ) -> Result<u64> {
        require_select(statement)?;
        self.refuse_if_cancelled()?;
        let (limits, cancel) = (self.limits, self.cancel.as_ref());
        if let Some(tx) = self.explicit.as_mut() {
            return stream::visit_owned(
                tx,
                statement,
                params,
                max_row_bytes,
                &limits,
                cancel,
                &mut visit,
            );
        }
        let mut read = self.db.begin_read()?;
        stream::visit_owned(
            &mut read,
            statement,
            params,
            max_row_bytes,
            &limits,
            cancel,
            &mut visit,
        )
    }

    /// Visits a prepared SELECT with borrowed values: no TEXT or BLOB value is copied.
    ///
    /// Each [`ValueRef`] borrows the scanned row (or a scratch buffer for a computed column) and
    /// is valid only during the callback call that receives it; the read snapshot outlives every
    /// call. Convert a value with [`ValueRef::to_owned`] to keep it. Early stop, errors, partial
    /// delivery and the byte limit behave as in [`Session::visit_prepared`].
    ///
    /// A borrowed value cannot leave the callback:
    ///
    /// ```compile_fail
    /// # use std::ops::ControlFlow;
    /// # use pincore::relational::{RelationalDatabase, Value, ValueRef};
    /// # fn leak(session: &mut pinsql::Session<'_>, statement: &mut pinsql::PreparedStatement) {
    /// let mut kept: Option<ValueRef<'_>> = None;
    /// session.visit_prepared_ref(statement, &[], 4096, |_, row| {
    ///     kept = Some(row[0]);
    ///     ControlFlow::Continue(())
    /// });
    /// # let _ = kept;
    /// # }
    /// ```
    pub fn visit_prepared_ref(
        &mut self,
        statement: &mut PreparedStatement,
        params: &[Value],
        max_row_bytes: usize,
        mut visit: impl FnMut(&[ResultColumn], &[ValueRef<'_>]) -> ControlFlow<()>,
    ) -> Result<u64> {
        require_select(statement)?;
        self.refuse_if_cancelled()?;
        let (limits, cancel) = (self.limits, self.cancel.as_ref());
        if let Some(tx) = self.explicit.as_mut() {
            return stream::visit(
                tx,
                statement,
                params,
                max_row_bytes,
                &limits,
                cancel,
                &mut visit,
            );
        }
        let mut read = self.db.begin_read()?;
        stream::visit(
            &mut read,
            statement,
            params,
            max_row_bytes,
            &limits,
            cancel,
            &mut visit,
        )
    }

    /// `CREATE INDEX` outside `BEGIN`: the bounded build of
    /// [`RelationalDatabase::create_index`], which fills the index in steps that each fit the
    /// transaction limits, so the table need not fit one transaction.
    fn create_index_in_steps(
        &mut self,
        stmt: &mut PreparedStatement,
        params: &[Value],
    ) -> Result<QueryResult> {
        let mut read = self.db.begin_read()?;
        stmt.validated_plan(&mut read)?;
        stmt.check_parameters(params)?;
        let PlanNode::CreateIndex(create) = &stmt.plan().root else {
            return Err(Error::new(
                ErrorKind::Semantic,
                "internal error: not a CREATE INDEX",
            ));
        };
        let table = &create.table;
        let exists = || {
            Error::new(
                ErrorKind::Semantic,
                format!("index `{}` already exists", create.name),
            )
        };
        // IF NOT EXISTS succeeds only on a finished index. One whose build was interrupted, or is
        // still running in another session, holds the name but enforces and serves nothing.
        let existing = |read: &pincore::relational::RelationalRead| -> Result<QueryResult> {
            match read.index_status(&table.schema, &create.name)? {
                Some((_, IndexState::Ready)) if create.if_not_exists => Ok(QueryResult::Ddl),
                Some(_) if create.if_not_exists => Err(Error::new(
                    ErrorKind::Semantic,
                    format!(
                        "index `{}` exists but its build has not finished: it was interrupted \
                         or is still running; drop the index and create it again",
                        create.name
                    ),
                )),
                Some(_) => Err(exists()),
                // The other session's build failed and gave the name back.
                None => Err(Error::new(
                    ErrorKind::Transaction,
                    format!(
                        "another session's CREATE INDEX of `{}` did not finish; try again",
                        create.name
                    ),
                )),
            }
        };
        if read.index_status(&table.schema, &create.name)?.is_some() {
            return existing(&read);
        }
        drop(read);
        // The definition's column numbers are those of the table the plan was made for. If
        // another session replaced the table since, the build conflicts instead of indexing
        // whatever column now has that number; a retry plans against the new table.
        // Cancelling stops the build between its steps and removes the unfinished index.
        let cancel = self.cancel.clone();
        let cancelled = move || cancel.as_ref().is_some_and(CancelToken::is_cancelled);
        match self.db.create_index_on_cancellable(
            &table.schema,
            &table.name,
            table.stamp.table_id().get(),
            &create.name,
            create.definition.clone(),
            &cancelled,
        ) {
            Ok(_) => Ok(QueryResult::Ddl),
            // Another session created the name since the check above.
            Err(pincore::relational::Error::AlreadyExists) => existing(&self.db.begin_read()?),
            Err(error) => Err(error.into()),
        }
    }

    fn control(&mut self, control: TransactionControl) -> Result<QueryResult> {
        match control {
            TransactionControl::Begin => {
                if self.explicit.is_some() {
                    return Err(Error::new(
                        ErrorKind::Transaction,
                        "a transaction is already in progress",
                    ));
                }
                self.explicit = Some(self.db.begin_write()?);
                Ok(QueryResult::Transaction)
            }
            TransactionControl::Commit => {
                let tx = self.explicit.take().ok_or_else(no_transaction)?;
                // A conflict surfaces here as an engine error. The transaction is gone either way.
                tx.commit()?;
                Ok(QueryResult::Transaction)
            }
            TransactionControl::Rollback => {
                let tx = self.explicit.take().ok_or_else(no_transaction)?;
                tx.rollback();
                Ok(QueryResult::Transaction)
            }
            TransactionControl::Savepoint { .. }
            | TransactionControl::RollbackTo { .. }
            | TransactionControl::Release { .. } => Err(Error::new(
                ErrorKind::Unsupported,
                "SAVEPOINT, RELEASE and ROLLBACK TO are parsed and bound but not executable: \
                 pincore savepoints are scoped to one call (see docs/SQL_DIALECT.md)",
            )),
        }
    }
}

/// The text of an `EXPLAIN` of any mode, planned (and for `ANALYZE` run) in `store`.
fn explain_text<S: Store + Catalog>(
    store: &mut S,
    stmt: &mut PreparedStatement,
    params: &[Value],
    limits: &Limits,
    cancel: Option<&CancelToken>,
) -> Result<String> {
    stmt.validated_plan(&mut *store)?;
    let stmt: &PreparedStatement = stmt;
    let PlanNode::Explain {
        inner,
        mode,
        rejected,
    } = &stmt.plan().root
    else {
        return Err(Error::new(
            ErrorKind::Semantic,
            "internal error: not an EXPLAIN",
        ));
    };
    if *mode == ExplainMode::Analyze || !params.is_empty() {
        stmt.check_parameters(params)?;
    }
    Ok(match mode {
        ExplainMode::Plan => crate::plan::render(inner),
        ExplainMode::Costs => explain::costs(inner, rejected),
        ExplainMode::Analyze => run::profile(store, inner, params, limits, cancel)?,
    })
}

fn no_transaction() -> Error {
    Error::new(ErrorKind::Transaction, "no transaction is in progress")
}

fn require_select(statement: &PreparedStatement) -> Result<()> {
    if is_select(&statement.plan().root) {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::Unsupported,
            "row visits require a SELECT",
        ))
    }
}

/// Whether a plan root is a SELECT: the top of a SELECT pipeline is a projection, or a limit,
/// sort or DISTINCT above one.
fn is_select(root: &PlanNode) -> bool {
    matches!(
        root,
        PlanNode::Project { .. }
            | PlanNode::Limit { .. }
            | PlanNode::Sort { .. }
            | PlanNode::Distinct { .. }
    )
}

/// Runs one write statement under a `pincore` savepoint: its effects are kept on success and
/// discarded on any error, and the transaction stays usable.
///
/// `pincore` savepoints roll back only when their closure returns an error, so the statement's
/// own error is parked in `failure` and a placeholder storage error is returned to trigger the
/// rollback. The placeholder is never surfaced.
fn in_savepoint<T>(
    tx: &mut RelationalWrite<'static>,
    run: impl FnOnce(&mut RelationalWrite<'_>) -> Result<T>,
) -> Result<T> {
    let _scope = pincore::profile::scope(pincore::profile::Phase::SqlSavepoint);
    let mut failure = None;
    let outcome = tx.with_savepoint(|inner| {
        run(inner).map_err(|error| {
            failure = Some(error);
            pincore::relational::Error::LimitExceeded
        })
    });
    match outcome {
        Ok(value) => Ok(value),
        Err(storage) => Err(failure.unwrap_or_else(|| Error::from(storage))),
    }
}
