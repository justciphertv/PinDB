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
//!   nothing, as `=` does.
//! * **Nested loop** reads the right rows once, charged to the budget, and tests every pair.

use std::collections::HashMap;
use std::ops::ControlFlow;

use pincore::relational::Value;

use crate::ast::JoinKind;
use crate::binder::{BoundExpr, BoundTableRef};
use crate::exec::aggregate::encode;
use crate::exec::context::{ExecContext, memory_limit};
use crate::exec::eval::{self, eval};
use crate::exec::filter::Filter;
use crate::exec::ops::{self, Sink, produce};
use crate::exec::run;
use crate::exec::store::Store;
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
    };
    match strategy {
        JoinStrategy::IndexNestedLoop => {
            let (table, access, used, filter) = right_scan(right)?;
            let probe = Probe {
                table,
                access,
                filter,
                used,
            };
            if let Some(snapshot) = store.shared_read() {
                let (mut outer, mut inner) = (snapshot, snapshot);
                let mut combined = Vec::new();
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
            let built = ops::collect(store, right, ctx)?;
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

/// The keys of one row, encoded. `false` when a key is NULL or NaN, which matches nothing.
fn hash_key(
    keys: &[BoundExpr],
    row: &[Value],
    ctx: &ExecContext<'_>,
    out: &mut Vec<u8>,
) -> Result<bool> {
    out.clear();
    for expr in keys {
        let value = eval(expr, row, ctx.params)?;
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
}

impl Pairs<'_> {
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
        for right in candidates {
            ctx.cancel.tick()?;
            combined.clear();
            combined.extend_from_slice(left);
            combined.extend_from_slice(right);
            if !self.passes(combined, ctx)? {
                continue;
            }
            matched = true;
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
        let mut matched = false;
        let mut stopped = false;
        let width = self.table.columns.len();
        let filter = Filter::new(self.filter, ctx.params, usize::MAX);
        run::visit_scan(
            store,
            self.table,
            self.access,
            ctx.params,
            left,
            &mut |row| {
                ctx.cancel.tick()?;
                let value_at = |position| row.value(position);
                if !filter.passes(&value_at)? {
                    return Ok(ControlFlow::Continue(()));
                }
                combined.clear();
                combined.extend_from_slice(left);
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
                matched = true;
                let flow = sink(combined)?;
                stopped = flow.is_break();
                Ok(flow)
            },
        )?;
        if stopped {
            return Ok(ControlFlow::Break(()));
        }
        pairs.pad(left, matched, combined, sink)
    }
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
