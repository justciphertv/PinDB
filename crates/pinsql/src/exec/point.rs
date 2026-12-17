// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::sync::Arc;

use pincore::relational::{Error as StorageError, RelationalRead, Value};

use crate::binder::{BoundExprKind, SqlType};
use crate::exec::{QueryResult, Rows, eval};
use crate::plan::{AccessPath, PlanNode};
use crate::{PreparedStatement, Result};

/// Runs a projection of plain columns using one validated, borrowed point read.
/// Other plan shapes and catalog changes go through the regular executor.
pub(super) fn select(
    snapshot: &RelationalRead,
    statement: &PreparedStatement,
    parameters: &[Value],
) -> Result<Option<QueryResult>> {
    if statement.needs_rebind() {
        return Ok(None);
    }
    let PlanNode::Project { input, columns } = &statement.plan().root else {
        return Ok(None);
    };
    let PlanNode::Scan { table, access } = input.as_ref() else {
        return Ok(None);
    };
    let AccessPath::PointLookup { key } = access.as_ref() else {
        return Ok(None);
    };
    let [key_expr] = key.as_slice() else {
        return Ok(None);
    };
    if columns
        .iter()
        .any(|column| !matches!(column.expr.kind, BoundExprKind::Column(_)))
    {
        return Ok(None);
    }

    statement.check_database(Some(snapshot.database_identity()))?;
    let handle = match snapshot.open_table(&table.schema, &table.name) {
        Ok(handle) => handle,
        Err(StorageError::NotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !table.stamp.shares_descriptor(handle.definition()) {
        return Ok(None);
    }
    statement.check_parameters(parameters)?;
    let converted;
    let key_value = match &key_expr.kind {
        BoundExprKind::Literal(value) => value,
        BoundExprKind::Parameter(index) => {
            let value = &parameters[*index as usize];
            let actual = value.as_ref().data_type();
            if actual.is_none() || actual.map(SqlType::Known) == Some(key_expr.ty) {
                value
            } else {
                converted = eval::eval(key_expr, &[], parameters)?;
                &converted
            }
        }
        _ => return Ok(None),
    };

    let row = if matches!(key_value, Value::Null) {
        None
    } else {
        handle.with_row(&[key_value.as_ref()], |row| {
            columns
                .iter()
                .map(|column| {
                    let BoundExprKind::Column(position) = column.expr.kind else {
                        unreachable!("projection was checked above");
                    };
                    Ok(row.get(position)?.to_owned())
                })
                .collect::<pincore::relational::Result<Vec<_>>>()
        })?
    };
    // The row's own vector becomes the result's value run: no second allocation.
    let rows = row.map_or_else(|| Rows::new(columns.len()), Rows::single);
    Ok(Some(QueryResult::Select {
        columns: Arc::clone(statement.shared_columns()),
        rows,
    }))
}
