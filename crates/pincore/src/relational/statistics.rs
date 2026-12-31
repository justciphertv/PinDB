// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Table statistics for the query planner (Phase 14E).
//!
//! `ANALYZE` reads one snapshot of a table in a single pass and keeps, in memory only:
//!
//! * the row count;
//! * per column: the NULL count, an estimate of the distinct non-NULL values (a HyperLogLog
//!   sketch, about 2% error), the most common values of a sample and an equi-depth histogram
//!   over a sample of the non-NULL values;
//! * for the primary key and for each ready secondary index: the number of distinct values of
//!   every leading prefix of its columns, among the rows where none of those columns is NULL
//!   (exact for the primary key, which the scan reads in order; estimated for indexes).
//!
//! Memory is bounded whatever the table size: a fixed sample of [`SAMPLE_SIZE`] values per
//! column (TEXT and BLOB values cut to [`SAMPLE_BYTES`]) and one 2 KiB sketch per column and per
//! index prefix.
//!
//! Statistics are never written to the database file. They live in the database handle, are
//! shared by every transaction of it, and are lost when it is dropped. A statistic is used only
//! while the table's column definitions are the ones it was gathered for. Statistics only ever
//! change which plan runs, never what a statement returns; stale statistics give a slower plan.
//! See `docs/STATISTICS.md`.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::{Arc, RwLock};

use super::index::IndexId;
use super::{Result, Table, TableDefinition, Value, ValueRef};

/// Non-NULL values sampled per column for the histogram and the common values.
pub const SAMPLE_SIZE: usize = 2048;
/// Histogram buckets per column, at most.
pub const HISTOGRAM_BUCKETS: usize = 64;
/// Most common values kept per column, at most.
pub const COMMON_VALUES: usize = 16;
/// Bytes of a TEXT or BLOB value kept in a sample. Longer values are cut, which keeps their
/// order against every shorter-or-equal prefix.
pub const SAMPLE_BYTES: usize = 64;

const SKETCH_BITS: u32 = 11;
const SKETCH_REGISTERS: usize = 1 << SKETCH_BITS;

/// What `ANALYZE` learned about one table.
#[derive(Clone, Debug, PartialEq)]
pub struct TableStatistics {
    definition: TableDefinition,
    commit_sequence: u64,
    rows: u64,
    columns: Vec<ColumnStatistics>,
    primary: KeyStatistics,
    indexes: Vec<(IndexId, KeyStatistics)>,
}

impl TableStatistics {
    /// The number of rows in the analyzed snapshot.
    pub fn rows(&self) -> u64 {
        self.rows
    }

    /// The commit sequence of the analyzed snapshot.
    pub fn commit_sequence(&self) -> u64 {
        self.commit_sequence
    }

    /// Statistics of one column, by position.
    pub fn column(&self, position: usize) -> Option<&ColumnStatistics> {
        self.columns.get(position)
    }

    pub fn columns(&self) -> &[ColumnStatistics] {
        &self.columns
    }

    /// Distinct leading prefixes of the primary key.
    pub fn primary_key(&self) -> &KeyStatistics {
        &self.primary
    }

    /// Distinct leading prefixes of a secondary index that was ready when the table was
    /// analyzed.
    pub fn index(&self, id: IndexId) -> Option<&KeyStatistics> {
        self.indexes
            .iter()
            .find_map(|(index, stats)| (*index == id).then_some(stats))
    }

    /// [`Self::index`] by the index's raw id, [`IndexId::get`].
    pub fn index_with_id(&self, id: u64) -> Option<&KeyStatistics> {
        self.indexes
            .iter()
            .find_map(|(index, stats)| (index.get() == id).then_some(stats))
    }

    /// Whether these statistics describe `table`'s current column definitions. Defaults are
    /// compared by their bits, so a NaN default equals itself.
    pub fn describes(&self, table: &Table) -> bool {
        super::migrate::same_definition(&self.definition, table.layout.definition())
    }
}

/// Statistics of one column.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnStatistics {
    nulls: u64,
    distinct: u64,
    common: Vec<(Value, u64)>,
    /// The smallest sampled value that is not a common value, or the column's smallest value
    /// when known: the lower end of the first bucket.
    lowest: Option<Value>,
    histogram: Vec<Bucket>,
    /// The smallest and largest non-NULL values of the column, exact (TEXT and BLOB cut as in
    /// the sample).
    min: Option<Value>,
    max: Option<Value>,
}

/// One equi-depth histogram bucket: the values above the previous bucket's `upper` (or every
/// value, for the first bucket) and at most `upper`. Counts are scaled from the sample to the
/// table and exclude the common values.
#[derive(Clone, Debug, PartialEq)]
pub struct Bucket {
    pub upper: Value,
    pub rows: u64,
    pub distinct: u64,
}

impl ColumnStatistics {
    pub fn nulls(&self) -> u64 {
        self.nulls
    }

    /// Estimated distinct non-NULL values.
    pub fn distinct(&self) -> u64 {
        self.distinct
    }

    /// The most frequent sampled values with their estimated row counts, most frequent first.
    pub fn common_values(&self) -> &[(Value, u64)] {
        &self.common
    }

    pub fn histogram(&self) -> &[Bucket] {
        &self.histogram
    }

    /// The smallest non-NULL value, exact (cut to [`SAMPLE_BYTES`] for TEXT and BLOB).
    pub fn min(&self) -> Option<&Value> {
        self.min.as_ref()
    }

    /// The largest non-NULL value, exact (cut to [`SAMPLE_BYTES`] for TEXT and BLOB).
    pub fn max(&self) -> Option<&Value> {
        self.max.as_ref()
    }

    /// Non-NULL rows: the common values plus the histogram.
    pub fn non_null(&self) -> u64 {
        self.common.iter().map(|(_, rows)| rows).sum::<u64>()
            + self.histogram.iter().map(|bucket| bucket.rows).sum::<u64>()
    }

    /// Estimated rows equal to `value`. NULL equals nothing.
    pub fn equal_rows(&self, value: ValueRef<'_>) -> f64 {
        if matches!(value, ValueRef::Null) {
            return 0.0;
        }
        let value = sample_value(value);
        for (common, rows) in &self.common {
            if common.as_ref().compare(value.as_ref()).ok() == Some(Ordering::Equal) {
                return *rows as f64;
            }
        }
        let bucket = self.histogram.iter().find(|bucket| {
            matches!(
                value.as_ref().compare(bucket.upper.as_ref()),
                Ok(Ordering::Less | Ordering::Equal)
            )
        });
        match bucket {
            Some(bucket) => bucket.rows as f64 / bucket.distinct.max(1) as f64,
            // Above every sampled value: about one row, as for a rare value.
            None => {
                let rest = self
                    .distinct
                    .saturating_sub(self.common.len() as u64)
                    .max(1);
                let rows: u64 = self.histogram.iter().map(|bucket| bucket.rows).sum();
                (rows as f64 / rest as f64).min(1.0)
            }
        }
    }

    /// Estimated rows strictly below `value` (`inclusive`: at most `value`), NULLs excluded.
    pub fn rows_below(&self, value: ValueRef<'_>, inclusive: bool) -> f64 {
        let value = sample_value(value);
        let below = |other: &Value| match other.as_ref().compare(value.as_ref()) {
            Ok(Ordering::Less) => true,
            Ok(Ordering::Equal) => inclusive,
            _ => false,
        };
        let mut rows = 0.0;
        for (common, count) in &self.common {
            if below(common) {
                rows += *count as f64;
            }
        }
        let mut previous = self.lowest.as_ref();
        for bucket in &self.histogram {
            if below(&bucket.upper) {
                rows += bucket.rows as f64;
            } else {
                // `value` falls in this bucket: take part of it, by position between the bounds
                // where the type allows, else half.
                let fraction = previous
                    .and_then(|low| position(low.as_ref(), value.as_ref(), bucket.upper.as_ref()))
                    .unwrap_or(0.5);
                rows += bucket.rows as f64 * fraction;
                break;
            }
            previous = Some(&bucket.upper);
        }
        rows
    }
}

/// Where `value` sits between `low` and `high`, from 0 to 1, for numeric types.
fn position(low: ValueRef<'_>, value: ValueRef<'_>, high: ValueRef<'_>) -> Option<f64> {
    let number = |value: ValueRef<'_>| -> Option<f64> {
        Some(match value {
            ValueRef::Int8(v) => v.into(),
            ValueRef::Int16(v) => v.into(),
            ValueRef::Int32(v) => v.into(),
            ValueRef::Int64(v) => v as f64,
            ValueRef::UInt64(v) => v as f64,
            ValueRef::Float32(v) => v.into(),
            ValueRef::Float64(v) => v,
            _ => return None,
        })
    };
    let (low, value, high) = (number(low)?, number(value)?, number(high)?);
    if high.partial_cmp(&low) != Some(Ordering::Greater) || !value.is_finite() {
        return None;
    }
    Some(((value - low) / (high - low)).clamp(0.0, 1.0))
}

/// Distinct leading prefixes of a key (primary key or index).
#[derive(Clone, Debug, PartialEq)]
pub struct KeyStatistics {
    /// `distinct[i]`: distinct values of the first `i + 1` key columns.
    distinct: Vec<u64>,
    /// `rows[i]`: rows where none of the first `i + 1` key columns is NULL.
    rows: Vec<u64>,
}

impl KeyStatistics {
    /// Distinct values of the first `columns` key columns, among rows where none is NULL.
    pub fn distinct(&self, columns: usize) -> Option<u64> {
        self.distinct.get(columns.checked_sub(1)?).copied()
    }

    /// Rows where none of the first `columns` key columns is NULL.
    pub fn rows(&self, columns: usize) -> Option<u64> {
        self.rows.get(columns.checked_sub(1)?).copied()
    }

    /// Estimated rows per distinct value of the first `columns` key columns.
    pub fn rows_per_value(&self, columns: usize) -> Option<f64> {
        let distinct = self.distinct(columns)?;
        let rows = self.rows(columns)?;
        Some(if distinct == 0 {
            0.0
        } else {
            rows as f64 / distinct as f64
        })
    }
}

/// Statistics shared by every transaction of one database handle.
#[derive(Default)]
pub(crate) struct StatisticsStore {
    /// Whether any table has statistics, so a bind skips the lock when none does.
    any: AtomicBool,
    tables: RwLock<HashMap<u64, Arc<TableStatistics>>>,
}

impl StatisticsStore {
    pub(crate) fn get(&self, table: &Table) -> Option<Arc<TableStatistics>> {
        if !self.any.load(AtomicOrdering::Relaxed) {
            return None;
        }
        let tables = self
            .tables
            .read()
            .unwrap_or_else(|poison| poison.into_inner());
        let stats = tables.get(&table.id.0)?;
        stats.describes(table).then(|| Arc::clone(stats))
    }

    pub(crate) fn put(&self, table: &Table, stats: Arc<TableStatistics>) {
        self.any.store(true, AtomicOrdering::Relaxed);
        self.tables
            .write()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(table.id.0, stats);
    }

    /// Whether statistics are held for the table with this id, whatever its definition.
    #[cfg(test)]
    pub(crate) fn holds(&self, table: u64) -> bool {
        self.tables
            .read()
            .unwrap_or_else(|poison| poison.into_inner())
            .contains_key(&table)
    }

    pub(crate) fn remove(&self, table: u64) {
        self.tables
            .write()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(&table);
    }
}

/// Gathers statistics in one pass over a table's rows, in primary-key order.
pub(crate) struct Collector<'t> {
    table: &'t Table,
    rows: u64,
    columns: Vec<ColumnCollector>,
    /// Ready indexes and their column positions.
    indexes: Vec<IndexCollector>,
    primary_distinct: Vec<u64>,
    primary_previous: Vec<Value>,
    random: u64,
}

/// A ready index: its id, its columns, one sketch per leading prefix and the rows where that
/// prefix has no NULL.
type IndexCollector = (IndexId, Vec<usize>, Vec<Sketch>, Vec<u64>);

struct ColumnCollector {
    nulls: u64,
    sketch: Sketch,
    sample: Vec<Value>,
    seen: u64,
    min: Option<Value>,
    max: Option<Value>,
}

impl<'t> Collector<'t> {
    pub(crate) fn new(table: &'t Table) -> Self {
        let definition = table.layout.definition();
        let columns = definition
            .columns()
            .iter()
            .map(|_| ColumnCollector {
                nulls: 0,
                sketch: Sketch::new(),
                sample: Vec::new(),
                seen: 0,
                min: None,
                max: None,
            })
            .collect();
        let indexes = table
            .indexes
            .iter()
            .filter(|index| index.is_ready())
            .map(|index| {
                let columns = index.columns().to_vec();
                let sketches = columns.iter().map(|_| Sketch::new()).collect();
                let rows = vec![0; columns.len()];
                (index.id, columns, sketches, rows)
            })
            .collect();
        let key_len = definition.primary_key().len();
        Self {
            table,
            rows: 0,
            columns,
            indexes,
            primary_distinct: vec![0; key_len],
            primary_previous: Vec::new(),
            random: 0x0005_eed0_fa11_5eed,
        }
    }

    /// Takes one row, in primary-key order.
    pub(crate) fn add(&mut self, row: &super::RowRef<'_>) -> Result<()> {
        self.rows += 1;
        let definition = self.table.layout.definition();
        let count = definition.columns().len();
        let mut hashes = [0_u64; super::types::MAX_COLUMNS];
        let mut nulls = [false; super::types::MAX_COLUMNS];
        for position in 0..count {
            let value = row.get(position)?;
            let column = &mut self.columns[position];
            if matches!(value, ValueRef::Null) {
                column.nulls += 1;
                nulls[position] = true;
                continue;
            }
            let hash = hash_value(value);
            hashes[position] = hash;
            column.sketch.add(hash);
            column.seen += 1;
            let below = |bound: &Option<Value>, order: Ordering| match bound {
                Some(bound) => value.compare(bound.as_ref()).ok() == Some(order),
                None => true,
            };
            if below(&column.min, Ordering::Less) {
                column.min = Some(sample_value(value));
            }
            if below(&column.max, Ordering::Greater) {
                column.max = Some(sample_value(value));
            }
            if column.sample.len() < SAMPLE_SIZE {
                column.sample.push(sample_value(value));
            } else {
                // Reservoir sampling with a fixed seed: the same table gives the same sample.
                self.random = splitmix(self.random);
                let slot = self.random % column.seen;
                if (slot as usize) < SAMPLE_SIZE {
                    column.sample[slot as usize] = sample_value(value);
                }
            }
        }
        // Primary key: rows arrive in key order, so a prefix is new when it differs from the
        // previous row's.
        let primary = definition.primary_key();
        let mut changed = self.primary_previous.is_empty();
        for (depth, &position) in primary.iter().enumerate() {
            let value = row.get(position)?;
            if !changed {
                let same = self.primary_previous[depth].as_ref().compare(value).ok()
                    == Some(Ordering::Equal);
                changed = !same;
            }
            if changed {
                self.primary_distinct[depth] += 1;
            }
        }
        if changed {
            self.primary_previous.clear();
            for &position in primary {
                self.primary_previous.push(row.get(position)?.to_owned());
            }
        }
        for (_, columns, sketches, rows) in &mut self.indexes {
            let mut combined = 0x1d_c0de_u64;
            for (depth, &position) in columns.iter().enumerate() {
                if nulls[position] {
                    break;
                }
                combined = splitmix(combined ^ hashes[position]);
                sketches[depth].add(combined);
                rows[depth] += 1;
            }
        }
        Ok(())
    }

    pub(crate) fn finish(self, commit_sequence: u64) -> TableStatistics {
        let rows = self.rows;
        let columns = self
            .columns
            .into_iter()
            .map(|column| {
                let non_null = rows - column.nulls;
                let distinct = column
                    .sketch
                    .estimate()
                    .min(non_null)
                    .max(u64::from(non_null > 0));
                let (common, lowest, histogram) = summarize(column.sample, non_null, distinct);
                // The exact minimum starts the first bucket, unless it is a common value.
                let lowest = match (&column.min, lowest) {
                    (Some(min), Some(sampled))
                        if !common.iter().any(|(value, _)| value == min)
                            && min.as_ref().compare(sampled.as_ref()).ok()
                                == Some(Ordering::Less) =>
                    {
                        Some(min.clone())
                    }
                    (_, lowest) => lowest,
                };
                ColumnStatistics {
                    nulls: column.nulls,
                    distinct,
                    common,
                    lowest,
                    histogram,
                    min: column.min,
                    max: column.max,
                }
            })
            .collect();
        let primary = KeyStatistics {
            distinct: self.primary_distinct.clone(),
            rows: vec![rows; self.primary_distinct.len()],
        };
        let indexes = self
            .indexes
            .into_iter()
            .map(|(id, _, sketches, counts)| {
                let distinct = sketches
                    .iter()
                    .zip(&counts)
                    .map(|(sketch, &count)| sketch.estimate().min(count).max(u64::from(count > 0)))
                    .collect();
                (
                    id,
                    KeyStatistics {
                        distinct,
                        rows: counts,
                    },
                )
            })
            .collect();
        TableStatistics {
            definition: self.table.layout.definition().clone(),
            commit_sequence,
            rows,
            columns,
            primary,
            indexes,
        }
    }
}

/// Common values and the equi-depth histogram from a column's sample.
type Summary = (Vec<(Value, u64)>, Option<Value>, Vec<Bucket>);

fn summarize(mut sample: Vec<Value>, non_null: u64, distinct: u64) -> Summary {
    if sample.is_empty() {
        return (Vec::new(), None, Vec::new());
    }
    sample.sort_by(|a, b| a.as_ref().compare(b.as_ref()).unwrap_or(Ordering::Equal));
    let scale = non_null as f64 / sample.len() as f64;
    // Runs of equal values.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start = 0;
    for index in 1..=sample.len() {
        if index == sample.len()
            || sample[index].as_ref().compare(sample[start].as_ref()).ok() != Some(Ordering::Equal)
        {
            runs.push((start, index - start));
            start = index;
        }
    }
    // A value is common when it fills more than one sample slot and more than the average
    // value would.
    let average = sample.len() as f64 / distinct.max(1) as f64;
    let mut frequent: Vec<(usize, usize)> = runs
        .iter()
        .copied()
        .filter(|&(_, len)| len > 1 && len as f64 > average * 1.25)
        .collect();
    frequent.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    frequent.truncate(COMMON_VALUES);
    let common_starts: Vec<usize> = frequent.iter().map(|&(start, _)| start).collect();
    let common: Vec<(Value, u64)> = frequent
        .iter()
        .map(|&(start, len)| {
            (
                sample[start].clone(),
                ((len as f64) * scale).round().max(1.0) as u64,
            )
        })
        .collect();
    let rest: Vec<(usize, usize)> = runs
        .into_iter()
        .filter(|(start, _)| !common_starts.contains(start))
        .collect();
    let remaining: usize = rest.iter().map(|&(_, len)| len).sum();
    let lowest = rest.first().map(|&(start, _)| sample[start].clone());
    let mut histogram = Vec::new();
    if remaining > 0 {
        let common_rows: u64 = common.iter().map(|(_, rows)| rows).sum();
        let rest_rows = non_null.saturating_sub(common_rows) as f64;
        let rest_distinct = distinct.saturating_sub(common.len() as u64).max(1) as f64;
        let target = remaining.div_ceil(HISTOGRAM_BUCKETS).max(1);
        let mut in_bucket = 0;
        let mut values = 0;
        for (position, &(start, len)) in rest.iter().enumerate() {
            in_bucket += len;
            values += 1;
            if in_bucket >= target || position + 1 == rest.len() {
                let share = in_bucket as f64 / remaining as f64;
                let rows = (rest_rows * share).round().max(1.0) as u64;
                // Distinct values in the table behind this bucket: its share of the
                // non-common distinct values, at least the ones sampled.
                let distinct = (rest_distinct * share).round().max(values as f64) as u64;
                histogram.push(Bucket {
                    upper: sample[start].clone(),
                    rows,
                    distinct: distinct.min(rows.max(1)),
                });
                in_bucket = 0;
                values = 0;
            }
        }
    }
    (common, lowest, histogram)
}

/// The value as kept in a sample: TEXT and BLOB cut to [`SAMPLE_BYTES`].
fn sample_value(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Text(text) if text.len() > SAMPLE_BYTES => {
            let mut end = SAMPLE_BYTES;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            Value::Text(text[..end].to_owned())
        }
        ValueRef::Blob(blob) if blob.len() > SAMPLE_BYTES => {
            Value::Blob(blob[..SAMPLE_BYTES].to_vec())
        }
        value => value.to_owned(),
    }
}

/// A HyperLogLog sketch of 2^11 one-byte registers.
#[derive(Clone)]
struct Sketch {
    registers: Box<[u8; SKETCH_REGISTERS]>,
}

impl Sketch {
    fn new() -> Self {
        Self {
            registers: Box::new([0; SKETCH_REGISTERS]),
        }
    }

    fn add(&mut self, hash: u64) {
        let index = (hash >> (64 - SKETCH_BITS)) as usize;
        let rest = (hash << SKETCH_BITS) | (1 << (SKETCH_BITS - 1));
        let rank = rest.leading_zeros() as u8 + 1;
        let register = &mut self.registers[index];
        if rank > *register {
            *register = rank;
        }
    }

    fn estimate(&self) -> u64 {
        let m = SKETCH_REGISTERS as f64;
        let mut sum = 0.0;
        let mut zeros = 0;
        for &register in self.registers.iter() {
            sum += 2_f64.powi(-i32::from(register));
            if register == 0 {
                zeros += 1;
            }
        }
        let alpha = 0.7213 / (1.0 + 1.079 / m);
        let raw = alpha * m * m / sum;
        let estimate = if raw <= 2.5 * m && zeros > 0 {
            // Small range: linear counting is far more accurate.
            m * (m / f64::from(zeros)).ln()
        } else {
            raw
        };
        estimate.round() as u64
    }
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A 64-bit hash of a non-NULL value. Equal values (as SQL compares them within one type) hash
/// equally; floats by their bits, with both zeros made one.
pub(crate) fn hash_value(value: ValueRef<'_>) -> u64 {
    let (tag, word, bytes): (u64, u64, &[u8]) = match value {
        ValueRef::Null => (0, 0, &[]),
        ValueRef::Boolean(v) => (1, v.into(), &[]),
        ValueRef::Int8(v) => (2, v as u64, &[]),
        ValueRef::Int16(v) => (2, v as u64, &[]),
        ValueRef::Int32(v) => (2, v as u64, &[]),
        ValueRef::Int64(v) => (2, v as u64, &[]),
        ValueRef::UInt64(v) => (3, v, &[]),
        ValueRef::Float32(v) => (4, f64::from(v + 0.0).to_bits(), &[]),
        ValueRef::Float64(v) => (4, (v + 0.0).to_bits(), &[]),
        ValueRef::Text(v) => (5, v.len() as u64, v.as_bytes()),
        ValueRef::Blob(v) => (6, v.len() as u64, v),
    };
    let mut hash = splitmix(tag.wrapping_mul(0x100_0000_01b3) ^ word);
    let (chunks, tail) = bytes.as_chunks::<8>();
    for chunk in chunks {
        hash = splitmix(hash ^ u64::from_le_bytes(*chunk));
    }
    if !tail.is_empty() {
        let mut word = [0; 8];
        word[..tail.len()].copy_from_slice(tail);
        hash = splitmix(hash ^ u64::from_le_bytes(word) ^ ((tail.len() as u64) << 56));
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_estimates_within_a_few_percent() {
        for count in [1_u64, 10, 100, 1_000, 10_000, 100_000, 1_000_000] {
            let mut sketch = Sketch::new();
            for value in 0..count {
                sketch.add(hash_value(ValueRef::Int64(value as i64)));
                // Duplicates do not count.
                sketch.add(hash_value(ValueRef::Int64(value as i64)));
            }
            let estimate = sketch.estimate() as f64;
            let error = (estimate - count as f64).abs() / count as f64;
            assert!(error < 0.06, "{count}: estimate {estimate}");
        }
    }

    #[test]
    fn histogram_is_equi_depth_and_keeps_common_values_out() {
        // 10,000 rows: value 7 fills half, the rest are 0..5,000 once each.
        let mut sample: Vec<Value> = (0..1024).map(|v| Value::Int64(v * 5)).collect();
        sample.extend((0..1024).map(|_| Value::Int64(7)));
        let (common, lowest, histogram) = summarize(sample, 10_000, 5_001);
        assert_eq!(lowest, Some(Value::Int64(0)));
        assert_eq!(common.len(), 1);
        assert_eq!(common[0].0, Value::Int64(7));
        assert!((4_900..=5_100).contains(&common[0].1));
        assert!(histogram.len() <= HISTOGRAM_BUCKETS);
        let rows: u64 = histogram.iter().map(|bucket| bucket.rows).sum();
        assert!((4_900..=5_100).contains(&rows), "{rows}");
        let stats = ColumnStatistics {
            nulls: 0,
            distinct: 5_001,
            common,
            lowest,
            histogram,
            min: Some(Value::Int64(0)),
            max: Some(Value::Int64(5_115)),
        };
        assert!((4_900.0..=5_100.0).contains(&stats.equal_rows(ValueRef::Int64(7))));
        let one = stats.equal_rows(ValueRef::Int64(15));
        assert!((0.5..=2.0).contains(&one), "{one}");
        // Half the non-common values are below 2,560, and so is the common value 7.
        let below = stats.rows_below(ValueRef::Int64(2_560), false);
        assert!((7_200.0..=7_800.0).contains(&below), "{below}");
        let below = stats.rows_below(ValueRef::Int64(5), true);
        assert!(below < 10.0, "{below}");
    }

    #[test]
    fn long_text_is_cut_on_a_character_boundary() {
        let text = "é".repeat(40);
        let Value::Text(cut) = sample_value(ValueRef::Text(&text)) else {
            panic!("text");
        };
        assert!(cut.len() <= SAMPLE_BYTES);
        assert!(text.starts_with(&cut));
    }
}
