// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Aggregation and DISTINCT.
//!
//! Group keys, DISTINCT rows and the values of a `DISTINCT` aggregate are compared through a
//! canonical byte encoding ([`encode`]): NULL equals NULL, integers compare by value, `-0.0`
//! equals `0.0`, every NaN equals every other NaN, and TEXT and BLOB compare byte-wise. A hash
//! table keyed by the encoding finds equal rows; its entries are charged to the statement's
//! meter.
//!
//! Integer `SUM` and `AVG` accumulate exactly in 128 bits; `SUM` fails with `NumericOverflow`
//! when the total does not fit its result type. Float sums use compensated (Neumaier)
//! summation, so the result does not depend much on input order.

use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::ops::ControlFlow;

use pincore::relational::Value;

use crate::binder::{AggregateFunction, BoundAggregate, BoundExpr};
use crate::exec::context::{ExecContext, memory_limit};
use crate::exec::eval::{self, payload_size};
use crate::exec::ops::{Sink, produce};
use crate::exec::order::compare_values;
use crate::exec::run::row_cost;
use crate::exec::store::Store;
use crate::plan::{AggregateStrategy, PlanNode};
use crate::{Error, ErrorKind, Result};

/// What a hash-table entry costs beyond its key bytes and values: the table's own slot, the
/// key's vector header and the group's index.
const ENTRY_OVERHEAD: usize = 64;

/// Appends the canonical encoding of `value` to `out`.
pub(crate) fn encode(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Null => out.push(0),
        Value::Boolean(v) => out.extend([1, u8::from(*v)]),
        Value::Int8(v) => integer(i128::from(*v), out),
        Value::Int16(v) => integer(i128::from(*v), out),
        Value::Int32(v) => integer(i128::from(*v), out),
        Value::Int64(v) => integer(i128::from(*v), out),
        Value::UInt64(v) => integer(i128::from(*v), out),
        Value::Float32(v) => float(f64::from(*v), out),
        Value::Float64(v) => float(*v, out),
        Value::Text(v) => bytes(4, v.as_bytes(), out),
        Value::Blob(v) => bytes(5, v, out),
    }
}

fn integer(value: i128, out: &mut Vec<u8>) {
    out.push(2);
    out.extend(value.to_be_bytes());
}

fn float(value: f64, out: &mut Vec<u8>) {
    out.push(3);
    let canonical = if value.is_nan() {
        f64::NAN
    } else if value == 0.0 {
        0.0
    } else {
        value
    };
    out.extend(canonical.to_bits().to_be_bytes());
}

fn bytes(tag: u8, data: &[u8], out: &mut Vec<u8>) {
    out.push(tag);
    out.extend((data.len() as u64).to_be_bytes());
    out.extend_from_slice(data);
}

fn encode_row(values: &[Value], out: &mut Vec<u8>) {
    out.clear();
    for value in values {
        encode(value, out);
    }
}

/// The running state of one aggregate in one group.
enum Accumulator {
    Count(i64),
    IntSum {
        total: i128,
        count: i64,
    },
    FloatSum {
        sum: f64,
        compensation: f64,
        count: i64,
    },
    Extreme(Option<Value>),
}

struct AggregateState {
    accumulator: Accumulator,
    /// The encodings of the values already counted, for a `DISTINCT` aggregate.
    seen: Option<HashSet<Vec<u8>>>,
}

impl AggregateState {
    fn new(aggregate: &BoundAggregate) -> Self {
        let float_input = aggregate
            .arg
            .as_ref()
            .is_some_and(|arg| matches!(arg.ty, crate::binder::SqlType::Known(t) if is_float(t)));
        let accumulator = match aggregate.function {
            AggregateFunction::Count => Accumulator::Count(0),
            AggregateFunction::Sum | AggregateFunction::Avg if float_input => {
                Accumulator::FloatSum {
                    sum: 0.0,
                    compensation: 0.0,
                    count: 0,
                }
            }
            AggregateFunction::Sum | AggregateFunction::Avg => {
                Accumulator::IntSum { total: 0, count: 0 }
            }
            AggregateFunction::Min | AggregateFunction::Max => Accumulator::Extreme(None),
        };
        Self {
            accumulator,
            seen: aggregate.distinct.then(HashSet::new),
        }
    }

    /// Adds one input row. `value` is the argument's value, or `None` for `COUNT(*)`. Keeps
    /// `charged`, the bytes this state holds against the meter, up to date.
    fn add(
        &mut self,
        aggregate: &BoundAggregate,
        value: Option<Value>,
        scratch: &mut Vec<u8>,
        ctx: &ExecContext<'_>,
        charged: &mut usize,
    ) -> Result<()> {
        let Some(value) = value else {
            if let Accumulator::Count(count) = &mut self.accumulator {
                *count += 1;
            }
            return Ok(());
        };
        if matches!(value, Value::Null) {
            return Ok(());
        }
        if let Some(seen) = &mut self.seen {
            scratch.clear();
            encode(&value, scratch);
            if seen.contains(scratch.as_slice()) {
                return Ok(());
            }
            let entry = scratch.len() + ENTRY_OVERHEAD;
            ctx.meter.charge(entry)?;
            *charged += entry;
            seen.try_reserve(1).map_err(|_| memory_limit())?;
            seen.insert(scratch.clone());
        }
        match &mut self.accumulator {
            Accumulator::Count(count) => *count += 1,
            Accumulator::IntSum { total, count } => {
                let number = integer_of(&value, aggregate)?;
                *total = total
                    .checked_add(number)
                    .ok_or_else(|| overflow(aggregate))?;
                *count += 1;
            }
            Accumulator::FloatSum {
                sum,
                compensation,
                count,
            } => {
                let x = match value {
                    Value::Float32(v) => f64::from(v),
                    Value::Float64(v) => v,
                    _ => return Err(internal(aggregate, "a float aggregate read a non-float")),
                };
                let total = *sum + x;
                if total.is_finite() {
                    *compensation += if sum.abs() >= x.abs() {
                        (*sum - total) + x
                    } else {
                        (x - total) + *sum
                    };
                }
                *sum = total;
                *count += 1;
            }
            Accumulator::Extreme(best) => {
                let replace = match best {
                    None => true,
                    Some(current) => {
                        let order = compare_values(&value, current);
                        if aggregate.function == AggregateFunction::Min {
                            order.is_lt()
                        } else {
                            order.is_gt()
                        }
                    }
                };
                if replace {
                    // The kept value's TEXT or BLOB bytes are held until the group ends.
                    let size = payload_size(value.as_ref());
                    ctx.meter.charge(size)?;
                    *charged += size;
                    if let Some(old) = best.replace(value) {
                        let old = payload_size(old.as_ref());
                        ctx.meter.release(old);
                        *charged -= old;
                    }
                }
            }
        }
        Ok(())
    }

    fn finish(self, aggregate: &BoundAggregate) -> Result<Value> {
        Ok(match self.accumulator {
            Accumulator::Count(count) => Value::Int64(count),
            Accumulator::IntSum { count: 0, .. } | Accumulator::FloatSum { count: 0, .. } => {
                Value::Null
            }
            Accumulator::IntSum { total, count } => match aggregate.function {
                AggregateFunction::Avg => Value::Float64(total as f64 / count as f64),
                _ => match aggregate.ty {
                    pincore::relational::DataType::UInt64 => {
                        Value::UInt64(u64::try_from(total).map_err(|_| overflow(aggregate))?)
                    }
                    _ => Value::Int64(i64::try_from(total).map_err(|_| overflow(aggregate))?),
                },
            },
            Accumulator::FloatSum {
                sum,
                compensation,
                count,
            } => {
                let total = if compensation.is_finite() {
                    sum + compensation
                } else {
                    sum
                };
                match aggregate.function {
                    AggregateFunction::Avg => Value::Float64(total / count as f64),
                    _ => Value::Float64(total),
                }
            }
            Accumulator::Extreme(best) => best.unwrap_or(Value::Null),
        })
    }
}

fn is_float(data_type: pincore::relational::DataType) -> bool {
    matches!(
        data_type,
        pincore::relational::DataType::Float32 | pincore::relational::DataType::Float64
    )
}

fn integer_of(value: &Value, aggregate: &BoundAggregate) -> Result<i128> {
    Ok(match value {
        Value::Int8(v) => i128::from(*v),
        Value::Int16(v) => i128::from(*v),
        Value::Int32(v) => i128::from(*v),
        Value::Int64(v) => i128::from(*v),
        Value::UInt64(v) => i128::from(*v),
        _ => {
            return Err(internal(
                aggregate,
                "an integer aggregate read a non-integer",
            ));
        }
    })
}

fn overflow(aggregate: &BoundAggregate) -> Error {
    Error::at(
        ErrorKind::NumericOverflow,
        aggregate.span,
        "SUM does not fit its result type",
    )
}

fn internal(aggregate: &BoundAggregate, message: &str) -> Error {
    Error::at(
        ErrorKind::Semantic,
        aggregate.span,
        format!("internal error: {message}"),
    )
}

/// One group: its key values and one state per aggregate, with what it holds in the meter.
struct Group {
    keys: Vec<Value>,
    states: Vec<AggregateState>,
    charged: usize,
}

impl Group {
    fn new(keys: Vec<Value>, aggregates: &[BoundAggregate]) -> Self {
        Self {
            keys,
            states: aggregates.iter().map(AggregateState::new).collect(),
            charged: 0,
        }
    }

    fn add(
        &mut self,
        row: &[Value],
        aggregates: &[BoundAggregate],
        scratch: &mut Vec<u8>,
        ctx: &ExecContext<'_>,
    ) -> Result<()> {
        let mut room = ctx.meter.budget();
        for (state, aggregate) in self.states.iter_mut().zip(aggregates) {
            let value = match &aggregate.arg {
                None => None,
                Some(arg) => Some(eval::eval_within(arg, row, ctx.params, &mut room)?),
            };
            state.add(aggregate, value, scratch, ctx, &mut self.charged)?;
        }
        Ok(())
    }

    /// The output row: the key values, then each aggregate's result.
    fn finish(self, aggregates: &[BoundAggregate]) -> Result<Vec<Value>> {
        let mut row = self.keys;
        for (state, aggregate) in self.states.into_iter().zip(aggregates) {
            row.push(state.finish(aggregate)?);
        }
        Ok(row)
    }
}

/// What holding a new group costs: its key, its values and its states.
fn group_cost(keys: &[Value], key_bytes: usize, aggregates: usize) -> Result<usize> {
    row_cost(keys.len(), keys.iter().map(Value::as_ref))?
        .checked_add(key_bytes + ENTRY_OVERHEAD)
        .and_then(|cost| cost.checked_add(aggregates * size_of::<AggregateState>()))
        .ok_or_else(memory_limit)
}

fn group_keys(group_by: &[BoundExpr], row: &[Value], ctx: &ExecContext<'_>) -> Result<Vec<Value>> {
    let mut room = ctx.meter.budget();
    group_by
        .iter()
        .map(|expr| eval::eval_within(expr, row, ctx.params, &mut room))
        .collect()
}

/// Runs a [`PlanNode::Aggregate`].
pub(crate) fn aggregate<S: Store + ?Sized>(
    store: &mut S,
    input: &PlanNode,
    group_by: &[BoundExpr],
    aggregates: &[BoundAggregate],
    strategy: AggregateStrategy,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    match strategy {
        AggregateStrategy::Hash => hashed(store, input, group_by, aggregates, ctx, sink),
        AggregateStrategy::Ordered => ordered(store, input, group_by, aggregates, ctx, sink),
    }
}

fn hashed<S: Store + ?Sized>(
    store: &mut S,
    input: &PlanNode,
    group_by: &[BoundExpr],
    aggregates: &[BoundAggregate],
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let mut index: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut key = Vec::new();
    let mut scratch = Vec::new();
    let _ = produce(store, input, ctx, &mut |row| {
        ctx.cancel.tick()?;
        let keys = group_keys(group_by, row, ctx)?;
        encode_row(&keys, &mut key);
        let slot = match index.get(key.as_slice()) {
            Some(&slot) => slot,
            None => {
                ctx.meter
                    .charge(group_cost(&keys, key.len(), aggregates.len())?)?;
                index.try_reserve(1).map_err(|_| memory_limit())?;
                groups.try_reserve(1).map_err(|_| memory_limit())?;
                index.insert(key.clone(), groups.len());
                groups.push(Group::new(keys, aggregates));
                groups.len() - 1
            }
        };
        groups[slot].add(row, aggregates, &mut scratch, ctx)?;
        Ok(ControlFlow::Continue(()))
    })?;
    drop(index);
    if groups.is_empty() && group_by.is_empty() {
        groups.push(Group::new(Vec::new(), aggregates));
    }
    for group in groups {
        ctx.cancel.tick()?;
        let row = group.finish(aggregates)?;
        if sink(&row)?.is_break() {
            return Ok(ControlFlow::Break(()));
        }
    }
    Ok(ControlFlow::Continue(()))
}

fn ordered<S: Store + ?Sized>(
    store: &mut S,
    input: &PlanNode,
    group_by: &[BoundExpr],
    aggregates: &[BoundAggregate],
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let mut current: Option<(Vec<u8>, Group)> = None;
    let mut key = Vec::new();
    let mut scratch = Vec::new();
    let mut stopped = false;
    let emit = |group: Group, sink: &mut Sink<'_>| -> Result<ControlFlow<()>> {
        ctx.meter.release(group.charged);
        let row = group.finish(aggregates)?;
        sink(&row)
    };
    let _ = produce(store, input, ctx, &mut |row| {
        ctx.cancel.tick()?;
        let keys = group_keys(group_by, row, ctx)?;
        encode_row(&keys, &mut key);
        if current.as_ref().is_none_or(|(held, _)| *held != key) {
            if let Some((_, done)) = current.take()
                && emit(done, sink)?.is_break()
            {
                stopped = true;
                return Ok(ControlFlow::Break(()));
            }
            current = Some((key.clone(), Group::new(keys, aggregates)));
        }
        if let Some((_, group)) = current.as_mut() {
            group.add(row, aggregates, &mut scratch, ctx)?;
        }
        Ok(ControlFlow::Continue(()))
    })?;
    if stopped {
        return Ok(ControlFlow::Break(()));
    }
    let last = match current.take() {
        Some((_, group)) => Some(group),
        None if group_by.is_empty() => Some(Group::new(Vec::new(), aggregates)),
        None => None,
    };
    if let Some(group) = last {
        return emit(group, sink);
    }
    Ok(ControlFlow::Continue(()))
}

/// Runs a [`PlanNode::Distinct`]: passes each row on the first time it is seen.
pub(crate) fn distinct<S: Store + ?Sized>(
    store: &mut S,
    input: &PlanNode,
    ctx: &ExecContext<'_>,
    sink: &mut Sink<'_>,
) -> Result<ControlFlow<()>> {
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    let mut key = Vec::new();
    produce(store, input, ctx, &mut |row| {
        encode_row(row, &mut key);
        if seen.contains(key.as_slice()) {
            return Ok(ControlFlow::Continue(()));
        }
        ctx.meter.charge(key.len() + ENTRY_OVERHEAD)?;
        seen.try_reserve(1).map_err(|_| memory_limit())?;
        seen.insert(key.clone());
        sink(row)
    })
}
