// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The operator tree: one operator per [`PlanNode`], composed as the plan is.
//!
//! Operators are push-based. [`produce`] runs a node and hands each of its output rows to a sink
//! (the parent operator, or the caller collecting the result); the sink answers
//! `ControlFlow::Break` when it needs no more rows, and that stop travels down to the scan so it
//! reads nothing further. Storage only offers visitor scans whose rows borrow the snapshot for one
//! callback, so a pull-based `next()` would have to copy every row the scan reads before its
//! parent could look at it. Pushing lets a filter test the borrowed row first and copy only the
//! rows that survive. See `docs/SQL_EXECUTION.md` and ADR 0022.
//!
//! Every operator shares one [`ExecContext`]: the parameter values, the statement's
//! [`MemoryMeter`](super::context::MemoryMeter) and the cancellation check, which each scan
//! ticks once per row it reads.
//!
//! The fused pipeline in `stream` remains the executor for a plain scan, filter, projection and
//! limit: it is the same operator chain specialized so that a projected row borrows the scanned
//! row instead of copying it. Plans with any other node run here.

use std::ops::ControlFlow;

use pincore::relational::{Value, ValueRef};

use crate::binder::{BoundOrder, BoundTableRef};
use crate::exec::context::ExecContext;
use crate::exec::eval::{self, eval};
use crate::exec::filter::Filter;
use crate::exec::run;
use crate::exec::store::{ScanRow, Store};
use crate::exec::{aggregate, join, order};
use crate::plan::{AccessPath, PlanNode};
use crate::{Error, ErrorKind, Result};

/// Where an operator delivers its rows. A row is valid for the call only.
pub(crate) type Sink<'s> = dyn FnMut(&[Value]) -> Result<ControlFlow<()>> + 's;

/// Runs `node` and passes every row it produces to `sink`, until the sink stops or the rows run
/// out. Returns `Break` when the sink stopped.
pub(crate) fn produce<S: Store + ?Sized>(
    store: &mut S,
    node: &PlanNode,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    match node {
        PlanNode::Scan {
            table,
            access,
            used,
        } => scan(store, table, access, used, &[], ctx, sink),
        PlanNode::Filter { input, predicates } => {
            if let PlanNode::Scan {
                table,
                access,
                used,
            } = input.as_ref()
            {
                // Predicates are tested against the borrowed row; only passing rows are copied.
                return scan(store, table, access, used, predicates, ctx, sink);
            }
            produce(store, input, ctx, &mut |row| {
                for predicate in predicates {
                    if !eval::passes(predicate, row, ctx.params)? {
                        return Ok(ControlFlow::Continue(()));
                    }
                }
                sink(row)
            })
        }
        PlanNode::Project { input, columns } => {
            let mut out: Vec<Value> = Vec::with_capacity(columns.len());
            produce(store, input, ctx, &mut |row| {
                out.clear();
                for column in columns {
                    out.push(eval(&column.expr, row, ctx.params)?);
                }
                sink(&out)
            })
        }
        PlanNode::Sort { input, keys, top } => {
            let keep = match top {
                None => None,
                Some(top) => {
                    let offset = match &top.offset {
                        Some(expr) => run::row_count(expr, ctx.params)?,
                        None => 0,
                    };
                    Some(run::row_count(&top.count, ctx.params)?.saturating_add(offset))
                }
            };
            sort(store, input, keys, keep, ctx, sink)
        }
        PlanNode::Aggregate {
            input,
            group_by,
            aggregates,
            strategy,
        } => aggregate::aggregate(store, input, group_by, aggregates, *strategy, ctx, sink),
        PlanNode::Distinct { input } => aggregate::distinct(store, input, ctx, sink),
        PlanNode::Join {
            kind,
            left,
            right,
            strategy,
            condition,
            right_width,
        } => join::join(
            store,
            *kind,
            left,
            right,
            strategy,
            condition,
            *right_width,
            ctx,
            sink,
        ),
        PlanNode::Limit {
            input,
            count,
            offset,
        } => {
            let mut skip = match offset {
                Some(expr) => run::row_count(expr, ctx.params)?,
                None => 0,
            };
            let take = match count {
                Some(expr) => run::row_count(expr, ctx.params)?,
                None => u64::MAX,
            };
            if take == 0 {
                return Ok(ControlFlow::Break(()));
            }
            let mut delivered = 0u64;
            let flow = produce(store, input, ctx, &mut |row| {
                if skip != 0 {
                    skip -= 1;
                    return Ok(ControlFlow::Continue(()));
                }
                delivered += 1;
                if sink(row)?.is_break() || delivered == take {
                    return Ok(ControlFlow::Break(()));
                }
                Ok(ControlFlow::Continue(()))
            })?;
            Ok(flow)
        }
        _ => Err(Error::new(
            ErrorKind::Semantic,
            "internal error: plan node does not produce rows",
        )),
    }
}

/// One row held by a sort, with its evaluated keys, its input position and what it costs.
struct Sorted {
    keys: Vec<Value>,
    row: Vec<Value>,
    seq: u64,
    cost: usize,
}

/// Sorts the rows of `input` by `keys` and passes them on in order. With `keep`, only the first
/// `keep` rows of the order are needed: the buffer is cut back to them whenever it reaches twice
/// that many, so it holds O(keep) rows whatever the input size. Ties keep input order.
fn sort<S: Store + ?Sized>(
    store: &mut S,
    input: &PlanNode,
    keys: &[BoundOrder],
    keep: Option<u64>,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let keep = keep.map(|keep| usize::try_from(keep).unwrap_or(usize::MAX));
    if keep == Some(0) {
        return Ok(ControlFlow::Continue(()));
    }
    let order = |a: &Sorted, b: &Sorted| {
        order::compare_keys(&a.keys, &b.keys, keys).then(a.seq.cmp(&b.seq))
    };
    let mut held: Vec<Sorted> = Vec::new();
    let mut seq = 0u64;
    // With a limit, the largest keys kept at the last cut: a later row whose keys are not
    // smaller sorts after every kept row, so it is dropped before it is copied.
    let mut threshold: Option<Vec<Value>> = None;
    let mut values = Vec::with_capacity(keys.len());
    let _ = produce(store, input, ctx, &mut |row| {
        ctx.cancel.tick()?;
        values.clear();
        for key in keys {
            values.push(eval(&key.expr, row, ctx.params)?);
        }
        if let Some(threshold) = &threshold
            && order::compare_keys(&values, threshold, keys) != std::cmp::Ordering::Less
        {
            return Ok(ControlFlow::Continue(()));
        }
        let cost = run::row_cost(row.len(), row.iter().map(Value::as_ref))?
            .checked_add(run::row_cost(
                values.len(),
                values.iter().map(Value::as_ref),
            )?)
            .ok_or_else(super::context::memory_limit)?;
        ctx.meter.charge(cost)?;
        held.try_reserve(1)
            .map_err(|_| super::context::memory_limit())?;
        held.push(Sorted {
            keys: std::mem::replace(&mut values, Vec::with_capacity(keys.len())),
            row: row.to_vec(),
            seq,
            cost,
        });
        seq += 1;
        if let Some(keep) = keep
            && held.len() >= keep.saturating_mul(2).max(64)
        {
            cut(&mut held, keep, &order, ctx);
            threshold = held
                .iter()
                .max_by(|a, b| order(a, b))
                .map(|last| last.keys.clone());
        }
        Ok(ControlFlow::Continue(()))
    })?;
    if let Some(keep) = keep {
        cut(&mut held, keep, &order, ctx);
    }
    held.sort_by(order);
    for entry in &held {
        ctx.cancel.tick()?;
        if sink(&entry.row)?.is_break() {
            return Ok(ControlFlow::Break(()));
        }
    }
    Ok(ControlFlow::Continue(()))
}

/// Keeps the `keep` first rows of `held` in sort order and releases the rest.
fn cut(
    held: &mut Vec<Sorted>,
    keep: usize,
    order: &impl Fn(&Sorted, &Sorted) -> std::cmp::Ordering,
    ctx: &ExecContext<'_>,
) {
    if held.len() <= keep {
        return;
    }
    held.select_nth_unstable_by(keep, order);
    for dropped in held.drain(keep..) {
        ctx.meter.release(dropped.cost);
    }
}

/// Runs `node` and keeps every row it produces, charging each against the statement's meter as
/// [`run::row_cost`] prices it. This is the row source of UPDATE and DELETE, which hold every target row
/// before writing any.
pub(crate) fn collect<S: Store + ?Sized>(
    store: &mut S,
    node: &PlanNode,
    ctx: &ExecContext<'_>,
) -> Result<Vec<Vec<Value>>> {
    let mut rows: Vec<Vec<Value>> = Vec::new();
    let _ = produce(store, node, ctx, &mut |row| {
        ctx.meter
            .charge(run::row_cost(row.len(), row.iter().map(Value::as_ref))?)?;
        rows.try_reserve(1)
            .map_err(|_| super::context::memory_limit())?;
        rows.push(row.to_vec());
        Ok(ControlFlow::Continue(()))
    })?;
    Ok(rows)
}

/// A scan with its residual predicates. Each row read ticks the cancellation check; a row that
/// passes every predicate is copied into one reused buffer, one value per table column, and
/// passed on.
fn scan<S: Store + ?Sized>(
    store: &mut S,
    table: &BoundTableRef,
    access: &AccessPath,
    used: &[bool],
    predicates: &[crate::binder::BoundExpr],
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    ctx.cancel.check()?;
    let width = table.columns.len();
    let mut buffer: Vec<Value> = Vec::with_capacity(width);
    let mut stopped = false;
    let filter = Filter::new(predicates, ctx.params, usize::MAX);
    run::visit_scan(store, table, access, ctx.params, &[], &mut |row| {
        ctx.cancel.tick()?;
        let value_at = |position| row.value(position);
        if !filter.passes(&value_at)? {
            return Ok(ControlFlow::Continue(()));
        }
        buffer.clear();
        fill_row(&row, width, used, &mut buffer)?;
        let flow = sink(&buffer)?;
        stopped = flow.is_break();
        Ok(flow)
    })?;
    Ok(if stopped {
        ControlFlow::Break(())
    } else {
        ControlFlow::Continue(())
    })
}

/// Copies a scanned row into `out`, one value per table column. A covering row holds only the
/// index and primary-key columns; the planner marks a scan covering only when nothing above it
/// reads another column, so the others stand as NULL.
fn fill_row(row: &ScanRow<'_>, width: usize, used: &[bool], out: &mut Vec<Value>) -> Result<()> {
    let skipped = |position: usize| !used.is_empty() && !used[position];
    match row {
        ScanRow::Covered { slots, values } => {
            for position in 0..width {
                if skipped(position) {
                    out.push(Value::Null);
                    continue;
                }
                let value = match slots.get(position) {
                    Some(Some(slot)) => values[*slot],
                    _ => ValueRef::Null,
                };
                out.push(value.to_owned());
            }
        }
        row => {
            for position in 0..width {
                if skipped(position) {
                    out.push(Value::Null);
                    continue;
                }
                let value = row.value(position)?.ok_or_else(|| {
                    Error::new(
                        ErrorKind::Engine,
                        format!("column {position} is missing from the scanned row"),
                    )
                })?;
                out.push(value.to_owned());
            }
        }
    }
    Ok(())
}
