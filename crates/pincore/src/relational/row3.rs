// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

// Errors on the row read path are built only when they happen (`ok_or_else`). `Error` owns
// heap data in some variants, so an eagerly built one is dropped on every row that decodes,
// which cost a scan about 100 instructions per row.
#![allow(clippy::unnecessary_lazy_evaluations)]

//! Row Format 3 (`docs/research/ROW_FORMAT_V3.md`): schema-aware rows with one header byte,
//! null bits only for nullable columns, zigzag/LEB128 integers and LEB128 lengths.
//!
//! ```text
//! row    := header nullbits [offsets] body
//! header := u8: bit 7 = field-offset table present, bits 0..6 = schema version 1..=127
//! ```
//!
//! Fixed-width primary-key columns are not stored; they are read from the B+ tree key with the
//! table descriptor. Text and blob primary-key columns stay in the row, because their key
//! bytes are escaped and a borrowed value could not point into the key. Decoding is strict
//! and fail-closed: every length, offset, bitmap bit and varint is validated before a row is
//! handed out, and no path indexes a slice unchecked.

use super::{
    DataType, Error, Result, TableDefinition, ValueRef,
    key::{self, ROW_TAG},
    row::take_component,
    types::MAX_COLUMNS,
};
use crate::btree::MAX_VALUE_SIZE;

/// Header bit 7: a field-offset table follows the null bitmap.
const OFFSET_FLAG: u8 = 0x80;
/// Highest schema version the 7-bit header field can name.
pub(crate) const MAX_VERSIONS: usize = 127;

/// Sizes that depend on the schema version of a row.
#[derive(Clone, Copy, Debug)]
struct Shape {
    /// The schema version these sizes are for.
    version: u8,
    /// Columns that exist in this version.
    columns: usize,
    /// Stored (non-key) columns among them.
    stored: usize,
    null_bits: usize,
}

impl Shape {
    fn null_bytes(self) -> usize {
        self.null_bits.div_ceil(8)
    }
}

/// Everything the codec derives from a descriptor once.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    /// Column index of each stored column, in declaration order.
    stored: Vec<usize>,
    /// Per column: its stored position.
    ordinal: Vec<Option<usize>>,
    /// Per column: its position in the primary key when the row does not store it.
    key_ordinal: Vec<Option<usize>>,
    /// Per column: its bit in the null bitmap (nullable stored columns only).
    null_bit: Vec<Option<usize>>,
    /// Per schema version (index `version - 1`).
    shapes: Vec<Shape>,
    /// Writers add the field-offset table to rows whose body is at most 255 bytes.
    offsets: bool,
}

fn elidable(kind: DataType) -> bool {
    !matches!(kind, DataType::Text | DataType::Blob)
}

impl Plan {
    pub(crate) fn new(definition: &TableDefinition, versions: &[usize], offsets: bool) -> Self {
        let columns = definition.columns();
        let mut key_ordinal = vec![None; columns.len()];
        for (ordinal, &position) in definition.primary_key().iter().enumerate() {
            if elidable(columns[position].data_type()) {
                key_ordinal[position] = Some(ordinal);
            }
        }
        let mut stored = Vec::new();
        let mut ordinal = vec![None; columns.len()];
        let mut null_bit = vec![None; columns.len()];
        let mut bits = 0;
        for (index, column) in columns.iter().enumerate() {
            if key_ordinal[index].is_some() {
                continue;
            }
            ordinal[index] = Some(stored.len());
            stored.push(index);
            if column.is_nullable() {
                null_bit[index] = Some(bits);
                bits += 1;
            }
        }
        let shapes = versions
            .iter()
            .zip(1u8..)
            .map(|(&count, version)| {
                let stored_n = stored.partition_point(|&index| index < count);
                let null_bits = stored[..stored_n]
                    .iter()
                    .filter(|&&index| null_bit[index].is_some())
                    .count();
                Shape {
                    version,
                    columns: count,
                    stored: stored_n,
                    null_bits,
                }
            })
            .collect();
        Self {
            stored,
            ordinal,
            key_ordinal,
            null_bit,
            shapes,
            offsets,
        }
    }

    pub(crate) fn with_offsets(mut self, offsets: bool) -> Self {
        self.offsets = offsets;
        self
    }

    /// Encodes `values` (a prefix of the columns; defaults fill the rest) at the newest
    /// schema version. `out` keeps its previous contents on error.
    pub(crate) fn encode(
        &self,
        definition: &TableDefinition,
        values: &[ValueRef<'_>],
        out: &mut Vec<u8>,
    ) -> Result<()> {
        let columns = definition.columns();
        let shape = *self
            .shapes
            .last()
            .ok_or_else(|| Error::Corrupt("row schema"))?;
        if values.len() > columns.len() {
            return Err(Error::FieldCount);
        }
        let version = u8::try_from(self.shapes.len()).map_err(|_| Error::LimitExceeded)?;
        let value_at = |index: usize| -> Result<ValueRef<'_>> {
            let column = &columns[index];
            let value = match values.get(index) {
                Some(value) => *value,
                None => column.missing()?,
            };
            column.validate_value(value)?;
            Ok(value)
        };
        let mut body_len = 0usize;
        for (index, ordinal) in self.ordinal.iter().enumerate() {
            let value = value_at(index)?;
            if ordinal.is_some() {
                body_len = body_len
                    .checked_add(encoded_size(value))
                    .ok_or_else(|| Error::RowTooLarge)?;
            }
        }
        let with_offsets = self.offsets && shape.stored > 1 && body_len <= 255;
        let table_len = if with_offsets { shape.stored - 1 } else { 0 };
        let total = 1 + shape.null_bytes() + table_len + body_len;
        if total > MAX_VALUE_SIZE {
            return Err(Error::RowTooLarge);
        }
        out.clear();
        out.reserve(total);
        out.push(version | if with_offsets { OFFSET_FLAG } else { 0 });
        let nulls_at = out.len();
        out.resize(nulls_at + shape.null_bytes(), 0);
        let table_at = out.len();
        out.resize(table_at + table_len, 0);
        let body_at = out.len();
        for (n, &index) in self.stored.iter().enumerate() {
            if with_offsets && n > 0 {
                out[table_at + n - 1] = (out.len() - body_at) as u8;
            }
            let value = value_at(index)?;
            if value == ValueRef::Null {
                if let Some(bit) = self.null_bit[index] {
                    out[nulls_at + bit / 8] |= 1 << (bit % 8);
                }
                continue;
            }
            write_value(value, out);
        }
        Ok(())
    }

    /// Validates the whole row and records where every stored column starts.
    pub(crate) fn decode<'a>(
        &'a self,
        definition: &TableDefinition,
        bytes: &'a [u8],
    ) -> Result<Row<'a>> {
        if bytes.len() > MAX_VALUE_SIZE {
            return Err(Error::Corrupt("oversized row"));
        }
        let header = *bytes
            .first()
            .ok_or_else(|| Error::Corrupt("short row header"))?;
        let version = header & !OFFSET_FLAG;
        let shape = usize::from(version)
            .checked_sub(1)
            .and_then(|slot| self.shapes.get(slot))
            .ok_or_else(|| Error::Corrupt("unknown row schema version"))?;
        let nulls = bytes
            .get(1..1 + shape.null_bytes())
            .ok_or_else(|| Error::Corrupt("short null bitmap"))?;
        let mut at = 1 + shape.null_bytes();
        let table = if header & OFFSET_FLAG != 0 {
            if shape.stored < 2 {
                return Err(Error::Corrupt("offset table without columns"));
            }
            let end = at + shape.stored - 1;
            let table = bytes
                .get(at..end)
                .ok_or_else(|| Error::Corrupt("short offset table"))?;
            at = end;
            Some(table)
        } else {
            None
        };
        let body = &bytes[at..];
        let used = shape.null_bits % 8;
        if used != 0 && nulls.last().is_some_and(|&last| last >> used != 0) {
            return Err(Error::Corrupt("reserved null bits"));
        }
        if table.is_some() && body.len() > 255 {
            return Err(Error::Corrupt("offset table on a long body"));
        }
        let columns = definition.columns();
        let mut starts = [0u16; MAX_COLUMNS];
        let mut pos = 0usize;
        for (n, &index) in self.stored[..shape.stored].iter().enumerate() {
            starts[n] = u16::try_from(pos).map_err(|_| Error::Corrupt("row offset"))?;
            if n > 0
                && let Some(table) = table
                && usize::from(table[n - 1]) != pos
            {
                return Err(Error::Corrupt("offset table disagrees with row"));
            }
            if is_null(nulls, self.null_bit[index]) {
                continue;
            }
            skip_value(columns[index].data_type(), body, &mut pos)?;
        }
        if pos != body.len() {
            return Err(Error::Corrupt("trailing row bytes"));
        }
        Ok(Row {
            shape,
            nulls,
            body,
            starts,
        })
    }
}

fn is_null(nulls: &[u8], bit: Option<usize>) -> bool {
    bit.is_some_and(|bit| {
        nulls
            .get(bit / 8)
            .is_some_and(|b| b & (1 << (bit % 8)) != 0)
    })
}

/// A validated row: where each stored column starts, and its null bitmap. It holds its
/// version's sizes by reference, which keeps it, and every row view, small to move.
pub(crate) struct Row<'a> {
    shape: &'a Shape,
    nulls: &'a [u8],
    body: &'a [u8],
    starts: [u16; MAX_COLUMNS],
}

impl<'a> Row<'a> {
    pub(crate) fn version(&self) -> u8 {
        self.shape.version
    }

    /// Column `index`, which the caller has checked exists in the table.
    pub(crate) fn get(
        &self,
        plan: &Plan,
        definition: &'a TableDefinition,
        key: &[u8],
        index: usize,
    ) -> Result<ValueRef<'a>> {
        let column = definition
            .columns()
            .get(index)
            .ok_or_else(|| Error::ColumnOutOfRange)?;
        if index >= self.shape.columns {
            return column.missing();
        }
        if let Some(Some(ordinal)) = plan.key_ordinal.get(index) {
            return key_value(definition, *ordinal, key);
        }
        if is_null(self.nulls, plan.null_bit[index]) {
            return Ok(ValueRef::Null);
        }
        let n = plan.ordinal[index].ok_or_else(|| Error::Corrupt("row column"))?;
        let mut pos = usize::from(
            *self
                .starts
                .get(n)
                .ok_or_else(|| Error::Corrupt("row column"))?,
        );
        read_value(column.data_type(), self.body, &mut pos)
    }
}

/// Reads one primary-key component of a key-format-2 row key by walking the components
/// before it.
pub(crate) fn key_value<'a>(
    definition: &TableDefinition,
    ordinal: usize,
    key: &[u8],
) -> Result<ValueRef<'a>> {
    let mut rest = match key.split_first() {
        Some((&ROW_TAG, rest)) => key::take_uvar(rest)?.1,
        _ => return Err(Error::Corrupt("row key namespace")),
    };
    let columns = definition.columns();
    let primary = definition.primary_key();
    for &position in primary
        .get(..ordinal)
        .ok_or_else(|| Error::Corrupt("key column"))?
    {
        rest = skip_component(columns[position].data_type(), rest)?;
    }
    let position = *primary
        .get(ordinal)
        .ok_or_else(|| Error::Corrupt("key column"))?;
    Ok(take_component(columns[position].data_type(), rest)?.0)
}

fn skip_component(kind: DataType, bytes: &[u8]) -> Result<&[u8]> {
    if !matches!(kind, DataType::Text | DataType::Blob) {
        return Ok(take_component(kind, bytes)?.1);
    }
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte != 0 {
            at += 1;
            continue;
        }
        match bytes.get(at + 1) {
            Some(0xff) => at += 2,
            Some(0) => return Ok(&bytes[at + 2..]),
            _ => return Err(Error::Corrupt("invalid key terminator")),
        }
    }
    Err(Error::Corrupt("unterminated key component"))
}

fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)).cast_unsigned()
}

fn unzigzag(value: u64) -> i64 {
    (value >> 1).cast_signed() ^ -((value & 1).cast_signed())
}

fn uvar_len(mut value: u64) -> usize {
    let mut n = 1;
    while value >= 0x80 {
        value >>= 7;
        n += 1;
    }
    n
}

fn put_uvar(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value & 0x7f) as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Canonical LEB128: no redundant final zero group, at most 10 bytes, no 64-bit overflow.
fn get_uvar(body: &[u8], pos: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for index in 0..10 {
        let byte = *body
            .get(*pos)
            .ok_or_else(|| Error::Corrupt("truncated varint"))?;
        *pos += 1;
        let low = u64::from(byte & 0x7f);
        if index == 9 && low > 1 {
            return Err(Error::Corrupt("varint overflow"));
        }
        value |= low << (7 * index);
        if byte & 0x80 == 0 {
            if index > 0 && byte == 0 {
                return Err(Error::Corrupt("non-canonical varint"));
            }
            return Ok(value);
        }
    }
    Err(Error::Corrupt("varint too long"))
}

fn encoded_size(value: ValueRef<'_>) -> usize {
    match value {
        ValueRef::Null => 0,
        ValueRef::Boolean(_) | ValueRef::Int8(_) => 1,
        ValueRef::Int16(v) => uvar_len(zigzag(v.into())),
        ValueRef::Int32(v) => uvar_len(zigzag(v.into())),
        ValueRef::Int64(v) => uvar_len(zigzag(v)),
        ValueRef::UInt64(v) => uvar_len(v),
        ValueRef::Float32(_) => 4,
        ValueRef::Float64(_) => 8,
        ValueRef::Text(v) => uvar_len(v.len() as u64) + v.len(),
        ValueRef::Blob(v) => uvar_len(v.len() as u64) + v.len(),
    }
}

fn write_value(value: ValueRef<'_>, out: &mut Vec<u8>) {
    match value {
        ValueRef::Null => {}
        ValueRef::Boolean(v) => out.push(u8::from(v)),
        ValueRef::Int8(v) => out.push(v.cast_unsigned()),
        ValueRef::Int16(v) => put_uvar(out, zigzag(v.into())),
        ValueRef::Int32(v) => put_uvar(out, zigzag(v.into())),
        ValueRef::Int64(v) => put_uvar(out, zigzag(v)),
        ValueRef::UInt64(v) => put_uvar(out, v),
        ValueRef::Float32(v) => out.extend_from_slice(&v.to_le_bytes()),
        ValueRef::Float64(v) => out.extend_from_slice(&v.to_le_bytes()),
        ValueRef::Text(v) => {
            put_uvar(out, v.len() as u64);
            out.extend_from_slice(v.as_bytes());
        }
        ValueRef::Blob(v) => {
            put_uvar(out, v.len() as u64);
            out.extend_from_slice(v);
        }
    }
}

fn take<'a>(body: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8]> {
    let end = pos
        .checked_add(n)
        .ok_or_else(|| Error::Corrupt("row length overflow"))?;
    let slice = body
        .get(*pos..end)
        .ok_or_else(|| Error::Corrupt("truncated column"))?;
    *pos = end;
    Ok(slice)
}

fn length(body: &[u8], pos: &mut usize) -> Result<usize> {
    usize::try_from(get_uvar(body, pos)?).map_err(|_| Error::Corrupt("row length overflow"))
}

/// Validates one value and advances past it. UTF-8 is checked on access, as in format 2.
fn skip_value(kind: DataType, body: &[u8], pos: &mut usize) -> Result<()> {
    match kind {
        DataType::Boolean => {
            if take(body, pos, 1)?[0] > 1 {
                return Err(Error::Corrupt("invalid boolean"));
            }
        }
        DataType::Int8 => {
            take(body, pos, 1)?;
        }
        DataType::Int16 => {
            if get_uvar(body, pos)? > u64::from(u16::MAX) {
                return Err(Error::Corrupt("integer out of range"));
            }
        }
        DataType::Int32 => {
            if get_uvar(body, pos)? > u64::from(u32::MAX) {
                return Err(Error::Corrupt("integer out of range"));
            }
        }
        DataType::Int64 | DataType::UInt64 => {
            get_uvar(body, pos)?;
        }
        DataType::Float32 => {
            take(body, pos, 4)?;
        }
        DataType::Float64 => {
            take(body, pos, 8)?;
        }
        DataType::Text | DataType::Blob => {
            let n = length(body, pos)?;
            take(body, pos, n)?;
        }
    }
    Ok(())
}

fn read_value<'a>(kind: DataType, body: &'a [u8], pos: &mut usize) -> Result<ValueRef<'a>> {
    let narrow = |_| Error::Corrupt("integer out of range");
    Ok(match kind {
        DataType::Boolean => match take(body, pos, 1)?[0] {
            0 => ValueRef::Boolean(false),
            1 => ValueRef::Boolean(true),
            _ => return Err(Error::Corrupt("invalid boolean")),
        },
        DataType::Int8 => ValueRef::Int8(take(body, pos, 1)?[0].cast_signed()),
        DataType::Int16 => {
            ValueRef::Int16(i16::try_from(unzigzag(get_uvar(body, pos)?)).map_err(narrow)?)
        }
        DataType::Int32 => {
            ValueRef::Int32(i32::try_from(unzigzag(get_uvar(body, pos)?)).map_err(narrow)?)
        }
        DataType::Int64 => ValueRef::Int64(unzigzag(get_uvar(body, pos)?)),
        DataType::UInt64 => ValueRef::UInt64(get_uvar(body, pos)?),
        DataType::Float32 => {
            let bytes = take(body, pos, 4)?
                .first_chunk::<4>()
                .ok_or_else(|| Error::Corrupt("truncated column"))?;
            ValueRef::Float32(f32::from_le_bytes(*bytes))
        }
        DataType::Float64 => {
            let bytes = take(body, pos, 8)?
                .first_chunk::<8>()
                .ok_or_else(|| Error::Corrupt("truncated column"))?;
            ValueRef::Float64(f64::from_le_bytes(*bytes))
        }
        DataType::Text => {
            let n = length(body, pos)?;
            let bytes = take(body, pos, n)?;
            ValueRef::Text(std::str::from_utf8(bytes).map_err(|_| Error::Corrupt("invalid UTF-8"))?)
        }
        DataType::Blob => {
            let n = length(body, pos)?;
            ValueRef::Blob(take(body, pos, n)?)
        }
    })
}

#[cfg(feature = "fuzzing")]
pub(crate) mod fuzz {
    //! Fuzz target `row_v3`: the format-3 row decoder with a canonical-re-encoding check.

    use std::sync::OnceLock;

    use super::super::{
        Column, DataType, KeyFormat, RowFormat, RowLayout, TableDefinition, TableId, Value,
        ValueRef, key::PrimaryKey,
    };

    struct Fixture {
        plain: RowLayout,
        offsets: RowLayout,
        sample: Vec<Value>,
    }

    fn fixture(
        columns: Vec<Column>,
        primary: Vec<usize>,
        versions: Option<Vec<usize>>,
        sample: Vec<Value>,
    ) -> Fixture {
        let definition = TableDefinition::new(columns, primary)
            .expect("fixture definition is valid")
            .with_key_format(KeyFormat::V2)
            .with_row_format(RowFormat::V3);
        let plain = match versions {
            Some(versions) => RowLayout::with_versions(definition, versions),
            None => RowLayout::new(definition),
        };
        let offsets = plain.clone().with_offset_table(true);
        Fixture {
            plain,
            offsets,
            sample,
        }
    }

    fn fixtures() -> &'static [Fixture] {
        static FIXTURES: OnceLock<Vec<Fixture>> = OnceLock::new();
        FIXTURES.get_or_init(|| {
            vec![
                fixture(
                    vec![
                        Column::new("id", DataType::Int64),
                        Column::new("name", DataType::Text),
                        Column::new("note", DataType::Text).nullable(),
                        Column::new("flag", DataType::Boolean).nullable(),
                        Column::new("score", DataType::Float64).nullable(),
                        Column::new("count", DataType::UInt64).with_default(Value::UInt64(7)),
                    ],
                    vec![0],
                    None,
                    vec![
                        Value::Int64(42),
                        Value::Text("alpha".into()),
                        Value::Text("n".into()),
                        Value::Boolean(true),
                        Value::Float64(1.5),
                        Value::UInt64(9),
                    ],
                ),
                // Composite key: fixed components elided, the text component stored.
                fixture(
                    vec![
                        Column::new("a", DataType::Int32),
                        Column::new("b", DataType::UInt64),
                        Column::new("c", DataType::Text),
                        Column::new("d", DataType::Int16),
                        Column::new("e", DataType::Blob),
                        Column::new("f", DataType::Int16).nullable(),
                        Column::new("g", DataType::Int8).nullable(),
                    ],
                    vec![0, 1, 2, 3],
                    None,
                    vec![
                        Value::Int32(-3),
                        Value::UInt64(9),
                        Value::Text("p\0k".into()),
                        Value::Int16(-300),
                        Value::Blob(vec![0, 1, 2]),
                        Value::Int16(5),
                        Value::Int8(-1),
                    ],
                ),
                // Only key columns and one nullable value.
                fixture(
                    vec![
                        Column::new("k", DataType::Boolean),
                        Column::new("v", DataType::Int32).nullable(),
                    ],
                    vec![0],
                    None,
                    vec![Value::Boolean(true), Value::Int32(i32::MIN)],
                ),
                // Two schema versions.
                fixture(
                    vec![
                        Column::new("id", DataType::Int16),
                        Column::new("a", DataType::Text),
                        Column::new("b", DataType::Int8).with_default(Value::Int8(7)),
                        Column::new("c", DataType::Blob).nullable(),
                    ],
                    vec![0],
                    Some(vec![2, 4]),
                    vec![
                        Value::Int16(-2),
                        Value::Text("row".into()),
                        Value::Int8(3),
                        Value::Blob(vec![9]),
                    ],
                ),
            ]
        })
    }

    fn canonical_key(fixture: &Fixture) -> Vec<u8> {
        let definition = fixture.plain.definition();
        let components: Vec<ValueRef<'_>> = definition
            .primary_key()
            .iter()
            .map(|&position| fixture.sample[position].as_ref())
            .collect();
        PrimaryKey::fuzz_encode(TableId(7), [7; 16], definition, &components)
            .expect("fixture key encodes")
            .as_bytes()
            .to_vec()
    }

    /// Input: `[fixture, mode, (key length, key)?, row bytes...]`; mode bit 0 takes the key
    /// from the input. Accepted rows must re-encode to the same bytes at the current version.
    pub(crate) fn run(data: &[u8]) -> bool {
        let fixtures = fixtures();
        let fixture = &fixtures[usize::from(data.first().copied().unwrap_or(0)) % fixtures.len()];
        let mode = data.get(1).copied().unwrap_or(0);
        let (key, row): (Vec<u8>, &[u8]) = if mode & 1 != 0 {
            let rest = data.get(3..).unwrap_or(&[]);
            let n = usize::from(data.get(2).copied().unwrap_or(0)).min(rest.len());
            (rest[..n].to_vec(), &rest[n..])
        } else {
            (canonical_key(fixture), data.get(2..).unwrap_or(&[]))
        };
        let layout = if row.first().is_some_and(|h| h & 0x80 != 0) {
            &fixture.offsets
        } else {
            &fixture.plain
        };
        let Ok(decoded) = layout.decode(&key, row) else {
            return false;
        };
        for index in 0..layout.definition().columns().len() {
            let _ = decoded.get(index);
        }
        let Ok(values) = decoded.to_owned() else {
            return false;
        };
        if decoded.stored_schema_version() == layout.schema_version() {
            let refs: Vec<ValueRef<'_>> = values.iter().map(Value::as_ref).collect();
            let again = layout.encode(&refs).expect("an accepted row re-encodes");
            assert_eq!(again, row, "format-3 row is not canonical");
        }
        true
    }

    pub(crate) fn seeds() -> Vec<Vec<u8>> {
        let mut seeds = Vec::new();
        for (index, fixture) in fixtures().iter().enumerate() {
            let index = u8::try_from(index).unwrap_or(0);
            let values: Vec<ValueRef<'_>> = fixture.sample.iter().map(Value::as_ref).collect();
            let key = canonical_key(fixture);
            for layout in [&fixture.plain, &fixture.offsets] {
                let row = layout.encode(&values).expect("fixture row encodes");
                seeds.push([&[index, 0][..], &row].concat());
                let n = u8::try_from(key.len()).unwrap_or(0);
                seeds.push([&[index, 1, n][..], &key, &row].concat());
            }
        }
        seeds
    }
}
