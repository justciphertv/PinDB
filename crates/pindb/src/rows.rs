// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::sync::Arc;

use crate::{Column, Error, ErrorKind, FromValue, Result, Value, ValueRef};

/// Names a column of a row: its position (`usize`, from 0) or its name (`&str`).
pub trait RowIndex {
    /// The column's position in `columns`.
    fn position(&self, columns: &[Column]) -> Result<usize>;
}

impl RowIndex for usize {
    fn position(&self, columns: &[Column]) -> Result<usize> {
        if *self < columns.len() {
            Ok(*self)
        } else {
            Err(Error::new(
                ErrorKind::Misuse,
                format!(
                    "column {self} is out of range; the row has {}",
                    columns.len()
                ),
            ))
        }
    }
}

impl RowIndex for &str {
    fn position(&self, columns: &[Column]) -> Result<usize> {
        columns
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(self))
            .ok_or_else(|| Error::new(ErrorKind::Misuse, format!("no column named {self}")))
    }
}

/// The rows a query returned, with their columns.
#[derive(Clone, Debug)]
pub struct Rows {
    columns: Arc<[Column]>,
    rows: pinsql::exec::Rows,
}

impl Rows {
    #[inline]
    pub(crate) fn new(columns: Arc<[Column]>, rows: pinsql::exec::Rows) -> Self {
        Self { columns, rows }
    }

    /// The result columns, in order.
    #[inline]
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The number of rows.
    #[inline]
    pub fn len(&self) -> usize {
        self.rows.iter().len()
    }

    /// Whether the query returned no rows.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The row at `index`, from 0.
    #[inline]
    pub fn get(&self, index: usize) -> Option<Row<'_>> {
        self.rows.get(index).map(|values| Row {
            columns: &self.columns,
            values,
        })
    }

    /// The rows in order.
    #[inline]
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Row<'_>> + '_ {
        self.rows.iter().map(|values| Row {
            columns: &self.columns,
            values,
        })
    }

    /// Every row as a vector of values.
    pub fn into_values(self) -> Vec<Vec<Value>> {
        self.rows.into_vecs()
    }
}

impl<'a> IntoIterator for &'a Rows {
    type Item = Row<'a>;
    type IntoIter = Box<dyn ExactSizeIterator<Item = Row<'a>> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

/// One row of [`Rows`]. Its values are borrowed from the result: a result keeps all its text
/// and blobs in a few shared buffers, not one allocation per value.
#[derive(Clone, Copy, Debug)]
pub struct Row<'r> {
    columns: &'r [Column],
    values: pinsql::exec::RowView<'r>,
}

impl<'r> Row<'r> {
    /// The value of a column, converted: `row.get::<i64>(0)` or `row.get::<String>("name")`.
    #[inline]
    pub fn get<T: FromValue>(&self, column: impl RowIndex) -> Result<T> {
        T::from_value_ref(self.value(column)?)
    }

    /// The borrowed value of a column.
    #[inline]
    pub fn value(&self, column: impl RowIndex) -> Result<ValueRef<'r>> {
        let position = column.position(self.columns)?;
        self.values
            .get(position)
            .ok_or_else(|| Error::new(ErrorKind::Misuse, format!("column {position} is missing")))
    }

    /// Every borrowed value, in column order.
    #[inline]
    pub fn values(&self) -> pinsql::exec::RowValues<'r> {
        self.values.iter()
    }

    /// The row's columns.
    #[inline]
    pub fn columns(&self) -> &'r [Column] {
        self.columns
    }

    /// A copy that outlives its [`Rows`].
    pub fn to_owned(&self) -> OwnedRow {
        OwnedRow {
            columns: self.columns.into(),
            values: self.values.to_vec(),
        }
    }
}

/// One row that owns its values, as [`Connection::query_row`](crate::Connection::query_row)
/// returns it.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedRow {
    columns: Arc<[Column]>,
    values: Vec<Value>,
}

impl OwnedRow {
    /// The value of a column, converted.
    #[inline]
    pub fn get<T: FromValue>(&self, column: impl RowIndex) -> Result<T> {
        T::from_value(&self.values[column.position(&self.columns)?])
    }

    /// Every value, in column order.
    #[inline]
    pub fn values(&self) -> &[Value] {
        &self.values
    }

    /// The row's columns.
    #[inline]
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The values, taken out of the row.
    pub fn into_values(self) -> Vec<Value> {
        self.values
    }
}

/// One row visited by [`Statement::for_each`](crate::Statement::for_each). Its values borrow
/// the stored row and are valid only during the call that receives them: no text or blob is
/// copied unless you ask for it with [`RowRef::get`].
#[derive(Clone, Copy, Debug)]
pub struct RowRef<'a> {
    pub(crate) columns: &'a [Column],
    pub(crate) values: &'a [ValueRef<'a>],
}

impl<'a> RowRef<'a> {
    /// The value of a column, copied and converted.
    #[inline]
    pub fn get<T: FromValue>(&self, column: impl RowIndex) -> Result<T> {
        T::from_value_ref(self.values[column.position(self.columns)?])
    }

    /// The borrowed value of a column.
    #[inline]
    pub fn value(&self, column: impl RowIndex) -> Result<ValueRef<'a>> {
        Ok(self.values[column.position(self.columns)?])
    }

    /// Every borrowed value, in column order.
    #[inline]
    pub fn values(&self) -> &'a [ValueRef<'a>] {
        self.values
    }

    /// The row's columns.
    #[inline]
    pub fn columns(&self) -> &'a [Column] {
        self.columns
    }
}
