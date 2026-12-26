// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prepared statements: parse once, bind and plan against a catalog, then revalidate the plan
//! against the catalog of whichever snapshot executes it. See `docs/PREPARED_STATEMENTS.md`.
//!
//! A [`PreparedStatement`] owns its syntax tree, so revalidation rebinds from the stored AST and
//! never parses again. It keeps one bound plan, plus the guards that decide whether that plan is
//! still valid for a given catalog: for every table the statement reads, writes, creates or drops,
//! the table's [`SchemaStamp`] (or its absence) at bind time. A plan is only handed out by
//! [`PreparedStatement::validated_plan`] after its guards have been checked against the catalog it
//! is about to run on.

mod params;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::ast::ParsedStatement;
use crate::binder::{
    BoundStatement, BoundStatementKind, BoundTableRef, Catalog, ParameterSlot, SchemaStamp,
    SqlType, bind,
};
use crate::plan::{LogicalPlan, PlanNode, plan as plan_statement};
use crate::{Error, ErrorKind, Limits, Result, parse};
use pincore::relational::Value;

/// The outcome of [`PreparedStatement::revalidate`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Revalidation {
    /// Every guard matched the catalog. Nothing was rebound and the stored plan is unchanged.
    Unchanged,
    /// The statement was rebound from its stored AST against the catalog. The stored plan, its
    /// stamps and its guards now describe that catalog. This includes a forced rebind after
    /// [`PreparedStatement::invalidate`] whose result happens to equal the old plan.
    Rebound,
}

/// One column of a `SELECT`'s result, in output order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultColumn {
    pub name: String,
    pub ty: SqlType,
    pub nullable: bool,
}

/// A statement parsed once, bound and planned against a catalog, and revalidated before each
/// execution.
///
/// Parameter values are checked with [`check_parameters`](Self::check_parameters). The plan may
/// only be executed after [`validated_plan`](Self::validated_plan) (or an explicit
/// [`revalidate`](Self::revalidate)) against the catalog of the executing snapshot.
#[derive(Debug)]
pub struct PreparedStatement {
    parsed: ParsedStatement,
    plan: LogicalPlan,
    guards: Vec<TableGuard>,
    parameter_nullable: Vec<bool>,
    result_columns: Arc<[ResultColumn]>,
    invalidated: bool,
    database_identity: Option<[u8; 16]>,
}

/// Parses `sql` once with `limits`, then binds and plans it against `catalog`.
///
/// Parse errors and bind errors (unknown names, type errors, parameters whose type cannot be
/// inferred) are returned as they are. Nothing is retained on failure.
pub fn prepare(sql: &str, limits: &Limits, catalog: &mut dyn Catalog) -> Result<PreparedStatement> {
    let parsed = parse(sql, limits)?;
    note_parse();
    prepare_parsed(parsed, catalog)
}

/// Binds and plans an already parsed statement; [`prepare`] is this plus the parse. The executor
/// uses it so it can read the statement's kind before it chooses a transaction.
pub(crate) fn prepare_parsed(
    parsed: ParsedStatement,
    catalog: &mut dyn Catalog,
) -> Result<PreparedStatement> {
    let _scope = pincore::profile::scope(pincore::profile::Phase::SqlBind);
    let compiled = compile(&parsed, catalog)?;
    Ok(PreparedStatement {
        parsed,
        plan: compiled.plan,
        guards: compiled.guards,
        parameter_nullable: compiled.parameter_nullable,
        result_columns: compiled.result_columns.into(),
        invalidated: false,
        database_identity: catalog.database_identity(),
    })
}

impl PreparedStatement {
    /// The positional parameter slots, in index order. Parameter `i` of a call takes the type of
    /// slot `i`.
    pub fn parameter_types(&self) -> &[ParameterSlot] {
        &self.plan.parameters
    }

    /// For each parameter slot, whether NULL is accepted. Same order as
    /// [`parameter_types`](Self::parameter_types).
    pub fn parameter_nullability(&self) -> &[bool] {
        &self.parameter_nullable
    }

    /// The output columns of a `SELECT`, in output order. Empty for other statements.
    pub fn result_columns(&self) -> &[ResultColumn] {
        &self.result_columns
    }

    /// The result columns as one shared allocation, so each execution hands its
    /// [`QueryResult::Select`](crate::QueryResult::Select) a reference instead of a copy.
    pub(crate) fn shared_columns(&self) -> &Arc<[ResultColumn]> {
        &self.result_columns
    }

    /// The table versions the stored plan was bound against.
    pub fn dependencies(&self) -> &[SchemaStamp] {
        &self.plan.dependencies
    }

    /// The stored plan. It reflects the last successful bind, which is not necessarily the
    /// catalog of the snapshot about to run. Executors should use
    /// [`validated_plan`](Self::validated_plan) instead.
    pub fn plan(&self) -> &LogicalPlan {
        &self.plan
    }

    /// Checks argument values against the parameter slots of the stored plan: the count must
    /// match exactly, each value must be of the slot's type (or an integer that fits it), and NULL
    /// is accepted only where [`parameter_nullability`](Self::parameter_nullability) allows it.
    /// See `docs/PREPARED_STATEMENTS.md` for the full rules.
    ///
    /// Call this after revalidation, so that the slots describe the catalog the statement runs on.
    pub fn check_parameters(&self, values: &[Value]) -> Result<()> {
        let _scope = pincore::profile::scope(pincore::profile::Phase::SqlValidate);
        params::check(values, &self.plan.parameters, &self.parameter_nullable)
    }

    /// Makes the stored plan match `catalog`.
    ///
    /// If every guard matches the catalog, nothing is done and the result is
    /// [`Revalidation::Unchanged`]. Otherwise, or after [`invalidate`](Self::invalidate), the
    /// statement is rebound from its stored AST. The new plan replaces the old one only if the
    /// rebind succeeds, keeps the same parameter slots, and (for `SELECT`) produces the same result
    /// columns. Then the result is [`Revalidation::Rebound`].
    ///
    /// Errors (the stored plan is left as it was):
    /// * [`ErrorKind::UnknownTable`] when a table the statement uses no longer resolves (dropped
    ///   or renamed). The binder's error is returned unchanged.
    /// * [`ErrorKind::SchemaChanged`] when the statement no longer binds for another reason (for
    ///   example a column it uses is gone), or when its parameter types or result columns would
    ///   change.
    /// * [`ErrorKind::Engine`] for a storage error. It is not a schema problem and is returned
    ///   unchanged.
    pub fn revalidate(&mut self, catalog: &mut dyn Catalog) -> Result<Revalidation> {
        let database_identity = catalog.database_identity();
        self.check_database(database_identity)?;
        if !self.invalidated && self.guards_match(catalog)? {
            self.database_identity = self.database_identity.or(database_identity);
            return Ok(Revalidation::Unchanged);
        }
        let compiled = compile(&self.parsed, catalog).map_err(rebind_error)?;
        for old in &self.guards {
            if old.require_same_object && compiled.guards.iter().any(|new| old.was_replaced_by(new))
            {
                return Err(Error::new(
                    ErrorKind::SchemaChanged,
                    "table was replaced; prepare the statement again",
                ));
            }
        }
        if compiled.plan.parameters != self.plan.parameters {
            return Err(Error::new(
                ErrorKind::SchemaChanged,
                "parameter types changed; prepare the statement again",
            ));
        }
        if compiled.result_columns[..] != self.result_columns[..] {
            return Err(Error::new(
                ErrorKind::SchemaChanged,
                "result columns changed; prepare the statement again",
            ));
        }
        self.plan = compiled.plan;
        self.guards = compiled.guards;
        self.parameter_nullable = compiled.parameter_nullable;
        self.result_columns = compiled.result_columns.into();
        self.invalidated = false;
        Ok(Revalidation::Rebound)
    }

    /// Revalidates against `catalog` and returns the plan to execute. This is the only way an
    /// executor should obtain a plan. On error no plan is returned.
    pub fn validated_plan(&mut self, catalog: &mut dyn Catalog) -> Result<&LogicalPlan> {
        let _scope = pincore::profile::scope(pincore::profile::Phase::SqlValidate);
        self.revalidate(catalog)?;
        Ok(&self.plan)
    }

    /// Every plan the planner compares for this statement, bound against `catalog` (see
    /// [`crate::plan::alternatives`]). For tests and benchmarks; the stored plan is unchanged.
    #[doc(hidden)]
    pub fn plan_alternatives(
        &self,
        catalog: &mut dyn Catalog,
    ) -> Result<Vec<crate::plan::Alternative>> {
        let bound = bind(&self.parsed, catalog)?;
        Ok(crate::plan::alternatives(bound))
    }

    /// Replaces the stored plan's root with one of [`Self::plan_alternatives`], until the next
    /// rebind. For tests and benchmarks: the caller must pass a plan of this same statement.
    #[doc(hidden)]
    pub fn use_plan_root(&mut self, root: PlanNode) {
        self.plan.root = root;
    }

    /// Forces the next [`revalidate`](Self::revalidate) to rebind, whatever the guards say.
    pub fn invalidate(&mut self) {
        self.invalidated = true;
    }

    pub(crate) fn check_database(&self, identity: Option<[u8; 16]>) -> Result<()> {
        if !self.guards.is_empty()
            && let (Some(expected), Some(actual)) = (self.database_identity, identity)
            && expected != actual
        {
            return Err(Error::new(
                ErrorKind::SchemaChanged,
                "statement belongs to a different database",
            ));
        }
        Ok(())
    }

    pub(crate) fn needs_rebind(&self) -> bool {
        self.invalidated
    }

    fn guards_match(&self, catalog: &mut dyn Catalog) -> Result<bool> {
        for guard in &self.guards {
            if !catalog.matches_table_stamp(&guard.schema, &guard.name, guard.stamp.as_ref())? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// The result of binding and planning one parsed statement against one catalog.
struct Compiled {
    plan: LogicalPlan,
    guards: Vec<TableGuard>,
    parameter_nullable: Vec<bool>,
    result_columns: Vec<ResultColumn>,
}

fn compile(parsed: &ParsedStatement, catalog: &mut dyn Catalog) -> Result<Compiled> {
    let bound = bind(parsed, catalog)?;
    let guards = guards_for(&bound, catalog)?;
    let plan = plan_statement(bound);
    let parameter_nullable = params::nullable_parameters(&plan.root, plan.parameters.len());
    let result_columns = result_columns(&plan.root);
    Ok(Compiled {
        plan,
        guards,
        parameter_nullable,
        result_columns,
    })
}

/// One table the statement's binding depends on: its name and what the catalog said about it.
/// `stamp` is `None` when the table did not exist at bind time, which is what `CREATE TABLE` and
/// `DROP TABLE IF EXISTS` depend on.
#[derive(Clone, Debug, Eq, PartialEq)]
struct TableGuard {
    schema: Arc<str>,
    name: Arc<str>,
    stamp: Option<SchemaStamp>,
    require_same_object: bool,
}

impl TableGuard {
    /// The table must still be the same object with the same definition and the same ready
    /// indexes: the plan may read through one of them.
    fn present(table: &BoundTableRef) -> Self {
        Self {
            schema: table.schema.clone(),
            name: table.name.clone(),
            stamp: Some(table.stamp.clone()),
            require_same_object: true,
        }
    }

    /// Like [`present`](Self::present), but any set of indexes is accepted. For statements
    /// whose plan never reads an index; `pincore` maintains entries on every write.
    fn present_ignoring_indexes(table: &BoundTableRef) -> Self {
        Self {
            stamp: Some(table.stamp.clone().ignoring_indexes()),
            ..Self::present(table)
        }
    }

    fn was_replaced_by(&self, new: &Self) -> bool {
        self.schema == new.schema
            && self.name == new.name
            && self.stamp.as_ref().map(SchemaStamp::table_id)
                != new.stamp.as_ref().map(SchemaStamp::table_id)
    }

    /// Records whatever the catalog currently says about `schema.name`.
    fn lookup(catalog: &mut dyn Catalog, schema: &str, name: &str) -> Result<Self> {
        let stamp = catalog.table(schema, name)?.map(|table| table.stamp);
        Ok(Self {
            schema: schema.into(),
            name: name.into(),
            stamp,
            require_same_object: false,
        })
    }
}

/// The guards for a bound statement. Schemas cannot be dropped in `pincore`, so schema existence
/// never changes after a successful bind and needs no guard.
fn guards_for(bound: &BoundStatement, catalog: &mut dyn Catalog) -> Result<Vec<TableGuard>> {
    guards_for_kind(&bound.kind, catalog)
}

fn guards_for_kind(
    kind: &BoundStatementKind,
    catalog: &mut dyn Catalog,
) -> Result<Vec<TableGuard>> {
    Ok(match kind {
        // The plan shown depends on everything the inner statement's plan depends on, indexes
        // included, so EXPLAIN guards the full table stamp even for INSERT.
        BoundStatementKind::Explain { inner, .. } => match inner.as_ref() {
            BoundStatementKind::Insert(insert) => vec![TableGuard::present(&insert.table)],
            other => guards_for_kind(other, catalog)?,
        },
        BoundStatementKind::Insert(insert) => {
            vec![TableGuard::present_ignoring_indexes(&insert.table)]
        }
        BoundStatementKind::Select(select) => std::iter::once(&select.table)
            .chain(select.joins.iter().map(|join| &join.table))
            .map(TableGuard::present)
            .collect(),
        BoundStatementKind::Update(update) => vec![TableGuard::present(&update.table)],
        BoundStatementKind::Delete(delete) => vec![TableGuard::present(&delete.table)],
        BoundStatementKind::CreateTable(create) => {
            vec![TableGuard::lookup(catalog, &create.schema, &create.name)?]
        }
        BoundStatementKind::DropTable(drop) => {
            vec![TableGuard::lookup(catalog, &drop.schema, &drop.name)?]
        }
        // Index existence is checked again at execution, so the table's indexes do not matter.
        BoundStatementKind::CreateIndex(create) => {
            vec![TableGuard::present_ignoring_indexes(&create.table)]
        }
        _ => Vec::new(),
    })
}

/// The output columns of the plan's projection. A `LIMIT`, sort or DISTINCT above the projection
/// does not change them.
fn result_columns(root: &PlanNode) -> Vec<ResultColumn> {
    match root {
        PlanNode::Project { columns, .. } => columns
            .iter()
            .map(|column| ResultColumn {
                name: column.name.clone(),
                ty: column.expr.ty,
                nullable: column.expr.nullable,
            })
            .collect(),
        PlanNode::Limit { input, .. }
        | PlanNode::Sort { input, .. }
        | PlanNode::Distinct { input } => result_columns(input),
        PlanNode::Explain { .. } => vec![ResultColumn {
            name: "plan".to_owned(),
            ty: SqlType::Known(pincore::relational::DataType::Text),
            nullable: false,
        }],
        _ => Vec::new(),
    }
}

/// Maps a failed rebind to the error a caller should see. Storage errors and missing tables keep
/// their kind. Any other bind failure means the statement no longer binds, which is a schema
/// change.
fn rebind_error(error: Error) -> Error {
    match error.kind() {
        ErrorKind::Engine | ErrorKind::UnknownTable => error,
        _ => Error::new(
            ErrorKind::SchemaChanged,
            format!("statement no longer binds: {error}"),
        ),
    }
}

#[cfg(test)]
thread_local! {
    static PARSE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts parses in tests so that "parse once" is checked, not assumed. Compiles to nothing
/// outside tests.
#[cfg(test)]
fn note_parse() {
    PARSE_CALLS.with(|calls| calls.set(calls.get() + 1));
}

#[cfg(not(test))]
fn note_parse() {}

#[cfg(test)]
fn parse_calls() -> usize {
    PARSE_CALLS.with(std::cell::Cell::get)
}
