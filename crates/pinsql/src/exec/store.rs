// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Row access for plan execution. [`Store`] is implemented for a read snapshot and for a write
//! transaction, so one executor serves both. Every call goes through the relational API only.

use std::ops::Bound;

use pincore::relational::{RelationalRead, RelationalWrite, Value, ValueRef};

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

    /// Every row between two bounds, in primary-key order.
    fn scan(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
    ) -> pincore::relational::Result<Vec<Vec<Value>>>;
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

    fn scan(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
    ) -> pincore::relational::Result<Vec<Vec<Value>>> {
        let handle = self.open_table(&table.schema, &table.name)?;
        let lower_refs = lower.map(refs);
        let upper_refs = upper.map(refs);
        let mut cursor = handle.scan(as_slice(&lower_refs), as_slice(&upper_refs))?;
        let mut rows = Vec::new();
        while let Some(row) = cursor.next_row()? {
            rows.push(row.to_owned()?);
        }
        Ok(rows)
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

    fn scan(
        &mut self,
        table: &BoundTableRef,
        lower: Bound<&[Value]>,
        upper: Bound<&[Value]>,
    ) -> pincore::relational::Result<Vec<Vec<Value>>> {
        let upper_refs = upper.map(refs);
        let mut start: Bound<Vec<Value>> = lower.map(<[Value]>::to_vec);
        let mut rows = Vec::new();
        loop {
            let start_refs = start.as_ref().map(|values| refs(values));
            let page = {
                let handle = self.open_table(&table.schema, &table.name)?;
                handle.range(as_slice(&start_refs), as_slice(&upper_refs), WRITE_PAGE)?
            };
            let full = page.len() == WRITE_PAGE;
            if let Some(last) = page.last().filter(|_| full) {
                start = Bound::Excluded(primary_key(table, last));
            }
            rows.extend(page);
            if !full {
                return Ok(rows);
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
