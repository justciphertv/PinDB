// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Access path selection. The rules, in order:
//!
//! 1. Split the WHERE clause into its top-level AND conjuncts.
//! 2. A conjunct is a *key comparison* when it is `column op value`, in either operand order,
//!    where `op` is `=`, `<`, `<=`, `>` or `>=`, the column side is a bare column, and the
//!    value side is a non-NULL literal or a parameter whose type equals the column's type.
//!    Everything else is not a key comparison: `<>`, OR, NOT, IS NULL, arithmetic, column-to-
//!    column comparisons, comparisons with NULL, and mismatched or widened types.
//! 3. Equalities on the primary key are consumed in key order while they match. If they cover
//!    the whole key, the path is a `PointLookup`.
//! 4. Otherwise, for the next key column, the first lower bound (`>`, `>=`) and first upper
//!    bound (`<`, `<=`) are consumed. With no bound at all, the path is a `PrefixRange` when
//!    some prefix matched, else a `FullScan`. With a bound, the path is a `Range` whose tuples
//!    are the matched prefix followed by the bound value.
//! 5. Every conjunct not consumed stays in the residual filter, in its original order.
//!
//! A consumed conjunct is exactly what its access path enforces, so the residual never needs
//! it again. That is why `=` and range conjuncts are consumed only when their type matches the
//! key column: `pincore` compares keys in the column's own encoding, and matching types make
//! that equal to SQL comparison.

use crate::ast::BinaryOp;
use crate::binder::{BoundExpr, BoundExprKind, BoundTableRef, SqlType};
use pincore::relational::Value;

use super::{AccessPath, KeyBound};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cmp {
    Eq,
    Lt,
    LtEq,
    Gt,
    GtEq,
}

impl Cmp {
    fn from_op(op: BinaryOp) -> Option<Self> {
        Some(match op {
            BinaryOp::Eq => Self::Eq,
            BinaryOp::Lt => Self::Lt,
            BinaryOp::LtEq => Self::LtEq,
            BinaryOp::Gt => Self::Gt,
            BinaryOp::GtEq => Self::GtEq,
            _ => return None,
        })
    }

    /// The operator with its operands swapped: `5 < id` is `id > 5`.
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

/// A key comparison: `key column op value`.
struct Comparison {
    column: usize,
    op: Cmp,
    value: BoundExpr,
}

/// Recognizes a conjunct of the form `column op value` that a key bound can enforce.
fn comparison(expr: &BoundExpr, table: &BoundTableRef) -> Option<Comparison> {
    let BoundExprKind::Binary { op, left, right } = &expr.kind else {
        return None;
    };
    let op = Cmp::from_op(*op)?;
    let (column, value, op) = match (&left.kind, &right.kind) {
        (BoundExprKind::Column(column), _) => (*column, right.as_ref(), op),
        (_, BoundExprKind::Column(column)) => (*column, left.as_ref(), op.flipped()),
        _ => return None,
    };
    let column_type = table.columns.get(column)?.data_type;
    let usable = match &value.kind {
        BoundExprKind::Literal(literal) => !matches!(literal, Value::Null),
        BoundExprKind::Parameter(_) => true,
        _ => false,
    };
    if !usable || value.ty != SqlType::Known(column_type) {
        return None;
    }
    Some(Comparison {
        column,
        op,
        value: value.clone(),
    })
}

/// Splits a predicate into its top-level AND conjuncts, left to right.
fn split_conjuncts(expr: BoundExpr, out: &mut Vec<BoundExpr>) {
    match expr.kind {
        BoundExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            split_conjuncts(*left, out);
            split_conjuncts(*right, out);
        }
        kind => out.push(BoundExpr {
            kind,
            ty: expr.ty,
            nullable: expr.nullable,
            span: expr.span,
        }),
    }
}

/// The index of the first unused comparison on `column` whose operator is in `ops`.
fn find(found: &[Option<Comparison>], used: &[bool], column: usize, ops: &[Cmp]) -> Option<usize> {
    found.iter().enumerate().find_map(|(index, candidate)| {
        let candidate = candidate.as_ref()?;
        (!used[index] && candidate.column == column && ops.contains(&candidate.op)).then_some(index)
    })
}

/// Chooses the access path for a table and its optional WHERE clause. Returns the path and the
/// residual predicates that must still be applied to the rows it produces.
pub(super) fn choose(
    table: &BoundTableRef,
    filter: Option<BoundExpr>,
) -> (AccessPath, Vec<BoundExpr>) {
    let mut conjuncts = Vec::new();
    if let Some(filter) = filter {
        split_conjuncts(filter, &mut conjuncts);
    }
    let found: Vec<Option<Comparison>> = conjuncts
        .iter()
        .map(|conjunct| comparison(conjunct, table))
        .collect();
    let mut used = vec![false; conjuncts.len()];
    let key = table.primary_key.as_slice();

    // Equalities on the leading key columns, in key order.
    let mut prefix: Vec<BoundExpr> = Vec::new();
    if !key.is_empty() {
        for &column in key {
            let Some(index) = find(&found, &used, column, &[Cmp::Eq]) else {
                break;
            };
            used[index] = true;
            prefix.push(value_of(&found, index));
        }
    }

    let access = if key.is_empty() {
        AccessPath::FullScan
    } else if prefix.len() == key.len() {
        AccessPath::PointLookup { key: prefix }
    } else {
        let next = key[prefix.len()];
        let lower = find(&found, &used, next, &[Cmp::Gt, Cmp::GtEq]);
        let upper = find(&found, &used, next, &[Cmp::Lt, Cmp::LtEq]);
        if lower.is_none() && upper.is_none() {
            if prefix.is_empty() {
                AccessPath::FullScan
            } else {
                AccessPath::PrefixRange { prefix }
            }
        } else {
            let lower = match lower {
                Some(index) => {
                    used[index] = true;
                    Some(KeyBound {
                        values: with_tail(&prefix, value_of(&found, index)),
                        inclusive: is_inclusive(&found, index),
                    })
                }
                None => (!prefix.is_empty()).then(|| KeyBound {
                    values: prefix.clone(),
                    inclusive: true,
                }),
            };
            let upper = match upper {
                Some(index) => {
                    used[index] = true;
                    Some(KeyBound {
                        values: with_tail(&prefix, value_of(&found, index)),
                        inclusive: is_inclusive(&found, index),
                    })
                }
                None => (!prefix.is_empty()).then(|| KeyBound {
                    values: prefix.clone(),
                    inclusive: true,
                }),
            };
            AccessPath::Range { lower, upper }
        }
    };

    let residual = conjuncts
        .into_iter()
        .zip(used)
        .filter_map(|(conjunct, used)| (!used).then_some(conjunct))
        .collect();
    (access, residual)
}

fn value_of(found: &[Option<Comparison>], index: usize) -> BoundExpr {
    found[index]
        .as_ref()
        .map(|comparison| comparison.value.clone())
        .expect("index refers to a key comparison")
}

/// Whether the comparison at `index` includes its bound (`>=` or `<=`).
fn is_inclusive(found: &[Option<Comparison>], index: usize) -> bool {
    matches!(
        found[index].as_ref().map(|comparison| comparison.op),
        Some(Cmp::GtEq | Cmp::LtEq)
    )
}

fn with_tail(prefix: &[BoundExpr], value: BoundExpr) -> Vec<BoundExpr> {
    let mut values = prefix.to_vec();
    values.push(value);
    values
}
