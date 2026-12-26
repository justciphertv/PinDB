// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Expression binding.
//!
//! Integer, decimal, `NULL` and parameter operands start as [`Pre`] values with no type. The
//! context that consumes them gives them one: the other operand of a comparison or arithmetic
//! operator, the target column, `WHERE` (Boolean), or `LIMIT`/`OFFSET` (UInt64). A `Pre` that
//! reaches the end of its context without a type is an error, except that an integer literal
//! falls back to Int64 (or UInt64 when it does not fit) and a decimal to Float64.

use pincore::relational::{DataType, Value};

use super::types::{BoundExpr, BoundExprKind, BoundTableRef, SqlType};
use super::{Binder, ParamUse};
use crate::ast::{BinaryOp, Expr, ExprKind, Ident, Literal, UnaryOp};
use crate::{Error, ErrorKind, Result, Span};

/// The table columns an expression may refer to. `None` where no row exists, such as `VALUES`
/// and `DEFAULT`.
#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) table: Option<&'a BoundTableRef>,
    /// The tables of a join, or of one aliased table, in FROM order. When not empty it replaces
    /// `table`: a column's position is its table's offset in the combined row plus its position
    /// in the table.
    pub(crate) tables: &'a [ScopeTable<'a>],
}

impl Scope<'_> {
    /// No row at all.
    pub(crate) const NONE: Scope<'static> = Scope {
        table: None,
        tables: &[],
    };

    /// Whether an unqualified `name` is a column of some table in scope.
    pub(crate) fn has_column(&self, name: &str) -> bool {
        if self.tables.is_empty() {
            self.table
                .is_some_and(|table| table.column_position(name).is_some())
        } else {
            self.tables
                .iter()
                .any(|entry| entry.table.column_position(name).is_some())
        }
    }
}

/// One table of a multi-table scope.
#[derive(Clone, Copy)]
pub(crate) struct ScopeTable<'a> {
    /// The name the statement refers to it by: its alias, or else its table name.
    pub(crate) name: &'a str,
    pub(crate) table: &'a BoundTableRef,
    /// Where its first column sits in the combined row.
    pub(crate) offset: usize,
    /// The right side of a LEFT JOIN: every column may be NULL in the combined row.
    pub(crate) padded: bool,
}

/// An expression whose type is not yet fixed.
pub(crate) enum Pre {
    Done(BoundExpr),
    Int { value: i128, span: Span },
    Float { value: f64, span: Span },
    Null { span: Span },
    Param { index: u32, span: Span },
}

impl Pre {
    pub(crate) fn span(&self) -> Span {
        match self {
            Self::Done(expr) => expr.span,
            Self::Int { span, .. }
            | Self::Float { span, .. }
            | Self::Null { span }
            | Self::Param { span, .. } => *span,
        }
    }
}

pub(crate) fn type_name(data_type: DataType) -> &'static str {
    match data_type {
        DataType::Boolean => "BOOLEAN",
        DataType::Int8 => "TINYINT",
        DataType::Int16 => "SMALLINT",
        DataType::Int32 => "INT",
        DataType::Int64 => "BIGINT",
        DataType::UInt64 => "UBIGINT",
        DataType::Float32 => "REAL",
        DataType::Float64 => "DOUBLE",
        DataType::Text => "TEXT",
        DataType::Blob => "BLOB",
    }
}

pub(crate) fn is_integer(data_type: DataType) -> bool {
    matches!(
        data_type,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
    )
}

pub(crate) fn is_signed(data_type: DataType) -> bool {
    matches!(
        data_type,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64
    )
}

pub(crate) fn is_float(data_type: DataType) -> bool {
    matches!(data_type, DataType::Float32 | DataType::Float64)
}

pub(crate) fn is_numeric(data_type: DataType) -> bool {
    is_integer(data_type) || is_float(data_type)
}

/// Lossless widenings: signed integer to a wider signed integer, and `REAL` to `DOUBLE`.
fn widens(from: DataType, to: DataType) -> bool {
    matches!(
        (from, to),
        (
            DataType::Int8,
            DataType::Int16 | DataType::Int32 | DataType::Int64
        ) | (DataType::Int16, DataType::Int32 | DataType::Int64)
            | (DataType::Int32, DataType::Int64)
            | (DataType::Float32, DataType::Float64)
    )
}

/// The type both operands of an arithmetic operator are converted to, if any.
fn common_type(a: DataType, b: DataType) -> Option<DataType> {
    if a == b {
        Some(a)
    } else if widens(a, b) {
        Some(b)
    } else if widens(b, a) {
        Some(a)
    } else {
        None
    }
}

fn int_value(value: i128, data_type: DataType) -> Option<Value> {
    match data_type {
        DataType::Int8 => i8::try_from(value).ok().map(Value::Int8),
        DataType::Int16 => i16::try_from(value).ok().map(Value::Int16),
        DataType::Int32 => i32::try_from(value).ok().map(Value::Int32),
        DataType::Int64 => i64::try_from(value).ok().map(Value::Int64),
        DataType::UInt64 => u64::try_from(value).ok().map(Value::UInt64),
        _ => None,
    }
}

/// Exact conversion of an integer to `f64`, or `None` if the value is not representable.
fn exact_f64(value: i128) -> Option<f64> {
    let float = value as f64;
    (float.is_finite() && float as i128 == value).then_some(float)
}

/// Exact conversion of an integer to `f32`, or `None` if the value is not representable.
fn exact_f32(value: i128) -> Option<f32> {
    let float = value as f32;
    (float.is_finite() && float as i128 == value).then_some(float)
}

/// The default type of an integer literal with no context: Int64, else UInt64.
fn default_int(value: i128, span: Span) -> Result<DataType> {
    if i64::try_from(value).is_ok() {
        Ok(DataType::Int64)
    } else if u64::try_from(value).is_ok() {
        Ok(DataType::UInt64)
    } else {
        Err(Error::at(
            ErrorKind::NumericOverflow,
            span,
            "integer literal is out of range",
        ))
    }
}

pub(crate) fn typed(
    kind: BoundExprKind,
    data_type: DataType,
    nullable: bool,
    span: Span,
) -> BoundExpr {
    BoundExpr {
        kind,
        ty: SqlType::Known(data_type),
        nullable,
        span,
    }
}

pub(crate) fn known_type(expr: &BoundExpr) -> Result<DataType> {
    match expr.ty {
        SqlType::Known(data_type) => Ok(data_type),
        SqlType::Null => Err(Error::at(
            ErrorKind::Semantic,
            expr.span,
            "NULL has no type here",
        )),
    }
}

fn mismatch(span: Span, found: DataType, expected: DataType) -> Error {
    Error::at(
        ErrorKind::TypeMismatch,
        span,
        format!(
            "expected {} but found {}",
            type_name(expected),
            type_name(found)
        ),
    )
}

fn overflow(span: Span, reason: &str) -> Error {
    Error::at(
        ErrorKind::NumericOverflow,
        span,
        format!("numeric literal {reason}"),
    )
}

fn uninferable(index: u32, span: Span) -> Error {
    Error::at(
        ErrorKind::Semantic,
        span,
        format!(
            "cannot infer the type of parameter {}; compare or assign it to a typed value",
            index + 1
        ),
    )
}

/// Converts a typed expression to a wider type, if the conversion is lossless.
fn widen_to(expr: BoundExpr, target: DataType) -> Result<BoundExpr> {
    let found = known_type(&expr)?;
    if found == target {
        return Ok(expr);
    }
    if widens(found, target) {
        let (nullable, span) = (expr.nullable, expr.span);
        return Ok(typed(
            BoundExprKind::Widen(Box::new(expr)),
            target,
            nullable,
            span,
        ));
    }
    Err(mismatch(expr.span, found, target))
}

fn int_literal(value: i128, target: DataType, span: Span) -> Result<BoundExpr> {
    let literal = match target {
        DataType::Float32 => exact_f32(value)
            .map(Value::Float32)
            .ok_or_else(|| overflow(span, "is not exactly representable as REAL"))?,
        DataType::Float64 => exact_f64(value)
            .map(Value::Float64)
            .ok_or_else(|| overflow(span, "is not exactly representable as DOUBLE"))?,
        target if is_integer(target) => int_value(value, target)
            .ok_or_else(|| overflow(span, &format!("does not fit {}", type_name(target))))?,
        other => {
            return Err(Error::at(
                ErrorKind::TypeMismatch,
                span,
                format!("expected {} but found an integer", type_name(other)),
            ));
        }
    };
    Ok(typed(BoundExprKind::Literal(literal), target, false, span))
}

fn float_literal(value: f64, target: DataType, span: Span) -> Result<BoundExpr> {
    let literal = match target {
        DataType::Float64 => Value::Float64(value),
        DataType::Float32 => {
            // Rounds to nearest. Only a value outside the REAL range is an error.
            let narrowed = value as f32;
            if narrowed.is_infinite() {
                return Err(overflow(span, "does not fit REAL"));
            }
            Value::Float32(narrowed)
        }
        other => {
            return Err(Error::at(
                ErrorKind::TypeMismatch,
                span,
                format!("expected {} but found a decimal literal", type_name(other)),
            ));
        }
    };
    Ok(typed(BoundExprKind::Literal(literal), target, false, span))
}

fn literal(literal: &Literal, span: Span) -> Result<Pre> {
    Ok(match literal {
        Literal::Integer(value) => Pre::Int {
            value: i128::from(*value),
            span,
        },
        Literal::Decimal(text) => {
            let value: f64 = text.parse().map_err(|_| {
                Error::at(
                    ErrorKind::MalformedLiteral,
                    span,
                    "malformed decimal literal",
                )
            })?;
            if !value.is_finite() {
                return Err(overflow(span, "is out of range for DOUBLE"));
            }
            Pre::Float { value, span }
        }
        Literal::String(text) => Pre::Done(typed(
            BoundExprKind::Literal(Value::Text(text.clone())),
            DataType::Text,
            false,
            span,
        )),
        Literal::Blob(bytes) => Pre::Done(typed(
            BoundExprKind::Literal(Value::Blob(bytes.clone())),
            DataType::Blob,
            false,
            span,
        )),
        Literal::Boolean(value) => Pre::Done(typed(
            BoundExprKind::Literal(Value::Boolean(*value)),
            DataType::Boolean,
            false,
            span,
        )),
        Literal::Null => Pre::Null { span },
    })
}

impl Binder<'_> {
    /// The data type a parameter has if it is already registered.
    fn registered(&self, index: u32) -> Option<DataType> {
        self.params
            .get(index as usize)
            .copied()
            .flatten()
            .map(|used| used.data_type)
    }

    /// Fixes a parameter's type, or checks it against the type already fixed.
    pub(crate) fn register_param(
        &mut self,
        index: u32,
        data_type: DataType,
        span: Span,
    ) -> Result<()> {
        let slot = self.params.get_mut(index as usize).ok_or_else(|| {
            Error::at(ErrorKind::Semantic, span, "parameter index is out of range")
        })?;
        match slot {
            None => {
                *slot = Some(ParamUse { data_type });
                Ok(())
            }
            Some(used) if used.data_type == data_type => Ok(()),
            Some(used) => Err(Error::at(
                ErrorKind::TypeMismatch,
                span,
                format!(
                    "parameter {} is {} here but {} elsewhere",
                    index + 1,
                    type_name(data_type),
                    type_name(used.data_type)
                ),
            )),
        }
    }

    /// Turns a parameter whose type is now known into a typed expression.
    pub(crate) fn settle(&self, pre: Pre) -> Pre {
        match pre {
            Pre::Param { index, span } => match self.registered(index) {
                Some(data_type) => Pre::Done(typed(
                    BoundExprKind::Parameter(index),
                    data_type,
                    true,
                    span,
                )),
                None => Pre::Param { index, span },
            },
            other => other,
        }
    }

    pub(crate) fn expr(&mut self, expr: &Expr, scope: Scope<'_>) -> Result<Pre> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Literal(value) => literal(value, span),
            ExprKind::Parameter(index) => self.parameter(*index, span),
            ExprKind::Column { table, column } => {
                Ok(Pre::Done(column_ref(scope, table.as_ref(), column, span)?))
            }
            ExprKind::Unary { op, operand } => self.unary(*op, operand, span, scope),
            ExprKind::Binary { op, left, right } => self.binary(*op, left, right, span, scope),
            ExprKind::IsNull { operand, negated } => {
                Ok(Pre::Done(self.is_null(operand, *negated, span, scope)?))
            }
            ExprKind::Nested(inner) => self.expr(inner, scope),
            ExprKind::Function {
                name,
                args,
                star,
                distinct,
            } => Ok(Pre::Done(
                self.function(name, args, *star, *distinct, span, scope)?,
            )),
        }
    }

    fn parameter(&mut self, index: u32, span: Span) -> Result<Pre> {
        if index as usize >= self.params.len() {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                "parameter index is out of range",
            ));
        }
        Ok(self.settle(Pre::Param { index, span }))
    }

    fn unary(&mut self, op: UnaryOp, operand: &Expr, span: Span, scope: Scope<'_>) -> Result<Pre> {
        let pre = self.expr(operand, scope)?;
        match op {
            UnaryOp::Not => {
                let inner = self.coerce(pre, DataType::Boolean)?;
                let nullable = inner.nullable;
                Ok(Pre::Done(typed(
                    BoundExprKind::Not(Box::new(inner)),
                    DataType::Boolean,
                    nullable,
                    span,
                )))
            }
            // Unary plus is the identity. It does not change a literal's untyped state.
            UnaryOp::Plus => match self.settle(pre) {
                Pre::Done(expr) => {
                    let data_type = known_type(&expr)?;
                    if !is_numeric(data_type) {
                        return Err(Error::at(
                            ErrorKind::TypeMismatch,
                            span,
                            format!(
                                "unary + needs a numeric operand, found {}",
                                type_name(data_type)
                            ),
                        ));
                    }
                    Ok(Pre::Done(expr))
                }
                other => Ok(other),
            },
            // Negating a literal folds into the literal, so `-9223372036854775808` is valid.
            UnaryOp::Neg => match self.settle(pre) {
                Pre::Int { value, .. } => Ok(Pre::Int {
                    value: -value,
                    span,
                }),
                Pre::Float { value, .. } => Ok(Pre::Float {
                    value: -value,
                    span,
                }),
                Pre::Null { .. } => Ok(Pre::Null { span }),
                Pre::Param { index, span: at } => Err(uninferable(index, at)),
                Pre::Done(expr) => {
                    let data_type = known_type(&expr)?;
                    if !(is_signed(data_type) || is_float(data_type)) {
                        return Err(Error::at(
                            ErrorKind::TypeMismatch,
                            span,
                            format!("cannot negate a {} value", type_name(data_type)),
                        ));
                    }
                    let nullable = expr.nullable;
                    Ok(Pre::Done(typed(
                        BoundExprKind::Negate(Box::new(expr)),
                        data_type,
                        nullable,
                        span,
                    )))
                }
            },
        }
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        scope: Scope<'_>,
    ) -> Result<Pre> {
        let l = self.expr(left, scope)?;
        let r = self.expr(right, scope)?;
        let bound = match op {
            BinaryOp::And | BinaryOp::Or => {
                let l = self.coerce(l, DataType::Boolean)?;
                let r = self.coerce(r, DataType::Boolean)?;
                let nullable = l.nullable || r.nullable;
                binary_node(op, l, r, DataType::Boolean, nullable, span)
            }
            BinaryOp::Eq
            | BinaryOp::NotEq
            | BinaryOp::Lt
            | BinaryOp::LtEq
            | BinaryOp::Gt
            | BinaryOp::GtEq => {
                let (l, r) = self.unify(l, r)?;
                let (l, r) = comparable(l, r, span)?;
                let nullable = l.nullable || r.nullable;
                binary_node(op, l, r, DataType::Boolean, nullable, span)
            }
            BinaryOp::Concat => {
                let (l, r) = self.unify(l, r)?;
                let data_type = known_type(&l)?;
                if known_type(&r)? != data_type
                    || !matches!(data_type, DataType::Text | DataType::Blob)
                {
                    return Err(Error::at(
                        ErrorKind::TypeMismatch,
                        span,
                        "|| needs two TEXT or two BLOB operands",
                    ));
                }
                let nullable = l.nullable || r.nullable;
                binary_node(op, l, r, data_type, nullable, span)
            }
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                let (l, r) = self.unify(l, r)?;
                let (l, r) = numeric_operands(l, r, span)?;
                let data_type = known_type(&l)?;
                let nullable = l.nullable || r.nullable;
                binary_node(op, l, r, data_type, nullable, span)
            }
        };
        Ok(Pre::Done(bound))
    }

    fn is_null(
        &mut self,
        operand: &Expr,
        negated: bool,
        span: Span,
        scope: Scope<'_>,
    ) -> Result<BoundExpr> {
        let pre = self.expr(operand, scope)?;
        let inner = match self.settle(pre) {
            Pre::Null { span } => BoundExpr {
                kind: BoundExprKind::Literal(Value::Null),
                ty: SqlType::Null,
                nullable: true,
                span,
            },
            Pre::Param { index, span } => return Err(uninferable(index, span)),
            other => self.default_pre(other)?,
        };
        Ok(typed(
            BoundExprKind::IsNull {
                operand: Box::new(inner),
                negated,
            },
            DataType::Boolean,
            false,
            span,
        ))
    }

    /// Converts a `Pre` to a given type. The context has fixed that type.
    pub(crate) fn coerce(&mut self, pre: Pre, target: DataType) -> Result<BoundExpr> {
        match self.settle(pre) {
            Pre::Done(expr) => widen_to(expr, target),
            Pre::Int { value, span } => int_literal(value, target, span),
            Pre::Float { value, span } => float_literal(value, target, span),
            Pre::Null { span } => Ok(typed(
                BoundExprKind::Literal(Value::Null),
                target,
                true,
                span,
            )),
            Pre::Param { index, span } => {
                self.register_param(index, target, span)?;
                Ok(typed(BoundExprKind::Parameter(index), target, true, span))
            }
        }
    }

    /// Converts a `Pre` that has no context. Integers default to Int64 (UInt64 when needed),
    /// decimals to DOUBLE. A bare NULL or parameter is an error.
    pub(crate) fn default_pre(&mut self, pre: Pre) -> Result<BoundExpr> {
        match self.settle(pre) {
            Pre::Done(expr) => Ok(expr),
            Pre::Int { value, span } => {
                let data_type = default_int(value, span)?;
                int_literal(value, data_type, span)
            }
            Pre::Float { value, span } => float_literal(value, DataType::Float64, span),
            Pre::Null { span } => Err(Error::at(
                ErrorKind::Semantic,
                span,
                "NULL has no type here; compare or assign it to a typed value",
            )),
            Pre::Param { index, span } => Err(uninferable(index, span)),
        }
    }

    /// Types both operands of a binary operator, letting an untyped side take the other's type.
    pub(crate) fn unify(&mut self, left: Pre, right: Pre) -> Result<(BoundExpr, BoundExpr)> {
        let left = self.settle(left);
        let right = self.settle(right);
        match (left, right) {
            (Pre::Done(l), Pre::Done(r)) => Ok((l, r)),
            (Pre::Done(l), other) => {
                let target = known_type(&l)?;
                let r = self.coerce(other, target)?;
                Ok((l, r))
            }
            (other, Pre::Done(r)) => {
                let target = known_type(&r)?;
                let l = self.coerce(other, target)?;
                Ok((l, r))
            }
            (l, r) => {
                let target = shared_default(&l, &r)?;
                let l = self.coerce(l, target)?;
                let r = self.coerce(r, target)?;
                Ok((l, r))
            }
        }
    }
}

/// The type two untyped operands take when neither has a context.
fn shared_default(l: &Pre, r: &Pre) -> Result<DataType> {
    match (l, r) {
        (Pre::Int { value: a, .. }, Pre::Int { value: b, .. }) => {
            Ok(if (*a).max(*b) > i128::from(i64::MAX) {
                DataType::UInt64
            } else {
                DataType::Int64
            })
        }
        (Pre::Int { .. } | Pre::Float { .. }, Pre::Int { .. } | Pre::Float { .. }) => {
            Ok(DataType::Float64)
        }
        (Pre::Int { value, span }, Pre::Null { .. } | Pre::Param { .. })
        | (Pre::Null { .. } | Pre::Param { .. }, Pre::Int { value, span }) => {
            default_int(*value, *span)
        }
        (Pre::Float { .. }, Pre::Null { .. } | Pre::Param { .. })
        | (Pre::Null { .. } | Pre::Param { .. }, Pre::Float { .. }) => Ok(DataType::Float64),
        _ => Err(untyped_error(l, r)),
    }
}

fn untyped_error(l: &Pre, r: &Pre) -> Error {
    for pre in [l, r] {
        if let Pre::Param { index, span } = pre {
            return uninferable(*index, *span);
        }
    }
    Error::at(
        ErrorKind::Semantic,
        l.span(),
        "NULL has no type here; compare or assign it to a typed value",
    )
}

fn column_ref(
    scope: Scope<'_>,
    qualifier: Option<&Ident>,
    column: &Ident,
    span: Span,
) -> Result<BoundExpr> {
    if !scope.tables.is_empty() {
        return joined_column_ref(scope.tables, qualifier, column, span);
    }
    let table = scope.table.ok_or_else(|| {
        Error::at(
            ErrorKind::UnknownColumn,
            column.span,
            "column references are not allowed here",
        )
    })?;
    if let Some(qualifier) = qualifier
        && *qualifier.name != *table.name
    {
        return Err(Error::at(
            ErrorKind::UnknownTable,
            qualifier.span,
            format!("no table `{}` in the FROM clause", qualifier.name),
        ));
    }
    let position = table.column_position(&column.name).ok_or_else(|| {
        Error::at(
            ErrorKind::UnknownColumn,
            column.span,
            format!("column `{}` does not exist", column.name),
        )
    })?;
    let definition = &table.columns[position];
    Ok(BoundExpr {
        kind: BoundExprKind::Column(position),
        ty: SqlType::Known(definition.data_type),
        nullable: definition.nullable,
        span,
    })
}

/// A column of a join: `table.column` names one table by its alias or name; a bare `column`
/// must belong to exactly one table.
fn joined_column_ref(
    tables: &[ScopeTable<'_>],
    qualifier: Option<&Ident>,
    column: &Ident,
    span: Span,
) -> Result<BoundExpr> {
    let mut found: Option<(&ScopeTable<'_>, usize)> = None;
    if let Some(qualifier) = qualifier {
        let entry = tables
            .iter()
            .find(|entry| entry.name == qualifier.name)
            .ok_or_else(|| {
                Error::at(
                    ErrorKind::UnknownTable,
                    qualifier.span,
                    format!("no table `{}` in the FROM clause", qualifier.name),
                )
            })?;
        let position = entry.table.column_position(&column.name).ok_or_else(|| {
            Error::at(
                ErrorKind::UnknownColumn,
                column.span,
                format!(
                    "column `{}` does not exist in `{}`",
                    column.name, entry.name
                ),
            )
        })?;
        found = Some((entry, position));
    } else {
        for entry in tables {
            if let Some(position) = entry.table.column_position(&column.name) {
                if found.is_some() {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        column.span,
                        format!(
                            "column `{}` is ambiguous; qualify it with its table",
                            column.name
                        ),
                    ));
                }
                found = Some((entry, position));
            }
        }
    }
    let (entry, position) = found.ok_or_else(|| {
        Error::at(
            ErrorKind::UnknownColumn,
            column.span,
            format!("column `{}` does not exist", column.name),
        )
    })?;
    let definition = &entry.table.columns[position];
    Ok(BoundExpr {
        kind: BoundExprKind::Column(entry.offset + position),
        ty: SqlType::Known(definition.data_type),
        nullable: definition.nullable || entry.padded,
        span,
    })
}

fn binary_node(
    op: BinaryOp,
    left: BoundExpr,
    right: BoundExpr,
    data_type: DataType,
    nullable: bool,
    span: Span,
) -> BoundExpr {
    typed(
        BoundExprKind::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        },
        data_type,
        nullable,
        span,
    )
}

/// Comparison: integers of any width compare by value, floats of any width compare after widening
/// to DOUBLE, and other types must match exactly.
fn comparable(l: BoundExpr, r: BoundExpr, span: Span) -> Result<(BoundExpr, BoundExpr)> {
    let (a, b) = (known_type(&l)?, known_type(&r)?);
    if is_integer(a) && is_integer(b) {
        return Ok((l, r));
    }
    if is_float(a) && is_float(b) {
        return widen_pair(l, r, span);
    }
    if a == b {
        return Ok((l, r));
    }
    Err(Error::at(
        ErrorKind::TypeMismatch,
        span,
        format!("cannot compare {} with {}", type_name(a), type_name(b)),
    ))
}

/// Arithmetic: both operands numeric, with a common type that is lossless for both.
fn numeric_operands(l: BoundExpr, r: BoundExpr, span: Span) -> Result<(BoundExpr, BoundExpr)> {
    let (a, b) = (known_type(&l)?, known_type(&r)?);
    if !(is_numeric(a) && is_numeric(b)) {
        return Err(Error::at(
            ErrorKind::TypeMismatch,
            span,
            format!(
                "arithmetic needs numeric operands, found {} and {}",
                type_name(a),
                type_name(b)
            ),
        ));
    }
    widen_pair(l, r, span)
}

fn widen_pair(l: BoundExpr, r: BoundExpr, span: Span) -> Result<(BoundExpr, BoundExpr)> {
    let (a, b) = (known_type(&l)?, known_type(&r)?);
    let target = common_type(a, b).ok_or_else(|| {
        Error::at(
            ErrorKind::TypeMismatch,
            span,
            format!(
                "cannot combine {} with {} without an explicit conversion",
                type_name(a),
                type_name(b)
            ),
        )
    })?;
    Ok((widen_to(l, target)?, widen_to(r, target)?))
}
