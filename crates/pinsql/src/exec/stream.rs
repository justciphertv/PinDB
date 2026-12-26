// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{mem::size_of, ops::ControlFlow};

use pincore::relational::{Value, ValueRef};

use crate::binder::{BoundExprKind, Catalog};
use crate::exec::context::{CancelCheck, CancelToken, ExecContext};
use crate::exec::filter::Filter;
use crate::exec::{eval, ops, run, store::Store, store::Tuple};
use crate::plan::PlanNode;
use crate::{Error, ErrorKind, Limits, PreparedStatement, Result, ResultColumn};

/// Visits a prepared SELECT with borrowed values. A value borrows the scanned row or, for a
/// computed expression, a scratch buffer; either way it lives only for the callback.
/// Projected rows up to this many columns are assembled without a heap allocation.
const INLINE_COLUMNS: usize = 16;

pub(super) fn visit<S: Store + Catalog>(
    store: &mut S,
    statement: &mut PreparedStatement,
    params: &[Value],
    max_row_bytes: usize,
    limits: &Limits,
    cancel: Option<&CancelToken>,
    consume: &mut impl FnMut(&[ResultColumn], &[ValueRef<'_>]) -> ControlFlow<()>,
) -> Result<u64> {
    statement.validated_plan(store)?;
    statement.check_parameters(params)?;
    let statement = &*statement;
    let root = &statement.plan().root;
    if !fusable(root) {
        return visit_operators(
            store,
            root,
            params,
            max_row_bytes,
            limits,
            cancel,
            &mut |row, _| Ok(consume(statement.result_columns(), row)),
        );
    }
    visit_plan(store, root, params, max_row_bytes, cancel, &mut |row, _| {
        Ok(consume(statement.result_columns(), row))
    })
}

/// Visits a prepared SELECT with owned values: each row is copied into one reused buffer.
pub(super) fn visit_owned<S: Store + Catalog>(
    store: &mut S,
    statement: &mut PreparedStatement,
    params: &[Value],
    max_row_bytes: usize,
    limits: &Limits,
    cancel: Option<&CancelToken>,
    consume: &mut impl FnMut(&[ResultColumn], &[Value]) -> ControlFlow<()>,
) -> Result<u64> {
    let mut owned = Vec::new();
    visit(
        store,
        statement,
        params,
        max_row_bytes,
        limits,
        cancel,
        &mut |columns, row| {
            owned.clear();
            owned.extend(row.iter().copied().map(ValueRef::to_owned));
            consume(columns, &owned)
        },
    )
}

/// Runs a SELECT plan (`Project`, optionally under `Limit`) one row at a time. Filter,
/// projection, OFFSET and LIMIT are fused into the scan, so the scan stops at the last row
/// LIMIT needs. `consume` receives the projected row and the byte cost of its
/// value slots and payloads, excluding the row header.
///
/// A bare column is passed through as a value borrowed from the scanned row, so projection
/// copies no TEXT or BLOB bytes. Other expressions are evaluated into a scratch buffer that is
/// reused for every row.
pub(super) fn visit_plan<S: Store + ?Sized>(
    store: &mut S,
    root: &PlanNode,
    params: &[Value],
    max_row_bytes: usize,
    cancel: Option<&CancelToken>,
    consume: &mut impl FnMut(&[ValueRef<'_>], usize) -> Result<ControlFlow<()>>,
) -> Result<u64> {
    visit_plan_watched(store, root, params, max_row_bytes, cancel, &mut (), consume)
}

/// What the fused pipeline reports as it runs, for `EXPLAIN ANALYZE`. The unit type watches
/// nothing and compiles away.
pub(super) trait Watch {
    /// One row read from the scan.
    fn read(&mut self) {}
    /// One row passed the residual filter.
    fn passed(&mut self) {}
}

impl Watch for () {}

/// Rows the fused pipeline read and kept.
#[derive(Default)]
pub(super) struct Counts {
    pub(super) read: u64,
    pub(super) passed: u64,
}

impl Watch for Counts {
    #[inline]
    fn read(&mut self) {
        self.read += 1;
    }

    #[inline]
    fn passed(&mut self) {
        self.passed += 1;
    }
}

/// [`visit_plan`], reporting to `watch`. Returns the rows delivered.
pub(super) fn visit_plan_watched<S: Store + ?Sized, W: Watch>(
    store: &mut S,
    root: &PlanNode,
    params: &[Value],
    max_row_bytes: usize,
    cancel: Option<&CancelToken>,
    watch: &mut W,
    consume: &mut impl FnMut(&[ValueRef<'_>], usize) -> Result<ControlFlow<()>>,
) -> Result<u64> {
    let cancel = CancelCheck::new(cancel.map(CancelToken::flag));
    cancel.check()?;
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
    let PlanNode::Scan { table, access, .. } = scan else {
        return Err(unsupported());
    };
    let mut computed: Vec<Value> = Vec::new();
    // When every output column is a bare column, rows are projected by position: no expression
    // dispatch per value. The positions are resolved once per statement.
    let mut positions = Tuple::<usize, INLINE_COLUMNS>::filled(columns.len(), || 0);
    let mut bare = true;
    for (slot, column) in positions.as_mut_slice().iter_mut().zip(columns) {
        match column.expr.kind {
            BoundExprKind::Column(position) => *slot = position,
            _ => bare = false,
        }
    }
    let positions = bare.then_some(positions);
    let mut delivered = 0;
    let filter = Filter::new(predicates, params, max_row_bytes);
    run::visit_scan(store, table, access, params, &[], &mut |row| {
        cancel.tick()?;
        watch.read();
        let value_at = |position| row.value(position);
        if !filter.passes(&value_at)? {
            return Ok(ControlFlow::Continue(()));
        }
        watch.passed();
        if skip != 0 {
            skip -= 1;
            return Ok(ControlFlow::Continue(()));
        }

        let row_slots = columns
            .len()
            .checked_mul(size_of::<Value>())
            .ok_or_else(limit)?;
        let mut remaining = max_row_bytes.checked_sub(row_slots).ok_or_else(limit)?;
        // Rows up to INLINE_COLUMNS wide are built on the stack; wider rows use one allocation.
        let mut inline = [ValueRef::Null; INLINE_COLUMNS];
        let mut spilled = Vec::new();
        let projected: &mut [ValueRef<'_>] = if columns.len() <= INLINE_COLUMNS {
            &mut inline[..columns.len()]
        } else {
            spilled
                .try_reserve_exact(columns.len())
                .map_err(|_| limit())?;
            spilled.resize(columns.len(), ValueRef::Null);
            &mut spilled
        };
        if let Some(positions) = &positions {
            let positions = positions.as_slice();
            for ((slot, &position), column) in projected.iter_mut().zip(positions).zip(columns) {
                let value = row.value(position)?.ok_or_else(unsupported)?;
                let size = eval::payload_size(value);
                if size > remaining {
                    return Err(eval::memory_limit(column.expr.span));
                }
                remaining -= size;
                *slot = value;
            }
            delivered += 1;
            let stop =
                consume(projected, max_row_bytes - remaining)?.is_break() || delivered == take;
            return Ok(if stop {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            });
        }
        // Columns are read and expressions evaluated left to right, so the first failing
        // column reports the error. Computed values go to `computed` and stand as NULL in
        // `projected` until every column has been evaluated.
        computed.clear();
        for (slot, column) in projected.iter_mut().zip(columns) {
            // Each check bounds the payload by `remaining`, so the subtractions cannot wrap.
            let value = match eval::column_ref(&column.expr, &value_at, remaining)? {
                Some(value) => {
                    remaining -= eval::payload_size(value);
                    value
                }
                None => {
                    let value = eval::eval_from(&column.expr, &value_at, params, remaining)?;
                    remaining -= eval::payload_size(value.as_ref());
                    computed.push(value);
                    ValueRef::Null
                }
            };
            *slot = value;
        }
        let mut owned = computed.iter();
        for (slot, column) in projected.iter_mut().zip(columns) {
            if !matches!(column.expr.kind, BoundExprKind::Column(_)) {
                *slot = owned.next().ok_or_else(unsupported)?.as_ref();
            }
        }
        delivered += 1;
        let stop = consume(projected, max_row_bytes - remaining)?.is_break() || delivered == take;
        Ok(if stop {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        })
    })?;
    Ok(delivered)
}

#[cfg(test)]
thread_local! {
    /// Tests set this to run every SELECT through the operator tree, so both executors can be
    /// compared on the same plans.
    pub(super) static FORCE_OPERATORS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether `root` is the shape the fused pipeline runs: a projection over a scan, optionally with
/// a residual filter between them and a limit above.
pub(super) fn fusable(root: &PlanNode) -> bool {
    #[cfg(test)]
    if FORCE_OPERATORS.with(std::cell::Cell::get) {
        return false;
    }
    let project = match root {
        PlanNode::Limit { input, .. } => input.as_ref(),
        project => project,
    };
    let PlanNode::Project { input, .. } = project else {
        return false;
    };
    let scan = match input.as_ref() {
        PlanNode::Filter { input, .. } => input.as_ref(),
        scan => scan,
    };
    matches!(scan, PlanNode::Scan { .. })
}

/// Runs any SELECT plan through the operator tree and hands each output row to `consume` as
/// borrowed values, with its byte cost as [`visit_plan`] reports it. Each row is checked against
/// `max_row_bytes`; operator state is charged against `limits.max_result_bytes`.
pub(super) fn visit_operators<S: Store + ?Sized>(
    store: &mut S,
    root: &PlanNode,
    params: &[Value],
    max_row_bytes: usize,
    limits: &Limits,
    cancel: Option<&CancelToken>,
    consume: &mut impl FnMut(&[ValueRef<'_>], usize) -> Result<ControlFlow<()>>,
) -> Result<u64> {
    let ctx = ExecContext::new(params, limits, cancel);
    let mut delivered = 0;
    let _ = ops::produce(store, root, &ctx, &mut |row| {
        let mut bytes = row
            .len()
            .checked_mul(size_of::<Value>())
            .filter(|&slots| slots <= max_row_bytes)
            .ok_or_else(limit)?;
        for value in row {
            bytes = bytes
                .checked_add(eval::payload_size(value.as_ref()))
                .filter(|&total| total <= max_row_bytes)
                .ok_or_else(limit)?;
        }
        // Borrowed views of the row, on the stack for rows up to `INLINE_VIEW` columns: one
        // allocation per delivered row was a measurable share of a join's cost.
        let mut inline = [ValueRef::Null; INLINE_VIEW];
        let heap: Vec<ValueRef<'_>>;
        let view: &[ValueRef<'_>] = if row.len() <= INLINE_VIEW {
            for (slot, value) in inline.iter_mut().zip(row) {
                *slot = value.as_ref();
            }
            &inline[..row.len()]
        } else {
            heap = row.iter().map(Value::as_ref).collect();
            &heap
        };
        delivered += 1;
        let flow = consume(view, bytes)?;
        Ok(flow)
    })?;
    Ok(delivered)
}

/// Columns of an operator's output row whose views [`visit_operators`] keeps on the stack.
const INLINE_VIEW: usize = 16;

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
