// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Logical planning: turns a bound statement into a tree of plan nodes.
//!
//! The planner makes no cost decisions. Access paths are chosen by fixed rules over the
//! primary key (see `plan/access.rs`), and everything the rules do not capture stays in a residual
//! [`PlanNode::Filter`]. A plan is pure data: it reads no storage, and it keeps the
//! [`SchemaStamp`]s and [`ParameterSlot`]s of the bound statement so a prepared statement can
//! revalidate it. See `docs/SQL_ARCHITECTURE.md`.

mod access;
mod display;
mod order;
pub(crate) use display::render;
#[cfg(test)]
mod tests;

use crate::binder::{
    BoundAssignment, BoundCreateIndex, BoundCreateTable, BoundDelete, BoundDropIndex,
    BoundDropTable, BoundExpr, BoundIndex, BoundOrder, BoundProjection, BoundSelect,
    BoundStatement, BoundStatementKind, BoundTableRef, BoundUpdate, ParameterSlot, SchemaStamp,
};

/// A planned statement.
///
/// Expressions refer to columns by position in the table they are evaluated against: the
/// row produced by the nearest [`PlanNode::Scan`] below them.
#[derive(Clone, Debug, PartialEq)]
pub struct LogicalPlan {
    pub root: PlanNode,
    /// One slot per parameter, in index order, copied from the bound statement.
    pub parameters: Vec<ParameterSlot>,
    /// The table versions the plan was built against, copied from the bound statement.
    pub dependencies: Vec<SchemaStamp>,
}

/// A node of the plan tree. Rows flow from the leaves (scans) to the root.
#[derive(Clone, Debug, PartialEq)]
pub enum PlanNode {
    /// `EXPLAIN`: the plan of the inner statement, returned as text rows. The inner statement
    /// is never executed.
    Explain(Box<PlanNode>),
    CreateTable(Box<BoundCreateTable>),
    DropTable(BoundDropTable),
    CreateIndex(Box<BoundCreateIndex>),
    DropIndex(BoundDropIndex),
    /// Rows of expressions, one per table column in table order. Omitted columns are already
    /// filled with their default or NULL by the binder.
    Insert {
        table: BoundTableRef,
        rows: Vec<Vec<BoundExpr>>,
    },
    /// Reads a table through one access path. Produces every row the path selects, which may
    /// include rows a residual filter above it then discards.
    Scan {
        table: BoundTableRef,
        /// Boxed: index paths with parameter bounds are much larger than every other node.
        access: Box<AccessPath>,
    },
    /// Keeps the rows for which every predicate is TRUE. The predicates are a conjunction, in
    /// the order the WHERE clause wrote them.
    Filter {
        input: Box<PlanNode>,
        predicates: Vec<BoundExpr>,
    },
    /// Output expressions with their names, evaluated against each input row.
    Project {
        input: Box<PlanNode>,
        columns: Vec<BoundProjection>,
    },
    /// Sorts its input by `keys`, most significant first. Rows whose keys compare equal keep
    /// their input order, so the result is deterministic. With `top`, only the first
    /// `count + offset` rows are kept while reading (a bounded top-k heap); the `Limit` above
    /// still skips and cuts.
    Sort {
        input: Box<PlanNode>,
        keys: Vec<BoundOrder>,
        top: Option<TopK>,
    },
    /// Skips `offset` rows, then returns at most `count` rows. Both are typed UInt64.
    Limit {
        input: Box<PlanNode>,
        count: Option<BoundExpr>,
        offset: Option<BoundExpr>,
    },
    /// Writes the rows produced by `input`. `input` is the row source of the UPDATE: a scan
    /// with its residual filter.
    Update {
        input: Box<PlanNode>,
        table: BoundTableRef,
        assignments: Vec<BoundAssignment>,
    },
    /// Deletes the rows produced by `input`, which is the row source of the DELETE.
    Delete {
        input: Box<PlanNode>,
        table: BoundTableRef,
    },
    Transaction(TransactionControl),
}

/// The `LIMIT` and `OFFSET` above a [`PlanNode::Sort`]: the sort needs to keep only its first
/// `count + offset` rows. Both are typed UInt64, as in [`PlanNode::Limit`].
#[derive(Clone, Debug, PartialEq)]
pub struct TopK {
    pub count: BoundExpr,
    pub offset: Option<BoundExpr>,
}

/// Transaction-control statements. They carry no plan of their own; the session executes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionControl {
    Begin,
    Commit,
    Rollback,
    RollbackTo { name: String },
    Savepoint { name: String },
    Release { name: String },
}

/// How a [`PlanNode::Scan`] reads its table. Key expressions are listed in primary-key order
/// and are evaluated once per execution, before the scan starts.
///
/// A key expression that evaluates to NULL matches no rows, because a comparison with NULL is
/// unknown. Executors must treat it that way rather than passing NULL to storage.
///
/// New access paths may be added, so code outside this crate must keep a wildcard arm.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AccessPath {
    /// Every primary-key column is fixed by an equality. Reads at most one row.
    PointLookup { key: Vec<BoundExpr> },
    /// Equality on a leading primary-key prefix, shorter than the whole key. Reads every row
    /// whose leading columns equal `prefix`.
    PrefixRange { prefix: Vec<BoundExpr> },
    /// Rows between two key bounds. A bound's tuple is a leading prefix of the primary key
    /// (see [`KeyBound`]). `None` is unbounded on that side.
    Range {
        lower: Option<KeyBound>,
        upper: Option<KeyBound>,
    },
    /// Entries of a ready secondary index whose leading columns equal `equal`, further
    /// restricted on the next index column by `lower` and `upper`, in index order. Each entry's
    /// row is read from the same snapshot. `equal` covers every index column, or a leading
    /// prefix; a bound is only present when `equal` is a strict prefix. Comparisons never match
    /// NULL, exactly as in SQL, so the conjuncts the path consumed need no residual check.
    Index {
        index: BoundIndex,
        equal: Vec<BoundExpr>,
        lower: Option<IndexBound>,
        upper: Option<IndexBound>,
        /// Set only for SELECT, when every column the statement reads (projection and residual
        /// predicates) is an index column or a primary-key column. Values then come from the
        /// index entry and the row is read only for entries the index cannot reproduce exactly.
        covering: bool,
    },
    /// Every row of the table.
    FullScan,
}

impl AccessPath {
    /// Whether the path reads at most one row: a full primary key, or every column of a unique
    /// index, fixed by equality.
    pub fn is_unique_lookup(&self) -> bool {
        match self {
            Self::PointLookup { .. } => true,
            Self::Index {
                index,
                equal,
                lower: None,
                upper: None,
                ..
            } => index.unique && equal.len() == index.columns.len(),
            _ => false,
        }
    }
}

/// One end of an [`AccessPath::Index`] range, on the index column after the equality prefix.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexBound {
    pub value: BoundExpr,
    pub inclusive: bool,
    /// Further bounds on the same side whose values are only known at execution (parameters).
    /// The executor uses the tightest of `value` and these; every one was consumed, so none is
    /// in the residual filter. Each entry is a value and whether it is inclusive.
    pub alternatives: Vec<(BoundExpr, bool)>,
}

/// One end of a [`AccessPath::Range`]. The tuple is a leading prefix of the primary key, so it
/// bounds every row whose leading columns match it, as in `pincore`'s `scan`:
///
/// * `inclusive` on a lower bound: rows whose prefix is greater than or equal to the tuple.
/// * `!inclusive` on a lower bound: rows whose prefix is greater than the tuple. For a prefix
///   tuple this skips the whole group, not just its first row.
/// * the same two cases mirrored for an upper bound.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyBound {
    pub values: Vec<BoundExpr>,
    pub inclusive: bool,
    /// Further values for the last tuple element on the same side, chosen between at execution
    /// as in [`IndexBound::alternatives`]. Empty unless a parameter bounds this side.
    pub alternatives: Vec<(BoundExpr, bool)>,
}

/// Plans a bound statement. It never fails: every bound statement has a plan.
///
/// Access paths and residual predicates follow the rules in `plan/access.rs`. The plan carries the
/// statement's parameter slots and dependencies unchanged.
pub fn plan(bound: BoundStatement) -> LogicalPlan {
    let BoundStatement {
        kind,
        parameters,
        dependencies,
    } = bound;
    let root = plan_kind(kind);
    LogicalPlan {
        root,
        parameters,
        dependencies,
    }
}

fn plan_kind(kind: BoundStatementKind) -> PlanNode {
    match kind {
        BoundStatementKind::CreateTable(create) => PlanNode::CreateTable(create),
        BoundStatementKind::DropTable(drop) => PlanNode::DropTable(drop),
        BoundStatementKind::CreateIndex(create) => PlanNode::CreateIndex(create),
        BoundStatementKind::DropIndex(drop) => PlanNode::DropIndex(drop),
        BoundStatementKind::Insert(insert) => PlanNode::Insert {
            table: insert.table,
            rows: insert.rows,
        },
        BoundStatementKind::Select(select) => plan_select(*select),
        BoundStatementKind::Update(update) => plan_update(*update),
        BoundStatementKind::Delete(delete) => plan_delete(*delete),
        BoundStatementKind::Begin => PlanNode::Transaction(TransactionControl::Begin),
        BoundStatementKind::Commit => PlanNode::Transaction(TransactionControl::Commit),
        BoundStatementKind::Rollback { savepoint: None } => {
            PlanNode::Transaction(TransactionControl::Rollback)
        }
        BoundStatementKind::Rollback {
            savepoint: Some(name),
        } => PlanNode::Transaction(TransactionControl::RollbackTo { name }),
        BoundStatementKind::Savepoint { name } => {
            PlanNode::Transaction(TransactionControl::Savepoint { name })
        }
        BoundStatementKind::Release { name } => {
            PlanNode::Transaction(TransactionControl::Release { name })
        }
        BoundStatementKind::Explain(inner) => PlanNode::Explain(Box::new(plan_kind(*inner))),
    }
}

/// `Scan`, then `Filter` for the residual, then `Sort` for `ORDER BY` unless the access path
/// already yields that order, then `Project`, then `Limit` when present.
fn plan_select(select: BoundSelect) -> PlanNode {
    let BoundSelect {
        table,
        projection,
        filter,
        order_by,
        limit,
        offset,
    } = select;
    let mut node = scan_with_filter(table, filter);
    let sorted = order_by.is_empty() || order::provide(&mut node, &order_by, limit.is_some());
    let used = projection
        .iter()
        .map(|column| &column.expr)
        .chain(order_by.iter().map(|key| &key.expr));
    mark_covering(&mut node, used);
    if !sorted {
        node = PlanNode::Sort {
            input: Box::new(node),
            keys: order_by,
            top: limit.clone().map(|count| TopK {
                count,
                offset: offset.clone(),
            }),
        };
    }
    node = PlanNode::Project {
        input: Box::new(node),
        columns: projection,
    };
    if limit.is_some() || offset.is_some() {
        node = PlanNode::Limit {
            input: Box::new(node),
            count: limit,
            offset,
        };
    }
    node
}

fn plan_update(update: BoundUpdate) -> PlanNode {
    let BoundUpdate {
        table,
        assignments,
        filter,
    } = update;
    PlanNode::Update {
        input: Box::new(scan_with_filter(table.clone(), filter)),
        table,
        assignments,
    }
}

fn plan_delete(delete: BoundDelete) -> PlanNode {
    let BoundDelete { table, filter } = delete;
    PlanNode::Delete {
        input: Box::new(scan_with_filter(table.clone(), filter)),
        table,
    }
}

/// Marks a SELECT's index path as covering when the index entry holds every column the
/// statement reads: `used` (the projection and the sort keys) and the residual predicates. Index
/// entries store the index columns and the primary key, so those are the columns available
/// without the row.
fn mark_covering<'e>(node: &mut PlanNode, used: impl Iterator<Item = &'e BoundExpr>) {
    let (scan, predicates) = match node {
        PlanNode::Filter { input, predicates } => (input.as_mut(), predicates.as_slice()),
        scan => (scan, &[][..]),
    };
    let PlanNode::Scan { table, access } = scan else {
        return;
    };
    let AccessPath::Index {
        index, covering, ..
    } = access.as_mut()
    else {
        return;
    };
    let available = |position: usize| {
        index.columns.contains(&position) || table.primary_key.contains(&position)
    };
    let mut all = true;
    for expr in used {
        expr.visit_columns(&mut |position| all &= available(position));
    }
    for expr in predicates {
        expr.visit_columns(&mut |position| all &= available(position));
    }
    *covering = all;
}

/// The row source for a table with an optional WHERE clause.
fn scan_with_filter(table: BoundTableRef, filter: Option<BoundExpr>) -> PlanNode {
    let (access, residual) = access::choose(&table, filter);
    let scan = PlanNode::Scan {
        table,
        access: Box::new(access),
    };
    if residual.is_empty() {
        scan
    } else {
        PlanNode::Filter {
            input: Box::new(scan),
            predicates: residual,
        }
    }
}
