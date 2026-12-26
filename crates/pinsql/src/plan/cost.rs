// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Cardinality estimation and the cost model (Phase 14F). See `docs/COST_MODEL.md`.
//!
//! [`estimate`] walks a finished plan tree bottom up and returns, for its root, the estimated
//! number of rows and the estimated time to produce the first and the last of them. Every
//! number is in nanoseconds of the cloud VM the constants were measured on
//! (`examples/planbench.rs --mode calibrate`); only their ratios matter for choosing plans.
//!
//! Selectivity follows the usual independence assumption: the fraction of rows a conjunction
//! keeps is the product of the fractions of its conjuncts. Equalities use the most common values
//! and the histogram for a literal, and `rows / distinct values` for a parameter or a per-probe
//! value; ranges use the histogram for a literal and one third for anything else. Index and
//! primary-key prefixes use their own distinct counts, which captures correlation between their
//! columns. Without statistics a table is assumed to hold [`DEFAULT_ROWS`] rows; the planner
//! only costs statements whose every table has statistics.

use pincore::relational::{ColumnStatistics, KeyStatistics, Value};

use super::{AccessPath, AggregateStrategy, JoinStrategy, KeyBound, PlanNode};
use crate::Span;
use crate::ast::{BinaryOp, JoinKind};
use crate::binder::{BoundExpr, BoundExprKind, BoundTableRef};

/// Reading one row of a primary-key scan, in order, with its used columns decoded.
pub(crate) const SCAN_ROW: f64 = 45.0;
/// Reading one entry of a secondary-index scan, in order.
pub(crate) const INDEX_ENTRY: f64 = 110.0;
/// Reading the row an index entry names: a second descent of the tree.
pub(crate) const FETCH: f64 = 500.0;
/// [`FETCH`] when the entries come in primary-key order (an equality on every index column of
/// a non-unique index): neighbouring rows share leaves.
pub(crate) const FETCH_IN_ORDER: f64 = 350.0;
/// Positioning a cursor or reading one row by its key.
pub(crate) const SEEK: f64 = 700.0;
/// Evaluating one predicate for one row.
pub(crate) const PREDICATE: f64 = 25.0;
/// Inserting one row into a hash table (join build side, DISTINCT).
pub(crate) const HASH_BUILD: f64 = 300.0;
/// Setting up a hash join: its table and the build pass.
pub(crate) const HASH_SETUP: f64 = 20_000.0;
/// Probing a hash table with one row.
pub(crate) const HASH_PROBE: f64 = 150.0;
/// Adding one row to a hash aggregation group.
pub(crate) const AGGREGATE_ROW: f64 = 130.0;
/// One comparison-and-move of a sort, per row per level (`n log2 n` in all).
pub(crate) const SORT_STEP: f64 = 100.0;
/// Producing one output row (projection, copying the row out).
pub(crate) const OUTPUT_ROW: f64 = 20.0;
/// Writing one row (UPDATE, DELETE), indexes included.
pub(crate) const WRITE_ROW: f64 = 2_000.0;

/// Rows assumed for a table without statistics.
pub(crate) const DEFAULT_ROWS: f64 = 1_000.0;
/// Rows assumed for `LIMIT ?`.
const DEFAULT_LIMIT: f64 = 100.0;
/// The fraction a range comparison keeps when its value is unknown.
const DEFAULT_RANGE: f64 = 1.0 / 3.0;
/// The fraction any other predicate keeps.
const DEFAULT_PREDICATE: f64 = 0.25;

/// The estimate for a plan subtree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate {
    /// Rows produced. For the right side of an index nested-loop join: rows per left row.
    pub rows: f64,
    /// Time until the first row can be produced: the work of blocking operators below.
    pub startup: f64,
    /// Time to produce every row. For the right side of an index nested-loop join: per left row.
    pub total: f64,
}

impl Estimate {
    fn new(rows: f64, startup: f64, total: f64) -> Self {
        Self {
            rows: rows.max(0.0),
            startup,
            total: total.max(startup),
        }
    }
}

/// Where one column of a node's output comes from: a table column, or a computed value.
type Sources<'a> = Vec<Option<(&'a BoundTableRef, usize)>>;

/// The estimate for `node`.
pub fn estimate(node: &PlanNode) -> Estimate {
    walk(node, &mut |_, _| {}, &mut Vec::new()).0
}

/// [`estimate`], calling `visit` with every node's estimate, children first.
pub fn estimate_each(node: &PlanNode, visit: &mut dyn FnMut(&PlanNode, &Estimate)) -> Estimate {
    walk(node, visit, &mut Vec::new()).0
}

/// `applied` collects the spans of the constants of every comparison already counted below: a
/// comparison copied across a join equality (`plan/join.rs`, `transitive`) keeps its original's
/// spans, and counting both would count one condition twice.
fn walk<'a>(
    node: &'a PlanNode,
    visit: &mut dyn FnMut(&PlanNode, &Estimate),
    applied: &mut Vec<Span>,
) -> (Estimate, Sources<'a>) {
    let (estimate, sources) = match node {
        PlanNode::Scan { table, access, .. } => {
            let sources = (0..table.columns.len()).map(|c| Some((table, c))).collect();
            for expr in super::join::path_exprs(access) {
                applied.push(expr.span);
            }
            (scan(table, access), sources)
        }
        PlanNode::Filter { input, predicates } => {
            let (input, sources) = walk(input, visit, applied);
            let keep: f64 = predicates
                .iter()
                .map(|p| fresh(p, applied, |p| selectivity(p, &sources)))
                .product();
            let work = input.rows * predicates.len() as f64 * PREDICATE;
            (
                Estimate::new(input.rows * keep, input.startup, input.total + work),
                sources,
            )
        }
        PlanNode::Project { input, columns } => {
            let (input, _) = walk(input, visit, applied);
            let estimate = Estimate::new(
                input.rows,
                input.startup,
                input.total + input.rows * OUTPUT_ROW,
            );
            (estimate, vec![None; columns.len()])
        }
        PlanNode::Sort { input, top, .. } => {
            let (input, sources) = walk(input, visit, applied);
            let n = input.rows.max(1.0);
            let levels = match top {
                Some(top) => limit_rows(&top.count, top.offset.as_ref())
                    .clamp(2.0, n.max(2.0))
                    .log2(),
                None => n.max(2.0).log2(),
            };
            let total = input.total + n * levels * SORT_STEP;
            (Estimate::new(input.rows, total, total), sources)
        }
        PlanNode::Aggregate {
            input,
            group_by,
            aggregates,
            strategy,
        } => {
            let (input, sources) = walk(input, visit, applied);
            let groups = if group_by.is_empty() {
                1.0
            } else {
                group_by
                    .iter()
                    .map(|expr| distinct(expr, &sources).unwrap_or(input.rows.sqrt()))
                    .product::<f64>()
                    .clamp(1.0, input.rows.max(1.0))
            };
            let work = input.rows * AGGREGATE_ROW * (1.0 + aggregates.len() as f64 / 4.0);
            let total = input.total + work;
            let startup = match strategy {
                AggregateStrategy::Hash => total,
                AggregateStrategy::Ordered => input.startup,
            };
            let width = group_by.len() + aggregates.len();
            (Estimate::new(groups, startup, total), vec![None; width])
        }
        PlanNode::Distinct { input } => {
            let (input, sources) = walk(input, visit, applied);
            (
                Estimate::new(
                    input.rows,
                    input.startup,
                    input.total + input.rows * HASH_BUILD,
                ),
                sources,
            )
        }
        PlanNode::Limit {
            input,
            count,
            offset,
        } => {
            let (input, sources) = walk(input, visit, applied);
            let wanted = match count {
                Some(count) => limit_rows(count, offset.as_ref()),
                None => f64::INFINITY,
            };
            let skipped = offset.as_ref().map_or(0.0, literal_count);
            let fraction = if input.rows <= 0.0 {
                1.0
            } else {
                (wanted / input.rows).min(1.0)
            };
            let total = input.startup + (input.total - input.startup) * fraction;
            let rows = (input.rows.min(wanted) - skipped).max(0.0);
            (Estimate::new(rows, input.startup, total), sources)
        }
        PlanNode::Join {
            kind,
            left,
            right,
            strategy,
            condition,
            ..
        } => {
            let (left, left_sources) = walk(left, visit, applied);
            let (right, right_sources) = walk(right, visit, applied);
            let mut sources = left_sources.clone();
            sources.extend(right_sources.iter().copied());
            let keep: f64 = condition
                .iter()
                .map(|p| {
                    fresh(p, applied, |p| {
                        join_selectivity(p, &sources, left_sources.len(), left.rows, right.rows)
                    })
                })
                .product();
            let (matches, startup, total) = match strategy {
                JoinStrategy::IndexNestedLoop => {
                    let pairs = left.rows * right.rows;
                    let total = left.total + left.rows * right.total;
                    (pairs, left.startup + right.startup, total)
                }
                JoinStrategy::Hash {
                    left_keys,
                    right_keys,
                } => {
                    let mut keys = 1.0;
                    for (l, r) in left_keys.iter().zip(right_keys) {
                        keys *= equi_selectivity(
                            l,
                            &left_sources,
                            left.rows,
                            r,
                            &right_sources,
                            right.rows,
                        );
                    }
                    let build = HASH_SETUP + right.total + right.rows * HASH_BUILD;
                    let total = left.total + build + left.rows * HASH_PROBE;
                    (left.rows * right.rows * keys, left.startup + build, total)
                }
                JoinStrategy::NestedLoop => {
                    let pairs = left.rows * right.rows;
                    let tests = pairs * condition.len().max(1) as f64 * PREDICATE;
                    let total = left.total + right.total + tests;
                    (pairs, left.startup + right.total, total)
                }
            };
            let mut rows = matches * keep;
            if *kind == JoinKind::Left {
                rows = rows.max(left.rows);
            }
            let total = total + matches * condition.len() as f64 * PREDICATE + rows * OUTPUT_ROW;
            (Estimate::new(rows, startup, total), sources)
        }
        PlanNode::Update { input, .. } | PlanNode::Delete { input, .. } => {
            let (input, _) = walk(input, visit, applied);
            (
                Estimate::new(
                    input.rows,
                    input.startup,
                    input.total + input.rows * WRITE_ROW,
                ),
                Vec::new(),
            )
        }
        PlanNode::Explain { inner, .. } => {
            let (inner, _) = walk(inner, visit, applied);
            (inner, Vec::new())
        }
        PlanNode::Insert { rows, .. } => (
            Estimate::new(rows.len() as f64, 0.0, rows.len() as f64 * WRITE_ROW),
            Vec::new(),
        ),
        _ => (Estimate::new(0.0, 0.0, 0.0), Vec::new()),
    };
    visit(node, &estimate);
    (estimate, sources)
}

/// `count + offset` of a LIMIT, with [`DEFAULT_LIMIT`] for a parameter.
fn limit_rows(count: &BoundExpr, offset: Option<&BoundExpr>) -> f64 {
    literal_count(count) + offset.map_or(0.0, literal_count)
}

fn literal_count(expr: &BoundExpr) -> f64 {
    match &expr.kind {
        BoundExprKind::Literal(Value::UInt64(n)) => *n as f64,
        BoundExprKind::Literal(Value::Int64(n)) => (*n).max(0) as f64,
        _ => DEFAULT_LIMIT,
    }
}

/// The rows in a table.
pub(crate) fn table_rows(table: &BoundTableRef) -> f64 {
    table
        .statistics
        .as_ref()
        .map_or(DEFAULT_ROWS, |stats| stats.rows() as f64)
}

fn column_stats(table: &BoundTableRef, column: usize) -> Option<&ColumnStatistics> {
    table.statistics.as_ref()?.column(column)
}

/// The estimate for one access path. An index nested loop's per-probe values count as unknown
/// values, so the estimate is per left row.
pub(crate) fn scan(table: &BoundTableRef, access: &AccessPath) -> Estimate {
    let rows = table_rows(table);
    match access {
        AccessPath::PointLookup { key } => {
            let found = if key.iter().any(is_null_literal) {
                0.0
            } else {
                rows.min(1.0)
            };
            Estimate::new(found, SEEK, SEEK)
        }
        AccessPath::PrefixRange { prefix } => {
            let key = &table.primary_key;
            let stats = table.statistics.as_ref().map(|s| s.primary_key());
            let found = equal_rows(table, &key[..prefix.len()], prefix, stats);
            Estimate::new(found, SEEK, SEEK + found * SCAN_ROW)
        }
        AccessPath::Range { lower, upper } => {
            let key = &table.primary_key;
            let fixed = fixed_len(lower.as_ref(), upper.as_ref());
            let stats = table.statistics.as_ref().map(|s| s.primary_key());
            let prefix: Vec<BoundExpr> = lower
                .as_ref()
                .or(upper.as_ref())
                .map(|bound| bound.values[..fixed].to_vec())
                .unwrap_or_default();
            let mut found = if fixed == 0 {
                rows
            } else {
                equal_rows(table, &key[..fixed], &prefix, stats)
            };
            if let Some(&column) = key.get(fixed) {
                found *= range_fraction(
                    table,
                    column,
                    tuple_side(lower.as_ref(), fixed),
                    tuple_side(upper.as_ref(), fixed),
                );
            }
            Estimate::new(found, SEEK, SEEK + found * SCAN_ROW)
        }
        AccessPath::Index {
            index,
            equal,
            lower,
            upper,
            covering,
        } => {
            let stats = table
                .statistics
                .as_ref()
                .and_then(|s| s.index_with_id(index.id.get()));
            let mut found = if equal.is_empty() {
                // NULLs are in the index too, and an unbounded read returns them.
                rows
            } else {
                equal_rows(table, &index.columns[..equal.len()], equal, stats)
            };
            if let Some(&column) = index.columns.get(equal.len())
                && (lower.is_some() || upper.is_some())
            {
                found *= range_fraction(
                    table,
                    column,
                    lower.as_ref().map(|b| (&b.value, b.inclusive)),
                    upper.as_ref().map(|b| (&b.value, b.inclusive)),
                );
            }
            let in_order = !index.unique && equal.len() == index.columns.len();
            let per_row = if *covering {
                INDEX_ENTRY
            } else if in_order {
                INDEX_ENTRY + FETCH_IN_ORDER
            } else {
                INDEX_ENTRY + FETCH
            };
            Estimate::new(found, SEEK, SEEK + found * per_row)
        }
        AccessPath::FullScan => Estimate::new(rows, 0.0, rows * SCAN_ROW),
    }
}

/// The element of a range tuple after its fixed prefix, if the tuple has one.
fn tuple_side(bound: Option<&KeyBound>, fixed: usize) -> Option<(&BoundExpr, bool)> {
    bound
        .filter(|bound| bound.values.len() > fixed)
        .map(|bound| (&bound.values[fixed], bound.inclusive))
}

/// The literal of a range side: `Some(None)` for no bound, `None` for a bound that is not a
/// literal.
fn literal_side(side: Option<(&BoundExpr, bool)>) -> Option<Option<(&Value, bool)>> {
    match side {
        Some((expr, inclusive)) => match &expr.kind {
            BoundExprKind::Literal(value) => Some(Some((value, inclusive))),
            _ => None,
        },
        None => Some(None),
    }
}

fn is_null_literal(expr: &BoundExpr) -> bool {
    matches!(expr.kind, BoundExprKind::Literal(Value::Null))
}

/// How many leading tuple elements both bounds share as the same constant: the equality part
/// of a primary-key range.
fn fixed_len(lower: Option<&KeyBound>, upper: Option<&KeyBound>) -> usize {
    match (lower, upper) {
        (Some(lower), Some(upper)) => {
            let shorter = lower.values.len().min(upper.values.len());
            let shared = lower
                .values
                .iter()
                .zip(&upper.values)
                .take_while(|(a, b)| a.kind == b.kind && a.ty == b.ty)
                .count();
            // A shared last element is a bound, not an equality, unless both tuples go past it.
            if shared == shorter && lower.values.len() == upper.values.len() {
                shared.saturating_sub(1)
            } else {
                shared.min(shorter.saturating_sub(1))
            }
        }
        (Some(bound), None) | (None, Some(bound)) => bound.values.len().saturating_sub(1),
        (None, None) => 0,
    }
}

/// Rows whose `columns` equal `values`, one value per column.
fn equal_rows(
    table: &BoundTableRef,
    columns: &[usize],
    values: &[BoundExpr],
    key: Option<&KeyStatistics>,
) -> f64 {
    let rows = table_rows(table);
    if values.iter().any(is_null_literal) {
        return 0.0;
    }
    if let ([column], [value]) = (columns, values)
        && let BoundExprKind::Literal(literal) = &value.kind
        && let Some(stats) = column_stats(table, *column)
    {
        return stats.equal_rows(literal.as_ref());
    }
    if let Some(per_value) = key.and_then(|key| key.rows_per_value(columns.len())) {
        return per_value;
    }
    let mut found = rows;
    for (&column, value) in columns.iter().zip(values) {
        found *= equality_fraction(table, column, Some(value));
    }
    found
}

/// The fraction of a table's rows whose `column` equals `value` (`None`: an unknown value).
fn equality_fraction(table: &BoundTableRef, column: usize, value: Option<&BoundExpr>) -> f64 {
    let rows = table_rows(table).max(1.0);
    let Some(stats) = column_stats(table, column) else {
        return 0.05;
    };
    if let Some(BoundExprKind::Literal(literal)) = value.map(|v| &v.kind) {
        return (stats.equal_rows(literal.as_ref()) / rows).min(1.0);
    }
    let non_null = (rows - stats.nulls() as f64).max(0.0);
    if stats.distinct() == 0 {
        0.0
    } else {
        non_null / stats.distinct() as f64 / rows
    }
}

/// The fraction of a table's rows whose `column` lies between the bounds.
fn range_fraction(
    table: &BoundTableRef,
    column: usize,
    lower: Option<(&BoundExpr, bool)>,
    upper: Option<(&BoundExpr, bool)>,
) -> f64 {
    let rows = table_rows(table).max(1.0);
    let stats = column_stats(table, column);
    match (stats, literal_side(lower), literal_side(upper)) {
        (Some(stats), Some(lower), Some(upper)) => {
            let non_null = (rows - stats.nulls() as f64).max(0.0);
            let below_upper = match upper {
                Some((value, inclusive)) => stats.rows_below(value.as_ref(), inclusive),
                None => non_null,
            };
            let below_lower = match lower {
                // `> v` keeps what is not at most v; `>= v` what is not below v.
                Some((value, inclusive)) => stats.rows_below(value.as_ref(), !inclusive),
                None => 0.0,
            };
            ((below_upper - below_lower).max(0.0) / rows).clamp(0.0, 1.0)
        }
        _ => {
            let sides = usize::from(lower.is_some()) + usize::from(upper.is_some());
            DEFAULT_RANGE.powi(sides as i32).max(0.05)
        }
    }
}

/// A bare column (through widening) and the table it comes from.
fn source<'a>(expr: &BoundExpr, sources: &Sources<'a>) -> Option<(&'a BoundTableRef, usize)> {
    match &expr.kind {
        BoundExprKind::Column(position) => sources.get(*position).copied().flatten(),
        BoundExprKind::Widen(inner) => source(inner, sources),
        _ => None,
    }
}

/// Estimated distinct values of an expression, when it is a column with statistics.
fn distinct(expr: &BoundExpr, sources: &Sources<'_>) -> Option<f64> {
    let (table, column) = source(expr, sources)?;
    Some(column_stats(table, column)?.distinct().max(1) as f64)
}

/// Whether an expression is a constant for one execution: literals, parameters and per-probe
/// outer values, without any column of the row being filtered.
fn constant(expr: &BoundExpr) -> bool {
    match &expr.kind {
        BoundExprKind::Literal(_) | BoundExprKind::Parameter(_) | BoundExprKind::OuterColumn(_) => {
            true
        }
        BoundExprKind::Column(_) | BoundExprKind::Aggregate(_) => false,
        BoundExprKind::Not(inner)
        | BoundExprKind::Negate(inner)
        | BoundExprKind::Widen(inner)
        | BoundExprKind::IsNull { operand: inner, .. } => constant(inner),
        BoundExprKind::Binary { left, right, .. } => constant(left) && constant(right),
    }
}

/// `left = right` between the two sides of a join: `1 / max(distinct)`, where a side holds at
/// most as many distinct values as it has rows (its filters have already kept only some).
fn equi_selectivity(
    left: &BoundExpr,
    left_sources: &Sources<'_>,
    left_rows: f64,
    right: &BoundExpr,
    right_sources: &Sources<'_>,
    right_rows: f64,
) -> f64 {
    let cap = |distinct: Option<f64>, rows: f64| distinct.map(|d| d.min(rows.max(1.0)));
    match (
        cap(distinct(left, left_sources), left_rows),
        cap(distinct(right, right_sources), right_rows),
    ) {
        (Some(l), Some(r)) => 1.0 / l.max(r),
        (Some(d), None) | (None, Some(d)) => 1.0 / d,
        (None, None) => 0.1,
    }
}

/// [`selectivity`] for a join condition over the combined row, whose first `width` columns are
/// the left side's: an equality between a left and a right column uses [`equi_selectivity`].
fn join_selectivity(
    expr: &BoundExpr,
    sources: &Sources<'_>,
    width: usize,
    left_rows: f64,
    right_rows: f64,
) -> f64 {
    if let BoundExprKind::Binary {
        op: BinaryOp::Eq,
        left,
        right,
    } = &expr.kind
        && let (Some(l), Some(r)) = (column_position(left), column_position(right))
        && (l < width) != (r < width)
    {
        let (l, r) = if l < width {
            (left, right)
        } else {
            (right, left)
        };
        let (left_sources, right_sources) = sources.split_at(width.min(sources.len()));
        let shifted = shift_column(r, width);
        return equi_selectivity(
            l,
            &left_sources.to_vec(),
            left_rows,
            &shifted,
            &right_sources.to_vec(),
            right_rows,
        );
    }
    selectivity(expr, sources)
}

fn column_position(expr: &BoundExpr) -> Option<usize> {
    match &expr.kind {
        BoundExprKind::Column(position) => Some(*position),
        BoundExprKind::Widen(inner) => column_position(inner),
        _ => None,
    }
}

/// A bare column moved `by` positions down, for reading it in the right side's own space.
fn shift_column(expr: &BoundExpr, by: usize) -> BoundExpr {
    match &expr.kind {
        BoundExprKind::Column(position) => BoundExpr {
            kind: BoundExprKind::Column(position - by),
            ..expr.clone()
        },
        BoundExprKind::Widen(inner) => BoundExpr {
            kind: BoundExprKind::Widen(Box::new(shift_column(inner, by))),
            ..expr.clone()
        },
        _ => expr.clone(),
    }
}

/// The selectivity of a predicate, or 1 when its constant was already counted below (a copy
/// across a join equality). Records its constants for the nodes above.
fn fresh(
    expr: &BoundExpr,
    applied: &mut Vec<Span>,
    selectivity: impl Fn(&BoundExpr) -> f64,
) -> f64 {
    let mut constants = Vec::new();
    constant_spans(expr, &mut constants);
    if !constants.is_empty() && constants.iter().all(|span| applied.contains(span)) {
        return 1.0;
    }
    applied.extend(constants);
    selectivity(expr)
}

/// The spans of the literal and parameter operands of the comparisons in `expr`.
fn constant_spans(expr: &BoundExpr, out: &mut Vec<Span>) {
    let BoundExprKind::Binary { op, left, right } = &expr.kind else {
        return;
    };
    match op {
        BinaryOp::And => {
            constant_spans(left, out);
            constant_spans(right, out);
        }
        BinaryOp::Eq | BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq => {
            for side in [left, right] {
                if matches!(
                    side.kind,
                    BoundExprKind::Literal(_) | BoundExprKind::Parameter(_)
                ) {
                    out.push(side.span);
                }
            }
        }
        _ => {}
    }
}

/// The fraction of rows a predicate keeps.
pub(crate) fn selectivity(expr: &BoundExpr, sources: &Sources<'_>) -> f64 {
    match &expr.kind {
        BoundExprKind::Literal(Value::Boolean(true)) => 1.0,
        BoundExprKind::Literal(_) => 0.0,
        BoundExprKind::Not(inner) => 1.0 - selectivity(inner, sources),
        BoundExprKind::IsNull { operand, negated } => {
            let nulls = match source(operand, sources) {
                Some((table, column)) => match column_stats(table, column) {
                    Some(stats) => stats.nulls() as f64 / table_rows(table).max(1.0),
                    None => 0.05,
                },
                None => 0.05,
            };
            if *negated { 1.0 - nulls } else { nulls }
        }
        BoundExprKind::Binary { op, left, right } => match op {
            BinaryOp::And => selectivity(left, sources) * selectivity(right, sources),
            BinaryOp::Or => {
                let (a, b) = (selectivity(left, sources), selectivity(right, sources));
                a + b - a * b
            }
            BinaryOp::Eq => comparison(Cmp::Eq, left, right, sources),
            BinaryOp::NotEq => 1.0 - comparison(Cmp::Eq, left, right, sources),
            BinaryOp::Lt => comparison(Cmp::Lt, left, right, sources),
            BinaryOp::LtEq => comparison(Cmp::LtEq, left, right, sources),
            BinaryOp::Gt => comparison(Cmp::Gt, left, right, sources),
            BinaryOp::GtEq => comparison(Cmp::GtEq, left, right, sources),
            _ => DEFAULT_PREDICATE,
        },
        _ => DEFAULT_PREDICATE,
    }
    .clamp(0.0, 1.0)
}

#[derive(Clone, Copy)]
enum Cmp {
    Eq,
    Lt,
    LtEq,
    Gt,
    GtEq,
}

impl Cmp {
    fn flipped(self) -> Self {
        match self {
            Self::Eq => Self::Eq,
            Self::Lt => Self::Gt,
            Self::LtEq => Self::GtEq,
            Self::Gt => Self::Lt,
            Self::GtEq => Self::LtEq,
        }
    }
}

fn comparison(op: Cmp, left: &BoundExpr, right: &BoundExpr, sources: &Sources<'_>) -> f64 {
    let (column, value, op) = match (source(left, sources), source(right, sources)) {
        (Some(column), None) if constant(right) => (column, right, op),
        (None, Some(column)) if constant(left) => (column, left, op.flipped()),
        (Some((lt, lc)), Some((rt, rc))) => {
            // Two columns: a join condition, or two columns of one row.
            if !matches!(op, Cmp::Eq) {
                return DEFAULT_RANGE;
            }
            let l = column_stats(lt, lc).map(|s| s.distinct().max(1) as f64);
            let r = column_stats(rt, rc).map(|s| s.distinct().max(1) as f64);
            return match (l, r) {
                (Some(l), Some(r)) => 1.0 / l.max(r),
                (Some(d), None) | (None, Some(d)) => 1.0 / d,
                (None, None) => 0.1,
            };
        }
        _ => {
            return match op {
                Cmp::Eq => 0.1,
                _ => DEFAULT_RANGE,
            };
        }
    };
    let (table, position) = column;
    match op {
        Cmp::Eq => equality_fraction(table, position, Some(value)),
        Cmp::Lt => range_fraction(table, position, None, Some((value, false))),
        Cmp::LtEq => range_fraction(table, position, None, Some((value, true))),
        Cmp::Gt => range_fraction(table, position, Some((value, false)), None),
        Cmp::GtEq => range_fraction(table, position, Some((value, true)), None),
    }
}
