// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Argument checking for prepared statements, and the NULL rules that decide which parameter
//! slots accept NULL.

use pincore::relational::{DataType, Value};

use crate::binder::{BoundExprKind, ParameterSlot};
use crate::plan::PlanNode;
use crate::{Error, ErrorKind, Result};

/// Checks `values` against the slots: exact count, then each value in turn.
pub(super) fn check(values: &[Value], slots: &[ParameterSlot], nullable: &[bool]) -> Result<()> {
    if values.len() != slots.len() {
        return Err(Error::new(
            ErrorKind::Parameter,
            format!(
                "statement takes {} parameter value(s), got {}",
                slots.len(),
                values.len()
            ),
        ));
    }
    for ((value, slot), &allows_null) in values.iter().zip(slots).zip(nullable) {
        check_one(value, *slot, allows_null)?;
    }
    Ok(())
}

fn check_one(value: &Value, slot: ParameterSlot, allows_null: bool) -> Result<()> {
    let number = slot.index + 1;
    let Some(actual) = value.as_ref().data_type() else {
        return if allows_null {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::Parameter,
                format!(
                    "parameter {number} is NULL, but its column is NOT NULL or part of the primary key"
                ),
            ))
        };
    };
    if actual == slot.data_type {
        return Ok(());
    }
    if is_integer(actual) && is_integer(slot.data_type) {
        // An integer of another integer type is accepted when it fits the slot exactly.
        return match value.as_ref().cast_integer(slot.data_type) {
            Ok(_) => Ok(()),
            Err(pincore::relational::Error::IntegerOverflow) => Err(Error::new(
                ErrorKind::NumericOverflow,
                format!(
                    "parameter {number} value {} does not fit {}",
                    describe(value),
                    type_name(slot.data_type)
                ),
            )),
            Err(_) => Err(type_error(number, actual, slot.data_type)),
        };
    }
    Err(type_error(number, actual, slot.data_type))
}

fn type_error(number: u32, actual: DataType, expected: DataType) -> Error {
    Error::new(
        ErrorKind::Parameter,
        format!(
            "parameter {number} is {} but the statement expects {}",
            type_name(actual),
            type_name(expected)
        ),
    )
}

fn is_integer(data_type: DataType) -> bool {
    matches!(
        data_type,
        DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
    )
}

fn type_name(data_type: DataType) -> &'static str {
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

/// The text of an integer value, for overflow messages. Only integers reach this.
fn describe(value: &Value) -> String {
    match value {
        Value::Int8(v) => v.to_string(),
        Value::Int16(v) => v.to_string(),
        Value::Int32(v) => v.to_string(),
        Value::Int64(v) => v.to_string(),
        Value::UInt64(v) => v.to_string(),
        _ => String::from("non-integer"),
    }
}

/// For each parameter slot, whether NULL is accepted.
///
/// The binder does not track this, so it is derived from the plan. NULL is refused for a slot
/// when some occurrence of the parameter:
/// * is the whole value written to a `NOT NULL` or primary-key column of an `INSERT` row or an
///   `UPDATE` assignment (SQL_SEMANTICS: such a NULL is an error), or
/// * is a `LIMIT` or `OFFSET` count. A NULL row count has no meaning, and the semantics do not
///   define one.
///
/// Every other occurrence (comparisons, select lists, nullable columns) accepts NULL. A NULL
/// comparison matches no rows, as SQL_SEMANTICS defines. The result has `count` entries, one per
/// slot.
pub(super) fn nullable_parameters(root: &PlanNode, count: usize) -> Vec<bool> {
    let mut nullable = vec![true; count];
    let mut refuse = |expr: &crate::binder::BoundExpr| {
        if let BoundExprKind::Parameter(index) = expr.kind
            && let Some(slot) = nullable.get_mut(index as usize)
        {
            *slot = false;
        }
    };
    visit_writes(root, &mut refuse);
    nullable
}

fn visit_writes(root: &PlanNode, refuse: &mut impl FnMut(&crate::binder::BoundExpr)) {
    match root {
        PlanNode::Insert { table, rows } => {
            for row in rows {
                for (position, expr) in row.iter().enumerate() {
                    let not_null = table.columns.get(position).is_some_and(|c| !c.nullable);
                    if not_null {
                        refuse(expr);
                    }
                }
            }
        }
        PlanNode::Update {
            table, assignments, ..
        } => {
            for assignment in assignments {
                let not_null = table
                    .columns
                    .get(assignment.position)
                    .is_some_and(|c| !c.nullable);
                if not_null {
                    refuse(&assignment.value);
                }
            }
        }
        PlanNode::Limit { count, offset, .. } => {
            if let Some(expr) = count {
                refuse(expr);
            }
            if let Some(expr) = offset {
                refuse(expr);
            }
        }
        _ => {}
    }
}
