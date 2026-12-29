// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The cost-based search over whole SELECT plans (Phase 14F). See `docs/COST_MODEL.md`.
//!
//! A SELECT whose every table has statistics is planned several ways and the plan with the
//! lowest estimated total time ([`cost::estimate`]) is kept:
//!
//! * one table: once per access-path candidate of `plan/access.rs` (the primary-key and index
//!   paths the rules know, the full scan, and a full read of every index), with the rest of the
//!   pipeline planned around it, so sort elision, `LIMIT` and covering reads are priced in. A
//!   candidate that reads at most one row is taken without a search.
//! * inner and cross joins of at most [`EXHAUSTIVE_TABLES`] tables: once per order of the
//!   tables (a left-deep tree each), every `ON` condition moved into `WHERE`, which is
//!   equivalent for inner joins, and expressions renumbered to the new combined row. Each join
//!   picks the cheaper of index nested loop and hash join. More tables: greedily, adding at
//!   each step the table that keeps the estimate lowest.
//! * any `LEFT JOIN`: the written order (a LEFT join cannot be reordered freely), with costed
//!   strategies and access paths.
//!
//! Every candidate is a plan the rule planner's operators can run, so all of them return the
//! same rows; only the order of rows that no `ORDER BY` fixes may differ.

use super::access::{self, Choice};
use super::cost::{self, Estimate};
use super::{PlanNode, plan_select};
use crate::ast::{BinaryOp, JoinKind};
use crate::binder::{BoundExpr, BoundExprKind, BoundJoin, BoundSelect, SqlType};
use pincore::relational::DataType;

/// Joins of up to this many tables are searched in every order.
pub(crate) const EXHAUSTIVE_TABLES: usize = 5;

/// One whole plan the search considered.
#[derive(Clone, Debug)]
pub struct Alternative {
    /// What sets this plan apart, for `EXPLAIN` and the planner benchmark.
    pub label: String,
    pub root: PlanNode,
    pub estimate: Estimate,
}

/// Whether every table of the SELECT has statistics.
pub(super) fn has_statistics(select: &BoundSelect) -> bool {
    select.table.statistics.is_some()
        && select
            .joins
            .iter()
            .all(|join| join.table.statistics.is_some())
}

/// The cheapest plan of [`alternatives`].
pub(super) fn cheapest(select: BoundSelect) -> PlanNode {
    let mut best: Option<Alternative> = None;
    for alternative in alternatives(select) {
        if best
            .as_ref()
            .is_none_or(|best| alternative.estimate.total < best.estimate.total)
        {
            best = Some(alternative);
        }
    }
    best.expect("at least one alternative").root
}

/// Every whole plan the search compares, the first one being the cheapest only by chance. Always
/// at least one.
pub(super) fn alternatives(select: BoundSelect) -> Vec<Alternative> {
    let mut out = Vec::new();
    if select.joins.is_empty() {
        let mut conjuncts = Vec::new();
        if let Some(filter) = select.filter.clone() {
            access::split_conjuncts(filter, &mut conjuncts);
        }
        if access::single_row(&select.table, &conjuncts) {
            push(
                &mut out,
                "single-row lookup".to_owned(),
                plan_select(select, Choice::Rules),
            );
            return out;
        }
        let candidates = access::candidate_costs(&select.table, &conjuncts);
        // Without ORDER BY, GROUP BY, DISTINCT or LIMIT the pipeline above the scan is the same
        // for every candidate, so a candidate whose best case (covering) costs more than another's
        // worst case cannot win, and a full index read (good only for its order) never does.
        let ordered = !select.order_by.is_empty()
            || select.distinct
            || select.limit.is_some()
            || select
                .aggregation
                .as_ref()
                .is_some_and(|aggregation| !aggregation.group_by.is_empty());
        let ceiling = candidates
            .costs
            .iter()
            .filter(|(_, _, full_read)| !full_read)
            .map(|&(_, worst, _)| worst)
            .fold(f64::INFINITY, f64::min);
        for (candidate, &(best, _, full_read)) in candidates.costs.iter().enumerate() {
            if !ordered && (full_read || best > ceiling) {
                continue;
            }
            let root = plan_select(select.clone(), Choice::Candidate(candidate));
            let label = access_label(&root);
            push(&mut out, label, root);
        }
        return out;
    }
    let reorderable = select.joins.iter().all(|join| join.kind == JoinKind::Inner);
    let tables = select.joins.len() + 1;
    if !reorderable {
        let label = order_label(&select, &(0..tables).collect::<Vec<_>>());
        push(&mut out, label, plan_select(select, Choice::Cost));
        return out;
    }
    if tables <= EXHAUSTIVE_TABLES {
        let mut order: Vec<usize> = (0..tables).collect();
        permutations(&mut order, 0, &mut |order| {
            let label = order_label(&select, order);
            push(
                &mut out,
                label,
                plan_select(reorder(&select, order), Choice::Cost),
            );
        });
        return out;
    }
    // Greedy: grow the order one table at a time, keeping the cheapest prefix. A prefix is
    // priced as the join of its tables alone, with the conditions among them.
    let mut order: Vec<usize> = Vec::new();
    let mut left: Vec<usize> = (0..tables).collect();
    while !left.is_empty() {
        let mut best: Option<(usize, f64)> = None;
        for (index, &table) in left.iter().enumerate() {
            let mut trial = order.clone();
            trial.push(table);
            let total = cost::estimate(&plan_select(prefix(&select, &trial), Choice::Cost)).total;
            if best.is_none_or(|(_, cost)| total < cost) {
                best = Some((index, total));
            }
        }
        let (index, _) = best.expect("a table is left");
        order.push(left.remove(index));
    }
    let label = order_label(&select, &order);
    push(
        &mut out,
        label,
        plan_select(reorder(&select, &order), Choice::Cost),
    );
    out
}

fn push(out: &mut Vec<Alternative>, label: String, root: PlanNode) {
    let estimate = cost::estimate(&root);
    out.push(Alternative {
        label,
        root,
        estimate,
    });
}

/// Calls `visit` with every permutation of `items[start..]` (Heap-style swaps, in a fixed
/// order: the identity first).
fn permutations(items: &mut Vec<usize>, start: usize, visit: &mut impl FnMut(&[usize])) {
    if start == items.len() {
        visit(items);
        return;
    }
    for index in start..items.len() {
        items.swap(start, index);
        permutations(items, start + 1, visit);
        items.swap(start, index);
    }
}

/// The access path of a single-table plan, in a few words.
fn access_label(root: &PlanNode) -> String {
    let mut label = String::from("full scan");
    visit_scans(root, &mut |table, access| {
        label = super::display::access_summary(table, access);
    });
    label
}

fn visit_scans(
    node: &PlanNode,
    visit: &mut impl FnMut(&crate::binder::BoundTableRef, &super::AccessPath),
) {
    match node {
        PlanNode::Scan { table, access, .. } => visit(table, access),
        PlanNode::Filter { input, .. }
        | PlanNode::Project { input, .. }
        | PlanNode::Sort { input, .. }
        | PlanNode::Aggregate { input, .. }
        | PlanNode::Distinct { input }
        | PlanNode::Limit { input, .. } => visit_scans(input, visit),
        PlanNode::Join { left, right, .. } => {
            visit_scans(left, visit);
            visit_scans(right, visit);
        }
        _ => {}
    }
}

/// `order a, b, c` by table name (alias-free: the binder keeps no alias in the plan).
fn order_label(select: &BoundSelect, order: &[usize]) -> String {
    let names: Vec<&str> = order
        .iter()
        .map(|&index| match index {
            0 => &*select.table.name,
            n => &*select.joins[n - 1].table.name,
        })
        .collect();
    format!("join order {}", names.join(", "))
}

/// The SELECT with its tables in `order` (indexes into FROM order). Inner joins only: every
/// `ON` condition joins the `WHERE` clause, and every expression that reads the combined row is
/// renumbered.
pub(super) fn reorder(select: &BoundSelect, order: &[usize]) -> BoundSelect {
    let tables: Vec<&crate::binder::BoundTableRef> = std::iter::once(&select.table)
        .chain(select.joins.iter().map(|join| &join.table))
        .collect();
    let mut old_offsets = Vec::with_capacity(tables.len());
    let mut offset = 0;
    for table in &tables {
        old_offsets.push(offset);
        offset += table.columns.len();
    }
    let mut new_offsets = vec![0; tables.len()];
    let mut offset = 0;
    for &index in order {
        new_offsets[index] = offset;
        offset += tables[index].columns.len();
    }
    let map = |position: usize| -> usize {
        let table = old_offsets
            .iter()
            .rposition(|&start| start <= position)
            .expect("a column of some table");
        new_offsets[table] + position - old_offsets[table]
    };
    let remap = |expr: &BoundExpr| renumber(expr.clone(), &map);

    let mut conjuncts: Vec<BoundExpr> = select.filter.iter().map(remap).collect();
    conjuncts.extend(
        select
            .joins
            .iter()
            .filter_map(|join| join.on.as_ref())
            .map(remap),
    );
    let filter = conjuncts.into_iter().reduce(and);

    let mut reordered = select.clone();
    reordered.table = tables[order[0]].clone();
    reordered.joins = order[1..]
        .iter()
        .map(|&index| BoundJoin {
            kind: JoinKind::Inner,
            table: tables[index].clone(),
            on: None,
        })
        .collect();
    reordered.filter = filter;
    match &mut reordered.aggregation {
        Some(aggregation) => {
            for expr in &mut aggregation.group_by {
                *expr = remap(expr);
            }
            for aggregate in &mut aggregation.aggregates {
                if let Some(arg) = &mut aggregate.arg {
                    *arg = remap(arg);
                }
            }
        }
        None => {
            for column in &mut reordered.projection {
                column.expr = remap(&column.expr);
            }
            // Under DISTINCT the keys read the projected row, whose columns do not move.
            if !reordered.distinct {
                for key in &mut reordered.order_by {
                    key.expr = remap(&key.expr);
                }
            }
        }
    }
    reordered
}

/// The SELECT reduced to the tables of `order` and the conditions among them, for pricing a
/// prefix of a greedy join order. Its projection is dropped.
fn prefix(select: &BoundSelect, order: &[usize]) -> BoundSelect {
    let full = reorder(select, &order_with_rest(select, order));
    let width: usize = order
        .iter()
        .map(|&index| match index {
            0 => select.table.columns.len(),
            n => select.joins[n - 1].table.columns.len(),
        })
        .sum();
    let mut kept = Vec::new();
    if let Some(filter) = full.filter.clone() {
        access::split_conjuncts(filter, &mut kept);
    }
    kept.retain(|conjunct| {
        let mut inside = true;
        conjunct.visit_columns(&mut |position| inside &= position < width);
        inside
    });
    BoundSelect {
        table: full.table,
        joins: full.joins.into_iter().take(order.len() - 1).collect(),
        projection: Vec::new(),
        filter: kept.into_iter().reduce(and),
        aggregation: None,
        having: None,
        distinct: false,
        order_by: Vec::new(),
        limit: None,
        offset: None,
    }
}

/// `order` followed by the tables it leaves out, in FROM order.
fn order_with_rest(select: &BoundSelect, order: &[usize]) -> Vec<usize> {
    let mut all = order.to_vec();
    all.extend((0..=select.joins.len()).filter(|index| !order.contains(index)));
    all
}

fn and(left: BoundExpr, right: BoundExpr) -> BoundExpr {
    let span = left.span;
    BoundExpr {
        nullable: left.nullable || right.nullable,
        kind: BoundExprKind::Binary {
            op: BinaryOp::And,
            left: Box::new(left),
            right: Box::new(right),
        },
        ty: SqlType::Known(DataType::Boolean),
        span,
    }
}

fn renumber(expr: BoundExpr, map: &impl Fn(usize) -> usize) -> BoundExpr {
    let BoundExpr {
        kind,
        ty,
        nullable,
        span,
    } = expr;
    let inner = |operand: Box<BoundExpr>| Box::new(renumber(*operand, map));
    let kind = match kind {
        BoundExprKind::Column(position) => BoundExprKind::Column(map(position)),
        kind @ (BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::Aggregate(_)
        | BoundExprKind::OuterColumn(_)) => kind,
        BoundExprKind::Not(operand) => BoundExprKind::Not(inner(operand)),
        BoundExprKind::Negate(operand) => BoundExprKind::Negate(inner(operand)),
        BoundExprKind::Widen(operand) => BoundExprKind::Widen(inner(operand)),
        BoundExprKind::IsNull { operand, negated } => BoundExprKind::IsNull {
            operand: inner(operand),
            negated,
        },
        BoundExprKind::Binary { op, left, right } => BoundExprKind::Binary {
            op,
            left: inner(left),
            right: inner(right),
        },
    };
    BoundExpr {
        kind,
        ty,
        nullable,
        span,
    }
}
