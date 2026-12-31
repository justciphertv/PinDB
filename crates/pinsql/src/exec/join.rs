// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Join operators. Each emits, for every left row in left order, the left row followed by each
//! matching right row in the right side's order, or followed by NULLs for a LEFT join row that
//! matched nothing.
//!
//! * **Index nested loop** evaluates the right scan's access path with the left row, and copies
//!   out of each right row only the columns the statement reads above the join. On a read
//!   snapshot the left side streams and each left row is probed at once, through a second shared
//!   handle on the same snapshot. Inside a write transaction a scan holds the transaction for its
//!   whole visit, so the left rows are read first and charged to the statement budget.
//! * **Hash join** reads the right rows into a hash table, charged to the budget, keyed by the
//!   canonical encoding of the right keys, then streams the left side. A NULL or NaN key matches
//!   nothing, as `=` does. Past the statement's spill threshold the right rows go to partition
//!   files by key instead (a Grace hash join): the left rows are partitioned the same way, each
//!   pair of partitions is joined in memory, and a sort on the left row's position puts the
//!   output back in the order above.
//! * **Nested loop** reads the right rows once, charged to the budget, and tests every pair.

use std::cell::Cell;
use std::collections::HashMap;
use std::mem::size_of;
use std::ops::ControlFlow;

use pincore::relational::{RowProbe, Value, ValueRef};

use crate::ast::JoinKind;
use crate::binder::{BoundExpr, BoundTableRef};
use crate::exec::aggregate::encode;
use crate::exec::context::{ExecContext, MemoryMeter, memory_limit};
use crate::exec::eval;
use crate::exec::filter::Filter;
use crate::exec::ops::{self, Sink, produce};
use crate::exec::profile::NodeStats;
use crate::exec::run;
use crate::exec::spill::{self, Partitions, Sorter, SpillFile};
use crate::exec::store::{ScanRow, Store, Tuple};
use crate::plan::{AccessPath, JoinStrategy, PlanNode};
use crate::{Error, ErrorKind, Result};

/// Runs a [`PlanNode::Join`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn join<S: Store + ?Sized>(
    store: &mut S,
    kind: JoinKind,
    left: &PlanNode,
    right: &PlanNode,
    strategy: &JoinStrategy,
    condition: &[BoundExpr],
    right_width: usize,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let pairs = Pairs {
        kind,
        condition,
        right_width,
        meter: &ctx.meter,
        held: Cell::new(0),
    };
    match strategy {
        JoinStrategy::IndexNestedLoop => {
            let (table, access, used, filter) = right_scan(right)?;
            let probe = Probe {
                table,
                access,
                filter,
                used,
                profiled: ctx.profile.and_then(|profile| profile.scan(access)),
            };
            if let Some(snapshot) = store.shared_read() {
                let (mut outer, mut inner) = (snapshot, snapshot);
                let mut combined = Vec::new();
                if let AccessPath::PointLookup { key } = access {
                    // One handle on the right table for the whole join, and one key buffer,
                    // instead of a table open and a key tuple per left row. The probe handle
                    // remembers the leaves it visited, so a key in one of them skips the walk
                    // from the root.
                    let handle = snapshot.open_table(&table.schema, &table.name)?;
                    let mut rows = handle.probe();
                    let filter = Filter::new(probe.filter, ctx.params, usize::MAX);
                    let mut values = Vec::with_capacity(key.len());
                    return produce(&mut outer, left, ctx, &mut |row| {
                        probe.run_point(
                            &mut rows,
                            key,
                            &mut values,
                            &filter,
                            row,
                            &pairs,
                            &mut combined,
                            ctx,
                            sink,
                        )
                    });
                }
                return produce(&mut outer, left, ctx, &mut |row| {
                    probe.run(&mut inner, row, &pairs, &mut combined, ctx, sink)
                });
            }
            // A write transaction cannot be probed while one of its scans is open.
            let rows = ops::collect(store, left, ctx)?;
            let mut combined = Vec::new();
            for row in &rows {
                if probe
                    .run(store, row, &pairs, &mut combined, ctx, sink)?
                    .is_break()
                {
                    return Ok(ControlFlow::Break(()));
                }
            }
            Ok(ControlFlow::Continue(()))
        }
        JoinStrategy::Hash {
            left_keys,
            right_keys,
        } => {
            let built = match build(store, right, right_keys, ctx)? {
                Built::Memory(rows) => rows,
                Built::Partitioned(partitions) => {
                    return grace(
                        store, left, left_keys, right_keys, partitions, &pairs, ctx, sink,
                    );
                }
            };
            let mut table: HashMap<Vec<u8>, Vec<usize>> = HashMap::new();
            let mut key = Vec::new();
            for (index, row) in built.iter().enumerate() {
                ctx.cancel.tick()?;
                if !hash_key(right_keys, row, ctx, &mut key)? {
                    continue;
                }
                ctx.meter.charge(key.len() + 64)?;
                table.try_reserve(1).map_err(|_| memory_limit())?;
                table.entry(key.clone()).or_default().push(index);
            }
            let mut combined = Vec::new();
            produce(store, left, ctx, &mut |row| {
                ctx.cancel.tick()?;
                let matches = if hash_key(left_keys, row, ctx, &mut key)? {
                    table.get(key.as_slice()).map_or(&[][..], Vec::as_slice)
                } else {
                    &[]
                };
                pairs.emit(
                    row,
                    matches.iter().map(|&index| built[index].as_slice()),
                    &mut combined,
                    ctx,
                    sink,
                )
            })
        }
        JoinStrategy::NestedLoop => {
            let built = ops::collect(store, right, ctx)?;
            let mut combined = Vec::new();
            produce(store, left, ctx, &mut |row| {
                pairs.emit(
                    row,
                    built.iter().map(Vec::as_slice),
                    &mut combined,
                    ctx,
                    sink,
                )
            })
        }
    }
}

/// A hash join's right rows: in memory, or spread over partition files once they pass the
/// statement's spill threshold.
enum Built {
    Memory(Vec<Vec<Value>>),
    Partitioned(Vec<SpillFile>),
}

/// Reads the right side of a hash join. Past the spill threshold the rows read so far and every
/// later row go to [`Partitions`] by key, each with its position in the right side's order; a
/// row whose key is NULL or NaN matches nothing and is dropped.
fn build<S: Store + ?Sized>(
    store: &mut S,
    right: &PlanNode,
    right_keys: &[BoundExpr],
    ctx: &ExecContext<'_>,
) -> Result<Built> {
    let mut rows: Vec<Vec<Value>> = Vec::new();
    let mut held = 0usize;
    let mut partitions: Option<Partitions> = None;
    let mut position = 0u64;
    let mut key = Vec::new();
    let _ = produce(store, right, ctx, &mut |row| {
        let at = position;
        position += 1;
        if let Some(partitions) = &mut partitions {
            if hash_key(right_keys, row, ctx, &mut key)? {
                partitions.write(&key, at, row, ctx)?;
            }
            return Ok(ControlFlow::Continue(()));
        }
        let cost = run::row_cost(row.len(), row.iter().map(Value::as_ref))?;
        let over = held.saturating_add(cost) > ctx.spill_at || !ctx.meter.fits(cost);
        if over && !rows.is_empty() && spill::enabled(ctx) {
            let mut spilled = Partitions::new(ctx, 0)?;
            for (earlier, held_row) in rows.iter().enumerate() {
                if hash_key(right_keys, held_row, ctx, &mut key)? {
                    spilled.write(&key, earlier as u64, held_row, ctx)?;
                }
            }
            rows = Vec::new();
            ctx.meter.release(held);
            held = 0;
            if hash_key(right_keys, row, ctx, &mut key)? {
                spilled.write(&key, at, row, ctx)?;
            }
            partitions = Some(spilled);
            return Ok(ControlFlow::Continue(()));
        }
        ctx.meter.charge(cost)?;
        held += cost;
        rows.try_reserve(1).map_err(|_| memory_limit())?;
        rows.push(row.to_vec());
        Ok(ControlFlow::Continue(()))
    })?;
    Ok(match partitions {
        Some(partitions) => Built::Partitioned(partitions.finish()?),
        None => Built::Memory(rows),
    })
}

/// Partitions deeper than this are joined in memory however large: the rows share a key, or
/// the hash keeps them together.
const MAX_PARTITION_DEPTH: u64 = 3;

/// A hash join whose right side was partitioned: the left rows are partitioned the same way,
/// each pair of partitions is joined in memory, and the joined rows go through a sort on (left
/// row, output of that left row) so they come out in the order the in-memory join gives.
#[allow(clippy::too_many_arguments)]
fn grace<S: Store + ?Sized>(
    store: &mut S,
    left: &PlanNode,
    left_keys: &[BoundExpr],
    right_keys: &[BoundExpr],
    built: Vec<SpillFile>,
    pairs: &Pairs<'_>,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let mut out = Sorter::new(spill::position_order);
    let mut probed = Partitions::new(ctx, 0)?;
    let mut key = Vec::new();
    let mut combined = Vec::new();
    let mut position = 0u64;
    let _ = produce(store, left, ctx, &mut |row| {
        ctx.cancel.tick()?;
        let at = position;
        position += 1;
        if hash_key(left_keys, row, ctx, &mut key)? {
            probed.write(&key, at, row, ctx)?;
            return Ok(ControlFlow::Continue(()));
        }
        // Matches nothing: a LEFT join pads it now.
        emit_in_order(pairs, row, at, &[], &mut combined, &mut out, ctx)?;
        Ok(ControlFlow::Continue(()))
    })?;
    let probed = probed.finish()?;
    for (build_part, probe_part) in built.into_iter().zip(probed) {
        join_partition(
            build_part,
            probe_part,
            left_keys,
            right_keys,
            1,
            pairs,
            &mut combined,
            &mut out,
            ctx,
        )?;
    }
    out.finish(ctx, sink)
}

/// Joins one partition: its right rows in a hash table, then its left rows probed in order.
#[allow(clippy::too_many_arguments)]
fn join_partition<O: Fn(&[Value], &[Value]) -> std::cmp::Ordering>(
    mut build_part: SpillFile,
    mut probe_part: SpillFile,
    left_keys: &[BoundExpr],
    right_keys: &[BoundExpr],
    depth: u64,
    pairs: &Pairs<'_>,
    combined: &mut Vec<Value>,
    out: &mut Sorter<O>,
    ctx: &ExecContext<'_>,
) -> Result<()> {
    let mut rows: Vec<Vec<Value>> = Vec::new();
    let mut table: HashMap<Vec<u8>, Vec<usize>> = HashMap::new();
    let mut held = 0usize;
    let mut key = Vec::new();
    while let Some(record) = build_part.read()? {
        ctx.cancel.tick()?;
        if !hash_key(right_keys, &record.row, ctx, &mut key)? {
            continue;
        }
        let cost = run::row_cost(record.row.len(), record.row.iter().map(Value::as_ref))?
            .saturating_add(key.len() + 64);
        let over = held.saturating_add(cost) > ctx.spill_at || !ctx.meter.fits(cost);
        if over && depth < MAX_PARTITION_DEPTH {
            // Still too large: split this partition again with another hash, both sides. The
            // rows read so far are dropped first, as their bytes are given back.
            drop(rows);
            drop(table);
            ctx.meter.release(held);
            return split_partition(
                build_part, probe_part, left_keys, right_keys, depth, pairs, combined, out, ctx,
            );
        }
        ctx.meter.charge(cost)?;
        held += cost;
        table.try_reserve(1).map_err(|_| memory_limit())?;
        table.entry(key.clone()).or_default().push(rows.len());
        rows.push(record.row);
    }
    while let Some(record) = probe_part.read()? {
        ctx.cancel.tick()?;
        let matches = if hash_key(left_keys, &record.row, ctx, &mut key)? {
            table.get(key.as_slice()).map_or(&[][..], Vec::as_slice)
        } else {
            &[]
        };
        let candidates: Vec<&[Value]> = matches.iter().map(|&i| rows[i].as_slice()).collect();
        emit_in_order(
            pairs,
            &record.row,
            record.seq,
            &candidates,
            combined,
            out,
            ctx,
        )?;
    }
    ctx.meter.release(held);
    Ok(())
}

/// [`join_partition`] for a partition still too large: rewrites its right rows, read again from
/// the start, and its left rows into sub-partitions by a hash with another seed, and joins each
/// pair.
#[allow(clippy::too_many_arguments)]
fn split_partition<O: Fn(&[Value], &[Value]) -> std::cmp::Ordering>(
    mut build_part: SpillFile,
    mut probe_part: SpillFile,
    left_keys: &[BoundExpr],
    right_keys: &[BoundExpr],
    depth: u64,
    pairs: &Pairs<'_>,
    combined: &mut Vec<Value>,
    out: &mut Sorter<O>,
    ctx: &ExecContext<'_>,
) -> Result<()> {
    build_part.rewind_reader()?;
    let mut builds = Partitions::new(ctx, depth)?;
    let mut key = Vec::new();
    while let Some(record) = build_part.read()? {
        ctx.cancel.tick()?;
        if hash_key(right_keys, &record.row, ctx, &mut key)? {
            builds.write(&key, record.seq, &record.row, ctx)?;
        }
    }
    drop(build_part);
    let mut probes = Partitions::new(ctx, depth)?;
    while let Some(record) = probe_part.read()? {
        ctx.cancel.tick()?;
        if hash_key(left_keys, &record.row, ctx, &mut key)? {
            probes.write(&key, record.seq, &record.row, ctx)?;
        }
    }
    drop(probe_part);
    for (build, probe) in builds.finish()?.into_iter().zip(probes.finish()?) {
        join_partition(
            build,
            probe,
            left_keys,
            right_keys,
            depth + 1,
            pairs,
            combined,
            out,
            ctx,
        )?;
    }
    Ok(())
}

/// Emits `left` joined to `candidates` (or padded) into `out`, keyed by the left row's position
/// and the output's position among that left row's outputs.
fn emit_in_order<O: Fn(&[Value], &[Value]) -> std::cmp::Ordering>(
    pairs: &Pairs<'_>,
    left: &[Value],
    at: u64,
    candidates: &[&[Value]],
    combined: &mut Vec<Value>,
    out: &mut Sorter<O>,
    ctx: &ExecContext<'_>,
) -> Result<()> {
    let mut nth = 0u64;
    let _ = pairs.emit(
        left,
        candidates.iter().copied(),
        combined,
        ctx,
        &mut |joined| {
            out.push(
                vec![Value::UInt64(at), Value::UInt64(nth)],
                joined.to_vec(),
                ctx,
            )?;
            nth += 1;
            Ok(ControlFlow::Continue(()))
        },
    )?;
    Ok(())
}

/// The keys of one row, encoded. `false` when a key is NULL or NaN, which matches nothing.
fn hash_key(
    keys: &[BoundExpr],
    row: &[Value],
    ctx: &ExecContext<'_>,
    out: &mut Vec<u8>,
) -> Result<bool> {
    out.clear();
    let mut room = ctx.meter.budget();
    for expr in keys {
        let value = eval::eval_within(expr, row, ctx.params, &mut room)?;
        let unmatchable = match value {
            Value::Null => true,
            Value::Float32(v) => v.is_nan(),
            Value::Float64(v) => v.is_nan(),
            _ => false,
        };
        if unmatchable {
            return Ok(false);
        }
        encode(&value, out);
    }
    Ok(true)
}

/// What every strategy shares: how a left row and its candidate right rows become output.
struct Pairs<'p> {
    kind: JoinKind,
    condition: &'p [BoundExpr],
    right_width: usize,
    meter: &'p MemoryMeter<'p>,
    /// Bytes of the combined row's slots charged to the meter; released when the join ends.
    held: Cell<usize>,
}

impl Drop for Pairs<'_> {
    fn drop(&mut self) {
        self.meter.release(self.held.get());
    }
}

impl Pairs<'_> {
    /// Charges the slots of the combined row buffer, `capacity` values, as it grows. Each join
    /// holds one such row, as wide as all the tables joined so far.
    fn hold(&self, capacity: usize) -> Result<()> {
        let bytes = capacity.saturating_mul(size_of::<Value>());
        let held = self.held.get();
        if bytes > held {
            self.meter.charge(bytes - held)?;
            self.held.set(bytes);
        }
        Ok(())
    }

    /// Emits `left` with each candidate that passes the condition, or padded with NULLs for a
    /// LEFT join when none does.
    fn emit<'r>(
        &self,
        left: &[Value],
        candidates: impl Iterator<Item = &'r [Value]>,
        combined: &mut Vec<Value>,
        ctx: &ExecContext<'_>,
        sink: &mut Sink<'_>,
    ) -> Result<ControlFlow<()>> {
        let mut matched = false;
        // The left values are copied once; each candidate replaces only the right part.
        combined.clear();
        combined.extend_from_slice(left);
        for right in candidates {
            ctx.cancel.tick()?;
            combined.truncate(left.len());
            combined.extend_from_slice(right);
            if !self.passes(combined, ctx)? {
                continue;
            }
            matched = true;
            self.hold(combined.capacity())?;
            if sink(combined)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
        self.pad(left, matched, combined, sink)
    }

    fn passes(&self, combined: &[Value], ctx: &ExecContext<'_>) -> Result<bool> {
        for conjunct in self.condition {
            if !eval::passes(conjunct, combined, ctx.params)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn pad(
        &self,
        left: &[Value],
        matched: bool,
        combined: &mut Vec<Value>,
        sink: &mut Sink<'_>,
    ) -> Result<ControlFlow<()>> {
        if matched || self.kind != JoinKind::Left {
            return Ok(ControlFlow::Continue(()));
        }
        combined.clear();
        combined.extend_from_slice(left);
        combined.extend(std::iter::repeat_n(Value::Null, self.right_width));
        self.hold(combined.capacity())?;
        sink(combined)
    }
}

/// An index nested loop's right side: one scan whose keys read the left row.
struct Probe<'p> {
    table: &'p BoundTableRef,
    access: &'p AccessPath,
    filter: &'p [BoundExpr],
    /// Which right columns to copy; the rest are NULL. Empty: all.
    used: &'p [bool],
    /// Under `EXPLAIN ANALYZE`: the right scan's entry.
    profiled: Option<&'p NodeStats>,
}

impl Probe<'_> {
    fn run<S: Store + ?Sized>(
        &self,
        store: &mut S,
        left: &[Value],
        pairs: &Pairs<'_>,
        combined: &mut Vec<Value>,
        ctx: &ExecContext<'_>,
        sink: &mut Sink<'_>,
    ) -> Result<ControlFlow<()>> {
        ctx.cancel.tick()?;
        if let Some(stats) = self.profiled {
            stats.scan_opened();
        }
        let mut state = Matches::default();
        let filter = Filter::new(self.filter, ctx.params, usize::MAX);
        start_with(combined, left);
        run::visit_scan(
            store,
            self.table,
            self.access,
            ctx.params,
            left,
            &mut |row| self.right_row(&row, left, &filter, pairs, combined, ctx, sink, &mut state),
        )?;
        self.finish(state, left, pairs, combined, sink)
    }

    /// [`Probe::run`] for a primary-key point lookup on a read snapshot, through a probe handle
    /// the join opened once. `values` is the key buffer, reused across left rows.
    #[allow(clippy::too_many_arguments)]
    fn run_point(
        &self,
        rows: &mut RowProbe<'_, '_>,
        key: &[BoundExpr],
        values: &mut Vec<Value>,
        filter: &Filter<'_>,
        left: &[Value],
        pairs: &Pairs<'_>,
        combined: &mut Vec<Value>,
        ctx: &ExecContext<'_>,
        sink: &mut Sink<'_>,
    ) -> Result<ControlFlow<()>> {
        ctx.cancel.tick()?;
        if let Some(stats) = self.profiled {
            stats.scan_opened();
        }
        let mut state = Matches::default();
        values.clear();
        let mut room = ctx.meter.budget();
        for expr in key {
            let value = eval::eval_within(expr, left, ctx.params, &mut room)?;
            // A NULL key matches no row.
            if matches!(value, Value::Null) {
                return self.finish(state, left, pairs, combined, sink);
            }
            values.push(value);
        }
        let refs: Tuple<ValueRef<'_>> = Tuple::from_values(values);
        start_with(combined, left);
        if let Some(step) = rows.with_row(refs.as_slice(), |row| {
            Ok(self.right_row(
                &ScanRow::Borrowed(row),
                left,
                filter,
                pairs,
                combined,
                ctx,
                sink,
                &mut state,
            ))
        })? {
            // One row at most: whether it asked to stop is in `state`.
            let _ = step?;
        }
        self.finish(state, left, pairs, combined, sink)
    }

    /// Emits `left` joined to one right row, if it passes the right filter and the join's
    /// condition. `combined` must start with `left` ([`start_with`]): only the right part is
    /// rewritten, so a left row's values are copied once however many rows it matches.
    #[allow(clippy::too_many_arguments)]
    fn right_row(
        &self,
        row: &ScanRow<'_>,
        left: &[Value],
        filter: &Filter<'_>,
        pairs: &Pairs<'_>,
        combined: &mut Vec<Value>,
        ctx: &ExecContext<'_>,
        sink: &mut Sink<'_>,
        state: &mut Matches,
    ) -> Result<ControlFlow<()>> {
        ctx.cancel.tick()?;
        if let Some(stats) = self.profiled {
            stats.row_read();
        }
        let width = self.table.columns.len();
        let value_at = |position| row.value(position);
        if !filter.passes(&value_at)? {
            return Ok(ControlFlow::Continue(()));
        }
        debug_assert!(combined.len() >= left.len());
        combined.truncate(left.len());
        for position in 0..width {
            if !self.used.is_empty() && !self.used[position] {
                combined.push(Value::Null);
                continue;
            }
            let value = row.value(position)?.ok_or_else(|| {
                Error::new(
                    ErrorKind::Engine,
                    format!("column {position} is missing from the scanned row"),
                )
            })?;
            combined.push(value.to_owned());
        }
        if !pairs.passes(combined, ctx)? {
            return Ok(ControlFlow::Continue(()));
        }
        state.matched = true;
        pairs.hold(combined.capacity())?;
        let flow = sink(combined)?;
        state.stopped = flow.is_break();
        Ok(flow)
    }

    fn finish(
        &self,
        state: Matches,
        left: &[Value],
        pairs: &Pairs<'_>,
        combined: &mut Vec<Value>,
        sink: &mut Sink<'_>,
    ) -> Result<ControlFlow<()>> {
        if state.stopped {
            return Ok(ControlFlow::Break(()));
        }
        pairs.pad(left, state.matched, combined, sink)
    }
}

/// Sets `combined` to `left`, the prefix [`Probe::right_row`] keeps.
fn start_with(combined: &mut Vec<Value>, left: &[Value]) {
    combined.clear();
    combined.extend_from_slice(left);
}

/// Whether a left row has matched a right row yet, and whether the consumer asked to stop.
#[derive(Default)]
struct Matches {
    matched: bool,
    stopped: bool,
}

type RightScan<'p> = (
    &'p BoundTableRef,
    &'p AccessPath,
    &'p [bool],
    &'p [BoundExpr],
);

/// The table, access path, used columns and residual filter of a join's right side.
fn right_scan(node: &PlanNode) -> Result<RightScan<'_>> {
    let (scan, filter) = match node {
        PlanNode::Filter { input, predicates } => (input.as_ref(), predicates.as_slice()),
        scan => (scan, &[][..]),
    };
    match scan {
        PlanNode::Scan {
            table,
            access,
            used,
        } => Ok((table, access, used, filter)),
        _ => Err(Error::new(
            ErrorKind::Semantic,
            "internal error: a join's right side is not a scan",
        )),
    }
}
