// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Expression evaluation over owned values. It implements `docs/SQL_SEMANTICS.md`: checked
//! integer arithmetic, IEEE floats, three-valued logic and NULL propagation.
//!
//! The binder has already decided every type and every widening, so this module only checks
//! operand types as a defence and never invents a conversion. Both operands of `AND` and `OR`
//! are always evaluated; errors are not short-circuited.

use std::cmp::Ordering;

use pincore::relational::{DataType, Value, ValueRef};

use crate::ast::BinaryOp;
use crate::binder::{BoundExpr, BoundExprKind, SqlType};
use crate::{Error, ErrorKind, Result, Span};

/// Evaluates `expr` against `row` (the columns of the input row, empty where no row exists) and
/// the parameter values.
pub(crate) fn eval(expr: &BoundExpr, row: &[Value], params: &[Value]) -> Result<Value> {
    // A bare column of the row is the common case (sort keys, group keys, projections): a
    // clone, which is what the general path below returns for it.
    if let BoundExprKind::Column(position) = expr.kind
        && let Some(value) = row.get(position)
    {
        return Ok(value.clone());
    }
    eval_from(
        expr,
        &|position| Ok(row.get(position).map(Value::as_ref)),
        params,
        usize::MAX,
    )
}

/// [`eval`] for a value that joins a row an operator holds: every value it builds, and the
/// result, must fit in `room`, which shrinks by the result's text or blob bytes. A row's
/// columns share one `room`, so the row fails as soon as it outgrows the statement's budget,
/// not after it was built whole.
pub(crate) fn eval_within(
    expr: &BoundExpr,
    row: &[Value],
    params: &[Value],
    room: &mut usize,
) -> Result<Value> {
    let value = if let BoundExprKind::Column(position) = expr.kind
        && let Some(value) = row.get(position)
    {
        if payload_size(value.as_ref()) > *room {
            return Err(memory_limit(expr.span));
        }
        value.clone()
    } else {
        eval_from(
            expr,
            &|position| Ok(row.get(position).map(Value::as_ref)),
            params,
            *room,
        )?
    };
    *room -= payload_size(value.as_ref());
    Ok(value)
}

pub(super) fn eval_from<'row>(
    expr: &BoundExpr,
    column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
    params: &[Value],
    max_payload: usize,
) -> Result<Value> {
    match &expr.kind {
        BoundExprKind::Literal(value) => own_value(value.as_ref(), max_payload, expr.span),
        BoundExprKind::Parameter(index) => parameter(expr, *index, params, max_payload),
        BoundExprKind::Column(position) | BoundExprKind::OuterColumn(position) => {
            let value = column(*position)?.ok_or_else(|| {
                internal(
                    expr.span,
                    format!("column {position} is outside the input row"),
                )
            })?;
            own_value(value, max_payload, expr.span)
        }
        BoundExprKind::Not(inner) => {
            let value = eval_from(inner, column, params, max_payload)?;
            Ok(from_truth(truth(&value, inner.span)?.map(|b| !b)))
        }
        BoundExprKind::Negate(inner) => negate(
            expr,
            eval_from(inner, column, params, max_payload)?,
            inner.span,
        ),
        BoundExprKind::Widen(inner) => widen(
            expr,
            eval_from(inner, column, params, max_payload)?,
            inner.span,
        ),
        BoundExprKind::IsNull { operand, negated } => {
            let value = eval_from(operand, column, params, max_payload)?;
            let is_null = matches!(value, Value::Null);
            Ok(Value::Boolean(is_null != *negated))
        }
        BoundExprKind::Aggregate(_) => Err(internal(
            expr.span,
            "an aggregate placeholder reached the executor",
        )),
        BoundExprKind::Binary { op, left, right } => {
            // A comparison of two plain operands (columns, literals, parameters) reads them
            // without copying. The result, the errors and their order are those of the general
            // path below.
            if is_comparison(*op) && is_leaf(left) && is_leaf(right) {
                let l = leaf_ref(left, column, params, max_payload)?;
                let r = leaf_ref(right, column, params, max_payload)?;
                if matches!(l, ValueRef::Null) || matches!(r, ValueRef::Null) {
                    return Ok(Value::Null);
                }
                let ordering = ordering_ref(l, r, left.span.to(right.span))?;
                return Ok(Value::Boolean(holds(*op, ordering)));
            }
            // Both operands are evaluated before the operator applies.
            let l = eval_from(left, column, params, max_payload)?;
            let r = eval_from(right, column, params, max_payload)?;
            binary(expr, *op, &l, &r, left.span.to(right.span), max_payload)
        }
    }
}

fn is_comparison(op: BinaryOp) -> bool {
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

/// A column, literal or parameter, or a lossless widening of one.
fn is_leaf(expr: &BoundExpr) -> bool {
    match &expr.kind {
        BoundExprKind::Column(_)
        | BoundExprKind::OuterColumn(_)
        | BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_) => true,
        BoundExprKind::Widen(inner) => is_leaf(inner),
        _ => false,
    }
}

/// The value of a leaf operand, borrowed, after the checks [`eval_from`] makes when it copies
/// one. An integer parameter or widening keeps its own width: comparisons read integers by value.
fn leaf_ref<'v, 'row: 'v>(
    expr: &'v BoundExpr,
    column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
    params: &'v [Value],
    max_payload: usize,
) -> Result<ValueRef<'v>> {
    let value = match &expr.kind {
        BoundExprKind::Literal(value) => value.as_ref(),
        BoundExprKind::Parameter(index) => params
            .get(*index as usize)
            .ok_or_else(|| {
                Error::at(
                    ErrorKind::Parameter,
                    expr.span,
                    format!("parameter {} has no value", index + 1),
                )
            })?
            .as_ref(),
        BoundExprKind::Column(position) | BoundExprKind::OuterColumn(position) => {
            column(*position)?.ok_or_else(|| {
                internal(
                    expr.span,
                    format!("column {position} is outside the input row"),
                )
            })?
        }
        BoundExprKind::Widen(inner) => {
            let value = leaf_ref(inner, column, params, max_payload)?;
            return Ok(match (value, known_type(expr)?) {
                (ValueRef::Null, _) => ValueRef::Null,
                (ValueRef::Float32(v), DataType::Float64) => ValueRef::Float64(f64::from(v)),
                (value, target) if is_integer(target) && integer_ref(value).is_some() => value,
                _ => return Err(type_error(expr.span, "a lossless widening")),
            });
        }
        _ => return Err(internal(expr.span, "not a leaf operand")),
    };
    if payload_size(value) > max_payload {
        return Err(memory_limit(expr.span));
    }
    Ok(value)
}

fn integer_ref(value: ValueRef<'_>) -> Option<i128> {
    Some(match value {
        ValueRef::Int8(v) => i128::from(v),
        ValueRef::Int16(v) => i128::from(v),
        ValueRef::Int32(v) => i128::from(v),
        ValueRef::Int64(v) => i128::from(v),
        ValueRef::UInt64(v) => i128::from(v),
        _ => return None,
    })
}

/// [`ordering`] over borrowed values.
fn ordering_ref(l: ValueRef<'_>, r: ValueRef<'_>, span: Span) -> Result<Option<Ordering>> {
    if let (Some(a), Some(b)) = (integer_ref(l), integer_ref(r)) {
        return Ok(Some(a.cmp(&b)));
    }
    Ok(match (l, r) {
        (ValueRef::Boolean(a), ValueRef::Boolean(b)) => Some(a.cmp(&b)),
        (ValueRef::Float32(a), ValueRef::Float32(b)) => a.partial_cmp(&b),
        (ValueRef::Float64(a), ValueRef::Float64(b)) => a.partial_cmp(&b),
        (ValueRef::Text(a), ValueRef::Text(b)) => Some(a.as_bytes().cmp(b.as_bytes())),
        (ValueRef::Blob(a), ValueRef::Blob(b)) => Some(a.cmp(b)),
        _ => return Err(type_error(span, "operands of one type family")),
    })
}

/// Reads a bare column reference without copying it. `None` when `expr` is not a bare column, so
/// the caller evaluates it instead. The payload is checked against `max_payload` as
/// [`eval_from`] would check it.
pub(super) fn column_ref<'row>(
    expr: &BoundExpr,
    column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
    max_payload: usize,
) -> Result<Option<ValueRef<'row>>> {
    let BoundExprKind::Column(position) = expr.kind else {
        return Ok(None);
    };
    let value = column(position)?.ok_or_else(|| {
        internal(
            expr.span,
            format!("column {position} is outside the input row"),
        )
    })?;
    if payload_size(value) > max_payload {
        return Err(memory_limit(expr.span));
    }
    Ok(Some(value))
}

/// Evaluates a predicate as a `WHERE` clause does: only TRUE passes.
pub(crate) fn passes(predicate: &BoundExpr, row: &[Value], params: &[Value]) -> Result<bool> {
    let value = eval(predicate, row, params)?;
    Ok(truth(&value, predicate.span)? == Some(true))
}

fn parameter(expr: &BoundExpr, index: u32, params: &[Value], max_payload: usize) -> Result<Value> {
    let value = params.get(index as usize).ok_or_else(|| {
        Error::at(
            ErrorKind::Parameter,
            expr.span,
            format!("parameter {} has no value", index + 1),
        )
    })?;
    match (value, expr.ty) {
        // An integer of another width is converted to the slot type. The check that ran before
        // execution has already proved that it fits.
        (value, SqlType::Known(target))
            if value_type(value).is_some_and(is_integer) && value_type(value) != Some(target) =>
        {
            value
                .as_ref()
                .cast_integer(target)
                .map_err(|_| overflow(expr.span, "parameter does not fit its type"))
        }
        (value, _) => own_value(value.as_ref(), max_payload, expr.span),
    }
}

pub(super) fn payload_size(value: ValueRef<'_>) -> usize {
    match value {
        ValueRef::Text(text) => text.len(),
        ValueRef::Blob(bytes) => bytes.len(),
        _ => 0,
    }
}

fn own_value(value: ValueRef<'_>, max_payload: usize, span: Span) -> Result<Value> {
    if payload_size(value) > max_payload {
        return Err(memory_limit(span));
    }
    Ok(value.to_owned())
}

pub(super) fn memory_limit(span: Span) -> Error {
    Error::at(
        ErrorKind::LimitExceeded,
        span,
        "expression exceeds query value memory limit",
    )
}

fn negate(expr: &BoundExpr, value: Value, operand: Span) -> Result<Value> {
    Ok(match value {
        Value::Null => Value::Null,
        Value::Float32(v) => Value::Float32(-v),
        Value::Float64(v) => Value::Float64(-v),
        other => {
            let target = known_type(expr)?;
            let number = integer_of(&other, operand)?;
            let negated = number
                .checked_neg()
                .ok_or_else(|| overflow(expr.span, "negation overflows"))?;
            integer_value(negated, target)
                .ok_or_else(|| overflow(expr.span, "negation overflows"))?
        }
    })
}

fn widen(expr: &BoundExpr, value: Value, operand: Span) -> Result<Value> {
    let target = known_type(expr)?;
    Ok(match (value, target) {
        (Value::Null, _) => Value::Null,
        (Value::Float32(v), DataType::Float64) => Value::Float64(f64::from(v)),
        (other, target) if is_integer(target) => {
            let number = integer_of(&other, operand)?;
            integer_value(number, target)
                .ok_or_else(|| overflow(expr.span, "widening does not fit the target"))?
        }
        _ => return Err(type_error(expr.span, "a lossless widening")),
    })
}

fn binary(
    expr: &BoundExpr,
    op: BinaryOp,
    l: &Value,
    r: &Value,
    span: Span,
    max_payload: usize,
) -> Result<Value> {
    match op {
        BinaryOp::And => Ok(from_truth(logical_and(truth(l, span)?, truth(r, span)?))),
        BinaryOp::Or => Ok(from_truth(logical_or(truth(l, span)?, truth(r, span)?))),
        BinaryOp::Eq
        | BinaryOp::NotEq
        | BinaryOp::Lt
        | BinaryOp::LtEq
        | BinaryOp::Gt
        | BinaryOp::GtEq => {
            if matches!(l, Value::Null) || matches!(r, Value::Null) {
                return Ok(Value::Null);
            }
            Ok(Value::Boolean(holds(op, ordering(l, r, span)?)))
        }
        BinaryOp::Concat => {
            if matches!(l, Value::Null) || matches!(r, Value::Null) {
                return Ok(Value::Null);
            }
            let size = payload_size(l.as_ref())
                .checked_add(payload_size(r.as_ref()))
                .filter(|&size| size <= max_payload)
                .ok_or_else(|| memory_limit(span))?;
            match (l, r) {
                (Value::Text(a), Value::Text(b)) => {
                    let mut joined = String::new();
                    joined
                        .try_reserve_exact(size)
                        .map_err(|_| memory_limit(span))?;
                    joined.push_str(a);
                    joined.push_str(b);
                    Ok(Value::Text(joined))
                }
                (Value::Blob(a), Value::Blob(b)) => {
                    let mut joined = Vec::new();
                    joined
                        .try_reserve_exact(size)
                        .map_err(|_| memory_limit(span))?;
                    joined.extend_from_slice(a);
                    joined.extend_from_slice(b);
                    Ok(Value::Blob(joined))
                }
                _ => Err(type_error(span, "two TEXT or two BLOB operands for ||")),
            }
        }
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
            if matches!(l, Value::Null) || matches!(r, Value::Null) {
                return Ok(Value::Null);
            }
            arithmetic(expr, op, l, r, span)
        }
    }
}

/// The three-valued truth of a value: `None` for NULL. Anything but a Boolean is an error.
pub(super) fn truth(value: &Value, span: Span) -> Result<Option<bool>> {
    match value {
        Value::Null => Ok(None),
        Value::Boolean(b) => Ok(Some(*b)),
        _ => Err(type_error(span, "a BOOLEAN operand")),
    }
}

fn from_truth(truth: Option<bool>) -> Value {
    match truth {
        Some(b) => Value::Boolean(b),
        None => Value::Null,
    }
}

/// `FALSE` dominates `AND`; `TRUE` dominates `OR`.
fn logical_and(l: Option<bool>, r: Option<bool>) -> Option<bool> {
    match (l, r) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

fn logical_or(l: Option<bool>, r: Option<bool>) -> Option<bool> {
    match (l, r) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (Some(false), Some(false)) => Some(false),
        _ => None,
    }
}

/// The ordering of two non-NULL values of one type family. `None` only for floats with a NaN.
fn ordering(l: &Value, r: &Value, span: Span) -> Result<Option<Ordering>> {
    if let (Some(a), Some(b)) = (integer_opt(l), integer_opt(r)) {
        // Integers of different widths compare by value.
        return Ok(Some(a.cmp(&b)));
    }
    Ok(match (l, r) {
        (Value::Boolean(a), Value::Boolean(b)) => Some(a.cmp(b)),
        (Value::Float32(a), Value::Float32(b)) => a.partial_cmp(b),
        (Value::Float64(a), Value::Float64(b)) => a.partial_cmp(b),
        (Value::Text(a), Value::Text(b)) => Some(a.as_bytes().cmp(b.as_bytes())),
        (Value::Blob(a), Value::Blob(b)) => Some(a.cmp(b)),
        _ => return Err(type_error(span, "operands of one type family")),
    })
}

/// IEEE semantics: every comparison with NaN is false except `<>`.
fn holds(op: BinaryOp, ordering: Option<Ordering>) -> bool {
    match op {
        BinaryOp::Eq => ordering == Some(Ordering::Equal),
        BinaryOp::NotEq => ordering != Some(Ordering::Equal),
        BinaryOp::Lt => ordering == Some(Ordering::Less),
        BinaryOp::LtEq => matches!(ordering, Some(Ordering::Less | Ordering::Equal)),
        BinaryOp::Gt => ordering == Some(Ordering::Greater),
        BinaryOp::GtEq => matches!(ordering, Some(Ordering::Greater | Ordering::Equal)),
        _ => false,
    }
}

fn arithmetic(expr: &BoundExpr, op: BinaryOp, l: &Value, r: &Value, span: Span) -> Result<Value> {
    let target = known_type(expr)?;
    if is_integer(target) {
        let a = integer_of(l, span)?;
        let b = integer_of(r, span)?;
        let result = match op {
            BinaryOp::Add => a.checked_add(b),
            BinaryOp::Sub => a.checked_sub(b),
            BinaryOp::Mul => a.checked_mul(b),
            BinaryOp::Div | BinaryOp::Rem if b == 0 => {
                return Err(Error::at(
                    ErrorKind::DivisionByZero,
                    span,
                    "division by zero",
                ));
            }
            // Truncates toward zero; the remainder takes the sign of the dividend.
            BinaryOp::Div => a.checked_div(b),
            BinaryOp::Rem => a.checked_rem(b),
            _ => unreachable!("arithmetic is only called for arithmetic operators"),
        };
        let result = result.ok_or_else(|| overflow(span, "integer arithmetic overflows"))?;
        return integer_value(result, target)
            .ok_or_else(|| overflow(span, "integer arithmetic overflows"));
    }
    match (l, r) {
        (Value::Float32(a), Value::Float32(b)) => Ok(Value::Float32(match op {
            BinaryOp::Add => a + b,
            BinaryOp::Sub => a - b,
            BinaryOp::Mul => a * b,
            BinaryOp::Div => a / b,
            _ => a % b,
        })),
        (Value::Float64(a), Value::Float64(b)) => Ok(Value::Float64(match op {
            BinaryOp::Add => a + b,
            BinaryOp::Sub => a - b,
            BinaryOp::Mul => a * b,
            BinaryOp::Div => a / b,
            _ => a % b,
        })),
        _ => Err(type_error(span, "two numeric operands of one type")),
    }
}

fn known_type(expr: &BoundExpr) -> Result<DataType> {
    match expr.ty {
        SqlType::Known(data_type) => Ok(data_type),
        SqlType::Null => Err(internal(expr.span, "expression has no type")),
    }
}

fn is_integer(data_type: DataType) -> bool {
    matches!(
        data_type,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
    )
}

fn integer_opt(value: &Value) -> Option<i128> {
    Some(match value {
        Value::Int8(v) => i128::from(*v),
        Value::Int16(v) => i128::from(*v),
        Value::Int32(v) => i128::from(*v),
        Value::Int64(v) => i128::from(*v),
        Value::UInt64(v) => i128::from(*v),
        _ => return None,
    })
}

fn integer_of(value: &Value, span: Span) -> Result<i128> {
    integer_opt(value).ok_or_else(|| type_error(span, "an integer operand"))
}

/// The value of `number` in `target`, or `None` if it does not fit.
fn integer_value(number: i128, target: DataType) -> Option<Value> {
    match target {
        DataType::Int8 => i8::try_from(number).ok().map(Value::Int8),
        DataType::Int16 => i16::try_from(number).ok().map(Value::Int16),
        DataType::Int32 => i32::try_from(number).ok().map(Value::Int32),
        DataType::Int64 => i64::try_from(number).ok().map(Value::Int64),
        DataType::UInt64 => u64::try_from(number).ok().map(Value::UInt64),
        _ => None,
    }
}

fn overflow(span: Span, reason: &str) -> Error {
    Error::at(ErrorKind::NumericOverflow, span, reason)
}

fn type_error(span: Span, expected: &str) -> Error {
    Error::at(
        ErrorKind::TypeMismatch,
        span,
        format!("expected {expected}"),
    )
}

fn internal(span: Span, message: impl Into<String>) -> Error {
    Error::at(
        ErrorKind::Semantic,
        span,
        format!("internal error: {}", message.into()),
    )
}

/// The `DataType` of a non-NULL value.
pub(crate) fn value_type(value: &Value) -> Option<DataType> {
    value.as_ref().data_type()
}
