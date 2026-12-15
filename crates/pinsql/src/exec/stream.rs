// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{mem::size_of, ops::ControlFlow};

use pincore::relational::Value;

use crate::binder::Catalog;
use crate::exec::{eval, run, store::Store};
use crate::plan::PlanNode;
use crate::{Error, ErrorKind, PreparedStatement, Result, ResultColumn};

pub(super) fn visit<S: Store + Catalog>(
    store: &mut S,
    statement: &mut PreparedStatement,
    params: &[Value],
    max_row_bytes: usize,
    consume: &mut impl FnMut(&[ResultColumn], &[Value]) -> ControlFlow<()>,
) -> Result<u64> {
    statement.validated_plan(store)?;
    statement.check_parameters(params)?;
    let statement = &*statement;
    visit_plan(
        store,
        &statement.plan().root,
        params,
        max_row_bytes,
        &mut |row| Ok(consume(statement.result_columns(), row)),
    )
}

/// Runs a SELECT plan (`Project`, optionally under `Limit`) one row at a time. Filter,
/// projection, OFFSET and LIMIT are fused into the scan, so the scan stops at the last row
/// LIMIT needs. `consume` sees each projected row and may stop early or fail.
pub(super) fn visit_plan<S: Store + ?Sized>(
    store: &mut S,
    root: &PlanNode,
    params: &[Value],
    max_row_bytes: usize,
    consume: &mut impl FnMut(&[Value]) -> Result<ControlFlow<()>>,
) -> Result<u64> {
    let (project, count, offset) = match root {
        PlanNode::Limit {
            input,
            count,
            offset,
        } => (input.as_ref(), count.as_ref(), offset.as_ref()),
        project => (project, None, None),
    };
    let mut skip = offset
        .map(|expr| run::row_count(expr, params))
        .transpose()?
        .unwrap_or(0);
    let take = count
        .map(|expr| run::row_count(expr, params))
        .transpose()?
        .unwrap_or(u64::MAX);
    if take == 0 {
        return Ok(0);
    }
    let PlanNode::Project { input, columns } = project else {
        return Err(unsupported());
    };
    let (scan, predicates) = match input.as_ref() {
        PlanNode::Filter { input, predicates } => (input.as_ref(), predicates.as_slice()),
        scan => (scan, &[][..]),
    };
    let PlanNode::Scan { table, access } = scan else {
        return Err(unsupported());
    };
    let mut projected = Vec::new();
    let mut delivered = 0;
    run::visit_scan(store, table, access, params, &mut |row| {
        let value_at = |position| row.value(position);
        for predicate in predicates {
            let value = eval::eval_from(predicate, &value_at, params, max_row_bytes)?;
            if eval::truth(&value, predicate.span)? != Some(true) {
                return Ok(ControlFlow::Continue(()));
            }
        }
        if skip != 0 {
            skip -= 1;
            return Ok(ControlFlow::Continue(()));
        }

        let row_slots = columns
            .len()
            .checked_mul(size_of::<Value>())
            .ok_or_else(limit)?;
        let mut remaining = max_row_bytes.checked_sub(row_slots).ok_or_else(limit)?;
        projected.clear();
        projected
            .try_reserve_exact(columns.len())
            .map_err(|_| limit())?;
        for column in columns {
            let value = eval::eval_from(&column.expr, &value_at, params, remaining)?;
            remaining -= eval::payload_size(value.as_ref());
            projected.push(value);
        }
        delivered += 1;
        let stop = consume(&projected)?.is_break() || delivered == take;
        Ok(if stop {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        })
    })?;
    Ok(delivered)
}

fn limit() -> Error {
    Error::new(
        ErrorKind::LimitExceeded,
        "projected row exceeds query row memory limit",
    )
}

fn unsupported() -> Error {
    Error::new(
        ErrorKind::Unsupported,
        "plan cannot be executed as a row visit",
    )
}
