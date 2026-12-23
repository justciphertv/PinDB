// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Join planning: a left-deep tree in FROM order, with predicate placement and a fixed choice of
//! join strategy. No statistics are read.
//!
//! Every conjunct of `WHERE` and of each inner join's `ON` goes to the lowest place that keeps
//! its meaning:
//!
//! * one table's columns only, and that table is not the right side of a LEFT JOIN: that
//!   table's scan, where it can choose the access path;
//! * a `WHERE` conjunct that reads a LEFT JOIN's right side: a filter above the whole join,
//!   because before padding it would turn a removed row into a padded one;
//! * anything else: the condition of the join that brings in the last table it reads (or, for
//!   an `ON` conjunct, its own join, whichever is later).
//!
//! A LEFT JOIN's own `ON` keeps its meaning only at that join: conjuncts that read only the right
//! table go to the right scan (they decide which right rows can match) and the rest stay in the
//! join's condition.
//!
//! The strategy, per join, in this order:
//!
//! 1. **Index nested loop** when the right table's access path, chosen by the usual rules over
//!    the right-only conjuncts plus the join conditions with left columns read as per-row values,
//!    uses at least one left column: one key lookup or range per left row.
//! 2. **Hash join** when the condition has an equality between an expression of the left tables
//!    and one of the right table, of one type (or two integer types).
//! 3. **Nested loop** otherwise: the right rows are read once and every pair is tested.

use super::access;
use super::{JoinStrategy, PlanNode, scan_with_filter};
use crate::ast::{BinaryOp, JoinKind};
use crate::binder::{BoundExpr, BoundExprKind, BoundJoin, BoundTableRef, SqlType};
use pincore::relational::DataType;

/// Where a table sits in the combined row.
struct Slot {
    offset: usize,
    width: usize,
    /// The right side of a LEFT JOIN.
    padded: bool,
}

/// Plans `first` joined with `joins` under `filter`.
pub(super) fn plan_from(
    first: BoundTableRef,
    joins: Vec<BoundJoin>,
    filter: Option<BoundExpr>,
) -> PlanNode {
    let mut slots = vec![Slot {
        offset: 0,
        width: first.columns.len(),
        padded: false,
    }];
    for join in &joins {
        let last = &slots[slots.len() - 1];
        slots.push(Slot {
            offset: last.offset + last.width,
            width: join.table.columns.len(),
            padded: join.kind == JoinKind::Left,
        });
    }
    let tables = slots.len();
    // Conjuncts each table's scan enforces, in that table's own column space.
    let mut scans: Vec<Vec<BoundExpr>> = (0..tables).map(|_| Vec::new()).collect();
    // Conjuncts each join tests, in the combined space. Index 0 is unused.
    let mut conditions: Vec<Vec<BoundExpr>> = (0..tables).map(|_| Vec::new()).collect();
    let mut residual = Vec::new();

    let mut place = |conjunct: BoundExpr, source: usize, from_where: bool| {
        let read = tables_read(&conjunct, &slots);
        let reads_padded = read.iter().any(|&table| slots[table].padded);
        if from_where && reads_padded {
            residual.push(conjunct);
            return;
        }
        if let [table] = read.as_slice()
            && !slots[*table].padded
        {
            scans[*table].push(shift(conjunct, slots[*table].offset));
            return;
        }
        let last = read.iter().copied().max().unwrap_or(0).max(source);
        if last == 0 {
            scans[0].push(conjunct);
        } else {
            conditions[last].push(conjunct);
        }
    };
    if let Some(filter) = filter {
        let mut conjuncts = Vec::new();
        access::split_conjuncts(filter, &mut conjuncts);
        for conjunct in conjuncts {
            place(conjunct, 0, true);
        }
    }
    let mut left_ons = Vec::new();
    for (index, join) in joins.iter().enumerate() {
        let Some(on) = join.on.clone() else {
            continue;
        };
        let mut conjuncts = Vec::new();
        access::split_conjuncts(on, &mut conjuncts);
        match join.kind {
            JoinKind::Inner => {
                for conjunct in conjuncts {
                    place(conjunct, index + 1, false);
                }
            }
            JoinKind::Left => left_ons.push((index + 1, conjuncts)),
        }
    }
    for (table, conjuncts) in left_ons {
        for conjunct in conjuncts {
            let read = tables_read(&conjunct, &slots);
            if read == [table] {
                scans[table].push(shift(conjunct, slots[table].offset));
            } else {
                conditions[table].push(conjunct);
            }
        }
    }

    let mut scans = scans.into_iter();
    let mut node = scan_with_filter(first, and_all(scans.next().unwrap_or_default()));
    for ((join, table_conjuncts), (condition, slot)) in joins
        .into_iter()
        .zip(scans)
        .zip(conditions.into_iter().skip(1).zip(slots.iter().skip(1)))
    {
        node = join_node(node, join, table_conjuncts, condition, slot);
    }
    if !residual.is_empty() {
        node = PlanNode::Filter {
            input: Box::new(node),
            predicates: residual,
        };
    }
    node
}

/// One join: the right scan and the strategy, per the module rules.
fn join_node(
    left: PlanNode,
    join: BoundJoin,
    local: Vec<BoundExpr>,
    condition: Vec<BoundExpr>,
    slot: &Slot,
) -> PlanNode {
    let BoundJoin { kind, table, .. } = join;
    let right_width = slot.width;
    let offset = slot.offset;

    // 1. Index nested loop: the right path with left columns as per-row values.
    let probes: Vec<BoundExpr> = condition
        .iter()
        .cloned()
        .map(|conjunct| to_inner(conjunct, offset))
        .collect();
    let mut candidates = local.clone();
    candidates.extend(probes);
    let (path, rest) = access::choose(&table, and_all(candidates));
    if reads_outer_path(&path) {
        let mut right_filter = Vec::new();
        let mut kept = Vec::new();
        for conjunct in rest {
            if has_outer(&conjunct) {
                kept.push(to_combined(conjunct, offset));
            } else {
                right_filter.push(conjunct);
            }
        }
        let mut right = PlanNode::Scan {
            table,
            access: Box::new(path),
        };
        if !right_filter.is_empty() {
            right = PlanNode::Filter {
                input: Box::new(right),
                predicates: right_filter,
            };
        }
        return PlanNode::Join {
            kind,
            left: Box::new(left),
            right: Box::new(right),
            strategy: JoinStrategy::IndexNestedLoop,
            condition: kept,
            right_width,
            right_used: Vec::new(),
        };
    }

    let right = scan_with_filter(table, and_all(local));
    // 2. Hash join on the equalities between the two sides.
    let mut left_keys = Vec::new();
    let mut right_keys = Vec::new();
    let mut kept = Vec::new();
    for conjunct in condition {
        match equi_sides(&conjunct, offset) {
            Some((left_side, right_side)) => {
                left_keys.push(left_side);
                right_keys.push(shift(right_side, offset));
            }
            None => kept.push(conjunct),
        }
    }
    let strategy = if left_keys.is_empty() {
        JoinStrategy::NestedLoop
    } else {
        JoinStrategy::Hash {
            left_keys,
            right_keys,
        }
    };
    PlanNode::Join {
        kind,
        left: Box::new(left),
        right: Box::new(right),
        strategy,
        condition: kept,
        right_width,
        right_used: Vec::new(),
    }
}

/// The tables a conjunct reads, by index, in ascending order.
fn tables_read(expr: &BoundExpr, slots: &[Slot]) -> Vec<usize> {
    let mut read = Vec::new();
    expr.visit_columns(&mut |position| {
        if let Some(table) = slots
            .iter()
            .position(|slot| (slot.offset..slot.offset + slot.width).contains(&position))
            && !read.contains(&table)
        {
            read.push(table);
        }
    });
    read.sort_unstable();
    read
}

/// `left_side = right_side` when one side reads only left columns (before `offset`), the other
/// only right ones, both read at least one column, and the two have one type or are both
/// integers, so the hash of their values agrees with `=`.
fn equi_sides(expr: &BoundExpr, offset: usize) -> Option<(BoundExpr, BoundExpr)> {
    let BoundExprKind::Binary {
        op: BinaryOp::Eq,
        left,
        right,
    } = &expr.kind
    else {
        return None;
    };
    let side = |expr: &BoundExpr| {
        let (mut before, mut after) = (false, false);
        expr.visit_columns(&mut |position| {
            if position < offset {
                before = true;
            } else {
                after = true;
            }
        });
        (before, after)
    };
    let hashable = match (left.ty, right.ty) {
        (SqlType::Known(a), SqlType::Known(b)) => a == b || (is_integer(a) && is_integer(b)),
        _ => false,
    };
    if !hashable {
        return None;
    }
    match (side(left), side(right)) {
        ((true, false), (false, true)) => Some(((**left).clone(), (**right).clone())),
        ((false, true), (true, false)) => Some(((**right).clone(), (**left).clone())),
        _ => None,
    }
}

fn is_integer(data_type: DataType) -> bool {
    matches!(
        data_type,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
    )
}

/// Rebuilds an AND of conjuncts, left to right. `None` for no conjuncts.
fn and_all(conjuncts: Vec<BoundExpr>) -> Option<BoundExpr> {
    conjuncts.into_iter().reduce(|left, right| {
        let span = left.span.to(right.span);
        let nullable = left.nullable || right.nullable;
        BoundExpr {
            kind: BoundExprKind::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
            },
            ty: SqlType::Known(DataType::Boolean),
            nullable,
            span,
        }
    })
}

/// Whether an access path's key expressions read the outer row.
fn reads_outer_path(path: &super::AccessPath) -> bool {
    path_exprs(path).into_iter().any(has_outer)
}

/// Every key and bound expression of an access path.
fn path_exprs(path: &super::AccessPath) -> Vec<&BoundExpr> {
    use super::AccessPath;
    let mut out = Vec::new();
    match path {
        AccessPath::PointLookup { key } => out.extend(key),
        AccessPath::PrefixRange { prefix } => out.extend(prefix),
        AccessPath::Range { lower, upper } => {
            for bound in [lower, upper].into_iter().flatten() {
                out.extend(&bound.values);
                out.extend(bound.alternatives.iter().map(|(value, _)| value));
            }
        }
        AccessPath::Index {
            equal,
            lower,
            upper,
            ..
        } => {
            out.extend(equal);
            for bound in [lower, upper].into_iter().flatten() {
                out.push(&bound.value);
                out.extend(bound.alternatives.iter().map(|(value, _)| value));
            }
        }
        AccessPath::FullScan => {}
    }
    out
}

/// Calls `visit` with the outer-row position of every [`BoundExprKind::OuterColumn`].
fn visit_outer(expr: &BoundExpr, visit: &mut impl FnMut(usize)) {
    match &expr.kind {
        BoundExprKind::OuterColumn(position) => visit(*position),
        BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::Column(_)
        | BoundExprKind::Aggregate(_) => {}
        BoundExprKind::Not(inner)
        | BoundExprKind::Negate(inner)
        | BoundExprKind::Widen(inner)
        | BoundExprKind::IsNull { operand: inner, .. } => visit_outer(inner, visit),
        BoundExprKind::Binary { left, right, .. } => {
            visit_outer(left, visit);
            visit_outer(right, visit);
        }
    }
}

/// Records, on every index nested loop in a join tree, which right columns are read above it:
/// by `used` (the expressions of the nodes over the tree), by the filters and join conditions
/// in the tree, and by the probe keys of the joins above. A probe then copies only those columns
/// out of each right row. Hash and nested-loop joins keep whole rows.
pub(super) fn mark_used<'e>(node: &mut PlanNode, used: impl Iterator<Item = &'e BoundExpr>) {
    if !matches!(node, PlanNode::Join { .. } | PlanNode::Filter { .. }) {
        return;
    }
    let mut needed = Vec::new();
    for expr in used {
        expr.visit_columns(&mut |position| mark(&mut needed, position));
    }
    prune(node, needed);
}

fn mark(needed: &mut Vec<bool>, position: usize) {
    if needed.len() <= position {
        needed.resize(position + 1, false);
    }
    needed[position] = true;
}

fn prune(node: &mut PlanNode, mut needed: Vec<bool>) {
    match node {
        PlanNode::Filter { input, predicates } => {
            for predicate in predicates.iter() {
                predicate.visit_columns(&mut |position| mark(&mut needed, position));
            }
            prune(input, needed);
        }
        PlanNode::Join {
            left,
            right,
            strategy,
            condition,
            right_width,
            right_used,
            ..
        } => {
            for conjunct in condition.iter() {
                conjunct.visit_columns(&mut |position| mark(&mut needed, position));
            }
            match strategy {
                JoinStrategy::IndexNestedLoop => {
                    let offset = width(left);
                    *right_used = (offset..offset + *right_width)
                        .map(|position| needed.get(position).copied().unwrap_or(false))
                        .collect();
                    // The probe keys read the left row.
                    let scan = match right.as_ref() {
                        PlanNode::Filter { input, .. } => input.as_ref(),
                        scan => scan,
                    };
                    if let PlanNode::Scan { access, .. } = scan {
                        for expr in path_exprs(access) {
                            visit_outer(expr, &mut |position| mark(&mut needed, position));
                        }
                    }
                }
                JoinStrategy::Hash { left_keys, .. } => {
                    for key in left_keys.iter() {
                        key.visit_columns(&mut |position| mark(&mut needed, position));
                    }
                }
                JoinStrategy::NestedLoop => {}
            }
            prune(left, needed);
        }
        _ => {}
    }
}

/// The number of columns a FROM-clause node produces.
fn width(node: &PlanNode) -> usize {
    match node {
        PlanNode::Scan { table, .. } => table.columns.len(),
        PlanNode::Filter { input, .. } => width(input),
        PlanNode::Join {
            left, right_width, ..
        } => width(left) + right_width,
        _ => 0,
    }
}

fn has_outer(expr: &BoundExpr) -> bool {
    match &expr.kind {
        BoundExprKind::OuterColumn(_) => true,
        BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::Column(_)
        | BoundExprKind::Aggregate(_) => false,
        BoundExprKind::Not(inner)
        | BoundExprKind::Negate(inner)
        | BoundExprKind::Widen(inner)
        | BoundExprKind::IsNull { operand: inner, .. } => has_outer(inner),
        BoundExprKind::Binary { left, right, .. } => has_outer(left) || has_outer(right),
    }
}

/// Rewrites every column reference with `map`.
fn map_columns(
    expr: BoundExpr,
    map: &impl Fn(&BoundExprKind) -> Option<BoundExprKind>,
) -> BoundExpr {
    let BoundExpr {
        kind,
        ty,
        nullable,
        span,
    } = expr;
    let inner = |operand: Box<BoundExpr>| Box::new(map_columns(*operand, map));
    let kind = match kind {
        kind @ (BoundExprKind::Column(_) | BoundExprKind::OuterColumn(_)) => {
            map(&kind).unwrap_or(kind)
        }
        kind @ (BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::Aggregate(_)) => kind,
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

/// A conjunct of the combined row as the right table sees it: its own columns shifted to its
/// own space.
fn shift(expr: BoundExpr, offset: usize) -> BoundExpr {
    if offset == 0 {
        return expr;
    }
    map_columns(expr, &|kind| match kind {
        BoundExprKind::Column(position) => Some(BoundExprKind::Column(position - offset)),
        _ => None,
    })
}

/// A join conjunct for the right scan's path choice: right columns in the right table's space,
/// left columns as outer-row references.
fn to_inner(expr: BoundExpr, offset: usize) -> BoundExpr {
    map_columns(expr, &|kind| match kind {
        BoundExprKind::Column(position) if *position < offset => {
            Some(BoundExprKind::OuterColumn(*position))
        }
        BoundExprKind::Column(position) => Some(BoundExprKind::Column(position - offset)),
        _ => None,
    })
}

/// The inverse of [`to_inner`].
fn to_combined(expr: BoundExpr, offset: usize) -> BoundExpr {
    map_columns(expr, &|kind| match kind {
        BoundExprKind::OuterColumn(position) => Some(BoundExprKind::Column(*position)),
        BoundExprKind::Column(position) => Some(BoundExprKind::Column(position + offset)),
        _ => None,
    })
}
