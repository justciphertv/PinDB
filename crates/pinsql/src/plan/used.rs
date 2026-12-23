// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Which columns each scan of a `SELECT` must copy. An operator scan (under a sort, an
//! aggregation, a join) copies every column of each row it passes up; most queries read only a
//! few. This pass marks, on every scan of a `FROM` tree, the columns that the nodes above read,
//! so the scan leaves the others NULL instead of copying them.
//!
//! A column is read when the expressions over the tree (select list, `ORDER BY` keys, `GROUP BY`
//! expressions and aggregate arguments) name it, when a filter over a join or a join condition
//! names it, when a hash join's keys name it, or when an index nested loop's probe keys read it
//! from the left row. Residual filters directly over a scan read the stored row before it is
//! copied, so they mark nothing.

use super::join::{path_exprs, visit_outer};
use super::{JoinStrategy, PlanNode};
use crate::binder::BoundExpr;

/// Marks the used columns of every scan in the `FROM` tree `node`, given the expressions the
/// nodes above it evaluate over its rows.
pub(super) fn mark_used<'e>(node: &mut PlanNode, used: impl Iterator<Item = &'e BoundExpr>) {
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

fn read(needed: &[bool], position: usize) -> bool {
    needed.get(position).copied().unwrap_or(false)
}

/// `needed` holds the node's output positions that are read above it.
fn prune(node: &mut PlanNode, mut needed: Vec<bool>) {
    match node {
        PlanNode::Scan { table, used, .. } => {
            let width = table.columns.len();
            *used = if (0..width).all(|position| read(&needed, position)) {
                Vec::new()
            } else {
                (0..width).map(|position| read(&needed, position)).collect()
            };
        }
        PlanNode::Filter { input, predicates } => {
            if !matches!(input.as_ref(), PlanNode::Scan { .. }) {
                for predicate in predicates.iter() {
                    predicate.visit_columns(&mut |position| mark(&mut needed, position));
                }
            }
            prune(input, needed);
        }
        PlanNode::Join {
            left,
            right,
            strategy,
            condition,
            right_width,
            ..
        } => {
            for conjunct in condition.iter() {
                conjunct.visit_columns(&mut |position| mark(&mut needed, position));
            }
            let offset = width(left);
            let mut right_needed: Vec<bool> = (offset..offset + *right_width)
                .map(|position| read(&needed, position))
                .collect();
            match strategy {
                JoinStrategy::IndexNestedLoop => {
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
                JoinStrategy::Hash {
                    left_keys,
                    right_keys,
                } => {
                    for key in left_keys.iter() {
                        key.visit_columns(&mut |position| mark(&mut needed, position));
                    }
                    // Right keys are over the right row's own positions.
                    for key in right_keys.iter() {
                        key.visit_columns(&mut |position| mark(&mut right_needed, position));
                    }
                }
                JoinStrategy::NestedLoop => {}
            }
            prune(right, right_needed);
            needed.truncate(offset);
            prune(left, needed);
        }
        // Not a FROM tree: leave every column copied.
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
