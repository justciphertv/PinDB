// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Sort elision: whether an access path already produces the order an `ORDER BY` asks for.
//!
//! A primary-key path (`FullScan`, `PrefixRange`, `Range`) yields rows in primary-key order and a
//! secondary-index path in index order: the index columns, then (for a non-unique index) the
//! primary key. Both encodings order values as SQL does, with NULL first, and neither holds a
//! floating-point column ([INDEX_KEY_ENCODING.md](../../../../docs/INDEX_KEY_ENCODING.md)). A
//! column fixed by an equality takes one value, so it may appear anywhere among the keys.
//!
//! The keys are satisfied when, after dropping keys on fixed columns and repeated keys, each is
//! a bare column that is the next column of that order, sorted ascending, with NULL first or on
//! a column that cannot be NULL. A path that reads at most one row satisfies any keys.
//!
//! One rewrite is made: a `FullScan` under `ORDER BY ... LIMIT` whose keys are a leading prefix
//! of a secondary index is read through that index instead, so the scan stops after `LIMIT`
//! rows. Without `LIMIT` the table is read in primary-key order and sorted in memory, since a
//! non-covering index scan reads every row a second time.

use super::{AccessPath, KeyBound, PlanNode};
use crate::binder::{BoundExpr, BoundExprKind, BoundIndex, BoundOrder, BoundTableRef};

/// Whether `node` (a scan, or a residual filter over one) produces rows in the order of
/// `keys`. It may switch a full scan to an index path when `limited` (see the module comment).
pub(super) fn provide(node: &mut PlanNode, keys: &[BoundOrder], limited: bool) -> bool {
    let scan = match node {
        PlanNode::Filter { input, .. } => input.as_mut(),
        scan => scan,
    };
    let PlanNode::Scan { table, access, .. } = scan else {
        return false;
    };
    if satisfied(table, access, keys) {
        return true;
    }
    if !limited || !matches!(**access, AccessPath::FullScan) {
        return false;
    }
    let candidate = table
        .indexes
        .iter()
        .filter(|index| leads(table, index, keys))
        .min_by_key(|index| (index.columns.len(), index.id));
    if let Some(index) = candidate {
        **access = AccessPath::Index {
            index: index.clone(),
            equal: Vec::new(),
            lower: None,
            upper: None,
            covering: false,
        };
        return true;
    }
    false
}

/// Whether every key is a bare column of the table `node` (a scan, or a filter over one) reads.
/// In a join that table's columns come first, so this tells keys on it from keys on later
/// tables, whose order no path of the first table provides.
pub(super) fn first_table_only(node: &PlanNode, keys: &[BoundOrder]) -> bool {
    let scan = match node {
        PlanNode::Filter { input, .. } => input.as_ref(),
        scan => scan,
    };
    let PlanNode::Scan { table, .. } = scan else {
        return false;
    };
    keys.iter().all(|key| {
        matches!(key.expr.kind, BoundExprKind::Column(column) if column < table.columns.len())
    })
}

/// The first table's scan (or the filter directly over it) at the bottom of the left spine of a
/// join tree: the node whose order a left-deep join tree keeps. `node` itself when it is not a
/// join.
pub(super) fn leftmost(node: &mut PlanNode) -> &mut PlanNode {
    let descend = match node {
        PlanNode::Join { .. } => true,
        PlanNode::Filter { input, .. } => matches!(**input, PlanNode::Join { .. }),
        _ => false,
    };
    if !descend {
        return node;
    }
    match node {
        PlanNode::Join { left, .. } => leftmost(left),
        PlanNode::Filter { input, .. } => leftmost(input),
        other => other,
    }
}

/// The columns an access path orders by, most significant first, and the columns it fixes.
/// `None` when the path reads at most one row.
fn delivered(table: &BoundTableRef, access: &AccessPath) -> Option<(Vec<usize>, Vec<usize>)> {
    let key = table.primary_key.to_vec();
    Some(match access {
        AccessPath::PointLookup { .. } => return None,
        AccessPath::FullScan => (key, Vec::new()),
        AccessPath::PrefixRange { prefix } => {
            let fixed = key[..prefix.len().min(key.len())].to_vec();
            (key, fixed)
        }
        AccessPath::Range { lower, upper } => {
            let fixed = key[..fixed_prefix(lower.as_ref(), upper.as_ref()).min(key.len())].to_vec();
            (key, fixed)
        }
        AccessPath::Index { index, equal, .. } => {
            if access.is_unique_lookup() {
                return None;
            }
            let mut order = index.columns.to_vec();
            if !index.unique {
                order.extend(key.iter().copied());
            }
            let fixed = index.columns[..equal.len().min(index.columns.len())].to_vec();
            (order, fixed)
        }
    })
}

/// How many leading key columns a range fixes: the elements both bounds hold, before the last of
/// either tuple, that are the same literal or parameter.
fn fixed_prefix(lower: Option<&KeyBound>, upper: Option<&KeyBound>) -> usize {
    let (Some(lower), Some(upper)) = (lower, upper) else {
        return 0;
    };
    lower
        .values
        .iter()
        .zip(&upper.values)
        .take_while(|(a, b)| same_constant(a, b))
        .count()
}

fn same_constant(a: &BoundExpr, b: &BoundExpr) -> bool {
    a.ty == b.ty
        && match (&a.kind, &b.kind) {
            (BoundExprKind::Literal(x), BoundExprKind::Literal(y)) => x == y,
            (BoundExprKind::Parameter(x), BoundExprKind::Parameter(y)) => x == y,
            _ => false,
        }
}

fn satisfied(table: &BoundTableRef, access: &AccessPath, keys: &[BoundOrder]) -> bool {
    let Some((order, fixed)) = delivered(table, access) else {
        return true;
    };
    follows(table, &order, &fixed, keys)
}

/// Whether `keys` are satisfied by rows ordered by `order` with `fixed` columns constant.
fn follows(table: &BoundTableRef, order: &[usize], fixed: &[usize], keys: &[BoundOrder]) -> bool {
    let mut next = order.iter().filter(|column| !fixed.contains(column));
    let mut seen: Vec<usize> = Vec::new();
    for key in keys {
        let BoundExprKind::Column(column) = key.expr.kind else {
            return false;
        };
        if fixed.contains(&column) || seen.contains(&column) {
            continue;
        }
        let nullable = table
            .columns
            .get(column)
            .is_none_or(|definition| definition.nullable);
        if key.descending || (nullable && !key.nulls_first) {
            return false;
        }
        if next.next() != Some(&column) {
            return false;
        }
        seen.push(column);
    }
    true
}

/// Whether a full read of `index` (no equality, no bound) yields the order of `keys`.
fn leads(table: &BoundTableRef, index: &BoundIndex, keys: &[BoundOrder]) -> bool {
    let mut order = index.columns.to_vec();
    if !index.unique {
        order.extend(table.primary_key.iter().copied());
    }
    // A key list that only names primary-key columns is already served by the full scan.
    !keys.is_empty() && follows(table, &order, &[], keys)
}

/// Whether `node` (a scan, or a residual filter over one) delivers rows with equal `group_by`
/// values next to each other, so aggregation can stream. True when every group expression is a
/// bare column and those columns, after the ones the path fixes, are the leading columns of its
/// order in any arrangement.
///
/// With `rewrite`, a full scan is switched to a secondary index whose leading columns are exactly
/// the group columns when that index also covers every column the aggregation reads (`used`):
/// the scan then reads index entries only, and the aggregation holds one group at a time. The
/// cost-based planner passes no `rewrite`: a full index read is one of its candidates.
pub(super) fn group_order(
    node: &mut PlanNode,
    group_by: &[BoundExpr],
    used: &[&BoundExpr],
    rewrite: bool,
) -> bool {
    let mut columns = Vec::with_capacity(group_by.len());
    for expr in group_by {
        let BoundExprKind::Column(column) = expr.kind else {
            return false;
        };
        if !columns.contains(&column) {
            columns.push(column);
        }
    }
    let (scan, predicates) = match node {
        PlanNode::Filter { input, predicates } => (input.as_mut(), predicates.as_slice()),
        scan => (scan, &[][..]),
    };
    let PlanNode::Scan { table, access, .. } = scan else {
        return false;
    };
    let Some((order, fixed)) = delivered(table, access) else {
        return true;
    };
    if groups_lead(&order, &fixed, &columns) {
        return true;
    }
    if !rewrite || columns.is_empty() || !matches!(**access, AccessPath::FullScan) {
        return false;
    }
    let mut read: Vec<usize> = Vec::new();
    for expr in used.iter().copied().chain(predicates) {
        expr.visit_columns(&mut |column| read.push(column));
    }
    let candidate = table
        .indexes
        .iter()
        .filter(|index| {
            let available = |column: &usize| {
                index.columns.contains(column) || table.primary_key.contains(column)
            };
            index.columns.len() >= columns.len()
                && columns
                    .iter()
                    .all(|column| index.columns[..columns.len()].contains(column))
                && read.iter().all(available)
        })
        .min_by_key(|index| (index.columns.len(), index.id));
    if let Some(index) = candidate {
        **access = AccessPath::Index {
            index: index.clone(),
            equal: Vec::new(),
            lower: None,
            upper: None,
            covering: false,
        };
        return true;
    }
    false
}

/// Whether `columns`, minus the `fixed` ones, are the leading columns of `order` (minus the
/// fixed ones) in some arrangement.
fn groups_lead(order: &[usize], fixed: &[usize], columns: &[usize]) -> bool {
    let needed: Vec<usize> = columns
        .iter()
        .copied()
        .filter(|column| !fixed.contains(column))
        .collect();
    let leading: Vec<usize> = order
        .iter()
        .copied()
        .filter(|column| !fixed.contains(column))
        .take(needed.len())
        .collect();
    leading.len() == needed.len() && needed.iter().all(|column| leading.contains(column))
}
