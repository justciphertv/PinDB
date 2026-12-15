// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row writes: `INSERT`, `UPDATE` and `DELETE`. Each function runs inside the caller's write
//! transaction. The caller makes the statement atomic (a savepoint or a whole autocommit
//! transaction), so a failure here leaves no partial effects.

use pincore::relational::{RelationalWrite, Value};

use crate::binder::{BoundAssignment, BoundExpr, BoundTableRef};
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
    for exprs in rows {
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

/// Deletes the target rows by primary key. Returns the number of rows removed.
pub(crate) fn delete(
    tx: &mut RelationalWrite<'_>,
    table: &BoundTableRef,
    targets: Vec<Vec<Value>>,
) -> Result<u64> {
    let mut count = 0_u64;
    for row in targets {
        let key = primary_key(table, &row);
        let mut handle = tx.open_table(&table.schema, &table.name)?;
        if handle.delete(&refs(&key))? {
            count += 1;
        }
    }
    Ok(count)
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
