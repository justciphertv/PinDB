// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! [`Rows`]: the rows of a materialized `SELECT`, stored in contiguous chunks of values.
//!
//! Rows are packed `width` values at a time into chunks of up to [`CHUNK_VALUES`] values
//! (125 KiB with today's 32-byte `Value`). Row `i` lives in chunk `i / chunk_rows` at row offset
//! `i % chunk_rows`. Compared with the one-vector-per-row layout of earlier releases, a result
//! makes one allocation per chunk instead of one per row and iterates adjacent memory. Compared
//! with a single growing vector, a large result never copies itself on growth and holds at most
//! one partly filled chunk of slack. The first chunk starts at four rows and doubles until it is
//! full, so small results stay small. TEXT and BLOB payloads are still owned per value. See
//! `docs/QUERY_MEMORY.md`.

use std::fmt;
use std::iter::FusedIterator;
use std::ops::Index;
use std::slice::ChunksExact;

use pincore::relational::Value;

/// Target value slots per chunk. 4,000 slots (125 KiB) keep a full chunk below glibc's default
/// 128 KiB mmap threshold: equal-size chunks above it are mapped and unmapped on every result,
/// which measured slower on Linux in Phase 12G. See `docs/QUERY_MEMORY.md`.
pub(crate) const CHUNK_VALUES: usize = 4000;

/// The rows of a `SELECT` result, in primary-key order.
///
/// Every row has [`width`](Rows::width) values. Rows are borrowed as `&[Value]` slices; indexing
/// with `rows[i]` panics when `i` is out of range, [`get`](Rows::get) does not.
#[derive(Clone, Default)]
pub struct Rows {
    width: usize,
    len: usize,
    /// Rows per full chunk; at least one.
    chunk_rows: usize,
    /// Every chunk but the last holds exactly `chunk_rows * width` values.
    chunks: Vec<Vec<Value>>,
}

const fn rows_per_chunk(width: usize) -> usize {
    if width == 0 || width >= CHUNK_VALUES {
        1
    } else {
        CHUNK_VALUES / width
    }
}

impl Rows {
    /// An empty result whose rows will have `width` values.
    pub const fn new(width: usize) -> Self {
        Self {
            width,
            len: 0,
            chunk_rows: rows_per_chunk(width),
            chunks: Vec::new(),
        }
    }

    /// Builds a result from separate rows. Returns `None` if any row does not have `width`
    /// values or the result cannot be allocated.
    pub fn from_rows(width: usize, rows: impl IntoIterator<Item = Vec<Value>>) -> Option<Self> {
        let mut out = Self::new(width);
        for row in rows {
            out.try_push(row.into_iter()).ok()?;
        }
        Some(out)
    }

    /// A one-row result that adopts `row` as its first chunk: no second allocation.
    pub(crate) fn single(row: Vec<Value>) -> Self {
        let mut out = Self::new(row.len());
        out.len = 1;
        if !row.is_empty() {
            out.chunks = vec![row];
        }
        out
    }

    /// Appends one row given as exactly `width` values. On any error (wrong value count,
    /// overflow, allocation failure) the result is left unchanged.
    pub(crate) fn try_push<I>(&mut self, row: I) -> Result<(), RowsFull>
    where
        I: ExactSizeIterator<Item = Value>,
    {
        if row.len() != self.width {
            return Err(RowsFull);
        }
        let len = self.len.checked_add(1).ok_or(RowsFull)?;
        if self.width > 0 {
            // `chunk_rows * width` is at most `max(CHUNK_VALUES, width)`: no overflow.
            let full = self.chunk_rows * self.width;
            let chunk = match self.chunks.last_mut() {
                Some(chunk) if chunk.len() < full => chunk,
                _ => {
                    // The first chunk starts at four rows; later chunks are allocated full.
                    let capacity = if self.chunks.is_empty() {
                        full.min(self.width.saturating_mul(4))
                    } else {
                        full
                    };
                    let mut chunk = Vec::new();
                    chunk.try_reserve_exact(capacity).map_err(|_| RowsFull)?;
                    self.chunks.try_reserve(1).map_err(|_| RowsFull)?;
                    self.chunks.push(chunk);
                    self.chunks.last_mut().ok_or(RowsFull)?
                }
            };
            if chunk.capacity() - chunk.len() < self.width {
                // Only the first chunk grows: double it, up to a full chunk.
                let target = chunk
                    .capacity()
                    .saturating_mul(2)
                    .clamp(chunk.len() + self.width, full);
                chunk
                    .try_reserve_exact(target - chunk.len())
                    .map_err(|_| RowsFull)?;
            }
            chunk.extend(row);
        }
        self.len = len;
        Ok(())
    }

    /// Values per row.
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Number of rows.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether there are no rows.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Row `index`, or `None` past the end.
    pub fn get(&self, index: usize) -> Option<&[Value]> {
        if index >= self.len {
            return None;
        }
        if self.width == 0 {
            return Some(&[]);
        }
        let chunk = self.chunks.get(index / self.chunk_rows)?;
        let start = (index % self.chunk_rows).checked_mul(self.width)?;
        chunk.get(start..start.checked_add(self.width)?)
    }

    /// The first row, if any.
    pub fn first(&self) -> Option<&[Value]> {
        self.get(0)
    }

    /// Iterates the rows as slices.
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            current: [].chunks_exact(self.width.max(1)),
            chunks: self.chunks.iter(),
            width: self.width,
            remaining: self.len,
        }
    }

    /// Copies the rows into one vector per row (the pre-contiguous layout).
    pub fn to_vecs(&self) -> Vec<Vec<Value>> {
        self.iter().map(<[Value]>::to_vec).collect()
    }

    /// Moves the rows into one vector per row (the pre-contiguous layout).
    pub fn into_vecs(self) -> Vec<Vec<Value>> {
        self.into_iter().collect()
    }
}

impl PartialEq for Rows {
    fn eq(&self, other: &Self) -> bool {
        self.width == other.width && self.len == other.len && self.iter().eq(other.iter())
    }
}

/// Error from [`Rows::try_push`]: wrong width, overflow or allocation failure.
#[derive(Debug)]
pub(crate) struct RowsFull;

impl fmt::Debug for Rows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl Index<usize> for Rows {
    type Output = [Value];

    fn index(&self, index: usize) -> &[Value] {
        match self.get(index) {
            Some(row) => row,
            None => panic!("row index {index} out of range for {} rows", self.len),
        }
    }
}

impl PartialEq<Vec<Vec<Value>>> for Rows {
    fn eq(&self, other: &Vec<Vec<Value>>) -> bool {
        self.len == other.len() && self.iter().zip(other).all(|(a, b)| a == b.as_slice())
    }
}

impl PartialEq<Rows> for Vec<Vec<Value>> {
    fn eq(&self, other: &Rows) -> bool {
        other == self
    }
}

impl<'a> IntoIterator for &'a Rows {
    type Item = &'a [Value];
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl IntoIterator for Rows {
    type Item = Vec<Value>;
    type IntoIter = IntoIter;

    fn into_iter(self) -> IntoIter {
        IntoIter {
            current: Vec::new().into_iter(),
            chunks: self.chunks.into_iter(),
            width: self.width,
            remaining: self.len,
        }
    }
}

/// Borrowing row iterator of [`Rows`].
#[derive(Clone, Debug)]
pub struct Iter<'a> {
    current: ChunksExact<'a, Value>,
    chunks: std::slice::Iter<'a, Vec<Value>>,
    width: usize,
    remaining: usize,
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a [Value];

    fn next(&mut self) -> Option<&'a [Value]> {
        self.remaining = self.remaining.checked_sub(1)?;
        if self.width == 0 {
            return Some(&[]);
        }
        loop {
            if let Some(row) = self.current.next() {
                return Some(row);
            }
            self.current = self.chunks.next()?.chunks_exact(self.width);
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for Iter<'_> {}
impl FusedIterator for Iter<'_> {}

/// Owning row iterator of [`Rows`]; each item is a newly allocated row vector.
#[derive(Debug)]
pub struct IntoIter {
    current: std::vec::IntoIter<Value>,
    chunks: std::vec::IntoIter<Vec<Value>>,
    width: usize,
    remaining: usize,
}

impl Iterator for IntoIter {
    type Item = Vec<Value>;

    fn next(&mut self) -> Option<Vec<Value>> {
        self.remaining = self.remaining.checked_sub(1)?;
        if self.width > 0 && self.current.len() == 0 {
            self.current = self.chunks.next()?.into_iter();
        }
        Some(self.current.by_ref().take(self.width).collect())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for IntoIter {}
impl FusedIterator for IntoIter {}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(v: i64) -> Value {
        Value::Int64(v)
    }

    #[test]
    fn rows_index_iterate_and_round_trip() {
        let vecs = vec![
            vec![int(1), Value::Null, Value::Text("a".into())],
            vec![int(2), Value::Blob(vec![0, 1]), Value::Null],
        ];
        let rows = Rows::from_rows(3, vecs.clone()).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.width(), 3);
        assert_eq!(&rows[1][1], &Value::Blob(vec![0, 1]));
        assert_eq!(rows.get(2), None);
        assert_eq!(rows.iter().len(), 2);
        assert_eq!(rows, vecs);
        assert_eq!(rows.to_vecs(), vecs);
        assert_eq!(rows.clone().into_vecs(), vecs);
        assert_eq!(format!("{rows:?}"), format!("{vecs:?}"));
    }

    #[test]
    fn chunked_rows_span_chunks_in_order() {
        for width in [1, 3, 16, CHUNK_VALUES - 1, CHUNK_VALUES, CHUNK_VALUES + 5] {
            let count = rows_per_chunk(width) * 3 + (rows_per_chunk(width) / 2).max(1);
            let mut rows = Rows::new(width);
            for r in 0..count {
                rows.try_push((0..width).map(|c| int((r * width + c) as i64)))
                    .unwrap();
            }
            assert_eq!(rows.len(), count);
            assert_eq!(rows.chunks.len(), 4, "width {width}");
            let full = rows_per_chunk(width) * width;
            assert!(
                rows.chunks[..3]
                    .iter()
                    .all(|c| c.len() == full && c.capacity() == full)
            );
            for (r, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), width);
                assert_eq!(row[0], int((r * width) as i64));
                assert_eq!(rows.get(r), Some(row));
            }
            assert_eq!(rows.get(count), None);
            let vecs = rows.to_vecs();
            assert_eq!(rows.clone().into_vecs(), vecs);
            assert_eq!(Rows::from_rows(width, vecs).unwrap(), rows);
        }
    }

    #[test]
    fn single_row_matches_pushed_row() {
        let mut pushed = Rows::new(2);
        pushed.try_push([int(1), Value::Null].into_iter()).unwrap();
        assert_eq!(Rows::single(vec![int(1), Value::Null]), pushed);
        assert_eq!(Rows::single(Vec::new()).len(), 1);
    }

    #[test]
    fn zero_width_rows_keep_their_count() {
        let mut rows = Rows::new(0);
        rows.try_push(std::iter::empty()).unwrap();
        rows.try_push(std::iter::empty()).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.iter().count(), 2);
        assert_eq!(rows.get(1), Some(&[][..]));
        assert_eq!(rows.into_vecs(), vec![Vec::<Value>::new(), Vec::new()]);
    }

    #[test]
    fn wrong_width_is_rejected_without_change() {
        let mut rows = Rows::new(2);
        assert!(rows.try_push([int(1)].into_iter()).is_err());
        assert!(rows.is_empty());
        assert_eq!(rows, Rows::new(2));
        assert!(Rows::from_rows(2, vec![vec![int(1)]]).is_none());
    }
}
