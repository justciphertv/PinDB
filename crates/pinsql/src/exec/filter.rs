// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `WHERE` conjuncts prepared once per execution. The common shapes, a column compared with a
//! constant and a column tested for NULL, are checked against the borrowed scanned value with
//! no expression dispatch; every other conjunct, and any row a fast test cannot decide, goes
//! through [`eval::eval_from`], so results and errors are those of the general evaluator.

use std::cmp::Ordering;

use pincore::relational::{DataType, Value, ValueRef};

use crate::Result;
use crate::ast::BinaryOp;
use crate::binder::{BoundExpr, BoundExprKind, SqlType};
use crate::exec::eval;

/// The conjuncts of one scan's filter, in order.
pub(super) struct Filter<'p> {
    tests: Vec<Test<'p>>,
    params: &'p [Value],
    max_payload: usize,
}

enum Test<'p> {
    /// `column op constant`, with the operator turned when the constant was on the left.
    Compare {
        position: usize,
        op: BinaryOp,
        constant: Constant<'p>,
        expr: &'p BoundExpr,
    },
    /// `column IS [NOT] NULL`.
    IsNull {
        position: usize,
        negated: bool,
        expr: &'p BoundExpr,
    },
    General(&'p BoundExpr),
}

enum Constant<'p> {
    Integer(i128),
    Text(&'p [u8]),
    Blob(&'p [u8]),
}

impl<'p> Filter<'p> {
    pub(super) fn new(
        predicates: &'p [BoundExpr],
        params: &'p [Value],
        max_payload: usize,
    ) -> Self {
        let tests = predicates
            .iter()
            .map(|predicate| test(predicate, params, max_payload))
            .collect();
        Self {
            tests,
            params,
            max_payload,
        }
    }

    /// Whether every conjunct is TRUE for the row that `column` reads.
    pub(super) fn passes<'row>(
        &self,
        column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
    ) -> Result<bool> {
        for test in &self.tests {
            let decided = match test {
                Test::Compare {
                    position,
                    op,
                    constant,
                    expr,
                } => match column(*position)? {
                    Some(value) => match compare(value, constant, self.max_payload) {
                        Some(None) => false,
                        Some(Some(ordering)) => holds(*op, ordering),
                        None => self.general(expr, column)?,
                    },
                    None => self.general(expr, column)?,
                },
                Test::IsNull {
                    position,
                    negated,
                    expr,
                } => match column(*position)? {
                    Some(value) if eval::payload_size(value) <= self.max_payload => {
                        matches!(value, ValueRef::Null) != *negated
                    }
                    _ => self.general(expr, column)?,
                },
                Test::General(expr) => self.general(expr, column)?,
            };
            if !decided {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn general<'row>(
        &self,
        expr: &BoundExpr,
        column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
    ) -> Result<bool> {
        let value = eval::eval_from(expr, column, self.params, self.max_payload)?;
        Ok(eval::truth(&value, expr.span)? == Some(true))
    }
}

/// `Some(None)` for a NULL value, `Some(ordering)` when the fast test decides, `None` when the
/// general evaluator must (another type, or a value over the payload limit).
fn compare(
    value: ValueRef<'_>,
    constant: &Constant<'_>,
    max_payload: usize,
) -> Option<Option<Ordering>> {
    match (value, constant) {
        // The common case first: a BIGINT column against an integer.
        (ValueRef::Int64(value), Constant::Integer(constant)) => {
            Some(Some(i128::from(value).cmp(constant)))
        }
        (ValueRef::Null, _) => Some(None),
        (ValueRef::Text(text), Constant::Text(bytes)) if text.len() <= max_payload => {
            Some(Some(text.as_bytes().cmp(bytes)))
        }
        (ValueRef::Blob(blob), Constant::Blob(bytes)) if blob.len() <= max_payload => {
            Some(Some(blob.cmp(bytes)))
        }
        (value, Constant::Integer(constant)) => integer(value).map(|v| Some(v.cmp(constant))),
        _ => None,
    }
}

fn holds(op: BinaryOp, ordering: Ordering) -> bool {
    match op {
        BinaryOp::Eq => ordering == Ordering::Equal,
        BinaryOp::NotEq => ordering != Ordering::Equal,
        BinaryOp::Lt => ordering == Ordering::Less,
        BinaryOp::LtEq => ordering != Ordering::Greater,
        BinaryOp::Gt => ordering == Ordering::Greater,
        BinaryOp::GtEq => ordering != Ordering::Less,
        _ => false,
    }
}

fn integer(value: ValueRef<'_>) -> Option<i128> {
    Some(match value {
        ValueRef::Int8(v) => i128::from(v),
        ValueRef::Int16(v) => i128::from(v),
        ValueRef::Int32(v) => i128::from(v),
        ValueRef::Int64(v) => i128::from(v),
        ValueRef::UInt64(v) => i128::from(v),
        _ => return None,
    })
}

fn test<'p>(expr: &'p BoundExpr, params: &'p [Value], max_payload: usize) -> Test<'p> {
    match &expr.kind {
        BoundExprKind::IsNull { operand, negated } => match operand.kind {
            BoundExprKind::Column(position) => Test::IsNull {
                position,
                negated: *negated,
                expr,
            },
            _ => Test::General(expr),
        },
        BoundExprKind::Binary { op, left, right } if comparison(*op) => {
            let fast = match (column_of(left), column_of(right)) {
                (Some(position), None) => {
                    constant(right, params, max_payload).map(|c| (position, *op, c))
                }
                (None, Some(position)) => {
                    constant(left, params, max_payload).map(|c| (position, turned(*op), c))
                }
                _ => None,
            };
            match fast {
                Some((position, op, constant)) => Test::Compare {
                    position,
                    op,
                    constant,
                    expr,
                },
                None => Test::General(expr),
            }
        }
        _ => Test::General(expr),
    }
}

fn comparison(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Eq
            | BinaryOp::NotEq
            | BinaryOp::Lt
            | BinaryOp::LtEq
            | BinaryOp::Gt
            | BinaryOp::GtEq
    )
}

/// `a op b` written as `b op' a`.
fn turned(op: BinaryOp) -> BinaryOp {
    match op {
        BinaryOp::Lt => BinaryOp::Gt,
        BinaryOp::LtEq => BinaryOp::GtEq,
        BinaryOp::Gt => BinaryOp::Lt,
        BinaryOp::GtEq => BinaryOp::LtEq,
        other => other,
    }
}

/// The position of a bare column, or of an integer column under an integer widening.
fn column_of(expr: &BoundExpr) -> Option<usize> {
    match &expr.kind {
        BoundExprKind::Column(position) => Some(*position),
        BoundExprKind::Widen(inner) if integer_type(expr) => match inner.kind {
            BoundExprKind::Column(position) if integer_type(inner) => Some(position),
            _ => None,
        },
        _ => None,
    }
}

fn integer_type(expr: &BoundExpr) -> bool {
    matches!(
        expr.ty,
        SqlType::Known(
            DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
        )
    )
}

/// A literal or parameter that is not NULL and fits the payload limit, as the fast test reads it.
/// Anything else stays with the general evaluator, which raises its errors.
fn constant<'p>(
    expr: &'p BoundExpr,
    params: &'p [Value],
    max_payload: usize,
) -> Option<Constant<'p>> {
    let value = match &expr.kind {
        BoundExprKind::Literal(value) => value,
        BoundExprKind::Parameter(index) => params.get(*index as usize)?,
        BoundExprKind::Widen(inner) if integer_type(expr) => {
            return match constant(inner, params, max_payload)? {
                constant @ Constant::Integer(_) => Some(constant),
                _ => None,
            };
        }
        _ => return None,
    };
    match value {
        Value::Text(text) if text.len() <= max_payload => Some(Constant::Text(text.as_bytes())),
        Value::Blob(blob) if blob.len() <= max_payload => Some(Constant::Blob(blob)),
        value => integer(value.as_ref()).map(Constant::Integer),
    }
}
