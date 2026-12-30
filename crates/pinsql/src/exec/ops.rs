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

use crate::binder::{BoundExprKind, BoundOrder, BoundTableRef};
use crate::exec::context::ExecContext;
use crate::exec::eval;
use crate::exec::filter::Filter;
use crate::exec::run;
use crate::exec::spill::Sorter;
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
    match ctx.profile {
        None => produce_node(store, node, ctx, sink),
        Some(profile) => profile.run(node, sink, |sink| produce_node(store, node, ctx, sink)),
    }
}

fn produce_node<S: Store + ?Sized>(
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
                let mut room = ctx.meter.budget();
                for column in columns {
                    out.push(eval::eval_within(&column.expr, row, ctx.params, &mut room)?);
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
    if keep.is_none() {
        // A full sort: in memory, or in sorted runs on disk past the spill threshold.
        let mut sorter = Sorter::new(|a: &[Value], b: &[Value]| order::compare_keys(a, b, keys));
        let _ = produce(store, input, ctx, &mut |row| {
            ctx.cancel.tick()?;
            let mut values = Vec::with_capacity(keys.len());
            let mut room = ctx.meter.budget();
            for key in keys {
                values.push(eval::eval_within(&key.expr, row, ctx.params, &mut room)?);
            }
            sorter.push(values, row.to_vec(), ctx)?;
            Ok(ControlFlow::Continue(()))
        })?;
        return sorter.finish(ctx, sink);
    }
    let mut held = Held::new(keys, keep);
    match (keep, scan_of(input)) {
        // A top-k over a scan tests each borrowed row against the kept rows before copying it:
        // past the first cut almost every row is dropped there, read but never copied.
        (Some(_), Some((table, access, used, predicates))) => {
            ctx.cancel.check()?;
            let width = table.columns.len();
            let mut buffer: Vec<Value> = Vec::with_capacity(width);
            let filter = Filter::new(predicates, ctx.params, usize::MAX);
            let profiled = scan_stats(ctx, access);
            run::visit_scan(store, table, access, ctx.params, &[], &mut |row| {
                ctx.cancel.tick()?;
                if let Some(stats) = profiled {
                    stats.row_read();
                }
                let value_at = |position| row.value(position);
                if !filter.passes(&value_at)? || !held.admits(&value_at, ctx.params)? {
                    return Ok(ControlFlow::Continue(()));
                }
                buffer.clear();
                fill_row(&row, width, used, &mut buffer)?;
                held.offer(&buffer, ctx)?;
                Ok(ControlFlow::Continue(()))
            })?;
        }
        _ => {
            let _ = produce(store, input, ctx, &mut |row| {
                ctx.cancel.tick()?;
                held.offer(row, ctx)?;
                Ok(ControlFlow::Continue(()))
            })?;
        }
    }
    held.finish(sink, ctx)
}

/// A scan node, with the residual predicates of a filter directly above it.
fn scan_of(
    node: &PlanNode,
) -> Option<(
    &BoundTableRef,
    &AccessPath,
    &[bool],
    &[crate::binder::BoundExpr],
)> {
    match node {
        PlanNode::Scan {
            table,
            access,
            used,
        } => Some((table, access, used, &[])),
        PlanNode::Filter { input, predicates } => match input.as_ref() {
            PlanNode::Scan {
                table,
                access,
                used,
            } => Some((table, access, used, predicates)),
            _ => None,
        },
        _ => None,
    }
}

/// The rows a sort holds, in input order, and with `keep` the bound that later rows must beat.
struct Held<'k> {
    keys: &'k [BoundOrder],
    keep: Option<usize>,
    rows: Vec<Sorted>,
    seq: u64,
    // With a limit, the largest keys kept at the last cut: a later row whose keys are not
    // smaller sorts after every kept row, so it is dropped before it is copied.
    threshold: Option<Vec<Value>>,
    values: Vec<Value>,
}

impl<'k> Held<'k> {
    fn new(keys: &'k [BoundOrder], keep: Option<usize>) -> Self {
        Self {
            keys,
            keep,
            rows: Vec::new(),
            seq: 0,
            threshold: None,
            values: Vec::with_capacity(keys.len()),
        }
    }

    fn order(keys: &[BoundOrder]) -> impl Fn(&Sorted, &Sorted) -> std::cmp::Ordering + '_ {
        move |a, b| order::compare_keys(&a.keys, &b.keys, keys).then(a.seq.cmp(&b.seq))
    }

    /// Whether a row whose columns `column` reads sorts before the threshold, so it may be
    /// kept. Bare column keys are read borrowed; any other key is evaluated.
    fn admits<'row>(
        &self,
        column: &impl Fn(usize) -> Result<Option<ValueRef<'row>>>,
        params: &[Value],
    ) -> Result<bool> {
        let Some(threshold) = &self.threshold else {
            return Ok(true);
        };
        for (key, bound) in self.keys.iter().zip(threshold) {
            let evaluated;
            let value = match key.expr.kind {
                BoundExprKind::Column(position) => column(position)?.ok_or_else(|| {
                    Error::new(
                        ErrorKind::Engine,
                        format!("column {position} is missing from the scanned row"),
                    )
                })?,
                _ => {
                    evaluated = eval::eval_from(&key.expr, column, params, usize::MAX)?;
                    evaluated.as_ref()
                }
            };
            match order::compare_key(value, bound.as_ref(), key) {
                std::cmp::Ordering::Less => return Ok(true),
                std::cmp::Ordering::Greater => return Ok(false),
                std::cmp::Ordering::Equal => {}
            }
        }
        Ok(false)
    }

    /// Evaluates `row`'s keys and holds a copy of it, unless the threshold already rules it out.
    fn offer(&mut self, row: &[Value], ctx: &ExecContext<'_>) -> Result<()> {
        self.values.clear();
        let mut room = ctx.meter.budget();
        for key in self.keys {
            self.values
                .push(eval::eval_within(&key.expr, row, ctx.params, &mut room)?);
        }
        if let Some(threshold) = &self.threshold
            && order::compare_keys(&self.values, threshold, self.keys) != std::cmp::Ordering::Less
        {
            return Ok(());
        }
        let cost = run::row_cost(row.len(), row.iter().map(Value::as_ref))?
            .checked_add(run::row_cost(
                self.values.len(),
                self.values.iter().map(Value::as_ref),
            )?)
            .ok_or_else(super::context::memory_limit)?;
        ctx.meter.charge(cost)?;
        self.rows
            .try_reserve(1)
            .map_err(|_| super::context::memory_limit())?;
        self.rows.push(Sorted {
            keys: std::mem::replace(&mut self.values, Vec::with_capacity(self.keys.len())),
            row: row.to_vec(),
            seq: self.seq,
            cost,
        });
        self.seq += 1;
        if let Some(keep) = self.keep
            && self.rows.len() >= keep.saturating_mul(2).max(64)
        {
            let order = Self::order(self.keys);
            cut(&mut self.rows, keep, &order, ctx);
            self.threshold = self
                .rows
                .iter()
                .max_by(|a, b| order(a, b))
                .map(|last| last.keys.clone());
        }
        Ok(())
    }

    /// Passes the held rows on in sort order.
    fn finish(mut self, sink: &mut Sink<'_>, ctx: &ExecContext<'_>) -> Result<ControlFlow<()>> {
        let order = Self::order(self.keys);
        if let Some(keep) = self.keep {
            cut(&mut self.rows, keep, &order, ctx);
        }
        self.rows.sort_by(&order);
        for entry in &self.rows {
            ctx.cancel.tick()?;
            if sink(&entry.row)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
        Ok(ControlFlow::Continue(()))
    }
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
    // Without predicates every row read is passed on, and the scan's own run counts it.
    let profiled = if predicates.is_empty() {
        None
    } else {
        scan_stats(ctx, access)
    };
    run::visit_scan(store, table, access, ctx.params, &[], &mut |row| {
        ctx.cancel.tick()?;
        if let Some(stats) = profiled {
            stats.row_read();
        }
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

/// Under `EXPLAIN ANALYZE`, the entry of the scan by `access`, with one more scan noted.
pub(super) fn scan_stats<'p>(
    ctx: &ExecContext<'p>,
    access: &AccessPath,
) -> Option<&'p crate::exec::profile::NodeStats> {
    ctx.profile?.scan(access).map(|stats| stats.scan_opened())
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
