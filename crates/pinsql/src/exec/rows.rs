// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! [`Rows`]: the rows of a materialized `SELECT`, stored in contiguous chunks of cells.
//!
//! Rows are packed `width` cells at a time into chunks of up to [`CHUNK_VALUES`] cells (62.5 KiB
//! with today's 16-byte cell). Row `i` lives in chunk `i / chunk_rows` at row offset
//! `i % chunk_rows`. Compared with the one-vector-per-row layout of earlier releases, a result
//! makes one allocation per chunk instead of one per row and iterates adjacent memory. Compared
//! with a single growing vector, a large result never copies itself on growth and holds at most
//! one partly filled chunk of slack. The first chunk starts at four rows and doubles until it is
//! full, so small results stay small.
//!
//! Since Jan 1, 2027 a cell holds no heap data of its own: the TEXT and BLOB payloads of a
//! result are appended to a few shared buffers that only grow, and a cell records where its
//! payload sits. A result of 32 rows with a name each makes one payload allocation instead of
//! 32, and dropping it frees no per-value memory. Rows are read as [`RowView`]s, whose values
//! are [`ValueRef`]s borrowed from the result. See `docs/QUERY_MEMORY.md`.

use std::fmt;
use std::iter::FusedIterator;
use std::slice::ChunksExact;

use pincore::relational::{Value, ValueRef};

use super::chunk_cache::{self, CachePolicy};
use crate::Limits;

/// Target cells per chunk. 4,000 cells (62.5 KiB) keep a full chunk below glibc's default
/// 128 KiB mmap threshold: equal-size chunks above it are mapped and unmapped on every result,
/// which measured slower on Linux in Phase 12G. See `docs/QUERY_MEMORY.md`. Full chunks of rows
/// narrower than this are allocated with exactly this capacity so the result-chunk cache can
/// reuse them for any width.
pub(crate) const CHUNK_VALUES: usize = 4000;

/// First capacity of a result's first payload buffer; later buffers double, up to
/// [`MAX_PAYLOAD_BUFFER`].
const FIRST_PAYLOAD_BUFFER: usize = 512;
/// Largest payload buffer made to hold several values; a longer value gets a buffer of its own.
const MAX_PAYLOAD_BUFFER: usize = 1 << 20;

/// One value of a stored row. TEXT and BLOB payloads live in the result's shared buffers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cell {
    Null,
    Boolean(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt64(u64),
    Float32(f32),
    Float64(f64),
    /// `len` bytes of text buffer `buffer` from `start`.
    Text {
        buffer: u32,
        start: u32,
        len: u32,
    },
    /// `len` bytes of blob buffer `buffer` from `start`.
    Blob {
        buffer: u32,
        start: u32,
        len: u32,
    },
}

// Chunk sizes, the result-chunk cache's byte bounds and `tests/result_cache.rs` count 16-byte
// cells.
const _: () = assert!(size_of::<Cell>() == 16);

/// Append-only payload buffers. A buffer is never grown past its first capacity, so the bytes
/// of earlier values never move.
#[derive(Clone, Debug, Default)]
struct Payloads<T> {
    buffers: Vec<T>,
}

trait Buffer: Default {
    type Item: ?Sized;
    fn with_room(capacity: usize) -> Option<Self>;
    fn room(&self) -> usize;
    fn used(&self) -> usize;
    fn put(&mut self, item: &Self::Item);
    fn size(item: &Self::Item) -> usize;
}

impl Buffer for String {
    type Item = str;
    fn with_room(capacity: usize) -> Option<Self> {
        let mut buffer = String::new();
        buffer.try_reserve_exact(capacity).ok()?;
        Some(buffer)
    }
    fn room(&self) -> usize {
        self.capacity() - self.len()
    }
    fn used(&self) -> usize {
        self.len()
    }
    fn put(&mut self, item: &str) {
        self.push_str(item);
    }
    fn size(item: &str) -> usize {
        item.len()
    }
}

impl Buffer for Vec<u8> {
    type Item = [u8];
    fn with_room(capacity: usize) -> Option<Self> {
        let mut buffer = Vec::new();
        buffer.try_reserve_exact(capacity).ok()?;
        Some(buffer)
    }
    fn room(&self) -> usize {
        self.capacity() - self.len()
    }
    fn used(&self) -> usize {
        self.len()
    }
    fn put(&mut self, item: &[u8]) {
        self.extend_from_slice(item);
    }
    fn size(item: &[u8]) -> usize {
        item.len()
    }
}

impl<T: Buffer> Payloads<T> {
    /// Appends `item` and returns `(buffer, start, len)`, or `None` on overflow or allocation
    /// failure. `first` is a buffer to start with when this is the first payload.
    fn push(
        &mut self,
        item: &T::Item,
        first: impl FnOnce() -> Option<T>,
    ) -> Option<(u32, u32, u32)> {
        let len = T::size(item);
        let len32 = u32::try_from(len).ok()?;
        let fits = self.buffers.last().is_some_and(|last| last.room() >= len);
        if !fits {
            let capacity = match self.buffers.last() {
                None => FIRST_PAYLOAD_BUFFER,
                Some(last) => last.used().saturating_add(last.room()).saturating_mul(2),
            }
            .min(MAX_PAYLOAD_BUFFER)
            .max(len);
            let buffer = match self.buffers.is_empty().then(first).flatten() {
                Some(buffer) if buffer.room() >= len => buffer,
                _ => T::with_room(capacity)?,
            };
            self.buffers.try_reserve(1).ok()?;
            self.buffers.push(buffer);
        }
        let index = u32::try_from(self.buffers.len() - 1).ok()?;
        let buffer = self.buffers.last_mut()?;
        let start = u32::try_from(buffer.used()).ok()?;
        buffer.put(item);
        Some((index, start, len32))
    }
}

/// The stored form of `value`, with any payload appended to the shared buffers, or `None` on
/// overflow or allocation failure. Inlined into the row copy: a value that fits the current
/// text buffer takes no other call.
#[inline(always)]
fn store_cell(
    text: &mut Payloads<String>,
    blobs: &mut Payloads<Vec<u8>>,
    cache: CachePolicy,
    value: ValueRef<'_>,
) -> Option<Cell> {
    Some(match value {
        ValueRef::Null => Cell::Null,
        ValueRef::Boolean(v) => Cell::Boolean(v),
        ValueRef::Int8(v) => Cell::Int8(v),
        ValueRef::Int16(v) => Cell::Int16(v),
        ValueRef::Int32(v) => Cell::Int32(v),
        ValueRef::Int64(v) => Cell::Int64(v),
        ValueRef::UInt64(v) => Cell::UInt64(v),
        ValueRef::Float32(v) => Cell::Float32(v),
        ValueRef::Float64(v) => Cell::Float64(v),
        ValueRef::Text(item) => {
            if let Some(last) = text.buffers.last_mut()
                && last.capacity() - last.len() >= item.len()
            {
                let start = u32::try_from(last.len()).ok()?;
                let len = u32::try_from(item.len()).ok()?;
                last.push_str(item);
                return Some(Cell::Text {
                    buffer: u32::try_from(text.buffers.len() - 1).ok()?,
                    start,
                    len,
                });
            }
            let (buffer, start, len) = text.push(item, || chunk_cache::acquire_text(cache))?;
            Cell::Text { buffer, start, len }
        }
        ValueRef::Blob(item) => {
            let (buffer, start, len) = blobs.push(item, || None)?;
            Cell::Blob { buffer, start, len }
        }
    })
}

/// The rows of a `SELECT` result, in primary-key order.
///
/// Every row has [`width`](Rows::width) values. Rows are read as [`RowView`]s; their values are
/// [`ValueRef`]s borrowed from the result, and [`RowView::to_vec`] or [`Rows::to_vecs`] copy
/// them out as owned [`Value`]s.
#[derive(Clone, Default)]
pub struct Rows {
    width: usize,
    len: usize,
    /// Rows per full chunk; at least one.
    chunk_rows: usize,
    /// Every chunk but the last holds exactly `chunk_rows * width` cells.
    chunks: Vec<Vec<Cell>>,
    text: Payloads<String>,
    blobs: Payloads<Vec<u8>>,
    /// Where full chunks come from and go to; see `chunk_cache`.
    cache: CachePolicy,
}

const DEFAULT_CACHE: CachePolicy = CachePolicy::new(
    Limits::DEFAULT.result_cache_thread_bytes,
    Limits::DEFAULT.result_cache_process_bytes,
);

const fn rows_per_chunk(width: usize) -> usize {
    if width == 0 || width >= CHUNK_VALUES {
        1
    } else {
        CHUNK_VALUES / width
    }
}

impl Rows {
    /// An empty result whose rows will have `width` values. Its chunks use the result-chunk
    /// cache bounds of [`Limits::DEFAULT`].
    pub const fn new(width: usize) -> Self {
        Self::with_cache(width, DEFAULT_CACHE)
    }

    /// An empty result whose full chunks follow the cache bounds of `limits`.
    pub(crate) const fn with_limits(width: usize, limits: &Limits) -> Self {
        Self::with_cache(
            width,
            CachePolicy::new(
                limits.result_cache_thread_bytes,
                limits.result_cache_process_bytes,
            ),
        )
    }

    pub(crate) const fn with_cache(width: usize, cache: CachePolicy) -> Self {
        Self {
            width,
            len: 0,
            chunk_rows: rows_per_chunk(width),
            chunks: Vec::new(),
            text: Payloads {
                buffers: Vec::new(),
            },
            blobs: Payloads {
                buffers: Vec::new(),
            },
            cache,
        }
    }

    /// Builds a result from separate rows. Returns `None` if any row does not have `width`
    /// values or the result cannot be allocated.
    pub fn from_rows(width: usize, rows: impl IntoIterator<Item = Vec<Value>>) -> Option<Self> {
        let mut out = Self::new(width);
        for row in rows {
            out.try_push(row.iter().map(Value::as_ref)).ok()?;
        }
        Some(out)
    }

    /// The value `cell` stands for, borrowed from this result's buffers.
    fn value(&self, cell: Cell) -> ValueRef<'_> {
        match cell {
            Cell::Null => ValueRef::Null,
            Cell::Boolean(v) => ValueRef::Boolean(v),
            Cell::Int8(v) => ValueRef::Int8(v),
            Cell::Int16(v) => ValueRef::Int16(v),
            Cell::Int32(v) => ValueRef::Int32(v),
            Cell::Int64(v) => ValueRef::Int64(v),
            Cell::UInt64(v) => ValueRef::UInt64(v),
            Cell::Float32(v) => ValueRef::Float32(v),
            Cell::Float64(v) => ValueRef::Float64(v),
            // Cells are only made by `cell`, so the ranges exist and fall on the boundaries of
            // the text that was appended. A missing range would be a bug; it reads as empty.
            Cell::Text { buffer, start, len } => ValueRef::Text(
                self.text
                    .buffers
                    .get(buffer as usize)
                    .and_then(|text| text.get(start as usize..(start as usize + len as usize)))
                    .unwrap_or(""),
            ),
            Cell::Blob { buffer, start, len } => ValueRef::Blob(
                self.blobs
                    .buffers
                    .get(buffer as usize)
                    .and_then(|bytes| bytes.get(start as usize..(start as usize + len as usize)))
                    .unwrap_or(&[]),
            ),
        }
    }

    /// Appends one row given as exactly `width` values. On any error (wrong value count,
    /// overflow, allocation failure) no row is added; payload bytes already appended to the
    /// shared buffers stay there unused.
    pub(crate) fn try_push<'v, I>(&mut self, row: I) -> Result<(), RowsFull>
    where
        I: ExactSizeIterator<Item = ValueRef<'v>>,
    {
        if row.len() != self.width {
            return Err(RowsFull);
        }
        let len = self.len.checked_add(1).ok_or(RowsFull)?;
        if self.width > 0 {
            // `chunk_rows * width` is at most `max(CHUNK_VALUES, width)`: no overflow.
            let full = self.chunk_rows * self.width;
            let needs_chunk = self.chunks.last().is_none_or(|chunk| chunk.len() >= full);
            if needs_chunk {
                // The first chunk starts at four rows; later chunks are allocated full.
                let first = self.width.saturating_mul(4);
                let chunk = if self.chunks.is_empty() && first < full {
                    match chunk_cache::acquire_small(self.cache, first) {
                        Some(chunk) => chunk,
                        None => {
                            let mut chunk = Vec::new();
                            chunk.try_reserve_exact(first).map_err(|_| RowsFull)?;
                            chunk
                        }
                    }
                } else {
                    full_chunk(self.cache, full)?
                };
                self.chunks.try_reserve(1).map_err(|_| RowsFull)?;
                self.chunks.push(chunk);
            }
            let cache = self.cache;
            let chunk = self.chunks.last_mut().ok_or(RowsFull)?;
            if chunk.capacity() - chunk.len() < self.width {
                // Only the first chunk grows: double it until a full chunk is needed, then move
                // its cells into a full chunk (from the cache when one is available).
                let target = chunk.capacity().saturating_mul(2);
                if target >= full {
                    let mut grown = full_chunk(cache, full)?;
                    grown.append(chunk);
                    *chunk = grown;
                } else {
                    let target = target.max(chunk.len() + self.width);
                    chunk
                        .try_reserve_exact(target - chunk.len())
                        .map_err(|_| RowsFull)?;
                }
            }
            let at = chunk.len();
            let (text, blobs) = (&mut self.text, &mut self.blobs);
            let mut failed = false;
            chunk.extend(
                row.map(|value| match store_cell(text, blobs, cache, value) {
                    Some(cell) => cell,
                    None => {
                        failed = true;
                        Cell::Null
                    }
                }),
            );
            if failed {
                chunk.truncate(at);
                return Err(RowsFull);
            }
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
    pub fn get(&self, index: usize) -> Option<RowView<'_>> {
        if index >= self.len {
            return None;
        }
        if self.width == 0 {
            return Some(RowView {
                cells: &[],
                rows: self,
            });
        }
        let chunk = self.chunks.get(index / self.chunk_rows)?;
        let start = (index % self.chunk_rows).checked_mul(self.width)?;
        Some(RowView {
            cells: chunk.get(start..start.checked_add(self.width)?)?,
            rows: self,
        })
    }

    /// The first row, if any.
    pub fn first(&self) -> Option<RowView<'_>> {
        self.get(0)
    }

    /// Iterates the rows.
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            current: [].chunks_exact(self.width.max(1)),
            chunks: self.chunks.iter(),
            rows: self,
            remaining: self.len,
        }
    }

    /// Copies the rows into one vector of owned values per row.
    pub fn to_vecs(&self) -> Vec<Vec<Value>> {
        self.iter().map(|row| row.to_vec()).collect()
    }

    /// Copies the rows into one vector of owned values per row and drops the result.
    pub fn into_vecs(self) -> Vec<Vec<Value>> {
        self.to_vecs()
    }
}

/// One row of [`Rows`]: its values, borrowed from the result.
#[derive(Clone, Copy)]
pub struct RowView<'a> {
    cells: &'a [Cell],
    rows: &'a Rows,
}

impl<'a> RowView<'a> {
    /// Number of values.
    pub const fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether the row has no values.
    pub const fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Value `index`, or `None` past the end.
    pub fn get(&self, index: usize) -> Option<ValueRef<'a>> {
        let rows = self.rows;
        self.cells.get(index).map(|&cell| rows.value(cell))
    }

    /// The values, in column order.
    pub fn iter(&self) -> RowValues<'a> {
        (*self).into_iter()
    }

    /// The values copied out as owned [`Value`]s.
    pub fn to_vec(&self) -> Vec<Value> {
        self.iter().map(ValueRef::to_owned).collect()
    }
}

impl<'a> IntoIterator for RowView<'a> {
    type Item = ValueRef<'a>;
    type IntoIter = RowValues<'a>;

    fn into_iter(self) -> RowValues<'a> {
        RowValues {
            cells: self.cells.iter(),
            rows: self.rows,
        }
    }
}

/// The values of a [`RowView`], in column order.
#[derive(Clone)]
pub struct RowValues<'a> {
    cells: std::slice::Iter<'a, Cell>,
    rows: &'a Rows,
}

impl<'a> Iterator for RowValues<'a> {
    type Item = ValueRef<'a>;

    fn next(&mut self) -> Option<ValueRef<'a>> {
        let rows = self.rows;
        self.cells.next().map(|&cell| rows.value(cell))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.cells.size_hint()
    }
}

impl ExactSizeIterator for RowValues<'_> {}
impl FusedIterator for RowValues<'_> {}

impl fmt::Debug for RowValues<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

impl fmt::Debug for RowView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl PartialEq for RowView<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl PartialEq<[Value]> for RowView<'_> {
    fn eq(&self, other: &[Value]) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter().map(Value::as_ref))
    }
}

impl PartialEq<&[Value]> for RowView<'_> {
    fn eq(&self, other: &&[Value]) -> bool {
        *self == **other
    }
}

impl PartialEq<Vec<Value>> for RowView<'_> {
    fn eq(&self, other: &Vec<Value>) -> bool {
        *self == **other
    }
}

impl<const N: usize> PartialEq<[Value; N]> for RowView<'_> {
    fn eq(&self, other: &[Value; N]) -> bool {
        *self == other[..]
    }
}

impl PartialEq<RowView<'_>> for [Value] {
    fn eq(&self, other: &RowView<'_>) -> bool {
        other == self
    }
}

impl PartialEq<RowView<'_>> for Vec<Value> {
    fn eq(&self, other: &RowView<'_>) -> bool {
        other == self
    }
}

/// An empty chunk able to hold `full` cells. Chunks of rows narrower than [`CHUNK_VALUES`] get
/// exactly `CHUNK_VALUES` slots, reused from the thread's cache when it has one.
fn full_chunk(cache: CachePolicy, full: usize) -> Result<Vec<Cell>, RowsFull> {
    if full <= CHUNK_VALUES
        && let Some(chunk) = chunk_cache::acquire(cache)
    {
        return Ok(chunk);
    }
    let capacity = if full <= CHUNK_VALUES {
        CHUNK_VALUES
    } else {
        full
    };
    let mut chunk = Vec::new();
    chunk.try_reserve_exact(capacity).map_err(|_| RowsFull)?;
    Ok(chunk)
}

impl Drop for Rows {
    fn drop(&mut self) {
        chunk_cache::release(self.cache, &mut self.chunks, &mut self.text.buffers);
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

impl PartialEq<Vec<Vec<Value>>> for Rows {
    fn eq(&self, other: &Vec<Vec<Value>>) -> bool {
        self.len == other.len() && self.iter().zip(other).all(|(a, b)| a == *b)
    }
}

impl PartialEq<Rows> for Vec<Vec<Value>> {
    fn eq(&self, other: &Rows) -> bool {
        other == self
    }
}

impl<'a> IntoIterator for &'a Rows {
    type Item = RowView<'a>;
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl IntoIterator for Rows {
    type Item = Vec<Value>;
    type IntoIter = std::vec::IntoIter<Vec<Value>>;

    fn into_iter(self) -> Self::IntoIter {
        self.into_vecs().into_iter()
    }
}

/// Borrowing row iterator of [`Rows`].
#[derive(Clone)]
pub struct Iter<'a> {
    current: ChunksExact<'a, Cell>,
    chunks: std::slice::Iter<'a, Vec<Cell>>,
    rows: &'a Rows,
    remaining: usize,
}

impl fmt::Debug for Iter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Iter")
            .field("remaining", &self.remaining)
            .finish()
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = RowView<'a>;

    fn next(&mut self) -> Option<RowView<'a>> {
        self.remaining = self.remaining.checked_sub(1)?;
        let rows = self.rows;
        if rows.width == 0 {
            return Some(RowView { cells: &[], rows });
        }
        loop {
            if let Some(cells) = self.current.next() {
                return Some(RowView { cells, rows });
            }
            self.current = self.chunks.next()?.chunks_exact(rows.width);
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for Iter<'_> {}
impl FusedIterator for Iter<'_> {}

/// Owning row iterator of [`Rows`]; each item is a newly allocated row vector.
pub type IntoIter = std::vec::IntoIter<Vec<Value>>;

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
        assert_eq!(rows.get(1).unwrap().get(1), Some(ValueRef::Blob(&[0, 1])));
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
                rows.try_push((0..width).map(|c| ValueRef::Int64((r * width + c) as i64)))
                    .unwrap();
            }
            assert_eq!(rows.len(), count);
            assert_eq!(rows.chunks.len(), 4, "width {width}");
            let full = rows_per_chunk(width) * width;
            let capacity = full.max(CHUNK_VALUES);
            assert!(
                rows.chunks[..3]
                    .iter()
                    .all(|c| c.len() == full && c.capacity() == capacity)
            );
            for (r, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), width);
                assert_eq!(row.get(0), Some(ValueRef::Int64((r * width) as i64)));
                assert_eq!(rows.get(r), Some(row));
            }
            assert_eq!(rows.get(count), None);
            let vecs = rows.to_vecs();
            assert_eq!(rows.clone().into_vecs(), vecs);
            assert_eq!(Rows::from_rows(width, vecs).unwrap(), rows);
        }
    }

    #[test]
    fn payloads_stay_put_as_buffers_fill() {
        // Enough text to fill several buffers, one value longer than the largest buffer, and
        // blobs: every value reads back as pushed.
        let mut rows = Rows::new(2);
        let long = "x".repeat(MAX_PAYLOAD_BUFFER + 3);
        let mut expected = Vec::new();
        for i in 0..5000 {
            let text = if i == 2500 {
                long.clone()
            } else {
                format!("name-{i}")
            };
            let blob = vec![i as u8; i % 7];
            rows.try_push([ValueRef::Text(&text), ValueRef::Blob(&blob)].into_iter())
                .unwrap();
            expected.push(vec![Value::Text(text), Value::Blob(blob)]);
        }
        assert!(rows.text.buffers.len() > 2);
        assert!(rows.text.buffers.iter().any(|b| b.len() == long.len()));
        assert_eq!(rows, expected);
        assert_eq!(rows.clone(), expected);
    }

    #[test]
    fn zero_width_rows_keep_their_count() {
        let mut rows = Rows::new(0);
        rows.try_push(std::iter::empty()).unwrap();
        rows.try_push(std::iter::empty()).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.iter().count(), 2);
        assert!(rows.get(1).unwrap().is_empty());
        assert_eq!(rows.into_vecs(), vec![Vec::<Value>::new(), Vec::new()]);
    }

    #[test]
    fn wrong_width_is_rejected_without_change() {
        let mut rows = Rows::new(2);
        assert!(rows.try_push([ValueRef::Int64(1)].into_iter()).is_err());
        assert!(rows.is_empty());
        assert_eq!(rows, Rows::new(2));
        assert!(Rows::from_rows(2, vec![vec![int(1)]]).is_none());
    }

    fn on_fresh_thread<T: Send>(f: impl FnOnce() -> T + Send) -> T {
        std::thread::scope(|scope| scope.spawn(f).join().unwrap())
    }

    fn full_rows(cache: CachePolicy, chunks: usize) -> Rows {
        let mut rows = Rows::with_cache(2, cache);
        for i in 0..(CHUNK_VALUES / 2) * chunks {
            rows.try_push(
                [ValueRef::Int64(i as i64), ValueRef::Text(&format!("v{i}"))].into_iter(),
            )
            .unwrap();
        }
        rows
    }

    const ON: CachePolicy = CachePolicy::new(512 << 10, 1 << 30);

    // `trim_result_cache` is process-wide, so it is tested in `tests/result_cache.rs`, where no
    // other test runs concurrently; calling it here could empty another test's cache mid-check.

    #[test]
    fn dropped_results_leave_at_most_four_empty_chunks() {
        on_fresh_thread(|| {
            drop(full_rows(ON, 6));
            assert_eq!(chunk_cache::local_chunks(), chunk_cache::MAX_THREAD_CHUNKS);
            assert_eq!(
                chunk_cache::local_list_capacity(),
                chunk_cache::MAX_THREAD_CHUNKS
            );
            // Reused chunks are empty, full-capacity and give the same rows.
            let chunk = chunk_cache::acquire(ON).unwrap();
            assert!(chunk.is_empty());
            assert_eq!(chunk.capacity(), CHUNK_VALUES);
            drop(chunk);
            let reused = full_rows(ON, 3);
            assert_eq!(chunk_cache::local_chunks(), 0);
            assert_eq!(reused, full_rows(CachePolicy::DISABLED, 3));
        });
    }

    #[test]
    fn cache_limits_and_disabling_hold() {
        on_fresh_thread(|| {
            drop(full_rows(CachePolicy::DISABLED, 6));
            assert_eq!(chunk_cache::local_chunks(), 0);
            drop(full_rows(
                CachePolicy::new(chunk_cache::CHUNK_BYTES * 2, 1 << 30),
                6,
            ));
            assert_eq!(chunk_cache::local_chunks(), 2);
            // Below one chunk of either limit the cache is off.
            assert!(!CachePolicy::new(chunk_cache::CHUNK_BYTES - 1, 1 << 30).enabled());
            assert!(!CachePolicy::new(1 << 30, chunk_cache::CHUNK_BYTES - 1).enabled());
        });
    }

    #[test]
    fn small_results_bypass_the_full_chunk_cache() {
        on_fresh_thread(|| {
            // A first chunk that never reached full size is not cacheable.
            drop(full_rows(ON, 0));
            let mut small = Rows::with_cache(2, ON);
            small
                .try_push([ValueRef::Int64(1), ValueRef::Null].into_iter())
                .unwrap();
            drop(small);
            assert_eq!(chunk_cache::local_chunks(), 0);
            chunk_cache::acquire_small(ON, 0);
            // into_vecs copies the values out and drops the result, whose full chunks then go
            // to the cache as on any drop.
            assert_eq!(full_rows(ON, 2).into_vecs().len(), CHUNK_VALUES);
            assert_eq!(chunk_cache::local_chunks(), 2);
        });
    }

    fn small_rows(cache: CachePolicy, count: usize) -> Rows {
        let mut rows = Rows::with_cache(3, cache);
        for i in 0..count {
            rows.try_push(
                [
                    ValueRef::Int64(i as i64),
                    ValueRef::Text(&format!("v{i}")),
                    ValueRef::Null,
                ]
                .into_iter(),
            )
            .unwrap();
        }
        rows
    }

    #[test]
    fn a_small_result_leaves_its_chunk_for_the_next() {
        on_fresh_thread(|| {
            drop(small_rows(CachePolicy::DISABLED, 32));
            assert_eq!(chunk_cache::local_small(), None);
            drop(small_rows(ON, 32));
            let kept = chunk_cache::local_small().unwrap();
            assert!((96..=chunk_cache::SMALL_VALUES).contains(&kept));
            // The next small result takes it, empty, and gives the same rows; its drop puts it
            // back.
            let reused = small_rows(ON, 20);
            assert_eq!(chunk_cache::local_small(), None);
            assert_eq!(reused, small_rows(CachePolicy::DISABLED, 20));
            drop(reused);
            assert_eq!(chunk_cache::local_small(), Some(kept));
            // A smaller chunk does not replace a larger one.
            drop(small_rows(ON, 1).clone());
            drop(small_rows(CachePolicy::new(512 << 10, 1 << 30), 1));
            assert_eq!(chunk_cache::local_small(), Some(kept));
            // A result that takes the chunk and grows past the small bound frees it, and a
            // result of several chunks leaves none.
            drop(small_rows(ON, 200));
            assert_eq!(chunk_cache::local_small(), None);
            drop(full_rows(ON, 2));
            assert_eq!(chunk_cache::local_small(), None);
        });
    }
}
