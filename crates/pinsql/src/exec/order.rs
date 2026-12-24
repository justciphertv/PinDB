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

use pincore::relational::{Value, ValueRef};

use crate::binder::BoundOrder;

/// The order of two values of one sort key. Neither is NULL.
pub(crate) fn compare_values(a: &Value, b: &Value) -> Ordering {
    compare_refs(a.as_ref(), b.as_ref())
}

/// [`compare_values`] on borrowed values, so a scanned row's key can be compared before the row
/// is copied.
pub(crate) fn compare_refs(a: ValueRef<'_>, b: ValueRef<'_>) -> Ordering {
    if let (ValueRef::Int64(x), ValueRef::Int64(y)) = (a, b) {
        return x.cmp(&y);
    }
    if let (Some(x), Some(y)) = (integer(a), integer(b)) {
        return x.cmp(&y);
    }
    match (a, b) {
        (ValueRef::Boolean(x), ValueRef::Boolean(y)) => x.cmp(&y),
        (ValueRef::Float32(x), ValueRef::Float32(y)) => float_order(f64::from(x), f64::from(y)),
        (ValueRef::Float64(x), ValueRef::Float64(y)) => float_order(x, y),
        (ValueRef::Text(x), ValueRef::Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (ValueRef::Blob(x), ValueRef::Blob(y)) => x.cmp(y),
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

/// The order of two rows' key values under `keys`.
pub(crate) fn compare_keys(a: &[Value], b: &[Value], keys: &[BoundOrder]) -> Ordering {
    for ((x, y), key) in a.iter().zip(b).zip(keys) {
        let order = compare_key(x.as_ref(), y.as_ref(), key);
        if order.is_ne() {
            return order;
        }
    }
    Ordering::Equal
}

/// The order of two values of one sort key, NULLs and direction included.
pub(crate) fn compare_key(x: ValueRef<'_>, y: ValueRef<'_>, key: &BoundOrder) -> Ordering {
    match (matches!(x, ValueRef::Null), matches!(y, ValueRef::Null)) {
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
            let order = compare_refs(x, y);
            if key.descending {
                order.reverse()
            } else {
                order
            }
        }
    }
}
