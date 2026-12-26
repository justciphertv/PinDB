// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Aggregate calls and the rewrite of grouped expressions.
//!
//! In a select list, `HAVING` or `ORDER BY`, an aggregate call is bound with its argument read
//! from the input row and recorded in the binder's aggregate list; the call itself becomes a
//! placeholder ([`BoundExprKind::Aggregate`]). Once the whole statement is bound,
//! [`group_space`] rewrites each grouped expression to read the aggregation's output row: a
//! subexpression equal to a `GROUP BY` expression becomes that group column, a placeholder
//! becomes its aggregate's column, and any other column reference is an error, because it has no
//! single value per group.

use pincore::relational::{DataType, Value};

use super::Binder;
use super::expr::{Scope, is_integer, is_numeric, known_type, type_name, typed};
use super::types::{AggregateFunction, BoundAggregate, BoundExpr, BoundExprKind};
use crate::ast::{Expr, Ident};
use crate::{Error, ErrorKind, Result, Span};

impl Binder<'_> {
    /// Binds `name(args)`. Only the aggregates exist; any other name is unsupported.
    pub(crate) fn function(
        &mut self,
        name: &Ident,
        args: &[Expr],
        star: bool,
        distinct: bool,
        span: Span,
        scope: Scope<'_>,
    ) -> Result<BoundExpr> {
        let function = match name.name.as_str() {
            "count" => AggregateFunction::Count,
            "sum" => AggregateFunction::Sum,
            "avg" => AggregateFunction::Avg,
            "min" => AggregateFunction::Min,
            "max" => AggregateFunction::Max,
            other => {
                return Err(Error::at(
                    ErrorKind::Unsupported,
                    name.span,
                    format!("function `{other}` is not supported yet"),
                ));
            }
        };
        let label = name.name.to_ascii_uppercase();
        if star && function != AggregateFunction::Count {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                format!("{label}(*) is not valid; only COUNT takes *"),
            ));
        }
        if !star && args.len() != 1 {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                format!("{label} takes exactly one argument"),
            ));
        }
        // Aggregates are not allowed here at all, or this call is inside another aggregate's
        // argument: either way the list is absent while the argument is bound.
        let Some(mut found) = self.aggregates.take() else {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                format!("aggregate function {label} is not allowed here"),
            ));
        };
        let arg = if star {
            None
        } else {
            let bound = self
                .expr(&args[0], scope)
                .and_then(|pre| self.default_pre(pre));
            match bound {
                Ok(arg) => Some(arg),
                Err(error) => {
                    self.aggregates = Some(found);
                    return Err(error);
                }
            }
        };
        let ty = match result_type(function, arg.as_ref(), &label, span) {
            Ok(ty) => ty,
            Err(error) => {
                self.aggregates = Some(found);
                return Err(error);
            }
        };
        let aggregate = BoundAggregate {
            function,
            arg,
            distinct,
            ty,
            span,
        };
        let nullable = aggregate.nullable();
        // The same call written twice is computed once.
        let index = match found
            .iter()
            .position(|seen| same_aggregate(seen, &aggregate))
        {
            Some(index) => index,
            None => {
                found.push(aggregate);
                found.len() - 1
            }
        };
        self.aggregates = Some(found);
        Ok(typed(BoundExprKind::Aggregate(index), ty, nullable, span))
    }
}

/// The result type of an aggregate over `arg`.
fn result_type(
    function: AggregateFunction,
    arg: Option<&BoundExpr>,
    label: &str,
    span: Span,
) -> Result<DataType> {
    let arg_type = match arg {
        None => return Ok(DataType::Int64),
        Some(arg) => known_type(arg)?,
    };
    let numeric = || {
        if is_numeric(arg_type) {
            Ok(())
        } else {
            Err(Error::at(
                ErrorKind::TypeMismatch,
                span,
                format!(
                    "{label} needs a numeric argument, found {}",
                    type_name(arg_type)
                ),
            ))
        }
    };
    Ok(match function {
        AggregateFunction::Count => DataType::Int64,
        AggregateFunction::Sum => {
            numeric()?;
            match arg_type {
                DataType::UInt64 => DataType::UInt64,
                data_type if is_integer(data_type) => DataType::Int64,
                _ => DataType::Float64,
            }
        }
        AggregateFunction::Avg => {
            numeric()?;
            DataType::Float64
        }
        AggregateFunction::Min | AggregateFunction::Max => arg_type,
    })
}

fn same_aggregate(a: &BoundAggregate, b: &BoundAggregate) -> bool {
    a.function == b.function
        && a.distinct == b.distinct
        && match (&a.arg, &b.arg) {
            (None, None) => true,
            (Some(x), Some(y)) => equivalent(x, y),
            _ => false,
        }
}

/// Whether two literals are the same value. Floats compare by bits, so `0.0` and `-0.0` stay
/// apart (they give different results, such as `1.0 / x`) and NaN matches itself.
fn same_literal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float32(x), Value::Float32(y)) => x.to_bits() == y.to_bits(),
        (Value::Float64(x), Value::Float64(y)) => x.to_bits() == y.to_bits(),
        _ => a == b,
    }
}

/// Whether two bound expressions compute the same value: the same tree, spans aside.
pub(crate) fn equivalent(a: &BoundExpr, b: &BoundExpr) -> bool {
    if a.ty != b.ty {
        return false;
    }
    match (&a.kind, &b.kind) {
        (BoundExprKind::Literal(x), BoundExprKind::Literal(y)) => same_literal(x, y),
        (BoundExprKind::Parameter(x), BoundExprKind::Parameter(y)) => x == y,
        (BoundExprKind::Column(x), BoundExprKind::Column(y)) => x == y,
        (BoundExprKind::Aggregate(x), BoundExprKind::Aggregate(y))
        | (BoundExprKind::OuterColumn(x), BoundExprKind::OuterColumn(y)) => x == y,
        (BoundExprKind::Not(x), BoundExprKind::Not(y))
        | (BoundExprKind::Negate(x), BoundExprKind::Negate(y))
        | (BoundExprKind::Widen(x), BoundExprKind::Widen(y)) => equivalent(x, y),
        (
            BoundExprKind::IsNull {
                operand: x,
                negated: m,
            },
            BoundExprKind::IsNull {
                operand: y,
                negated: n,
            },
        ) => m == n && equivalent(x, y),
        (
            BoundExprKind::Binary {
                op: p,
                left: l1,
                right: r1,
            },
            BoundExprKind::Binary {
                op: q,
                left: l2,
                right: r2,
            },
        ) => p == q && equivalent(l1, l2) && equivalent(r1, r2),
        _ => false,
    }
}

/// Rewrites a grouped expression to read the aggregation's output row, whose first
/// `groups.len()` columns are the group values and the rest the aggregate values.
pub(crate) fn group_space(expr: BoundExpr, groups: &[BoundExpr]) -> Result<BoundExpr> {
    if let Some(position) = groups.iter().position(|group| equivalent(group, &expr)) {
        return Ok(BoundExpr {
            kind: BoundExprKind::Column(position),
            ..expr
        });
    }
    let BoundExpr {
        kind,
        ty,
        nullable,
        span,
    } = expr;
    let rewrite = |inner: Box<BoundExpr>| group_space(*inner, groups).map(Box::new);
    let kind = match kind {
        BoundExprKind::Aggregate(index) => BoundExprKind::Column(groups.len() + index),
        BoundExprKind::Column(_) => {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                "a column outside an aggregate must appear in GROUP BY",
            ));
        }
        kind @ (BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::OuterColumn(_)) => kind,
        BoundExprKind::Not(inner) => BoundExprKind::Not(rewrite(inner)?),
        BoundExprKind::Negate(inner) => BoundExprKind::Negate(rewrite(inner)?),
        BoundExprKind::Widen(inner) => BoundExprKind::Widen(rewrite(inner)?),
        BoundExprKind::IsNull { operand, negated } => BoundExprKind::IsNull {
            operand: rewrite(operand)?,
            negated,
        },
        BoundExprKind::Binary { op, left, right } => BoundExprKind::Binary {
            op,
            left: rewrite(left)?,
            right: rewrite(right)?,
        },
    };
    Ok(BoundExpr {
        kind,
        ty,
        nullable,
        span,
    })
}
