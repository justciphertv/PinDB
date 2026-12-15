// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Evaluator unit tests: every operator against the rules in `docs/SQL_SEMANTICS.md`.

use pincore::relational::{DataType, Value};

use super::eval::{eval, passes};
use crate::ast::BinaryOp;
use crate::binder::{BoundExpr, BoundExprKind, SqlType};
use crate::{ErrorKind, Span};

fn typed(kind: BoundExprKind, ty: DataType) -> BoundExpr {
    BoundExpr {
        kind,
        ty: SqlType::Known(ty),
        nullable: true,
        span: Span::default(),
    }
}

fn lit(value: Value, ty: DataType) -> BoundExpr {
    typed(BoundExprKind::Literal(value), ty)
}

fn null(ty: DataType) -> BoundExpr {
    lit(Value::Null, ty)
}

fn bin(op: BinaryOp, left: BoundExpr, right: BoundExpr, ty: DataType) -> BoundExpr {
    typed(
        BoundExprKind::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        },
        ty,
    )
}

fn run(expr: &BoundExpr) -> crate::Result<Value> {
    eval(expr, &[], &[])
}

fn boolean(value: bool) -> Value {
    Value::Boolean(value)
}

fn i64_lit(value: i64) -> BoundExpr {
    lit(Value::Int64(value), DataType::Int64)
}

fn expect_kind(expr: &BoundExpr, kind: ErrorKind) {
    let error = run(expr).expect_err("expected an error");
    assert_eq!(error.kind(), kind, "{}", error.message());
}

#[test]
fn checked_addition_overflows_at_every_width() {
    let cases: [(BoundExpr, BoundExpr, DataType); 5] = [
        (
            lit(Value::Int8(i8::MAX), DataType::Int8),
            lit(Value::Int8(1), DataType::Int8),
            DataType::Int8,
        ),
        (
            lit(Value::Int16(i16::MAX), DataType::Int16),
            lit(Value::Int16(1), DataType::Int16),
            DataType::Int16,
        ),
        (
            lit(Value::Int32(i32::MAX), DataType::Int32),
            lit(Value::Int32(1), DataType::Int32),
            DataType::Int32,
        ),
        (i64_lit(i64::MAX), i64_lit(1), DataType::Int64),
        (
            lit(Value::UInt64(u64::MAX), DataType::UInt64),
            lit(Value::UInt64(1), DataType::UInt64),
            DataType::UInt64,
        ),
    ];
    for (left, right, ty) in cases {
        let expr = bin(BinaryOp::Add, left, right, ty);
        expect_kind(&expr, ErrorKind::NumericOverflow);
    }
}

#[test]
fn checked_subtraction_and_multiplication_overflow() {
    let below = bin(
        BinaryOp::Sub,
        lit(Value::Int8(i8::MIN), DataType::Int8),
        lit(Value::Int8(1), DataType::Int8),
        DataType::Int8,
    );
    expect_kind(&below, ErrorKind::NumericOverflow);

    let unsigned = bin(
        BinaryOp::Sub,
        lit(Value::UInt64(0), DataType::UInt64),
        lit(Value::UInt64(1), DataType::UInt64),
        DataType::UInt64,
    );
    expect_kind(&unsigned, ErrorKind::NumericOverflow);

    let product = bin(
        BinaryOp::Mul,
        lit(Value::Int32(i32::MAX), DataType::Int32),
        lit(Value::Int32(2), DataType::Int32),
        DataType::Int32,
    );
    expect_kind(&product, ErrorKind::NumericOverflow);

    let product64 = bin(
        BinaryOp::Mul,
        i64_lit(i64::MIN),
        i64_lit(-1),
        DataType::Int64,
    );
    expect_kind(&product64, ErrorKind::NumericOverflow);
}

#[test]
fn in_range_arithmetic_at_the_bounds_succeeds() {
    let max = bin(
        BinaryOp::Add,
        lit(Value::Int8(i8::MAX - 1), DataType::Int8),
        lit(Value::Int8(1), DataType::Int8),
        DataType::Int8,
    );
    assert_eq!(run(&max).unwrap(), Value::Int8(i8::MAX));

    let min = bin(
        BinaryOp::Sub,
        i64_lit(i64::MIN + 1),
        i64_lit(1),
        DataType::Int64,
    );
    assert_eq!(run(&min).unwrap(), Value::Int64(i64::MIN));

    let umax = bin(
        BinaryOp::Add,
        lit(Value::UInt64(u64::MAX - 1), DataType::UInt64),
        lit(Value::UInt64(1), DataType::UInt64),
        DataType::UInt64,
    );
    assert_eq!(run(&umax).unwrap(), Value::UInt64(u64::MAX));
}

#[test]
fn integer_division_truncates_toward_zero_and_remainder_takes_dividend_sign() {
    let div = |a: i64, b: i64| run(&bin(BinaryOp::Div, i64_lit(a), i64_lit(b), DataType::Int64));
    let rem = |a: i64, b: i64| run(&bin(BinaryOp::Rem, i64_lit(a), i64_lit(b), DataType::Int64));

    assert_eq!(div(7, 2).unwrap(), Value::Int64(3));
    assert_eq!(div(-7, 2).unwrap(), Value::Int64(-3));
    assert_eq!(div(7, -2).unwrap(), Value::Int64(-3));
    assert_eq!(div(-7, -2).unwrap(), Value::Int64(3));

    assert_eq!(rem(7, 2).unwrap(), Value::Int64(1));
    assert_eq!(rem(-7, 2).unwrap(), Value::Int64(-1));
    assert_eq!(rem(7, -2).unwrap(), Value::Int64(1));
    assert_eq!(rem(-7, -2).unwrap(), Value::Int64(-1));
}

#[test]
fn integer_division_by_zero_is_an_error_for_div_and_rem() {
    expect_kind(
        &bin(BinaryOp::Div, i64_lit(1), i64_lit(0), DataType::Int64),
        ErrorKind::DivisionByZero,
    );
    expect_kind(
        &bin(BinaryOp::Rem, i64_lit(1), i64_lit(0), DataType::Int64),
        ErrorKind::DivisionByZero,
    );
    expect_kind(
        &bin(
            BinaryOp::Div,
            lit(Value::UInt64(1), DataType::UInt64),
            lit(Value::UInt64(0), DataType::UInt64),
            DataType::UInt64,
        ),
        ErrorKind::DivisionByZero,
    );
}

#[test]
fn minimum_divided_by_minus_one_overflows() {
    expect_kind(
        &bin(
            BinaryOp::Div,
            lit(Value::Int8(i8::MIN), DataType::Int8),
            lit(Value::Int8(-1), DataType::Int8),
            DataType::Int8,
        ),
        ErrorKind::NumericOverflow,
    );
    expect_kind(
        &bin(
            BinaryOp::Div,
            i64_lit(i64::MIN),
            i64_lit(-1),
            DataType::Int64,
        ),
        ErrorKind::NumericOverflow,
    );
}

#[test]
fn float_arithmetic_follows_ieee() {
    let div_zero = bin(
        BinaryOp::Div,
        lit(Value::Float64(1.0), DataType::Float64),
        lit(Value::Float64(0.0), DataType::Float64),
        DataType::Float64,
    );
    assert_eq!(run(&div_zero).unwrap(), Value::Float64(f64::INFINITY));

    let zero_zero = bin(
        BinaryOp::Div,
        lit(Value::Float64(0.0), DataType::Float64),
        lit(Value::Float64(0.0), DataType::Float64),
        DataType::Float64,
    );
    assert!(matches!(run(&zero_zero).unwrap(), Value::Float64(v) if v.is_nan()));

    // Float overflow is IEEE infinity, not an error.
    let overflow = bin(
        BinaryOp::Mul,
        lit(Value::Float32(f32::MAX), DataType::Float32),
        lit(Value::Float32(2.0), DataType::Float32),
        DataType::Float32,
    );
    assert_eq!(run(&overflow).unwrap(), Value::Float32(f32::INFINITY));

    let rem = bin(
        BinaryOp::Rem,
        lit(Value::Float64(-7.5), DataType::Float64),
        lit(Value::Float64(2.0), DataType::Float64),
        DataType::Float64,
    );
    assert_eq!(run(&rem).unwrap(), Value::Float64(-1.5));
}

#[test]
fn negation_is_checked_and_widening_is_lossless() {
    let neg_min = typed(
        BoundExprKind::Negate(Box::new(lit(Value::Int8(i8::MIN), DataType::Int8))),
        DataType::Int8,
    );
    expect_kind(&neg_min, ErrorKind::NumericOverflow);

    let neg_min64 = typed(
        BoundExprKind::Negate(Box::new(i64_lit(i64::MIN))),
        DataType::Int64,
    );
    expect_kind(&neg_min64, ErrorKind::NumericOverflow);

    let neg = typed(BoundExprKind::Negate(Box::new(i64_lit(5))), DataType::Int64);
    assert_eq!(run(&neg).unwrap(), Value::Int64(-5));

    let widened = typed(
        BoundExprKind::Widen(Box::new(lit(Value::Int8(-3), DataType::Int8))),
        DataType::Int64,
    );
    assert_eq!(run(&widened).unwrap(), Value::Int64(-3));

    let real = typed(
        BoundExprKind::Widen(Box::new(lit(Value::Float32(0.5), DataType::Float32))),
        DataType::Float64,
    );
    assert_eq!(run(&real).unwrap(), Value::Float64(0.5));
}

#[test]
fn null_propagates_through_arithmetic_comparison_and_concat() {
    let sum = bin(
        BinaryOp::Add,
        i64_lit(1),
        null(DataType::Int64),
        DataType::Int64,
    );
    assert_eq!(run(&sum).unwrap(), Value::Null);

    let eq = bin(
        BinaryOp::Eq,
        null(DataType::Int64),
        i64_lit(1),
        DataType::Boolean,
    );
    assert_eq!(run(&eq).unwrap(), Value::Null);

    let neq = bin(
        BinaryOp::NotEq,
        null(DataType::Text),
        null(DataType::Text),
        DataType::Boolean,
    );
    assert_eq!(run(&neq).unwrap(), Value::Null);

    let concat = bin(
        BinaryOp::Concat,
        lit(Value::Text("a".into()), DataType::Text),
        null(DataType::Text),
        DataType::Text,
    );
    assert_eq!(run(&concat).unwrap(), Value::Null);
}

#[test]
fn and_or_not_follow_three_valued_logic() {
    let all = [Some(true), Some(false), None];
    let to_expr = |truth: Option<bool>| match truth {
        Some(b) => lit(boolean(b), DataType::Boolean),
        None => null(DataType::Boolean),
    };
    let to_value = |truth: Option<bool>| match truth {
        Some(b) => boolean(b),
        None => Value::Null,
    };

    for l in all {
        for r in all {
            let and = bin(BinaryOp::And, to_expr(l), to_expr(r), DataType::Boolean);
            let expected_and = match (l, r) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            };
            assert_eq!(
                run(&and).unwrap(),
                to_value(expected_and),
                "{l:?} AND {r:?}"
            );

            let or = bin(BinaryOp::Or, to_expr(l), to_expr(r), DataType::Boolean);
            let expected_or = match (l, r) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            };
            assert_eq!(run(&or).unwrap(), to_value(expected_or), "{l:?} OR {r:?}");
        }
        let not = typed(BoundExprKind::Not(Box::new(to_expr(l))), DataType::Boolean);
        assert_eq!(run(&not).unwrap(), to_value(l.map(|b| !b)), "NOT {l:?}");
    }
}

#[test]
fn false_and_null_is_false_and_true_or_null_is_true() {
    let false_and_null = bin(
        BinaryOp::And,
        lit(boolean(false), DataType::Boolean),
        null(DataType::Boolean),
        DataType::Boolean,
    );
    assert_eq!(run(&false_and_null).unwrap(), boolean(false));

    let true_or_null = bin(
        BinaryOp::Or,
        lit(boolean(true), DataType::Boolean),
        null(DataType::Boolean),
        DataType::Boolean,
    );
    assert_eq!(run(&true_or_null).unwrap(), boolean(true));
}

#[test]
fn is_null_and_is_not_null_never_yield_null() {
    let is_null = |value: BoundExpr, negated: bool| {
        typed(
            BoundExprKind::IsNull {
                operand: Box::new(value),
                negated,
            },
            DataType::Boolean,
        )
    };
    assert_eq!(
        run(&is_null(null(DataType::Int64), false)).unwrap(),
        boolean(true)
    );
    assert_eq!(
        run(&is_null(null(DataType::Int64), true)).unwrap(),
        boolean(false)
    );
    assert_eq!(run(&is_null(i64_lit(0), false)).unwrap(), boolean(false));
    assert_eq!(run(&is_null(i64_lit(0), true)).unwrap(), boolean(true));
}

#[test]
fn text_and_blob_concatenate() {
    let text = bin(
        BinaryOp::Concat,
        lit(Value::Text("ab".into()), DataType::Text),
        lit(Value::Text("cé".into()), DataType::Text),
        DataType::Text,
    );
    assert_eq!(run(&text).unwrap(), Value::Text("abcé".into()));

    let blob = bin(
        BinaryOp::Concat,
        lit(Value::Blob(vec![0, 1]), DataType::Blob),
        lit(Value::Blob(vec![2]), DataType::Blob),
        DataType::Blob,
    );
    assert_eq!(run(&blob).unwrap(), Value::Blob(vec![0, 1, 2]));
}

#[test]
fn text_compares_by_bytes_and_blob_by_prefix_order() {
    let cmp = |op, l: &str, r: &str| {
        run(&bin(
            op,
            lit(Value::Text(l.into()), DataType::Text),
            lit(Value::Text(r.into()), DataType::Text),
            DataType::Boolean,
        ))
        .unwrap()
    };
    assert_eq!(cmp(BinaryOp::Lt, "B", "a"), boolean(true));
    assert_eq!(cmp(BinaryOp::Lt, "a", "ab"), boolean(true));
    assert_eq!(cmp(BinaryOp::Eq, "a", "A"), boolean(false));
    assert_eq!(cmp(BinaryOp::Gt, "é", "z"), boolean(true));

    let blob = bin(
        BinaryOp::Lt,
        lit(Value::Blob(vec![1]), DataType::Blob),
        lit(Value::Blob(vec![1, 0]), DataType::Blob),
        DataType::Boolean,
    );
    assert_eq!(run(&blob).unwrap(), boolean(true));
}

#[test]
fn integers_of_different_widths_compare_by_value() {
    let cmp = |op, l: Value, lt: DataType, r: Value, rt: DataType| {
        run(&bin(op, lit(l, lt), lit(r, rt), DataType::Boolean)).unwrap()
    };
    assert_eq!(
        cmp(
            BinaryOp::Lt,
            Value::Int8(5),
            DataType::Int8,
            Value::Int64(6),
            DataType::Int64
        ),
        boolean(true)
    );
    assert_eq!(
        cmp(
            BinaryOp::Eq,
            Value::Int32(-1),
            DataType::Int32,
            Value::Int64(-1),
            DataType::Int64
        ),
        boolean(true)
    );
    // A UINT64 above i64::MAX is greater than any signed value.
    assert_eq!(
        cmp(
            BinaryOp::Gt,
            Value::UInt64(u64::MAX),
            DataType::UInt64,
            Value::Int64(i64::MAX),
            DataType::Int64
        ),
        boolean(true)
    );
    assert_eq!(
        cmp(
            BinaryOp::GtEq,
            Value::UInt64(0),
            DataType::UInt64,
            Value::Int16(-1),
            DataType::Int16
        ),
        boolean(true)
    );
}

#[test]
fn nan_compares_false_except_not_equal() {
    let nan = || lit(Value::Float64(f64::NAN), DataType::Float64);
    let one = || lit(Value::Float64(1.0), DataType::Float64);
    let cmp = |op, l: BoundExpr, r: BoundExpr| run(&bin(op, l, r, DataType::Boolean)).unwrap();

    assert_eq!(cmp(BinaryOp::Eq, nan(), nan()), boolean(false));
    assert_eq!(cmp(BinaryOp::NotEq, nan(), nan()), boolean(true));
    assert_eq!(cmp(BinaryOp::Lt, nan(), one()), boolean(false));
    assert_eq!(cmp(BinaryOp::GtEq, nan(), one()), boolean(false));
    assert_eq!(cmp(BinaryOp::LtEq, one(), one()), boolean(true));
}

#[test]
fn comparing_different_families_is_a_type_error() {
    expect_kind(
        &bin(
            BinaryOp::Eq,
            lit(Value::Text("1".into()), DataType::Text),
            i64_lit(1),
            DataType::Boolean,
        ),
        ErrorKind::TypeMismatch,
    );
}

#[test]
fn passes_keeps_only_true() {
    let row = [Value::Null];
    let column_null = typed(BoundExprKind::Column(0), DataType::Boolean);
    assert!(!passes(&column_null, &row, &[]).unwrap());
    assert!(passes(&lit(boolean(true), DataType::Boolean), &[], &[]).unwrap());
    assert!(!passes(&lit(boolean(false), DataType::Boolean), &[], &[]).unwrap());
}

#[test]
fn parameters_are_converted_to_their_slot_type() {
    let slot = typed(BoundExprKind::Parameter(0), DataType::Int64);
    let value = eval(&slot, &[], &[Value::Int32(7)]).unwrap();
    assert_eq!(value, Value::Int64(7));

    let unsigned_slot = typed(BoundExprKind::Parameter(0), DataType::UInt64);
    let error = eval(&unsigned_slot, &[], &[Value::Int64(-1)]).expect_err("does not fit");
    assert_eq!(error.kind(), ErrorKind::NumericOverflow);

    let null_slot = typed(BoundExprKind::Parameter(0), DataType::Int64);
    assert_eq!(eval(&null_slot, &[], &[Value::Null]).unwrap(), Value::Null);
}

#[test]
fn column_reads_the_input_row() {
    let row = [Value::Int64(4), Value::Text("x".into())];
    let second = typed(BoundExprKind::Column(1), DataType::Text);
    assert_eq!(eval(&second, &row, &[]).unwrap(), Value::Text("x".into()));
}
