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

use super::access::{self, Choice};
use super::cost;
use super::{JoinStrategy, PlanNode, scan_with_conjuncts};
use crate::ast::{BinaryOp, JoinKind};
use crate::binder::{BoundExpr, BoundExprKind, BoundJoin, BoundTableRef, SqlType};
use pincore::relational::DataType;
use std::collections::{HashMap, HashSet};

/// Where a table sits in the combined row.
struct Slot {
    offset: usize,
    width: usize,
    /// The right side of a LEFT JOIN.
    padded: bool,
}

/// Plans `first` joined with `joins` under `filter`.
///
/// `above`: the expressions the nodes over the join evaluate (projection, sort keys, grouping),
/// for the columns each table must provide.
pub(super) fn plan_from(
    first: BoundTableRef,
    joins: Vec<BoundJoin>,
    filter: Option<BoundExpr>,
    choice: Choice,
    above: &[&BoundExpr],
) -> PlanNode {
    let costed = choice != Choice::Rules;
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
    // The columns of each table the statement reads, in that table's own space.
    let mut needed: Vec<Vec<bool>> = slots.iter().map(|slot| vec![false; slot.width]).collect();
    {
        let mut mark = |expr: &BoundExpr| {
            expr.visit_columns(&mut |position| {
                if let Some(table) = slots
                    .iter()
                    .position(|slot| (slot.offset..slot.offset + slot.width).contains(&position))
                {
                    needed[table][position - slots[table].offset] = true;
                }
            });
        };
        above.iter().copied().for_each(&mut mark);
        filter.iter().for_each(&mut mark);
        joins
            .iter()
            .filter_map(|join| join.on.as_ref())
            .for_each(&mut mark);
    }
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
    let mut where_conjuncts = Vec::new();
    if let Some(filter) = filter {
        access::split_conjuncts(filter, &mut where_conjuncts);
    }
    let derived = transitive(&where_conjuncts, &joins, &slots);
    // Copies in each table's own column space, with the table each was made for, to recognize
    // them in that table's residual filter later. Two tables' columns can share a position, so
    // a copy for one table can look exactly like an original condition on another.
    let derived_local: Vec<(usize, BoundExpr)> = derived
        .iter()
        .filter_map(|copy| {
            let read = tables_read(copy, &slots);
            let [table] = read.as_slice() else {
                return None;
            };
            Some((*table, shift(copy.clone(), slots[*table].offset)))
        })
        .collect();
    for conjunct in where_conjuncts.into_iter().chain(derived) {
        place(conjunct, 0, true);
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
    let mut needs = needed.into_iter();
    let first_needed = needs.next().unwrap_or_default();
    let mut node = scan_with_conjuncts(
        first,
        scans.next().unwrap_or_default(),
        choice,
        Some(&first_needed),
    );
    for (((join, table_conjuncts), (condition, slot)), needed) in joins
        .into_iter()
        .zip(scans)
        .zip(conditions.into_iter().skip(1).zip(slots.iter().skip(1)))
        .zip(needs)
    {
        node = if costed {
            cheapest_join(node, join, table_conjuncts, condition, slot, &needed)
        } else {
            let strategy = Strategy::Rules;
            join_node(
                node,
                join,
                table_conjuncts,
                condition,
                slot,
                strategy,
                &needed,
            )
        };
    }
    if !derived_local.is_empty() {
        drop_unused_copies(&mut node, slots.len() - 1, &derived_local);
    }
    if !residual.is_empty() {
        access::infallible_first(&mut residual);
        node = PlanNode::Filter {
            input: Box::new(node),
            predicates: residual,
        };
    }
    node
}

/// Removes the copied comparisons of [`transitive`] that a later table's scan could not use as
/// a key and kept as a residual filter: the table they were copied from already enforced the
/// original before the join reached this one, so testing the copy again on every row only costs.
/// The first table keeps its copies, which filter rows before any join work.
///
/// `table` is the index of the table `node`'s right side reads: the joins are left-deep, so the
/// outermost join reads the last table. Only copies made for that table are removed from it.
fn drop_unused_copies(node: &mut PlanNode, table: usize, copies: &[(usize, BoundExpr)]) {
    let PlanNode::Join { left, right, .. } = node else {
        return;
    };
    if table > 1 {
        drop_unused_copies(left, table - 1, copies);
    }
    if let PlanNode::Filter { input, predicates } = right.as_mut()
        && matches!(**input, PlanNode::Scan { .. })
    {
        predicates.retain(|predicate| {
            !copies
                .iter()
                .any(|(made_for, copy)| *made_for == table && copy == predicate)
        });
        if predicates.is_empty() {
            let scan = std::mem::replace(
                input.as_mut(),
                PlanNode::Transaction(super::TransactionControl::Begin),
            );
            **right = scan;
        }
    }
}

/// Which strategy [`join_node`] builds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Strategy {
    /// The module rules, in order; access paths by the fixed rules.
    Rules,
    /// Index nested loop, if the right path can read the left row; access paths by cost.
    IndexNestedLoop,
    /// Hash join on the equalities, or nested loop when there are none; access paths by cost.
    Hash,
}

/// The cheapest of the strategies [`join_node`] can build for this join, by estimate.
fn cheapest_join(
    left: PlanNode,
    join: BoundJoin,
    local: Vec<BoundExpr>,
    condition: Vec<BoundExpr>,
    slot: &Slot,
    needed: &[bool],
) -> PlanNode {
    let index = join_node(
        left.clone(),
        join.clone(),
        local.clone(),
        condition.clone(),
        slot,
        Strategy::IndexNestedLoop,
        needed,
    );
    let hash = join_node(left, join, local, condition, slot, Strategy::Hash, needed);
    let is_inlj = matches!(
        index,
        PlanNode::Join {
            strategy: JoinStrategy::IndexNestedLoop,
            ..
        }
    );
    if !is_inlj {
        return hash;
    }
    let (a, b) = (cost::estimate(&index), cost::estimate(&hash));
    if b.total < a.total { hash } else { index }
}

/// One join: the right scan and the strategy, per the module rules (or, with a costed
/// `strategy`, the one asked for where it applies).
fn join_node(
    left: PlanNode,
    join: BoundJoin,
    local: Vec<BoundExpr>,
    condition: Vec<BoundExpr>,
    slot: &Slot,
    strategy: Strategy,
    needed: &[bool],
) -> PlanNode {
    let BoundJoin { kind, table, .. } = join;
    let right_width = slot.width;
    let offset = slot.offset;
    let choice = if strategy == Strategy::Rules {
        Choice::Rules
    } else {
        Choice::Cost
    };

    // 1. Index nested loop: the right path with left columns as per-row values.
    let probes: Vec<BoundExpr> = condition
        .iter()
        .cloned()
        .map(|conjunct| to_inner(conjunct, offset))
        .collect();
    let mut candidates = local.clone();
    candidates.extend(probes);
    let (path, rest) = access::choose(&table, candidates, choice, Some(needed));
    if strategy != Strategy::Hash && reads_outer_path(&path) {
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
            used: Vec::new(),
        };
        if !right_filter.is_empty() {
            access::infallible_first(&mut right_filter);
            right = PlanNode::Filter {
                input: Box::new(right),
                predicates: right_filter,
            };
        }
        access::infallible_first(&mut kept);
        return PlanNode::Join {
            kind,
            left: Box::new(left),
            right: Box::new(right),
            strategy: JoinStrategy::IndexNestedLoop,
            condition: kept,
            right_width,
        };
    }

    let right = scan_with_conjuncts(table, local, choice, Some(needed));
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
    access::infallible_first(&mut kept);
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
    }
}

/// Comparisons implied by column equalities between tables (Phase 14G): from `a.x = b.y` and
/// `a.x op v`, with `v` a literal or a parameter, follows `b.y op v`, which `b`'s scan can then use
/// as a key bound or filter. Only `WHERE` and inner `ON` conjuncts take part, only columns of one
/// type, and never a column of a LEFT JOIN's right table, whose padded NULLs would not satisfy
/// a copied comparison. The copies are implied by the conjuncts that remain, so the rows are the
/// same.
fn transitive(
    where_conjuncts: &[BoundExpr],
    joins: &[BoundJoin],
    slots: &[Slot],
) -> Vec<BoundExpr> {
    let mut conjuncts: Vec<&BoundExpr> = where_conjuncts.iter().collect();
    let mut inner_ons = Vec::new();
    for join in joins {
        if join.kind == JoinKind::Inner
            && let Some(on) = join.on.clone()
        {
            access::split_conjuncts(on, &mut inner_ons);
        }
    }
    conjuncts.extend(inner_ons.iter());
    let table_of = |position: usize| {
        slots
            .iter()
            .position(|slot| (slot.offset..slot.offset + slot.width).contains(&position))
    };
    let usable = |position: usize| table_of(position).is_some_and(|table| !slots[table].padded);
    // Classes of equal columns, joined with a union-find over the column positions, so a
    // class is worked out once per statement, not once per comparison.
    let mut parent: HashMap<usize, usize> = HashMap::new();
    fn root(parent: &mut HashMap<usize, usize>, mut at: usize) -> usize {
        while let Some(&up) = parent.get(&at) {
            if up == at {
                break;
            }
            let grand = parent.get(&up).copied().unwrap_or(up);
            parent.insert(at, grand);
            at = up;
        }
        at
    }
    let mut linked = false;
    for conjunct in &conjuncts {
        if let BoundExprKind::Binary {
            op: BinaryOp::Eq,
            left,
            right,
        } = &conjunct.kind
            && let (BoundExprKind::Column(a), BoundExprKind::Column(b)) = (&left.kind, &right.kind)
            && left.ty == right.ty
            && table_of(*a) != table_of(*b)
            && usable(*a)
            && usable(*b)
        {
            parent.entry(*a).or_insert(*a);
            parent.entry(*b).or_insert(*b);
            let (ra, rb) = (root(&mut parent, *a), root(&mut parent, *b));
            if ra != rb {
                parent.insert(ra.max(rb), ra.min(rb));
            }
            linked = true;
        }
    }
    if !linked {
        return Vec::new();
    }
    let mut members: Vec<usize> = parent.keys().copied().collect();
    members.sort_unstable();
    let mut classes: HashMap<usize, Vec<usize>> = HashMap::new();
    for member in members {
        let class = root(&mut parent, member);
        classes.entry(class).or_default().push(member);
    }
    let constant = |e: &BoundExpr| {
        matches!(
            e.kind,
            BoundExprKind::Literal(_) | BoundExprKind::Parameter(_)
        ) && !matches!(
            e.kind,
            BoundExprKind::Literal(pincore::relational::Value::Null)
        )
    };
    // A comparison of a column with a constant, as `(op, column, column on the left,
    // constant)`, the key that finds a repeated comparison in a hash set.
    let key = |expr: &BoundExpr| -> Option<(String, usize, bool)> {
        let BoundExprKind::Binary { op, left, right } = &expr.kind else {
            return None;
        };
        if !matches!(
            op,
            BinaryOp::Eq | BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq
        ) {
            return None;
        }
        match (&left.kind, &right.kind) {
            (BoundExprKind::Column(c), value) if constant(right) => {
                Some((format!("{op:?} {value:?}"), *c, true))
            }
            (value, BoundExprKind::Column(c)) if constant(left) => {
                Some((format!("{op:?} {value:?}"), *c, false))
            }
            _ => None,
        }
    };
    let mut seen: HashSet<(String, usize, bool)> =
        conjuncts.iter().filter_map(|c| key(c)).collect();
    let mut derived: Vec<BoundExpr> = Vec::new();
    'conjuncts: for conjunct in &conjuncts {
        let Some((shape, column, column_left)) = key(conjunct) else {
            continue;
        };
        let BoundExprKind::Binary { op, left, right } = &conjunct.kind else {
            continue;
        };
        if !usable(column) || !parent.contains_key(&column) {
            continue;
        }
        let column_expr = if column_left { left } else { right };
        let class = &classes[&root(&mut parent, column)];
        for &other in class {
            if other == column || !seen.insert((shape.clone(), other, column_left)) {
                continue;
            }
            if derived.len() == MAX_DERIVED {
                break 'conjuncts;
            }
            let replaced = BoundExpr {
                kind: BoundExprKind::Column(other),
                ..(**column_expr).clone()
            };
            let (l, r) = if column_left {
                (replaced, (**right).clone())
            } else {
                ((**left).clone(), replaced)
            };
            derived.push(BoundExpr {
                kind: BoundExprKind::Binary {
                    op: *op,
                    left: Box::new(l),
                    right: Box::new(r),
                },
                ..(*conjunct).clone()
            });
        }
    }
    derived
}

/// The most comparisons [`transitive`] adds to one statement. They only narrow scans, so
/// stopping early costs speed, never rows; without a cap a statement of a few kilobytes could
/// add hundreds of thousands.
const MAX_DERIVED: usize = 1_024;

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

/// Whether an access path's key expressions read the outer row.
fn reads_outer_path(path: &super::AccessPath) -> bool {
    path_exprs(path).into_iter().any(has_outer)
}

/// Every key and bound expression of an access path.
pub(super) fn path_exprs(path: &super::AccessPath) -> Vec<&BoundExpr> {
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
pub(super) fn visit_outer(expr: &BoundExpr, visit: &mut impl FnMut(usize)) {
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
