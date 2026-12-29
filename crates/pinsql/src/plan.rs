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
pub mod cost;
mod search;
pub use search::Alternative;
mod display;
mod join;
mod order;
mod used;
pub(crate) use display::render;
#[cfg(test)]
mod tests;

use crate::ast::{ExplainMode, JoinKind};
use crate::binder::{
    BoundAggregate, BoundAggregation, BoundAssignment, BoundCreateIndex, BoundCreateTable,
    BoundDelete, BoundDropIndex, BoundDropTable, BoundExpr, BoundIndex, BoundOrder,
    BoundProjection, BoundSelect, BoundStatement, BoundStatementKind, BoundTableRef, BoundUpdate,
    ParameterSlot, SchemaStamp,
};
use access::Choice;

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
    /// `EXPLAIN`: the plan of the inner statement, returned as text rows. Only `EXPLAIN
    /// ANALYZE` executes the inner statement, which is then a `SELECT`.
    Explain {
        inner: Box<PlanNode>,
        mode: ExplainMode,
        /// For `EXPLAIN COSTS` with statistics: the plans compared and not chosen.
        rejected: Vec<Rejected>,
    },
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
        /// Which columns the nodes above read, by position; an operator scan copies only those
        /// out of each row and leaves the others NULL. Empty: all of them. Residual filters
        /// directly over the scan read the stored row and need no column here.
        used: Vec<bool>,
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
    /// Groups its input by `group_by` and computes `aggregates` per group. Each output row is the
    /// group values followed by the aggregate values. Without `group_by` it produces exactly one
    /// row, even for an empty input. Groups come out in the order their first row arrived.
    Aggregate {
        input: Box<PlanNode>,
        group_by: Vec<BoundExpr>,
        aggregates: Vec<BoundAggregate>,
        strategy: AggregateStrategy,
    },
    /// Combines each row of `left` with the rows of `right` (a scan of one table, in that
    /// table's own column space) that satisfy `condition`. The output row is the left row
    /// followed by the right row; a LEFT join pads with NULLs a left row that matched nothing.
    /// Rows come out in left order, and for each left row in right order.
    Join {
        kind: JoinKind,
        left: Box<PlanNode>,
        right: Box<PlanNode>,
        strategy: JoinStrategy,
        /// Conjuncts over the combined row, tested on every candidate pair. Conjuncts the
        /// strategy enforces itself (index keys, hash keys) are not repeated here.
        condition: Vec<BoundExpr>,
        /// The number of right columns, for NULL padding.
        right_width: usize,
    },
    /// Drops every row equal to an earlier one (NULL equal to NULL), keeping the first.
    Distinct {
        input: Box<PlanNode>,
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
    /// `ANALYZE`: gathers statistics for `table`, or for every table when `None`. Runs outside
    /// any transaction and writes nothing to the database.
    Analyze {
        table: Option<BoundTableRef>,
    },
}

/// How a [`PlanNode::Join`] finds the right rows for a left row.
#[derive(Clone, Debug, PartialEq)]
pub enum JoinStrategy {
    /// The right scan's access path reads the left row: its key expressions hold
    /// [`OuterColumn`](crate::binder::BoundExprKind::OuterColumn) references, evaluated once
    /// per left row, so each left row costs one index or primary-key lookup.
    IndexNestedLoop,
    /// The right side is read once into a hash table keyed by `right_keys` (right column space);
    /// each left row probes it with `left_keys` (combined space). A NULL key matches nothing.
    Hash {
        left_keys: Vec<BoundExpr>,
        right_keys: Vec<BoundExpr>,
    },
    /// The right side is read once and every pair is tested against the condition.
    NestedLoop,
}

/// How a [`PlanNode::Aggregate`] finds the groups.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AggregateStrategy {
    /// A hash table holds every group until the input ends. Memory grows with the group count.
    Hash,
    /// The input arrives in group order, so each group ends when the next begins and one group
    /// is held at a time.
    Ordered,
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
    let root = plan_kind(kind, true);
    LogicalPlan {
        root,
        parameters,
        dependencies,
    }
}

/// Every whole plan the cost-based planner compares for a SELECT whose tables all have
/// statistics, with a label and its estimate, followed by the rule planner's plan (labelled
/// `rules`). Any other statement gets the rule plan alone. The plan [`plan`] returns is the
/// cheapest of the cost alternatives. For `EXPLAIN`, tests and the planner benchmark.
pub fn alternatives(bound: BoundStatement) -> Vec<Alternative> {
    alternatives_of(bound.kind)
}

fn alternatives_of(kind: BoundStatementKind) -> Vec<Alternative> {
    let rules = plan_kind(kind.clone(), false);
    let mut out = match kind {
        BoundStatementKind::Select(select) if search::has_statistics(&select) => {
            search::alternatives(*select)
        }
        _ => Vec::new(),
    };
    let estimate = cost::estimate(&rules);
    out.push(Alternative {
        label: "rules".to_owned(),
        root: rules,
        estimate,
    });
    out
}

/// A node's inputs, in the order `EXPLAIN` prints them.
pub(crate) fn children(node: &PlanNode) -> Vec<&PlanNode> {
    let mut out = Vec::new();
    visit_children(node, &mut |child| out.push(child));
    out
}

/// Calls `visit` with each of a node's inputs, in the order `EXPLAIN` prints them.
pub(crate) fn visit_children<'a>(node: &'a PlanNode, visit: &mut impl FnMut(&'a PlanNode)) {
    match node {
        PlanNode::Explain { inner, .. } => visit(inner),
        PlanNode::Filter { input, .. }
        | PlanNode::Project { input, .. }
        | PlanNode::Sort { input, .. }
        | PlanNode::Aggregate { input, .. }
        | PlanNode::Distinct { input }
        | PlanNode::Limit { input, .. }
        | PlanNode::Update { input, .. }
        | PlanNode::Delete { input, .. } => visit(input),
        PlanNode::Join { left, right, .. } => {
            visit(left);
            visit(right);
        }
        _ => {}
    }
}

/// The alternatives whose plans differ from `chosen`, each once, cheapest first.
fn rejected(chosen: &PlanNode, alternatives: Vec<Alternative>) -> Vec<Rejected> {
    let mut seen = vec![render(chosen)];
    let mut out = Vec::new();
    for alternative in alternatives {
        let text = render(&alternative.root);
        if seen.contains(&text) {
            continue;
        }
        seen.push(text);
        out.push(Rejected {
            label: if alternative.label == "rules" {
                "the plan without statistics".to_owned()
            } else {
                alternative.label
            },
            estimate: alternative.estimate,
        });
    }
    out.sort_by(|a, b| a.estimate.total.total_cmp(&b.estimate.total));
    out
}

/// A plan the cost planner compared for `EXPLAIN COSTS` and did not choose.
#[derive(Clone, Debug, PartialEq)]
pub struct Rejected {
    /// What sets it apart: its access path or join order.
    pub label: String,
    pub estimate: cost::Estimate,
}

/// Plans the statement with the fixed rules only, whatever statistics its tables have: the plan
/// before Phase 14F. For tests and benchmarks.
pub fn plan_with_rules(bound: BoundStatement) -> LogicalPlan {
    let BoundStatement {
        kind,
        parameters,
        dependencies,
    } = bound;
    LogicalPlan {
        root: plan_kind(kind, false),
        parameters,
        dependencies,
    }
}

/// Plans `kind`. With `costed`, statements whose every table has statistics are planned by
/// estimated cost; the others, and every statement without `costed`, by the fixed rules.
fn plan_kind(kind: BoundStatementKind, costed: bool) -> PlanNode {
    match kind {
        BoundStatementKind::CreateTable(create) => PlanNode::CreateTable(create),
        BoundStatementKind::DropTable(drop) => PlanNode::DropTable(drop),
        BoundStatementKind::CreateIndex(create) => PlanNode::CreateIndex(create),
        BoundStatementKind::DropIndex(drop) => PlanNode::DropIndex(drop),
        BoundStatementKind::Insert(insert) => PlanNode::Insert {
            table: insert.table,
            rows: insert.rows,
        },
        BoundStatementKind::Select(select) => {
            if costed && search::has_statistics(&select) {
                search::cheapest(*select)
            } else {
                plan_select(*select, Choice::Rules)
            }
        }
        BoundStatementKind::Update(update) => {
            let choice = cost_choice(costed, &update.table);
            plan_update(*update, choice)
        }
        BoundStatementKind::Delete(delete) => {
            let choice = cost_choice(costed, &delete.table);
            plan_delete(*delete, choice)
        }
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
        BoundStatementKind::Explain { inner, mode } => {
            let alternatives = if mode == ExplainMode::Costs && costed {
                alternatives_of((*inner).clone())
            } else {
                Vec::new()
            };
            let inner = plan_kind(*inner, costed);
            PlanNode::Explain {
                rejected: rejected(&inner, alternatives),
                inner: Box::new(inner),
                mode,
            }
        }
        BoundStatementKind::Analyze(table) => PlanNode::Analyze { table },
    }
}

/// [`Choice::Cost`] when costing is on and `table` has statistics, else the rules.
fn cost_choice(costed: bool, table: &BoundTableRef) -> Choice {
    if costed && table.statistics.is_some() {
        Choice::Cost
    } else {
        Choice::Rules
    }
}

/// The SELECT pipeline, bottom up: `Scan`, `Filter` for the residual WHERE, then for a grouped
/// query `Aggregate` and `Filter` for HAVING. Without DISTINCT: `Sort` for ORDER BY unless the
/// access path already yields that order, then `Project`. With DISTINCT: `Project`, `Distinct`,
/// then `Sort` over the output columns. `Limit` last.
///
/// `choice` picks the first table's access path. With any choice but [`Choice::Rules`], joins
/// pick their strategies by estimated cost too, and the `ORDER BY ... LIMIT` and grouping
/// rewrites of `plan/order.rs` are left to the candidates (a full index read is one of them).
fn plan_select(select: BoundSelect, choice: Choice) -> PlanNode {
    let BoundSelect {
        table,
        joins,
        projection,
        filter,
        aggregation,
        having,
        distinct,
        order_by,
        limit,
        offset,
    } = select;
    let rewrite = choice == Choice::Rules;
    let (filter, having) = match &aggregation {
        Some(aggregation) if !aggregation.group_by.is_empty() => {
            push_having(filter, having, &aggregation.group_by)
        }
        _ => (filter, having),
    };
    let joined = !joins.is_empty();
    let mut node = if joins.is_empty() {
        let needed = columns_read(
            &above(&projection, &order_by, aggregation.as_ref()),
            filter.as_ref(),
            table.columns.len(),
        );
        scan_with_filter(table, filter, choice, Some(&needed))
    } else {
        let above = above(&projection, &order_by, aggregation.as_ref());
        join::plan_from(table, joins, filter, choice, &above)
    };
    let mut sorted = order_by.is_empty();
    match aggregation {
        Some(BoundAggregation {
            group_by,
            aggregates,
        }) => {
            let used: Vec<&BoundExpr> = group_by
                .iter()
                .chain(
                    aggregates
                        .iter()
                        .filter_map(|aggregate| aggregate.arg.as_ref()),
                )
                .collect();
            let strategy = if order::group_order(&mut node, &group_by, &used, rewrite) {
                AggregateStrategy::Ordered
            } else {
                AggregateStrategy::Hash
            };
            used::mark_used(&mut node, used.iter().copied());
            cover(&mut node);
            node = PlanNode::Aggregate {
                input: Box::new(node),
                group_by,
                aggregates,
                strategy,
            };
            if let Some(having) = having {
                node = PlanNode::Filter {
                    input: Box::new(node),
                    predicates: vec![having],
                };
            }
        }
        None => {
            if !distinct && !sorted {
                sorted = if joined {
                    // Joins keep the left row order, so keys over the first table alone are
                    // served by that table's path, as for a single table (no rewrite). A key on
                    // a later table is not, even when the first table reads one row.
                    let first = order::leftmost(&mut node);
                    order::first_table_only(first, &order_by)
                        && order::provide(first, &order_by, false)
                } else {
                    order::provide(&mut node, &order_by, limit.is_some() && rewrite)
                };
            }
            let used = || {
                projection
                    .iter()
                    .map(|column| &column.expr)
                    .chain(order_by.iter().map(|key| &key.expr).filter(|_| !distinct))
            };
            used::mark_used(&mut node, used());
            cover(&mut node);
        }
    }
    let top = || {
        limit.clone().map(|count| TopK {
            count,
            offset: offset.clone(),
        })
    };
    if distinct {
        node = PlanNode::Project {
            input: Box::new(node),
            columns: projection,
        };
        node = PlanNode::Distinct {
            input: Box::new(node),
        };
        if !sorted {
            node = PlanNode::Sort {
                input: Box::new(node),
                keys: order_by,
                top: top(),
            };
        }
    } else {
        if !sorted {
            node = PlanNode::Sort {
                input: Box::new(node),
                keys: order_by,
                top: top(),
            };
        }
        node = PlanNode::Project {
            input: Box::new(node),
            columns: projection,
        };
    }
    if limit.is_some() || offset.is_some() {
        node = PlanNode::Limit {
            input: Box::new(node),
            count: limit,
            offset,
        };
    }
    node
}

fn plan_update(update: BoundUpdate, choice: Choice) -> PlanNode {
    let BoundUpdate {
        table,
        assignments,
        filter,
    } = update;
    PlanNode::Update {
        input: Box::new(scan_with_filter(table.clone(), filter, choice, None)),
        table,
        assignments,
    }
}

fn plan_delete(delete: BoundDelete, choice: Choice) -> PlanNode {
    let BoundDelete { table, filter } = delete;
    PlanNode::Delete {
        input: Box::new(scan_with_filter(table.clone(), filter, choice, None)),
        table,
    }
}

/// Marks every index scan of a SELECT's `FROM` tree as covering when its index entries hold
/// every column read from it: the columns the nodes above read (the scan's `used`, set by
/// `plan/used.rs`) and those of the residual filter directly over it. Index entries store the
/// index columns and the primary key. Under joins and aggregations too (Phase 14G).
fn cover(node: &mut PlanNode) {
    match node {
        PlanNode::Filter { input, predicates } if matches!(**input, PlanNode::Scan { .. }) => {
            cover_scan(input, predicates);
        }
        PlanNode::Scan { .. } => cover_scan(node, &[]),
        PlanNode::Filter { input, .. }
        | PlanNode::Project { input, .. }
        | PlanNode::Sort { input, .. }
        | PlanNode::Aggregate { input, .. }
        | PlanNode::Distinct { input }
        | PlanNode::Limit { input, .. } => cover(input),
        PlanNode::Join { left, right, .. } => {
            cover(left);
            cover(right);
        }
        _ => {}
    }
}

fn cover_scan(scan: &mut PlanNode, predicates: &[BoundExpr]) {
    let PlanNode::Scan {
        table,
        access,
        used,
    } = scan
    else {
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
    let mut all = if used.is_empty() {
        (0..table.columns.len()).all(available)
    } else {
        used.iter()
            .enumerate()
            .all(|(position, &read)| !read || available(position))
    };
    for predicate in predicates {
        predicate.visit_columns(&mut |position| all &= available(position));
    }
    *covering = all;
}

/// The expressions evaluated over the `FROM` rows above the filter: the group expressions and
/// aggregate arguments of a grouped SELECT, else its projection and `ORDER BY` keys.
fn above<'e>(
    projection: &'e [BoundProjection],
    order_by: &'e [BoundOrder],
    aggregation: Option<&'e BoundAggregation>,
) -> Vec<&'e BoundExpr> {
    match aggregation {
        Some(aggregation) => aggregation
            .group_by
            .iter()
            .chain(aggregation.aggregates.iter().filter_map(|a| a.arg.as_ref()))
            .collect(),
        None => projection
            .iter()
            .map(|column| &column.expr)
            .chain(order_by.iter().map(|key| &key.expr))
            .collect(),
    }
}

/// The columns of a `width`-column row that `exprs` and `filter` read.
fn columns_read(exprs: &[&BoundExpr], filter: Option<&BoundExpr>, width: usize) -> Vec<bool> {
    let mut read = vec![false; width];
    for expr in exprs.iter().copied().chain(filter) {
        expr.visit_columns(&mut |position| {
            if let Some(slot) = read.get_mut(position) {
                *slot = true;
            }
        });
    }
    read
}

/// Moves the conjuncts of `having` that only compare a group column with a literal or a
/// parameter into the WHERE clause, rewritten over the input row (Phase 14G): a group's value of
/// that column is every one of its rows' value, so filtering rows first drops exactly the
/// groups HAVING would drop, before they are built. Such a comparison cannot fail, so moving it
/// never raises an error HAVING would not. The rest of `having` stays.
fn push_having(
    filter: Option<BoundExpr>,
    having: Option<BoundExpr>,
    group_by: &[BoundExpr],
) -> (Option<BoundExpr>, Option<BoundExpr>) {
    let Some(having) = having else {
        return (filter, None);
    };
    let mut conjuncts = Vec::new();
    access::split_conjuncts(having, &mut conjuncts);
    let mut pushed: Vec<BoundExpr> = Vec::new();
    let mut kept: Vec<BoundExpr> = Vec::new();
    for conjunct in conjuncts {
        match group_comparison(&conjunct, group_by) {
            Some(rewritten) => pushed.push(rewritten),
            None => kept.push(conjunct),
        }
    }
    let and = |left: BoundExpr, right: BoundExpr| BoundExpr {
        nullable: left.nullable || right.nullable,
        span: left.span,
        ty: left.ty,
        kind: crate::binder::BoundExprKind::Binary {
            op: crate::ast::BinaryOp::And,
            left: Box::new(left),
            right: Box::new(right),
        },
    };
    let filter = filter.into_iter().chain(pushed).reduce(and);
    (filter, kept.into_iter().reduce(and))
}

/// `group column op value` in the aggregation's output space, rewritten over the input row,
/// when the group expression is a bare input column and `value` a literal or parameter.
fn group_comparison(expr: &BoundExpr, group_by: &[BoundExpr]) -> Option<BoundExpr> {
    use crate::ast::BinaryOp;
    use crate::binder::BoundExprKind as K;
    let K::Binary { op, left, right } = &expr.kind else {
        return None;
    };
    if !matches!(
        op,
        BinaryOp::Eq
            | BinaryOp::NotEq
            | BinaryOp::Lt
            | BinaryOp::LtEq
            | BinaryOp::Gt
            | BinaryOp::GtEq
    ) {
        return None;
    }
    let constant = |e: &BoundExpr| matches!(e.kind, K::Literal(_) | K::Parameter(_));
    let group = |e: &BoundExpr| match e.kind {
        K::Column(position) => group_by
            .get(position)
            .filter(|g| matches!(g.kind, K::Column(_)))
            .cloned(),
        _ => None,
    };
    let (new_left, new_right) = match (group(left), group(right)) {
        (Some(column), None) if constant(right) => (column, (**right).clone()),
        (None, Some(column)) if constant(left) => ((**left).clone(), column),
        _ => return None,
    };
    Some(BoundExpr {
        kind: K::Binary {
            op: *op,
            left: Box::new(new_left),
            right: Box::new(new_right),
        },
        ..expr.clone()
    })
}

/// The row source for a table with an optional WHERE clause.
fn scan_with_filter(
    table: BoundTableRef,
    filter: Option<BoundExpr>,
    choice: Choice,
    needed: Option<&[bool]>,
) -> PlanNode {
    let mut conjuncts = Vec::new();
    if let Some(filter) = filter {
        access::split_conjuncts(filter, &mut conjuncts);
    }
    scan_with_conjuncts(table, conjuncts, choice, needed)
}

/// [`scan_with_filter`] for a filter already split into conjuncts. A list, not a rebuilt AND
/// tree, so its length is not limited by the expression depth.
///
/// `needed`: the table's columns the statement reads, if known; an index whose entries hold them
/// all is costed as covering when the path is chosen by cost.
fn scan_with_conjuncts(
    table: BoundTableRef,
    conjuncts: Vec<BoundExpr>,
    choice: Choice,
    needed: Option<&[bool]>,
) -> PlanNode {
    let (access, residual) = access::choose(&table, conjuncts, choice, needed);
    let scan = PlanNode::Scan {
        table,
        access: Box::new(access),
        used: Vec::new(),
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
