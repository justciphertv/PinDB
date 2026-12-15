// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row access for plan execution. [`Store`] is implemented for a read snapshot and for a write
//! transaction, so one executor serves both. Every call goes through the relational API only.

use std::ops::{Bound, ControlFlow};

use pincore::relational::{RelationalRead, RelationalWrite, RowRef, Value, ValueRef};

use crate::Result;
use crate::binder::BoundTableRef;

/// Rows fetched per call when a write transaction scans. `pincore` refuses a `range` limit above
/// the transaction's key budget, which is 4096 by default, so the scan pages. Each page resumes
/// after the last primary key it returned.
const WRITE_PAGE: usize = 512;

/// Reads whole rows by primary key or key range. Key tuples are in primary-key order. An empty
/// tuple is unbounded on its side, as in `pincore`.
pub(crate) trait Store {
    /// The row with the full primary key `key`, if it exists.
    fn get(
        &mut self,
        table: &BoundTableRef,
        key: &[Value],
    ) -> pincore::relational::Result<Option<Vec<Value>>>;

    /// Visits a range in primary-key order until the consumer stops or runs out of rows.
    fn visit_range(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()>;
}

pub(super) enum ScanRow<'row> {
    Borrowed(RowRef<'row>),
    Owned(Vec<Value>),
}

impl ScanRow<'_> {
    pub(super) fn value(&self, position: usize) -> Result<Option<ValueRef<'_>>> {
        match self {
            Self::Borrowed(row) => Ok(Some(row.get(position)?)),
            Self::Owned(values) => Ok(values.get(position).map(Value::as_ref)),
        }
    }

    pub(super) fn into_owned(self) -> Result<Vec<Value>> {
        match self {
            Self::Borrowed(row) => Ok(row.to_owned()?),
            Self::Owned(values) => Ok(values),
        }
    }
}

pub(crate) fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

/// The primary-key components of a full row, in primary-key order.
pub(crate) fn primary_key(table: &BoundTableRef, row: &[Value]) -> Vec<Value> {
    table
        .primary_key
        .iter()
        .map(|&position| row[position].clone())
        .collect()
}

impl Store for RelationalRead {
    fn get(
        &mut self,
        table: &BoundTableRef,
        key: &[Value],
    ) -> pincore::relational::Result<Option<Vec<Value>>> {
        let handle = self.open_table(&table.schema, &table.name)?;
        handle.get(&refs(key))
    }

    fn visit_range(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let handle = self.open_table(&table.schema, &table.name)?;
        let lower_refs = lower.map(refs);
        let upper_refs = upper.map(refs);
        let mut cursor = handle.scan(as_slice(&lower_refs), as_slice(&upper_refs))?;
        while let Some(row) = cursor.next_row()? {
            if visit(ScanRow::Borrowed(row))?.is_break() {
                break;
            }
        }
        Ok(())
    }
}

impl Store for RelationalWrite<'_> {
    fn get(
        &mut self,
        table: &BoundTableRef,
        key: &[Value],
    ) -> pincore::relational::Result<Option<Vec<Value>>> {
        let handle = self.open_table(&table.schema, &table.name)?;
        handle.get(&refs(key))
    }

    fn visit_range(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
        visit: &mut impl FnMut(ScanRow<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<()> {
        let page_limit = WRITE_PAGE.min(self.range_page_limit());
        let upper_refs = upper.map(refs);
        let mut start: Bound<Vec<Value>> = lower.map(<[Value]>::to_vec);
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
}

/// `Bound<&[ValueRef]>` view of an owned bound, as `pincore` takes it.
fn as_slice<'a, 'v>(bound: &'a Bound<Vec<ValueRef<'v>>>) -> Bound<&'a [ValueRef<'v>]> {
    match bound {
        Bound::Included(values) => Bound::Included(values.as_slice()),
        Bound::Excluded(values) => Bound::Excluded(values.as_slice()),
        Bound::Unbounded => Bound::Included(&[]),
    }
}
