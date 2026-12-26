// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row writes: `INSERT`, `UPDATE` and `DELETE`. Each function runs inside the caller's write
//! transaction. The caller makes the statement atomic (a savepoint or a whole autocommit
//! transaction), so a failure here leaves no partial effects.

use pincore::relational::{RelationalWrite, Value, ValueRef};

use crate::binder::{BoundAssignment, BoundExpr, BoundExprKind, BoundTableRef, SqlType};
use crate::exec::eval::{eval, value_type};
use crate::exec::store::{primary_key, refs};
use crate::{Error, ErrorKind, Result};

/// Inserts each row of a `VALUES` list. Returns the number of rows inserted.
pub(crate) fn insert(
    tx: &mut RelationalWrite<'_>,
    table: &BoundTableRef,
    rows: &[Vec<BoundExpr>],
    params: &[Value],
) -> Result<u64> {
    let mut count = 0_u64;
    let mut inline = [ValueRef::Null; 8];
    for exprs in rows {
        if let Some(values) = inline.get_mut(..exprs.len())
            && borrow_values(table, exprs, params, values)
        {
            tx.open_table(&table.schema, &table.name)?.insert(values)?;
            count += 1;
            continue;
        }
        let row = exprs
            .iter()
            .map(|expr| eval(expr, &[], params))
            .collect::<Result<Vec<Value>>>()?;
        check_row(table, &row)?;
        let mut handle = tx.open_table(&table.schema, &table.name)?;
        handle.insert(&refs(&row))?;
        count += 1;
    }
    Ok(count)
}

/// Borrow simple VALUES without cloning TEXT/BLOB payloads. Fall back to the
/// evaluator for conversions, computed expressions and all diagnostics, so a
/// later expression error still precedes row validation.
fn borrow_values<'a>(
    table: &BoundTableRef,
    exprs: &'a [BoundExpr],
    params: &'a [Value],
    out: &mut [ValueRef<'a>],
) -> bool {
    if exprs.len() != table.columns.len() {
        return false;
    }
    for ((expr, column), slot) in exprs.iter().zip(table.columns.iter()).zip(out) {
        let value = match &expr.kind {
            BoundExprKind::Literal(value) => value,
            BoundExprKind::Parameter(index) => {
                let Some(value) = params.get(*index as usize) else {
                    return false;
                };
                if expr.ty != SqlType::Known(column.data_type) {
                    return false;
                }
                value
            }
            _ => return false,
        };
        match value_type(value) {
            Some(kind) if kind == column.data_type => {}
            None if column.nullable => {}
            _ => return false,
        }
        *slot = value.as_ref();
    }
    true
}

/// Applies assignments to the target rows, which the caller has already collected. Every
/// assignment reads the old row. A row whose primary key changes is moved: the old key is removed
/// and the new one inserted, which fails with a duplicate-key error if the new key is occupied.
/// Returns the number of target rows.
pub(crate) fn update(
    tx: &mut RelationalWrite<'_>,
    table: &BoundTableRef,
    assignments: &[BoundAssignment],
    targets: Vec<Vec<Value>>,
    params: &[Value],
) -> Result<u64> {
    let mut count = 0_u64;
    for old in targets {
        let mut new = old.clone();
        for assignment in assignments {
            new[assignment.position] = eval(&assignment.value, &old, params)?;
        }
        check_row(table, &new)?;
        let old_key = primary_key(table, &old);
        let mut handle = tx.open_table(&table.schema, &table.name)?;
        handle.update(&refs(&old_key), &refs(&new))?;
        count += 1;
    }
    Ok(count)
}

/// Deletes the target rows by primary key. Returns the number of rows removed. `NO ACTION`
/// foreign keys are checked once every target is gone, so the result does not depend on the
/// order the plan produced the rows in.
pub(crate) fn delete(
    tx: &mut RelationalWrite<'_>,
    table: &BoundTableRef,
    targets: Vec<Vec<Value>>,
) -> Result<u64> {
    let keys = targets
        .iter()
        .map(|row| primary_key(table, row))
        .collect::<Vec<_>>();
    let keys = keys.iter().map(|key| refs(key)).collect::<Vec<_>>();
    let mut handle = tx.open_table(&table.schema, &table.name)?;
    Ok(handle.delete_batch(keys.iter().map(Vec::as_slice))?)
}

/// Defence in depth: the binder types every value and the check before execution refuses most
/// NULLs, but the storage rules are enforced here as well.
fn check_row(table: &BoundTableRef, row: &[Value]) -> Result<()> {
    if row.len() != table.columns.len() {
        return Err(Error::new(
            ErrorKind::Semantic,
            "internal error: row width does not match the table",
        ));
    }
    for (column, value) in table.columns.iter().zip(row) {
        match value_type(value) {
            None if !column.nullable => {
                return Err(Error::new(
                    ErrorKind::Semantic,
                    format!("column `{}` is NOT NULL", column.name),
                ));
            }
            Some(found) if found != column.data_type => {
                return Err(Error::new(
                    ErrorKind::TypeMismatch,
                    format!(
                        "column `{}` expects {:?} but received {:?}",
                        column.name, column.data_type, found
                    ),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}
