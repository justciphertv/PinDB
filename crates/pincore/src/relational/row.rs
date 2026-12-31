// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

// Errors on the row read path are built only when they happen (`ok_or_else`). `Error` owns
// heap data in some variants, so an eagerly built one is dropped on every row that decodes,
// which cost a scan about 100 instructions per row.
#![allow(clippy::unnecessary_lazy_evaluations)]

use super::key::{self, KeyFormat, NAMESPACE_LEN};
use super::{
    Column, Error, Result, TableDefinition, Value, ValueRef,
    row3::{self, Plan},
    types::{DataType, decode_value},
};
use crate::btree::MAX_VALUE_SIZE;

/// How a database encodes row values. Recorded once per database in the catalog meta
/// record together with the key format; a database never mixes row formats, because row
/// bytes are not self-identifying across them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RowFormat {
    /// Row formats 1 and 2: fixed-width columns, 2-byte offsets, elided leading key columns.
    #[default]
    Current,
    /// Row Format 3 (`docs/research/ROW_FORMAT_V3.md`): compact schema-aware rows. Requires
    /// key format 2. Builds without it reject the database with `UnsupportedFormat(3)`.
    V3,
}

impl RowFormat {
    /// The format `RelationalDatabase::create` records when none is named: the current
    /// format, or format 3 under the qualification-only `test-row-format-3` feature.
    pub const DEFAULT_NEW: Self = if cfg!(any(
        feature = "test-row-format-3",
        feature = "test-leaf-format-2"
    )) {
        Self::V3
    } else {
        Self::Current
    };
}

const FORMAT: u8 = 1;
/// Omits primary-key columns that are rebuilt from the B-tree key.
const FORMAT_ELIDED: u8 = 2;
const HEADER: usize = 2; // format and table-local append-only schema version

#[derive(Clone, Debug)]
struct Slot {
    offset: usize,
    end: usize,
    previous_var: Option<usize>,
    variable: bool,
}

/// A primary-key component at a static offset in the encoded key.
#[derive(Clone, Copy, Debug)]
struct KeyField {
    /// Byte offset in a format-1 key.
    offset: usize,
    /// Component position in the primary key, for format 2, whose widths vary.
    ordinal: usize,
    kind: DataType,
}

#[derive(Clone, Debug)]
pub struct RowLayout {
    definition: TableDefinition,
    versions: Vec<usize>,
    /// Format 1 slots: one per column.
    slots: Vec<Slot>,
    /// Format 2 slots: elided columns have zero width.
    packed: Vec<Slot>,
    /// Per column, the key field that replaces it in format 2.
    elided: Vec<Option<KeyField>>,
    /// Minimum key length a format 2 row requires (key format 1).
    key_len: usize,
    /// Whether writers omit at least one primary-key column from the row.
    elides: bool,
    /// Row Format 3 codec, when the database uses it.
    compact: Option<Plan>,
    /// Null bitmap masks of the columns that may not be NULL in a format 1 row (NOT NULL
    /// columns) and in a format 2 row (also the key-derived ones): one AND per byte decides that
    /// a row has no forbidden NULL.
    forbidden: Vec<u8>,
    forbidden_packed: Vec<u8>,
    /// Positions of the variable-width columns, ascending.
    variables: Vec<usize>,
    /// Identifies this layout's row check on the tree leaves it has checked: nonzero, and
    /// different for every layout built, so a leaf checked under one layout is checked again
    /// under any other (for example after a schema change).
    mark: CheckMark,
}

/// A [`RowLayout`]'s check mark. Its `Debug` form omits the number, so two layouts built from
/// one definition print alike.
#[derive(Clone, Copy)]
struct CheckMark(u64);

impl std::fmt::Debug for CheckMark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CheckMark")
    }
}

/// The next [`RowLayout::mark`]. Starts at 1: 0 means a leaf carries no mark.
fn next_mark() -> CheckMark {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    CheckMark(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// Width of a primary-key component with a static key offset.
fn key_width(kind: DataType) -> Option<usize> {
    match kind {
        DataType::Boolean
        | DataType::Int8
        | DataType::Int16
        | DataType::Int32
        | DataType::Int64
        | DataType::UInt64 => kind.width(),
        _ => None,
    }
}

fn build_slots(columns: &[Column], skipped: &[bool]) -> Vec<Slot> {
    let mut offset = 0;
    let mut previous_var = None;
    columns
        .iter()
        .zip(skipped)
        .map(|(column, &skip)| {
            let (width, variable) = if skip {
                (0, false)
            } else {
                match column.data_type().width() {
                    Some(width) => (width, false),
                    None => (2, true),
                }
            };
            let slot = Slot {
                offset,
                end: offset + width,
                previous_var,
                variable,
            };
            if variable {
                previous_var = Some(offset);
            }
            offset = slot.end;
            slot
        })
        .collect()
}

impl RowLayout {
    pub fn new(definition: TableDefinition) -> Self {
        let count = definition.columns.len();
        Self::with_versions(definition, vec![count])
    }

    pub(crate) fn with_versions(definition: TableDefinition, versions: Vec<usize>) -> Self {
        let columns = definition.columns();
        // Only a leading run of fixed-width key components has a static key offset.
        let mut elided = vec![None; columns.len()];
        let mut key_len = NAMESPACE_LEN;
        let mut elides = false;
        for (ordinal, &position) in definition.primary_key().iter().enumerate() {
            let kind = columns[position].data_type();
            let Some(width) = key_width(kind) else {
                break;
            };
            elided[position] = Some(KeyField {
                offset: key_len,
                ordinal,
                kind,
            });
            key_len += width;
            elides = true;
        }
        if definition.key_format() == KeyFormat::V2 {
            // Widths vary; components are found by walking the key.
            key_len = 0;
        }
        let skipped: Vec<bool> = elided.iter().map(Option::is_some).collect();
        let slots = build_slots(columns, &vec![false; columns.len()]);
        let packed = build_slots(columns, &skipped);
        let compact = (definition.row_format() == RowFormat::V3)
            .then(|| Plan::new(&definition, &versions, false));
        let mut forbidden = vec![0u8; columns.len().div_ceil(8)];
        let mut forbidden_packed = forbidden.clone();
        for (index, column) in columns.iter().enumerate() {
            let bit = 1 << (index % 8);
            if !column.is_nullable() {
                forbidden[index / 8] |= bit;
                forbidden_packed[index / 8] |= bit;
            }
            if elided[index].is_some() {
                forbidden_packed[index / 8] |= bit;
            }
        }
        let variables = slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.variable)
            .map(|(index, _)| index)
            .collect();
        Self {
            definition,
            versions,
            slots,
            packed,
            elided,
            key_len,
            elides,
            compact,
            forbidden,
            forbidden_packed,
            variables,
            mark: next_mark(),
        }
    }

    /// Row Format 3 only: writers add the field-offset table to rows with a body of at most
    /// 255 bytes. Readers accept rows with and without it, so this is not persisted.
    pub fn with_offset_table(mut self, offsets: bool) -> Self {
        self.mark = next_mark();
        self.compact = self.compact.map(|plan| plan.with_offsets(offsets));
        self
    }

    pub fn definition(&self) -> &TableDefinition {
        &self.definition
    }
    pub fn schema_version(&self) -> u8 {
        self.versions().len() as u8
    }
    pub(crate) fn versions(&self) -> &[usize] {
        &self.versions
    }

    /// Whether writers omit at least one primary-key column from the row.
    fn elides(&self) -> bool {
        self.elides
    }

    pub fn encode(&self, values: &[ValueRef<'_>]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.encode_into(values, &mut bytes)?;
        Ok(bytes)
    }

    /// Encodes a prefix of columns and supplies defaults for omitted trailing columns.
    /// Layouts with elided primary-key columns write format 2. On error the reusable
    /// output buffer retains its previous contents.
    pub fn encode_into(&self, values: &[ValueRef<'_>], bytes: &mut Vec<u8>) -> Result<()> {
        if let Some(plan) = &self.compact {
            return plan.encode(&self.definition, values, bytes);
        }
        self.encode_format(values, bytes, self.elides())
    }

    /// Encodes format 1 regardless of elision, for compatibility tests.
    #[cfg(any(test, feature = "fuzzing"))]
    pub(crate) fn encode_legacy(&self, values: &[ValueRef<'_>]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.encode_format(values, &mut bytes, false)?;
        Ok(bytes)
    }

    fn encode_format(
        &self,
        values: &[ValueRef<'_>],
        bytes: &mut Vec<u8>,
        packed: bool,
    ) -> Result<()> {
        let (format, slots) = if packed {
            (FORMAT_ELIDED, &self.packed)
        } else {
            (FORMAT, &self.slots)
        };
        let count = slots.len();
        if values.len() > count {
            return Err(Error::FieldCount);
        }
        let fixed_start = HEADER + count.div_ceil(8);
        let payload_start = fixed_start + slots[count - 1].end;
        let mut total = payload_start;
        for (index, column) in self.definition.columns.iter().enumerate() {
            let value = match values.get(index) {
                Some(value) => *value,
                None => column.missing()?,
            };
            column.validate_value(value)?;
            if slots[index].variable {
                total = total
                    .checked_add(value.encoded_len())
                    .ok_or_else(|| Error::RowTooLarge)?;
            }
        }
        if total > MAX_VALUE_SIZE {
            return Err(Error::RowTooLarge);
        }

        bytes.clear();
        bytes.resize(total, 0);
        bytes[..HEADER].copy_from_slice(&[format, self.schema_version()]);
        let mut end = 0;
        for (index, (column, slot)) in self.definition.columns.iter().zip(slots).enumerate() {
            let value = match values.get(index) {
                Some(value) => *value,
                None => column.missing()?,
            };
            if value == ValueRef::Null {
                bytes[HEADER + index / 8] |= 1 << (index % 8);
            }
            if packed && self.elided[index].is_some() {
                continue;
            }
            let field = fixed_start + slot.offset..fixed_start + slot.end;
            if slot.variable {
                let next = end + value.encoded_len();
                bytes[field].copy_from_slice(&(next as u16).to_le_bytes());
                value.encode(&mut bytes[payload_start + end..payload_start + next]);
                end = next;
            } else {
                value.encode(&mut bytes[field]);
            }
        }
        Ok(())
    }

    /// Validates framing and offsets. Boolean and UTF-8 values are checked on access.
    /// Format 2 rebuilds elided primary-key columns from `key`, the full encoded B-tree
    /// key. Format 1 ignores it.
    /// The mark a scan leaves on a tree leaf once [`RowLayout::decode`] has accepted every row
    /// of this table there.
    pub(crate) fn mark(&self) -> u64 {
        self.mark.0
    }

    /// [`RowLayout::decode`] for a row that `decode` accepted before under this same layout,
    /// from bytes that have not changed since: a row of a leaf a scan marked with
    /// [`RowLayout::mark`]. Skips the checks of the null bitmap and the variable offsets, which
    /// held then and still hold, and builds the same view. Row Format 3 rows are always checked.
    pub(crate) fn decode_checked<'a>(
        &'a self,
        key: &'a [u8],
        bytes: &'a [u8],
    ) -> Result<RowRef<'a>> {
        if self.compact.is_some() {
            return self.decode(key, bytes);
        }
        let [format, version] = bytes
            .first_chunk::<HEADER>()
            .copied()
            .ok_or_else(|| Error::Corrupt("short row header"))?;
        let packed = format == FORMAT_ELIDED;
        let slots = if packed { &self.packed } else { &self.slots };
        let count = *self
            .versions
            .get(usize::from(version.wrapping_sub(1)))
            .ok_or_else(|| Error::Corrupt("unknown row schema version"))?;
        let fixed_start = HEADER + count.div_ceil(8);
        let body_end = fixed_start + slots[count - 1].end;
        let fixed = bytes
            .get(fixed_start..body_end)
            .ok_or_else(|| Error::Corrupt("truncated fixed region"))?;
        Ok(RowRef {
            layout: self,
            key,
            repr: Repr::Legacy(Legacy {
                slots,
                packed,
                count,
                version,
                nulls: &bytes[HEADER..fixed_start],
                fixed,
                payload: &bytes[body_end..],
            }),
        })
    }

    pub fn decode<'a>(&'a self, key: &'a [u8], bytes: &'a [u8]) -> Result<RowRef<'a>> {
        if bytes.len() > MAX_VALUE_SIZE {
            return Err(Error::Corrupt("oversized row"));
        }
        if let Some(plan) = &self.compact {
            return Ok(RowRef {
                layout: self,
                key,
                repr: Repr::Compact(plan.decode(&self.definition, bytes)?),
            });
        }
        let [format, version] = bytes
            .first_chunk::<HEADER>()
            .copied()
            .ok_or_else(|| Error::Corrupt("short row header"))?;
        let packed = match format {
            FORMAT => false,
            FORMAT_ELIDED if self.elides() => {
                if key.len() < self.key_len {
                    return Err(Error::Corrupt("short row key"));
                }
                true
            }
            _ => return Err(Error::UnsupportedFormat(u16::from(format))),
        };
        let slots = if packed { &self.packed } else { &self.slots };
        let slot = version
            .checked_sub(1)
            .ok_or_else(|| Error::Corrupt("zero row schema version"))?;
        let count = *self
            .versions
            .get(usize::from(slot))
            .ok_or_else(|| Error::Corrupt("unknown row schema version"))?;
        let fixed_start = HEADER + count.div_ceil(8);
        // Elided slots end where they start, so the last slot still bounds the fixed region.
        let body_end = fixed_start + slots[count - 1].end;
        let fixed = bytes
            .get(fixed_start..body_end)
            .ok_or_else(|| Error::Corrupt("truncated fixed region"))?;
        let nulls = &bytes[HEADER..fixed_start];
        let payload = &bytes[body_end..];
        let unused = count % 8;
        if unused != 0 && nulls[nulls.len() - 1] >> unused != 0 {
            return Err(Error::Corrupt("reserved null bits"));
        }
        let forbidden = if packed {
            &self.forbidden_packed
        } else {
            &self.forbidden
        };
        // Bits past `count` are reserved and were checked zero above.
        if nulls
            .iter()
            .zip(forbidden)
            .any(|(&byte, &mask)| byte & mask != 0)
        {
            // Report the first fault in column order, as a full check finds it.
            return Err(self.first_fault(slots, nulls, fixed, payload, packed, count));
        }
        let mut prior = 0;
        for &index in &self.variables {
            if index >= count {
                break;
            }
            let null = nulls[index / 8] & (1 << (index % 8)) != 0;
            let end = offset(fixed, slots[index].offset);
            if end < prior || end > payload.len() || (null && end != prior) {
                return Err(Error::Corrupt("out-of-bounds variable offset"));
            }
            prior = end;
        }
        if prior != payload.len() {
            return Err(Error::Corrupt("trailing row bytes"));
        }
        Ok(RowRef {
            layout: self,
            key,
            repr: Repr::Legacy(Legacy {
                slots,
                packed,
                count,
                version,
                nulls,
                fixed,
                payload,
            }),
        })
    }
}

impl RowLayout {
    /// The first fault of a row whose null bitmap has a forbidden NULL, checking each column in
    /// order: a NULL key-derived column, a NULL required column, then its variable offset.
    #[cold]
    fn first_fault(
        &self,
        slots: &[Slot],
        nulls: &[u8],
        fixed: &[u8],
        payload: &[u8],
        packed: bool,
        count: usize,
    ) -> Error {
        let mut prior = 0;
        for (index, slot) in slots[..count].iter().enumerate() {
            let null = nulls[index / 8] & (1 << (index % 8)) != 0;
            if null && packed && self.elided[index].is_some() {
                return Error::Corrupt("NULL in key-derived column");
            }
            if null && !self.definition.columns[index].is_nullable() {
                return Error::Corrupt("NULL in required column");
            }
            if slot.variable {
                let end = offset(fixed, slot.offset);
                if end < prior || end > payload.len() || (null && end != prior) {
                    return Error::Corrupt("out-of-bounds variable offset");
                }
                prior = end;
            }
        }
        Error::Corrupt("NULL in required column")
    }
}

fn offset(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]))
}

fn be<const N: usize>(bytes: &[u8]) -> Result<[u8; N]> {
    bytes
        .try_into()
        .map_err(|_| Error::Corrupt("invalid key width"))
}

/// Decodes one leading fixed-type primary-key component of a format-2 row key.
pub(super) fn take_component(kind: DataType, bytes: &[u8]) -> Result<(ValueRef<'static>, &[u8])> {
    let narrow = |_| Error::Corrupt("key integer out of range");
    Ok(match kind {
        DataType::Boolean => match bytes.split_first() {
            Some((0, rest)) => (ValueRef::Boolean(false), rest),
            Some((1, rest)) => (ValueRef::Boolean(true), rest),
            _ => return Err(Error::Corrupt("invalid key boolean")),
        },
        DataType::Int8 => match bytes.split_first() {
            Some((&byte, rest)) => (ValueRef::Int8((byte ^ 0x80).cast_signed()), rest),
            None => return Err(Error::Corrupt("short row key")),
        },
        DataType::Int16 => {
            let (value, rest) = key::take_svar(bytes)?;
            (ValueRef::Int16(i16::try_from(value).map_err(narrow)?), rest)
        }
        DataType::Int32 => {
            let (value, rest) = key::take_svar(bytes)?;
            (ValueRef::Int32(i32::try_from(value).map_err(narrow)?), rest)
        }
        DataType::Int64 => {
            let (value, rest) = key::take_svar(bytes)?;
            (ValueRef::Int64(value), rest)
        }
        DataType::UInt64 => {
            let (value, rest) = key::take_uvar(bytes)?;
            (ValueRef::UInt64(value), rest)
        }
        _ => return Err(Error::Corrupt("invalid key column")),
    })
}

/// Rebuilds an elided column from a format-2 key by walking the leading components.
fn key_value_v2<'a>(layout: &RowLayout, field: KeyField, key: &[u8]) -> Result<ValueRef<'a>> {
    let rest = match key.split_first() {
        Some((&key::ROW_TAG, rest)) => key::take_uvar(rest)?.1,
        _ => return Err(Error::Corrupt("row key namespace")),
    };
    let columns = layout.definition.columns();
    let mut rest = rest;
    for &position in &layout.definition.primary_key()[..field.ordinal] {
        rest = take_component(columns[position].data_type(), rest)?.1;
    }
    Ok(take_component(field.kind, rest)?.0)
}

/// Inverts the primary-key encoding in `key.rs` for one elided component.
fn key_value<'a>(field: KeyField, key: &[u8]) -> Result<ValueRef<'a>> {
    let width = key_width(field.kind).ok_or_else(|| Error::Corrupt("invalid key column"))?;
    let bytes = key
        .get(field.offset..field.offset + width)
        .ok_or_else(|| Error::Corrupt("short row key"))?;
    Ok(match field.kind {
        DataType::Boolean => match bytes {
            [0] => ValueRef::Boolean(false),
            [1] => ValueRef::Boolean(true),
            _ => return Err(Error::Corrupt("invalid key boolean")),
        },
        DataType::Int8 => ValueRef::Int8((u8::from_be_bytes(be(bytes)?) ^ 0x80).cast_signed()),
        DataType::Int16 => ValueRef::Int16((u16::from_be_bytes(be(bytes)?) ^ 0x8000).cast_signed()),
        DataType::Int32 => {
            ValueRef::Int32((u32::from_be_bytes(be(bytes)?) ^ 0x8000_0000).cast_signed())
        }
        DataType::Int64 => {
            ValueRef::Int64((u64::from_be_bytes(be(bytes)?) ^ 0x8000_0000_0000_0000).cast_signed())
        }
        DataType::UInt64 => ValueRef::UInt64(u64::from_be_bytes(be(bytes)?)),
        _ => return Err(Error::Corrupt("invalid key column")),
    })
}

pub struct RowRef<'a> {
    layout: &'a RowLayout,
    key: &'a [u8],
    repr: Repr<'a>,
}

enum Repr<'a> {
    Legacy(Legacy<'a>),
    Compact(row3::Row<'a>),
}

struct Legacy<'a> {
    slots: &'a [Slot],
    packed: bool,
    count: usize,
    version: u8,
    nulls: &'a [u8],
    fixed: &'a [u8],
    payload: &'a [u8],
}

impl<'a> RowRef<'a> {
    /// The row's full tree key, for tests that write a row's bytes directly.
    #[cfg(test)]
    pub(crate) fn key_for_test(&self) -> &'a [u8] {
        self.key
    }

    pub fn stored_schema_version(&self) -> u8 {
        match &self.repr {
            Repr::Legacy(row) => row.version,
            Repr::Compact(row) => row.version(),
        }
    }

    #[inline]
    pub fn get(&self, index: usize) -> Result<ValueRef<'a>> {
        let row = match &self.repr {
            Repr::Legacy(row) => row,
            Repr::Compact(row) => {
                let plan = self
                    .layout
                    .compact
                    .as_ref()
                    .ok_or_else(|| Error::Corrupt("row"))?;
                return row.get(plan, &self.layout.definition, self.key, index);
            }
        };
        let column = self
            .layout
            .definition
            .columns
            .get(index)
            .ok_or_else(|| Error::ColumnOutOfRange)?;
        if index >= row.count {
            return column.missing();
        }
        if row.nulls[index / 8] & (1 << (index % 8)) != 0 {
            return Ok(ValueRef::Null);
        }
        if row.packed
            && let Some(field) = self.layout.elided[index]
        {
            return match self.layout.definition.key_format() {
                KeyFormat::V1 => key_value(field, self.key),
                KeyFormat::V2 => key_value_v2(self.layout, field, self.key),
            };
        }
        let slot = &row.slots[index];
        let bytes = if slot.variable {
            let start = slot.previous_var.map_or(0, |at| offset(row.fixed, at));
            &row.payload[start..offset(row.fixed, slot.offset)]
        } else {
            &row.fixed[slot.offset..slot.end]
        };
        decode_value(column.data_type(), bytes)
    }

    pub fn to_owned(&self) -> Result<Vec<Value>> {
        self.project(0..self.layout.slots.len())
    }

    pub fn project(&self, columns: impl IntoIterator<Item = usize>) -> Result<Vec<Value>> {
        columns
            .into_iter()
            .map(|index| self.get(index).map(ValueRef::to_owned))
            .collect()
    }
}

/// Fuzzing hooks for catalog encodings. `catalog` is private to this module, so
/// its functions are reached through inherent methods on [`Table`].
#[cfg(feature = "fuzzing")]
impl super::Table {
    pub(crate) fn fuzz_decode(bytes: &[u8]) -> Result<Self> {
        super::catalog::decode_table(bytes, KeyFormat::V1)
    }

    pub(crate) fn fuzz_encode(&self) -> Result<Vec<u8>> {
        super::catalog::encode_table(self)
    }

    pub(crate) fn fuzz_meta(identity: [u8; 16], next: u64) -> Vec<u8> {
        super::catalog::meta(KeyFormat::V1, identity, next)
    }

    pub(crate) fn fuzz_next_id(bytes: &[u8], identity: [u8; 16]) -> Result<u64> {
        super::catalog::next_id(bytes, identity, KeyFormat::V1)
    }

    pub(crate) fn fuzz_name(bytes: &[u8]) -> Result<&str> {
        super::catalog::catalog_name(bytes)
    }

    pub(crate) fn fuzz_id_value(bytes: &[u8]) -> Result<u64> {
        super::catalog::id_value(bytes)
    }
}
