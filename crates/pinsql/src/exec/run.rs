// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Plan interpretation. A `SELECT` runs through the fused row pipeline in `stream` and collects
//! its output. An `UPDATE` or `DELETE` holds every target row before it writes anything (the
//! Halloween rule). Both are charged against [`Limits::max_result_bytes`](crate::Limits).
//! Access paths are evaluated once per call, before the scan.

use std::cmp::Ordering;
use std::mem::size_of;
use std::ops::{Bound, ControlFlow};
use std::sync::Arc;

use pincore::relational::{RelationalWrite, Value, ValueRef};

use crate::binder::{BoundExpr, BoundTableRef};
use crate::exec::dml;
use crate::exec::eval::{eval, passes, payload_size};
use crate::exec::store::{ScanRow, Store, Tuple};
use crate::exec::stream;
use crate::exec::{QueryResult, Rows};
use crate::plan::{AccessPath, IndexBound, KeyBound, PlanNode};
use crate::prepared::ResultColumn;
use crate::{Error, ErrorKind, Limits, Result};

const EMPTY: &[Value] = &[];

/// Runs a `SELECT` plan (a `Project`, optionally under a `Limit`) against a store and collects
/// its rows. The collected rows are charged against `limits.max_result_bytes`; their chunks follow
/// the result-chunk cache bounds of `limits`.
pub(crate) fn select<S: Store + ?Sized>(
    store: &mut S,
    root: &PlanNode,
    columns: &Arc<[ResultColumn]>,
    params: &[Value],
    limits: &Limits,
) -> Result<QueryResult> {
    let budget = limits.max_result_bytes;
    let mut rows = Rows::with_limits(columns.len(), limits);
    let mut remaining = budget;
    stream::visit_plan(store, root, params, budget, &mut |row, bytes| {
        // Projection already accounted for every slot and variable-length value.
        remaining = remaining
            .checked_sub(bytes)
            .and_then(|left| left.checked_sub(size_of::<Vec<Value>>()))
            .ok_or_else(result_limit)?;
        rows.try_push(row.iter().copied().map(ValueRef::to_owned))
            .map_err(|_| result_limit())?;
        Ok(ControlFlow::Continue(()))
    })?;
    Ok(QueryResult::Select {
        columns: Arc::clone(columns),
        rows,
    })
}

/// Deducts one held row from a statement budget: its vector header, one `Value` slot per column
/// and its TEXT and BLOB bytes.
pub(super) fn charge(remaining: &mut usize, row: &[Value]) -> Result<()> {
    charge_values(remaining, row.len(), row.iter().map(Value::as_ref))
}

/// [`charge`] for a row of `columns` values, whatever holds them.
pub(super) fn charge_values<'v>(
    remaining: &mut usize,
    columns: usize,
    mut values: impl Iterator<Item = ValueRef<'v>>,
) -> Result<()> {
    let slots = columns
        .checked_mul(size_of::<Value>())
        .and_then(|bytes| bytes.checked_add(size_of::<Vec<Value>>()))
        .ok_or_else(result_limit)?;
    let cost = values
        .try_fold(slots, |sum, value| sum.checked_add(payload_size(value)))
        .ok_or_else(result_limit)?;
    *remaining = remaining.checked_sub(cost).ok_or_else(result_limit)?;
    Ok(())
}

fn result_limit() -> Error {
    Error::new(
        ErrorKind::LimitExceeded,
        "statement exceeds query result memory limit",
    )
}

/// Runs any non-transaction plan inside a write transaction. The caller decides whether the call
/// is wrapped in a savepoint.
pub(crate) fn write(
    tx: &mut RelationalWrite<'_>,
    root: &PlanNode,
    columns: &Arc<[ResultColumn]>,
    params: &[Value],
    limits: &Limits,
) -> Result<QueryResult> {
    let _scope = pincore::profile::scope(pincore::profile::Phase::SqlEval);
    let budget = limits.max_result_bytes;
    match root {
        PlanNode::CreateTable(create) => {
            if !create.already_exists {
                match tx.create_table_with(
                    &create.schema,
                    &create.name,
                    create.definition.clone(),
                    create.constraints.clone(),
                ) {
                    Err(pincore::relational::Error::AlreadyExists)
                        if !create.constraints.is_empty() =>
                    {
                        return Err(Error::new(
                            ErrorKind::Semantic,
                            format!(
                                "table `{}` or an index named after one of its constraints already exists",
                                create.name
                            ),
                        ));
                    }
                    result => result?,
                }
            }
            Ok(QueryResult::Ddl)
        }
        PlanNode::DropTable(drop) => {
            if drop.existed {
                tx.drop_table(&drop.schema, &drop.name)?;
            }
            Ok(QueryResult::Ddl)
        }
        PlanNode::CreateIndex(create) => {
            let table = &create.table;
            match tx.index_table(&table.schema, &create.name)? {
                Some(_) if create.if_not_exists => {}
                Some(_) => {
                    return Err(Error::new(
                        ErrorKind::Semantic,
                        format!("index `{}` already exists", create.name),
                    ));
                }
                None => {
                    tx.create_index(
                        &table.schema,
                        &table.name,
                        &create.name,
                        create.definition.clone(),
                    )?;
                }
            }
            Ok(QueryResult::Ddl)
        }
        PlanNode::DropIndex(drop) => {
            match tx.index_table(&drop.schema, &drop.name) {
                Ok(Some(_)) => {
                    tx.drop_index(&drop.schema, &drop.name)?;
                }
                Ok(None) | Err(pincore::relational::Error::NotFound) if drop.if_exists => {}
                Ok(None) | Err(pincore::relational::Error::NotFound) => {
                    return Err(Error::new(
                        ErrorKind::UnknownTable,
                        format!("index `{}` does not exist", drop.name),
                    ));
                }
                Err(error) => return Err(error.into()),
            }
            Ok(QueryResult::Ddl)
        }
        PlanNode::Insert { table, rows } => {
            Ok(QueryResult::Affected(dml::insert(tx, table, rows, params)?))
        }
        PlanNode::Update {
            input,
            table,
            assignments,
        } => {
            let mut targets = rows_of(tx, input, params, &mut { budget })?;
            in_key_order(input, table, &mut targets);
            Ok(QueryResult::Affected(dml::update(
                tx,
                table,
                assignments,
                targets,
                params,
            )?))
        }
        PlanNode::Delete { input, table } => {
            let targets = rows_of(tx, input, params, &mut { budget })?;
            Ok(QueryResult::Affected(dml::delete(tx, table, targets)?))
        }
        PlanNode::Project { .. } | PlanNode::Limit { .. } => {
            select(tx, root, columns, params, limits)
        }
        PlanNode::Scan { .. }
        | PlanNode::Filter { .. }
        | PlanNode::Transaction(_)
        | PlanNode::Explain(_) => Err(Error::new(
            ErrorKind::Semantic,
            "internal error: plan root is not a statement",
        )),
    }
}

/// Puts UPDATE targets read through a secondary index back into primary-key order.
///
/// Rows are written one at a time and each write is checked at once (duplicate primary keys,
/// UNIQUE indexes), so whether a statement such as `SET id = id + 1` succeeds can depend on the
/// order rows are written. Writing in primary-key order whatever the access path keeps the
/// planner's choice of index from changing a statement's outcome. Primary-key paths already
/// produce this order, so only index paths are sorted.
fn in_key_order(input: &PlanNode, table: &BoundTableRef, targets: &mut [Vec<Value>]) {
    let mut node = input;
    while let PlanNode::Filter { input, .. } = node {
        node = input;
    }
    if !matches!(node, PlanNode::Scan { access, .. } if matches!(**access, AccessPath::Index { .. }))
    {
        return;
    }
    targets.sort_by(|a, b| {
        table
            .primary_key
            .iter()
            .map(|&position| key_cmp(&a[position], &b[position]))
            .find(|ordering| ordering.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// The order of two primary-key values of one column, which is the order of their storage key
/// encoding. Key columns are never NULL and never floating point.
fn key_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a, b) {
        (Value::Boolean(x), Value::Boolean(y)) => x.cmp(y),
        (Value::Int8(x), Value::Int8(y)) => x.cmp(y),
        (Value::Int16(x), Value::Int16(y)) => x.cmp(y),
        (Value::Int32(x), Value::Int32(y)) => x.cmp(y),
        (Value::Int64(x), Value::Int64(y)) => x.cmp(y),
        (Value::UInt64(x), Value::UInt64(y)) => x.cmp(y),
        (Value::Text(x), Value::Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Value::Blob(x), Value::Blob(y)) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    }
}

/// Produces the rows of a row-source subtree: scans, filters, projections and limits.
pub(crate) fn rows_of<S: Store + ?Sized>(
    store: &mut S,
    node: &PlanNode,
    params: &[Value],
    budget: &mut usize,
) -> Result<Vec<Vec<Value>>> {
    match node {
        PlanNode::Scan { table, access } => scan(store, table, access, params, budget),
        PlanNode::Filter { input, predicates } => {
            let mut kept = Vec::new();
            for row in rows_of(store, input, params, budget)? {
                let mut keep = true;
                for predicate in predicates {
                    if !passes(predicate, &row, params)? {
                        keep = false;
                        break;
                    }
                }
                if keep {
                    kept.push(row);
                }
            }
            Ok(kept)
        }
        PlanNode::Project { input, columns } => {
            let mut out = Vec::new();
            for row in rows_of(store, input, params, budget)? {
                let projected = columns
                    .iter()
                    .map(|column| eval(&column.expr, &row, params))
                    .collect::<Result<Vec<Value>>>()?;
                out.push(projected);
            }
            Ok(out)
        }
        PlanNode::Limit {
            input,
            count,
            offset,
        } => {
            let rows = rows_of(store, input, params, budget)?;
            let skip = match offset {
                Some(expr) => row_count(expr, params)?,
                None => 0,
            };
            let take = match count {
                Some(expr) => row_count(expr, params)?,
                None => u64::MAX,
            };
            let skip = usize::try_from(skip).unwrap_or(usize::MAX);
            let take = usize::try_from(take).unwrap_or(usize::MAX);
            Ok(rows.into_iter().skip(skip).take(take).collect())
        }
        _ => Err(Error::new(
            ErrorKind::Semantic,
            "internal error: plan node does not produce rows",
        )),
    }
}

/// Reads one table through its access path.
fn scan<S: Store + ?Sized>(
    store: &mut S,
    table: &BoundTableRef,
    access: &AccessPath,
    params: &[Value],
    budget: &mut usize,
) -> Result<Vec<Vec<Value>>> {
    let mut rows = Vec::new();
    visit_scan(store, table, access, params, &mut |row| {
        let row = row.into_owned()?;
        charge(budget, &row)?;
        rows.try_reserve(1).map_err(|_| result_limit())?;
        rows.push(row);
        Ok(ControlFlow::Continue(()))
    })?;
    Ok(rows)
}

pub(super) fn visit_scan<S: Store + ?Sized>(
    store: &mut S,
    table: &BoundTableRef,
    access: &AccessPath,
    params: &[Value],
    visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
) -> Result<()> {
    match access {
        AccessPath::PointLookup { key } => {
            if let Some(key) = key_values(key, params)? {
                let refs = key.refs();
                store.visit_point(table, refs.as_slice(), &mut |row| visit(row))?;
            }
        }
        AccessPath::PrefixRange { prefix } => {
            if let Some(prefix) = key_values(prefix, params)? {
                let refs = prefix.refs();
                let slice = refs.as_slice();
                store.visit_range(table, Bound::Included(slice), Bound::Included(slice), visit)?;
            }
        }
        AccessPath::Range { lower, upper } => {
            let lower = key_bound(lower.as_ref(), false, params)?;
            let upper = key_bound(upper.as_ref(), true, params)?;
            // A NULL bound matches no rows, on either side.
            if let (Some(lower), Some(upper)) = (lower, upper) {
                let (lower_refs, upper_refs) = (lower.0.refs(), upper.0.refs());
                store.visit_range(
                    table,
                    bound(lower_refs.as_slice(), lower.1),
                    bound(upper_refs.as_slice(), upper.1),
                    visit,
                )?;
            }
        }
        AccessPath::Index {
            index,
            equal,
            lower,
            upper,
            covering,
        } => {
            // A NULL in the equality prefix or in a bound matches no rows.
            let Some(equal) = key_values(equal, params)? else {
                return Ok(());
            };
            let (Some(lower), Some(upper)) = (
                index_bound(lower.as_ref(), false, params)?,
                index_bound(upper.as_ref(), true, params)?,
            ) else {
                return Ok(());
            };
            let refs = equal.refs();
            store.visit_index(
                table,
                index,
                refs.as_slice(),
                value_bound(lower.as_ref()),
                value_bound(upper.as_ref()),
                *covering,
                visit,
            )?;
        }
        AccessPath::FullScan => {
            store.visit_range(table, Bound::Included(&[]), Bound::Included(&[]), visit)?;
        }
    }
    Ok(())
}

/// Evaluates one end of an index range. `Ok(None)` means a value is NULL; an absent end is
/// `Unbounded`. With parameter alternatives the tightest value is used.
fn index_bound(
    bound: Option<&IndexBound>,
    upper: bool,
    params: &[Value],
) -> Result<Option<Bound<Value>>> {
    let Some(bound) = bound else {
        return Ok(Some(Bound::Unbounded));
    };
    let value = eval(&bound.value, EMPTY, params)?;
    if matches!(value, Value::Null) {
        return Ok(None);
    }
    let Some((value, inclusive)) =
        tightest((value, bound.inclusive), &bound.alternatives, upper, params)?
    else {
        return Ok(None);
    };
    Ok(Some(if inclusive {
        Bound::Included(value)
    } else {
        Bound::Excluded(value)
    }))
}

/// The tightest of `chosen` and `alternatives` on one side of a range: the largest lower or
/// smallest upper value, the exclusive one on a tie. `None` when an alternative is NULL, which
/// matches no row. The planner only groups comparisons of the column's own type, so a failed
/// comparison is an internal error rather than a reason to drop a predicate.
fn tightest(
    chosen: (Value, bool),
    alternatives: &[(BoundExpr, bool)],
    upper: bool,
    params: &[Value],
) -> Result<Option<(Value, bool)>> {
    let mut best = chosen;
    for (expr, inclusive) in alternatives {
        let value = eval(expr, EMPTY, params)?;
        if matches!(value, Value::Null) {
            return Ok(None);
        }
        let order = value.as_ref().compare(best.0.as_ref()).map_err(|_| {
            Error::at(
                ErrorKind::TypeMismatch,
                expr.span,
                "range bounds on one column have different types",
            )
        })?;
        let narrows = match order {
            Ordering::Equal => !*inclusive && best.1,
            Ordering::Greater => !upper,
            Ordering::Less => upper,
        };
        if narrows {
            best = (value, *inclusive);
        }
    }
    Ok(Some(best))
}

fn value_bound(bound: Bound<&Value>) -> Bound<ValueRef<'_>> {
    bound.map(Value::as_ref)
}

/// Evaluates a key tuple. `None` when any component is NULL: a comparison with NULL matches no
/// row, so the whole access path is empty.
fn key_values(exprs: &[BoundExpr], params: &[Value]) -> Result<Option<Tuple<Value>>> {
    let mut values = Tuple::filled(exprs.len(), || Value::Null);
    for (slot, expr) in values.as_mut_slice().iter_mut().zip(exprs) {
        let value = eval(expr, EMPTY, params)?;
        if matches!(value, Value::Null) {
            return Ok(None);
        }
        *slot = value;
    }
    Ok(Some(values))
}

/// Evaluates one end of a range. `Ok(None)` means the end is NULL. An absent end is an empty
/// tuple, which is unbounded.
fn key_bound(
    bound: Option<&KeyBound>,
    upper: bool,
    params: &[Value],
) -> Result<Option<(Tuple<Value>, bool)>> {
    match bound {
        None => Ok(Some((Tuple::filled(0, || Value::Null), true))),
        Some(bound) => {
            let Some(mut values) = key_values(&bound.values, params)? else {
                return Ok(None);
            };
            if bound.alternatives.is_empty() {
                return Ok(Some((values, bound.inclusive)));
            }
            let slots = values.as_mut_slice();
            let last = slots
                .last_mut()
                .expect("a bound with alternatives has a value");
            let chosen = (std::mem::replace(last, Value::Null), bound.inclusive);
            let Some((value, inclusive)) = tightest(chosen, &bound.alternatives, upper, params)?
            else {
                return Ok(None);
            };
            *last = value;
            Ok(Some((values, inclusive)))
        }
    }
}

/// The `pincore` bound for an evaluated tuple. An empty tuple is unbounded on its side.
fn bound<'a, 'v>(values: &'a [ValueRef<'v>], inclusive: bool) -> Bound<&'a [ValueRef<'v>]> {
    if inclusive || values.is_empty() {
        Bound::Included(values)
    } else {
        Bound::Excluded(values)
    }
}

/// A non-negative `LIMIT` or `OFFSET` count.
pub(super) fn row_count(expr: &BoundExpr, params: &[Value]) -> Result<u64> {
    match eval(expr, EMPTY, params)? {
        Value::UInt64(count) => Ok(count),
        Value::Null => Err(Error::at(
            ErrorKind::Parameter,
            expr.span,
            "LIMIT and OFFSET cannot be NULL",
        )),
        _ => Err(Error::at(
            ErrorKind::TypeMismatch,
            expr.span,
            "LIMIT and OFFSET take an unsigned integer",
        )),
    }
}
