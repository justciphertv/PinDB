// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row access for plan execution. [`Store`] is implemented for a read snapshot and for a write
//! transaction, so one executor serves both. Every call goes through the relational API only.

use std::ops::{Bound, ControlFlow};

use pincore::relational::{
    IndexId, RelationalRead, RelationalWrite, RowRef, Table, Value, ValueRef,
};

use crate::binder::{BoundIndex, BoundTableRef};
use crate::{Error, ErrorKind, Result};

/// Rows fetched per call when a write transaction scans. `pincore` refuses a `range` limit above
/// the transaction's key budget, which is 4096 by default, so the scan pages. Each page resumes
/// after the last primary key it returned.
const WRITE_PAGE: usize = 512;

/// Reads whole rows by primary key or key range. Key tuples are in primary-key order. An empty
/// tuple is unbounded on its side, as in `pincore`.
pub(crate) trait Store {
    /// The row with the full primary key `key`, if it exists.
    /// Visits the row with primary key `key`, if any, borrowed for the callback.
    ///
    /// The callback is a trait object on purpose: passing the executor's row closure here as a
    /// second generic call site changed how it was inlined into the range loop, and narrow
    /// streamed ranges ran 8-14% slower (Phase 13.5 Stage 4B).
    fn visit_point(
        &mut self,
        table: &BoundTableRef,
        key: &[ValueRef<'_>],
        visit: &mut dyn FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()>;

    /// Visits a range in primary-key order until the consumer stops or runs out of rows.
    fn visit_range(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[ValueRef<'_>]>,
        upper: Bound<&[ValueRef<'_>]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()>;

    /// Visits the rows of a ready secondary index, in index order, until the consumer stops or
    /// runs out of rows. `equal`, `lower` and `upper` follow `pincore`'s `scan_index`.
    ///
    /// With `covering`, the consumer reads only index and primary-key columns, so a store may
    /// pass [`ScanRow::Covered`] rows built from the index entries instead of reading each row.
    #[allow(clippy::too_many_arguments)]
    fn visit_index(
        &mut self,
        table: &BoundTableRef,
        index: &BoundIndex,
        equal: &[ValueRef<'_>],
        lower: Bound<ValueRef<'_>>,
        upper: Bound<ValueRef<'_>>,
        covering: bool,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()>;

    /// The read snapshot behind this store, when one may be shared: snapshot reads borrow it
    /// immutably, so a join can probe it while another scan of it is still open. A write
    /// transaction's reads need it mutably and return `None`.
    fn shared_read(&self) -> Option<&RelationalRead> {
        None
    }
}

/// The storage id of a bound index in the snapshot's descriptor. The plan was validated against
/// this snapshot, so the index is there and ready; anything else means the plan is stale.
fn index_id(descriptor: &Table, index: &BoundIndex) -> Result<IndexId> {
    descriptor
        .indexes()
        .iter()
        .find(|candidate| candidate.id().get() == index.id.get() && candidate.is_ready())
        .map(pincore::relational::Index::id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::SchemaChanged,
                format!(
                    "index `{}` changed; prepare the statement again",
                    index.name
                ),
            )
        })
}

pub(super) enum ScanRow<'row> {
    Borrowed(RowRef<'row>),
    Owned(Vec<Value>),
    /// The columns of a covering index entry. `slots[position]` is the index into `values` of
    /// table column `position`, or `None` for a column the entry does not hold; the planner
    /// only chooses a covering scan when the statement reads no such column.
    Covered {
        slots: &'row [Option<usize>],
        values: &'row [ValueRef<'row>],
    },
}

impl ScanRow<'_> {
    #[inline]
    pub(super) fn value(&self, position: usize) -> Result<Option<ValueRef<'_>>> {
        match self {
            Self::Borrowed(row) => Ok(Some(row.get(position)?)),
            Self::Owned(values) => Ok(values.get(position).map(Value::as_ref)),
            Self::Covered { slots, values } => match slots.get(position) {
                Some(Some(slot)) => Ok(Some(values[*slot])),
                _ => Err(Error::new(
                    ErrorKind::Engine,
                    format!("column {position} is not in the covering index"),
                )),
            },
        }
    }
}

/// Where each table column sits in a covering entry: index columns first, then primary-key
/// columns not already in the index. See [`ScanRow::Covered`].
fn covered_slots(table: &BoundTableRef, index: &BoundIndex) -> Vec<Option<usize>> {
    let mut slots = vec![None; table.columns.len()];
    for (slot, &position) in index
        .columns
        .iter()
        .chain(table.primary_key.iter())
        .enumerate()
    {
        if let Some(entry) = slots.get_mut(position) {
            entry.get_or_insert(slot);
        }
    }
    slots
}

pub(crate) fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

/// Key tuples up to this many components are held without a heap allocation.
const INLINE_KEY: usize = 4;

/// A fixed-length tuple. Up to `N` components live inline; longer tuples use one allocation.
/// Primary keys and most projections are short, so the common case allocates nothing.
pub(crate) struct Tuple<T, const N: usize = INLINE_KEY> {
    inline: [T; N],
    len: usize,
    heap: Vec<T>,
}

impl<T, const N: usize> Tuple<T, N> {
    /// A tuple of `len` copies of `fill()`.
    pub(crate) fn filled(len: usize, fill: impl Fn() -> T) -> Self {
        let heap = if len > N {
            (0..len).map(|_| fill()).collect()
        } else {
            Vec::new()
        };
        Self {
            inline: std::array::from_fn(|_| fill()),
            len,
            heap,
        }
    }

    pub(crate) fn as_slice(&self) -> &[T] {
        if self.len > N {
            &self.heap
        } else {
            &self.inline[..self.len]
        }
    }

    pub(crate) fn as_mut_slice(&mut self) -> &mut [T] {
        if self.len > N {
            &mut self.heap
        } else {
            &mut self.inline[..self.len]
        }
    }
}

impl<'v> Tuple<ValueRef<'v>> {
    /// Borrowed views of `values`, in a tuple of the same length.
    pub(crate) fn from_values(values: &'v [Value]) -> Self {
        let mut refs = Tuple::filled(values.len(), || ValueRef::Null);
        for (slot, value) in refs.as_mut_slice().iter_mut().zip(values) {
            *slot = value.as_ref();
        }
        refs
    }
}

impl Tuple<Value> {
    /// Borrowed views of the components, in a tuple of the same length.
    pub(crate) fn refs(&self) -> Tuple<ValueRef<'_>> {
        let mut refs = Tuple::filled(self.len, || ValueRef::Null);
        for (slot, value) in refs.as_mut_slice().iter_mut().zip(self.as_slice()) {
            *slot = value.as_ref();
        }
        refs
    }
}

/// The primary-key components of a full row, in primary-key order.
pub(crate) fn primary_key(table: &BoundTableRef, row: &[Value]) -> Vec<Value> {
    table
        .primary_key
        .iter()
        .map(|&position| row[position].clone())
        .collect()
}

/// The snapshot reads behind both read-store implementations. Each takes the snapshot by shared
/// reference.
mod read {
    use super::*;

    pub(super) fn visit_point(
        snapshot: &RelationalRead,
        table: &BoundTableRef,
        key: &[ValueRef<'_>],
        visit: &mut dyn FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let handle = snapshot.open_table(&table.schema, &table.name)?;
        if let Some(step) = handle.with_row(key, |row| Ok(visit(ScanRow::Borrowed(row))))? {
            // One row at most: whether it asked to stop changes nothing.
            let _ = step?;
        }
        Ok(())
    }

    pub(super) fn visit_range(
        snapshot: &RelationalRead,
        table: &BoundTableRef,
        lower: Bound<&[ValueRef<'_>]>,
        upper: Bound<&[ValueRef<'_>]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let handle = snapshot.open_table(&table.schema, &table.name)?;
        let mut cursor = handle.scan(unbounded_as_empty(lower), unbounded_as_empty(upper))?;
        // A leaf at a time: `visit`'s error, if any, is what the visit broke with.
        let stopped = cursor.visit_rows(|row| match visit(ScanRow::Borrowed(row)) {
            Ok(ControlFlow::Continue(())) => ControlFlow::Continue(()),
            Ok(ControlFlow::Break(())) => ControlFlow::Break(Ok(())),
            Err(error) => ControlFlow::Break(Err(error)),
        })?;
        stopped.unwrap_or(Ok(()))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn visit_index(
        snapshot: &RelationalRead,
        table: &BoundTableRef,
        index: &BoundIndex,
        equal: &[ValueRef<'_>],
        lower: Bound<ValueRef<'_>>,
        upper: Bound<ValueRef<'_>>,
        covering: bool,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let handle = snapshot.open_table(&table.schema, &table.name)?;
        let id = index_id(handle.definition(), index)?;
        if !covering && unique_point(handle.definition(), id, equal, &lower, &upper) {
            // At most one row: two point reads, the entry and then its row, with no cursor.
            if let Some(step) =
                handle.with_unique_row(id, equal, |row| Ok(visit(ScanRow::Borrowed(row))))?
            {
                // One row at most: whether it asked to stop changes nothing.
                let _ = step?;
            }
            return Ok(());
        }
        let Some(mut cursor) = handle.scan_index(id, equal, lower, upper)? else {
            return Ok(());
        };
        if !covering {
            // The row is borrowed from the snapshot for the duration of the callback only.
            while let Some(step) = cursor.next_row(|_, row| Ok(visit(ScanRow::Borrowed(row))))? {
                if step?.is_break() {
                    break;
                }
            }
            return Ok(());
        }
        // Covering: values come from the entry. An entry with an escaped component falls back
        // to its row, read from the same snapshot.
        let slots = covered_slots(table, index);
        while let Some(step) = cursor.next_covered_values(
            visit,
            |visit, values| {
                Ok(visit(ScanRow::Covered {
                    slots: &slots,
                    values,
                }))
            },
            |visit, row| Ok(visit(ScanRow::Borrowed(row))),
        )? {
            if step?.is_break() {
                break;
            }
        }
        Ok(())
    }
}

macro_rules! read_store {
    ($self_:ident => $snapshot:expr) => {
        fn visit_point(
            &mut $self_,
            table: &BoundTableRef,
            key: &[ValueRef<'_>],
            visit: &mut dyn FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
        ) -> Result<()> {
            read::visit_point($snapshot, table, key, visit)
        }

        fn visit_range(
            &mut $self_,
            table: &BoundTableRef,
            lower: Bound<&[ValueRef<'_>]>,
            upper: Bound<&[ValueRef<'_>]>,
            visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
        ) -> Result<()> {
            read::visit_range($snapshot, table, lower, upper, visit)
        }

        fn visit_index(
            &mut $self_,
            table: &BoundTableRef,
            index: &BoundIndex,
            equal: &[ValueRef<'_>],
            lower: Bound<ValueRef<'_>>,
            upper: Bound<ValueRef<'_>>,
            covering: bool,
            visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
        ) -> Result<()> {
            read::visit_index($snapshot, table, index, equal, lower, upper, covering, visit)
        }

        fn shared_read(&$self_) -> Option<&RelationalRead> {
            Some($snapshot)
        }
    };
}

impl Store for RelationalRead {
    read_store!(self => self);
}

/// A shared snapshot is a store too, so two operators of one statement (a join's outer scan
/// and its probes) can each hold one.
impl Store for &RelationalRead {
    read_store!(self => *self);
}

impl Store for RelationalWrite<'_> {
    fn visit_point(
        &mut self,
        table: &BoundTableRef,
        key: &[ValueRef<'_>],
        visit: &mut dyn FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let handle = self.open_table(&table.schema, &table.name)?;
        if let Some(step) = handle.with_row(key, |row| Ok(visit(ScanRow::Borrowed(row))))? {
            // One row at most: whether it asked to stop changes nothing.
            let _ = step?;
        }
        Ok(())
    }

    fn visit_range(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[ValueRef<'_>]>,
        upper: Bound<&[ValueRef<'_>]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let page_limit = WRITE_PAGE.min(self.range_page_limit());
        let upper_refs = upper.map(<[ValueRef<'_>]>::to_vec);
        let mut start: Bound<Vec<Value>> =
            lower.map(|values| values.iter().copied().map(ValueRef::to_owned).collect());
        loop {
            let start_refs = start.as_ref().map(|values| refs(values));
            let page = {
                let handle = self.open_table(&table.schema, &table.name)?;
                handle.range(as_slice(&start_refs), as_slice(&upper_refs), page_limit)?
            };
            let full = page.len() == page_limit;
            if let Some(last) = page.last().filter(|_| full) {
                start = Bound::Excluded(primary_key(table, last));
            }
            for row in page {
                if visit(ScanRow::Owned(row))?.is_break() {
                    return Ok(());
                }
            }
            if !full {
                return Ok(());
            }
        }
    }

    fn visit_index(
        &mut self,
        table: &BoundTableRef,
        index: &BoundIndex,
        equal: &[ValueRef<'_>],
        lower: Bound<ValueRef<'_>>,
        upper: Bound<ValueRef<'_>>,
        covering: bool,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        // Pages of merged rows, including this transaction's own changes. Each page resumes
        // after the last index entry it returned. The pages hold whole rows, so `covering`
        // changes nothing here.
        let _ = covering;
        let page_limit = WRITE_PAGE.min(self.range_page_limit());
        let mut after: Option<Vec<u8>> = None;
        loop {
            let (rows, next) = {
                let handle = self.open_table(&table.schema, &table.name)?;
                let id = index_id(handle.definition(), index)?;
                handle.index_range(id, equal, lower, upper, after.as_deref(), page_limit)?
            };
            for row in rows {
                if visit(ScanRow::Owned(row))?.is_break() {
                    return Ok(());
                }
            }
            match next {
                Some(key) => after = Some(key),
                None => return Ok(()),
            }
        }
    }
}

/// Whether a scan of index `id` is an equality on every column of a unique index, which
/// selects at most one row.
fn unique_point(
    descriptor: &Table,
    id: IndexId,
    equal: &[ValueRef<'_>],
    lower: &Bound<ValueRef<'_>>,
    upper: &Bound<ValueRef<'_>>,
) -> bool {
    matches!((lower, upper), (Bound::Unbounded, Bound::Unbounded))
        && descriptor.indexes().iter().any(|candidate| {
            candidate.id() == id
                && candidate.is_unique()
                && candidate.columns().len() == equal.len()
        })
}

/// `pincore` spells an unbounded side as an empty tuple.
fn unbounded_as_empty<'a, 'v>(bound: Bound<&'a [ValueRef<'v>]>) -> Bound<&'a [ValueRef<'v>]> {
    match bound {
        Bound::Unbounded => Bound::Included(&[]),
        bound => bound,
    }
}

/// `Bound<&[ValueRef]>` view of an owned bound, as `pincore` takes it.
fn as_slice<'a, 'v>(bound: &'a Bound<Vec<ValueRef<'v>>>) -> Bound<&'a [ValueRef<'v>]> {
    match bound {
        Bound::Included(values) => Bound::Included(values.as_slice()),
        Bound::Excluded(values) => Bound::Excluded(values.as_slice()),
        Bound::Unbounded => Bound::Included(&[]),
    }
}
