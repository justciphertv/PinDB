// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! CHECK constraint expressions.
//!
//! A [`CheckExpr`] is a typed expression over one row, stored in the table descriptor and
//! evaluated by every writer, so the typed API and PinSQL enforce the same rule. Its semantics
//! match PinSQL's evaluator (`docs/SQL_SEMANTICS.md`): checked integer arithmetic, IEEE floats,
//! three-valued logic and NULL propagation. A row satisfies a constraint unless the expression
//! is FALSE; NULL passes, as in the SQL standard.
//!
//! Expressions are type-checked when built and when decoded, so evaluation never meets an
//! operand of the wrong type. Depth is bounded by [`MAX_CHECK_DEPTH`].

use std::cmp::Ordering;

use super::types::decode_value;
use super::{DataType, Error, Result, TableDefinition, Value, ValueRef};

/// Maximum nesting depth of a stored expression.
pub const MAX_CHECK_DEPTH: usize = 64;

/// A binary operator of a CHECK expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum CheckOp {
    Or = 1,
    And,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Concat,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl CheckOp {
    fn from_tag(tag: u8) -> Result<Self> {
        Ok(match tag {
            1 => Self::Or,
            2 => Self::And,
            3 => Self::Eq,
            4 => Self::NotEq,
            5 => Self::Lt,
            6 => Self::LtEq,
            7 => Self::Gt,
            8 => Self::GtEq,
            9 => Self::Concat,
            10 => Self::Add,
            11 => Self::Sub,
            12 => Self::Mul,
            13 => Self::Div,
            14 => Self::Rem,
            _ => return Err(Error::Corrupt("check operator")),
        })
    }

    fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Eq | Self::NotEq | Self::Lt | Self::LtEq | Self::Gt | Self::GtEq
        )
    }

    fn is_arithmetic(self) -> bool {
        matches!(
            self,
            Self::Add | Self::Sub | Self::Mul | Self::Div | Self::Rem
        )
    }
}

/// A typed expression over the columns of one row.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CheckExpr {
    /// A constant, or a NULL.
    Literal(Value),
    /// A column of the row, by position.
    Column(usize),
    Not(Box<CheckExpr>),
    /// Checked negation of a signed integer or a float.
    Negate(Box<CheckExpr>),
    /// Lossless widening: a signed integer to a wider signed integer, or `Float32` to `Float64`.
    Widen(DataType, Box<CheckExpr>),
    /// `IS NULL`, or `IS NOT NULL` when `negated`.
    IsNull(bool, Box<CheckExpr>),
    Binary(CheckOp, Box<CheckExpr>, Box<CheckExpr>),
}

/// A named CHECK constraint of a table.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub(crate) name: String,
    pub(crate) expr: CheckExpr,
}

impl Check {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn expr(&self) -> &CheckExpr {
        &self.expr
    }
}

impl CheckExpr {
    /// Type-checks the expression against a table definition and returns its type (`None` for
    /// an untyped NULL). A constraint must be BOOLEAN or NULL.
    pub(crate) fn validate(&self, definition: &TableDefinition) -> Result<()> {
        match self.type_of(definition, 1)? {
            None | Some(DataType::Boolean) => Ok(()),
            Some(_) => Err(Error::InvalidDefinition("CHECK expression must be BOOLEAN")),
        }
    }

    fn type_of(&self, definition: &TableDefinition, depth: usize) -> Result<Option<DataType>> {
        const INVALID: Error = Error::InvalidDefinition("ill-typed CHECK expression");
        if depth > MAX_CHECK_DEPTH {
            return Err(Error::LimitExceeded);
        }
        let next = depth + 1;
        Ok(match self {
            Self::Literal(value) => value.as_ref().data_type(),
            Self::Column(position) => Some(
                definition
                    .columns()
                    .get(*position)
                    .ok_or(Error::ColumnOutOfRange)?
                    .data_type(),
            ),
            Self::Not(operand) => match operand.type_of(definition, next)? {
                None | Some(DataType::Boolean) => Some(DataType::Boolean),
                _ => return Err(INVALID),
            },
            Self::Negate(operand) => match operand.type_of(definition, next)? {
                Some(t) if is_signed(t) || is_float(t) => Some(t),
                None => None,
                _ => return Err(INVALID),
            },
            Self::Widen(target, operand) => match operand.type_of(definition, next)? {
                Some(from) if widens(from, *target) => Some(*target),
                None => Some(*target),
                _ => return Err(INVALID),
            },
            Self::IsNull(_, operand) => {
                operand.type_of(definition, next)?;
                Some(DataType::Boolean)
            }
            Self::Binary(op, left, right) => {
                let l = left.type_of(definition, next)?;
                let r = right.type_of(definition, next)?;
                match op {
                    CheckOp::And | CheckOp::Or => {
                        for side in [l, r] {
                            if !matches!(side, None | Some(DataType::Boolean)) {
                                return Err(INVALID);
                            }
                        }
                        Some(DataType::Boolean)
                    }
                    op if op.is_comparison() => {
                        if let (Some(a), Some(b)) = (l, r)
                            && a != b
                            && !(is_integer(a) && is_integer(b))
                        {
                            return Err(INVALID);
                        }
                        Some(DataType::Boolean)
                    }
                    CheckOp::Concat => match shared(l, r)? {
                        t @ (DataType::Text | DataType::Blob) => Some(t),
                        _ => return Err(INVALID),
                    },
                    _ => match shared(l, r)? {
                        t if is_integer(t) || is_float(t) => Some(t),
                        _ => return Err(INVALID),
                    },
                }
            }
        })
    }

    /// Evaluates the expression. `column` returns a column of the row by position.
    pub(crate) fn eval<'a>(
        &self,
        column: &impl Fn(usize) -> Result<ValueRef<'a>>,
    ) -> Result<Val<'a>> {
        Ok(match self {
            Self::Literal(value) => Val::Owned(value.clone()),
            Self::Column(position) => Val::Borrowed(column(*position)?),
            Self::Not(operand) => {
                let value = operand.eval(column)?;
                from_truth(truth(value.get())?.map(|b| !b))
            }
            Self::Negate(operand) => {
                let value = operand.eval(column)?;
                Val::Owned(match value.get() {
                    ValueRef::Null => Value::Null,
                    ValueRef::Float32(v) => Value::Float32(-v),
                    ValueRef::Float64(v) => Value::Float64(-v),
                    other => {
                        let target = other.data_type().ok_or(TYPE)?;
                        let negated = integer(other)?
                            .checked_neg()
                            .ok_or(Error::IntegerOverflow)?;
                        integer_value(negated, target)?
                    }
                })
            }
            Self::Widen(target, operand) => {
                let value = operand.eval(column)?;
                Val::Owned(match (value.get(), *target) {
                    (ValueRef::Null, _) => Value::Null,
                    (ValueRef::Float32(v), DataType::Float64) => Value::Float64(f64::from(v)),
                    (other, target) if is_integer(target) => {
                        integer_value(integer(other)?, target)?
                    }
                    _ => return Err(TYPE),
                })
            }
            Self::IsNull(negated, operand) => {
                let value = operand.eval(column)?;
                Val::Owned(Value::Boolean(
                    matches!(value.get(), ValueRef::Null) != *negated,
                ))
            }
            Self::Binary(op, left, right) => {
                // Both operands are evaluated before the operator applies, as in PinSQL.
                let l = left.eval(column)?;
                let r = right.eval(column)?;
                binary(*op, l.get(), r.get())?
            }
        })
    }

    pub(crate) fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        match self {
            Self::Literal(value) => {
                out.push(1);
                match value.as_ref().data_type() {
                    None => out.push(0),
                    Some(kind) => {
                        out.push(kind as u8);
                        let value = value.as_ref();
                        let len = u16::try_from(value.encoded_len())
                            .map_err(|_| Error::CatalogTooLarge)?;
                        out.extend(len.to_le_bytes());
                        let offset = out.len();
                        out.resize(offset + usize::from(len), 0);
                        value.encode(&mut out[offset..]);
                    }
                }
            }
            Self::Column(position) => {
                out.push(2);
                out.push(u8::try_from(*position).map_err(|_| Error::ColumnOutOfRange)?);
            }
            Self::Not(operand) => {
                out.push(3);
                operand.encode(out)?;
            }
            Self::Negate(operand) => {
                out.push(4);
                operand.encode(out)?;
            }
            Self::Widen(target, operand) => {
                out.push(5);
                out.push(*target as u8);
                operand.encode(out)?;
            }
            Self::IsNull(negated, operand) => {
                out.push(6);
                out.push(u8::from(*negated));
                operand.encode(out)?;
            }
            Self::Binary(op, left, right) => {
                out.push(7);
                out.push(*op as u8);
                left.encode(out)?;
                right.encode(out)?;
            }
        }
        Ok(())
    }

    /// Decodes one expression from the front of `input`, advancing it.
    pub(crate) fn decode(input: &mut &[u8], depth: usize) -> Result<Self> {
        const CORRUPT: Error = Error::Corrupt("check expression");
        if depth > MAX_CHECK_DEPTH {
            return Err(CORRUPT);
        }
        let mut take = |n: usize| -> Result<&[u8]> {
            let (head, rest) = input.split_at_checked(n).ok_or(CORRUPT)?;
            *input = rest;
            Ok(head)
        };
        let tag = take(1)?[0];
        let next = depth + 1;
        Ok(match tag {
            1 => match take(1)?[0] {
                0 => Self::Literal(Value::Null),
                kind => {
                    let kind = DataType::from_tag(kind)?;
                    let len = usize::from(u16::from_le_bytes(take(2)?.try_into().unwrap()));
                    Self::Literal(decode_value(kind, take(len)?)?.to_owned())
                }
            },
            2 => Self::Column(usize::from(take(1)?[0])),
            3 => Self::Not(Box::new(Self::decode(input, next)?)),
            4 => Self::Negate(Box::new(Self::decode(input, next)?)),
            5 => {
                let target = DataType::from_tag(take(1)?[0])?;
                Self::Widen(target, Box::new(Self::decode(input, next)?))
            }
            6 => {
                let negated = match take(1)?[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(CORRUPT),
                };
                Self::IsNull(negated, Box::new(Self::decode(input, next)?))
            }
            7 => {
                let op = CheckOp::from_tag(take(1)?[0])?;
                let left = Self::decode(input, next)?;
                let right = Self::decode(input, next)?;
                Self::Binary(op, Box::new(left), Box::new(right))
            }
            _ => return Err(CORRUPT),
        })
    }
}

/// A value produced while evaluating: a column borrowed from the row, or a computed value.
pub(crate) enum Val<'a> {
    Borrowed(ValueRef<'a>),
    Owned(Value),
}

impl Val<'_> {
    pub(crate) fn get(&self) -> ValueRef<'_> {
        match self {
            Self::Borrowed(value) => *value,
            Self::Owned(value) => value.as_ref(),
        }
    }
}

/// Evaluation met an operand that type checking should have excluded.
const TYPE: Error = Error::Corrupt("check expression operand type");

fn shared(l: Option<DataType>, r: Option<DataType>) -> Result<DataType> {
    match (l, r) {
        (Some(a), Some(b)) if a == b => Ok(a),
        (Some(t), None) | (None, Some(t)) => Ok(t),
        _ => Err(Error::InvalidDefinition("ill-typed CHECK expression")),
    }
}

fn is_signed(t: DataType) -> bool {
    matches!(
        t,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64
    )
}

fn is_integer(t: DataType) -> bool {
    is_signed(t) || t == DataType::UInt64
}

fn is_float(t: DataType) -> bool {
    matches!(t, DataType::Float32 | DataType::Float64)
}

fn widens(from: DataType, to: DataType) -> bool {
    let rank = |t| match t {
        DataType::Int8 => 1,
        DataType::Int16 => 2,
        DataType::Int32 => 3,
        DataType::Int64 => 4,
        _ => 0,
    };
    (rank(from) > 0 && rank(from) < rank(to))
        || (from == DataType::Float32 && to == DataType::Float64)
}

fn truth(value: ValueRef<'_>) -> Result<Option<bool>> {
    match value {
        ValueRef::Null => Ok(None),
        ValueRef::Boolean(b) => Ok(Some(b)),
        _ => Err(TYPE),
    }
}

fn from_truth<'a>(truth: Option<bool>) -> Val<'a> {
    Val::Owned(truth.map_or(Value::Null, Value::Boolean))
}

fn integer_opt(value: ValueRef<'_>) -> Option<i128> {
    Some(match value {
        ValueRef::Int8(v) => i128::from(v),
        ValueRef::Int16(v) => i128::from(v),
        ValueRef::Int32(v) => i128::from(v),
        ValueRef::Int64(v) => i128::from(v),
        ValueRef::UInt64(v) => i128::from(v),
        _ => return None,
    })
}

fn integer(value: ValueRef<'_>) -> Result<i128> {
    integer_opt(value).ok_or(TYPE)
}

fn integer_value(number: i128, target: DataType) -> Result<Value> {
    let value = match target {
        DataType::Int8 => i8::try_from(number).ok().map(Value::Int8),
        DataType::Int16 => i16::try_from(number).ok().map(Value::Int16),
        DataType::Int32 => i32::try_from(number).ok().map(Value::Int32),
        DataType::Int64 => i64::try_from(number).ok().map(Value::Int64),
        DataType::UInt64 => u64::try_from(number).ok().map(Value::UInt64),
        _ => return Err(TYPE),
    };
    value.ok_or(Error::IntegerOverflow)
}

/// Ordering of two non-NULL values of one family. `None` only for floats with a NaN.
fn ordering(l: ValueRef<'_>, r: ValueRef<'_>) -> Result<Option<Ordering>> {
    if let (Some(a), Some(b)) = (integer_opt(l), integer_opt(r)) {
        return Ok(Some(a.cmp(&b)));
    }
    Ok(match (l, r) {
        (ValueRef::Boolean(a), ValueRef::Boolean(b)) => Some(a.cmp(&b)),
        (ValueRef::Float32(a), ValueRef::Float32(b)) => a.partial_cmp(&b),
        (ValueRef::Float64(a), ValueRef::Float64(b)) => a.partial_cmp(&b),
        (ValueRef::Text(a), ValueRef::Text(b)) => Some(a.as_bytes().cmp(b.as_bytes())),
        (ValueRef::Blob(a), ValueRef::Blob(b)) => Some(a.cmp(b)),
        _ => return Err(TYPE),
    })
}

/// IEEE semantics: every comparison with NaN is false except `<>`.
fn holds(op: CheckOp, ordering: Option<Ordering>) -> bool {
    match op {
        CheckOp::Eq => ordering == Some(Ordering::Equal),
        CheckOp::NotEq => ordering != Some(Ordering::Equal),
        CheckOp::Lt => ordering == Some(Ordering::Less),
        CheckOp::LtEq => matches!(ordering, Some(Ordering::Less | Ordering::Equal)),
        CheckOp::Gt => ordering == Some(Ordering::Greater),
        CheckOp::GtEq => matches!(ordering, Some(Ordering::Greater | Ordering::Equal)),
        _ => false,
    }
}

fn binary<'a>(op: CheckOp, l: ValueRef<'_>, r: ValueRef<'_>) -> Result<Val<'a>> {
    let null = matches!(l, ValueRef::Null) || matches!(r, ValueRef::Null);
    Ok(match op {
        CheckOp::And => from_truth(match (truth(l)?, truth(r)?) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        }),
        CheckOp::Or => from_truth(match (truth(l)?, truth(r)?) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        }),
        _ if null => Val::Owned(Value::Null),
        op if op.is_comparison() => Val::Owned(Value::Boolean(holds(op, ordering(l, r)?))),
        CheckOp::Concat => Val::Owned(match (l, r) {
            (ValueRef::Text(a), ValueRef::Text(b)) => Value::Text([a, b].concat()),
            (ValueRef::Blob(a), ValueRef::Blob(b)) => Value::Blob([a, b].concat()),
            _ => return Err(TYPE),
        }),
        op => {
            debug_assert!(op.is_arithmetic());
            Val::Owned(arithmetic(op, l, r)?)
        }
    })
}

fn arithmetic(op: CheckOp, l: ValueRef<'_>, r: ValueRef<'_>) -> Result<Value> {
    if let (Some(a), Some(b)) = (integer_opt(l), integer_opt(r)) {
        let target = l.data_type().ok_or(TYPE)?;
        let result = match op {
            CheckOp::Add => a.checked_add(b),
            CheckOp::Sub => a.checked_sub(b),
            CheckOp::Mul => a.checked_mul(b),
            CheckOp::Div | CheckOp::Rem if b == 0 => return Err(Error::DivisionByZero),
            // Truncates toward zero; the remainder takes the sign of the dividend.
            CheckOp::Div => a.checked_div(b),
            CheckOp::Rem => a.checked_rem(b),
            _ => return Err(TYPE),
        };
        return integer_value(result.ok_or(Error::IntegerOverflow)?, target);
    }
    Ok(match (l, r) {
        (ValueRef::Float32(a), ValueRef::Float32(b)) => Value::Float32(match op {
            CheckOp::Add => a + b,
            CheckOp::Sub => a - b,
            CheckOp::Mul => a * b,
            CheckOp::Div => a / b,
            _ => a % b,
        }),
        (ValueRef::Float64(a), ValueRef::Float64(b)) => Value::Float64(match op {
            CheckOp::Add => a + b,
            CheckOp::Sub => a - b,
            CheckOp::Mul => a * b,
            CheckOp::Div => a / b,
            _ => a % b,
        }),
        _ => return Err(TYPE),
    })
}

/// Whether `row` satisfies the expression: anything but FALSE passes.
pub(crate) fn satisfied<'a>(
    expr: &CheckExpr,
    column: &impl Fn(usize) -> Result<ValueRef<'a>>,
) -> Result<bool> {
    Ok(!matches!(
        expr.eval(column)?.get(),
        ValueRef::Boolean(false)
    ))
}
