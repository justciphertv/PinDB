// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The order `ORDER BY` sorts by, and the in-memory sort and top-k operators.
//!
//! Values of one key compare as SQL compares them: integers of any width by value, TEXT and BLOB
//! byte-wise, FALSE before TRUE. The order is total so that a sort is deterministic: `-0.0` and
//! `0.0` are equal, and NaN sorts after every other number. NULL sorts before every value unless
//! the key says `NULLS LAST` (the default for `DESC`), as in SQLite. Keys that compare equal keep
//! their input order.

use std::cmp::Ordering;

use pincore::relational::Value;

use crate::binder::BoundOrder;

/// The order of two values of one sort key. Neither is NULL.
pub(crate) fn compare_values(a: &Value, b: &Value) -> Ordering {
    if let (Some(x), Some(y)) = (integer(a), integer(b)) {
        return x.cmp(&y);
    }
    match (a, b) {
        (Value::Boolean(x), Value::Boolean(y)) => x.cmp(y),
        (Value::Float32(x), Value::Float32(y)) => float_order(f64::from(*x), f64::from(*y)),
        (Value::Float64(x), Value::Float64(y)) => float_order(*x, *y),
        (Value::Text(x), Value::Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Value::Blob(x), Value::Blob(y)) => x.cmp(y),
        // The binder gives every key one type; a mixed pair is not reachable.
        _ => Ordering::Equal,
    }
}

fn float_order(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        // partial_cmp is total without NaN, and treats -0.0 and 0.0 as equal.
        (false, false) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
    }
}

fn integer(value: &Value) -> Option<i128> {
    Some(match value {
        Value::Int8(v) => i128::from(*v),
        Value::Int16(v) => i128::from(*v),
        Value::Int32(v) => i128::from(*v),
        Value::Int64(v) => i128::from(*v),
        Value::UInt64(v) => i128::from(*v),
        _ => return None,
    })
}

/// The order of two rows' key values under `keys`.
pub(crate) fn compare_keys(a: &[Value], b: &[Value], keys: &[BoundOrder]) -> Ordering {
    for ((x, y), key) in a.iter().zip(b).zip(keys) {
        let order = match (matches!(x, Value::Null), matches!(y, Value::Null)) {
            (true, true) => Ordering::Equal,
            (true, false) => {
                if key.nulls_first {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            (false, true) => {
                if key.nulls_first {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
            (false, false) => {
                let order = compare_values(x, y);
                if key.descending {
                    order.reverse()
                } else {
                    order
                }
            }
        };
        if order.is_ne() {
            return order;
        }
    }
    Ordering::Equal
}
