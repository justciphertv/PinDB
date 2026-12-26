// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

// Errors on the read path are built only when they happen (`ok_or_else`): an eagerly built
// `Error` is dropped on every call that succeeds, and some variants own heap data.
#![allow(clippy::unnecessary_lazy_evaluations)]

//! Secondary index metadata and the ordered index-key encoding.
//!
//! An index entry is a record in the shared B+ tree under its own namespace:
//!
//! ```text
//! 0x21 | big-endian index id | component* | [primary-key suffix]
//! ```
//!
//! Each component is `0x00` for NULL, or `0x01` followed by the same order-preserving,
//! self-delimiting encoding the primary key uses. NULL therefore sorts before every value.
//! The primary-key suffix is the row key without its table namespace. It is omitted from the
//! key of a unique index entry whose components are all non-null; such an entry stores the
//! suffix as its value instead, so two rows with the same indexed values write the same key
//! and the second writer conflicts or fails the uniqueness check.
//!
//! This is key format 1. Key format 2 (`docs/KEY_FORMAT_V2.md`) writes the index id as an
//! order-preserving varint, omits the tag of NOT NULL components, encodes wider integers as
//! varints, and leaves the last text or blob component of a unique entry unterminated.

use std::ops::Bound;

use super::key::{self, KeyFormat, NAMESPACE_LEN};
use super::{DataType, Error, Result, TableDefinition, ValueRef};
use crate::btree::MAX_KEY_SIZE;

pub(crate) const INDEX_TAG: u8 = 0x21;
/// Indexes per table, including those that enforce UNIQUE constraints.
pub const MAX_INDEXES: usize = 16;
/// Columns per index.
pub const MAX_INDEX_COLUMNS: usize = 16;
/// The key encoding written by this version. Recorded per index in the catalog.
pub(crate) const ENCODING: u8 = 1;
const NULL: u8 = 0x00;
const PRESENT: u8 = 0x01;

/// A stable index identifier, allocated from the catalog object sequence and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IndexId(pub(crate) u64);

impl IndexId {
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Whether queries may use an index. Writers maintain entries in both states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexState {
    /// Entries for existing rows may be missing. Never used to answer queries.
    Building,
    /// Every visible row has exactly its entry.
    Ready,
}

/// The columns and uniqueness of a new index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexDefinition {
    pub(crate) columns: Vec<usize>,
    pub(crate) unique: bool,
}

impl IndexDefinition {
    /// Column positions are zero-based, in comparison order.
    pub fn new(columns: Vec<usize>) -> Self {
        Self {
            columns,
            unique: false,
        }
    }

    /// Rejects two rows whose indexed values are all non-null and equal.
    #[must_use]
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    pub fn columns(&self) -> &[usize] {
        &self.columns
    }

    pub fn is_unique(&self) -> bool {
        self.unique
    }

    pub(crate) fn validate(&self, table: &TableDefinition) -> Result<()> {
        if self.columns.is_empty() || self.columns.len() > MAX_INDEX_COLUMNS {
            return Err(Error::InvalidDefinition("invalid index column count"));
        }
        for (index, &position) in self.columns.iter().enumerate() {
            let column = table
                .columns()
                .get(position)
                .ok_or_else(|| Error::ColumnOutOfRange)?;
            if !column.data_type().can_key() {
                return Err(Error::InvalidDefinition(
                    "index column type cannot be indexed",
                ));
            }
            if self.columns[..index].contains(&position) {
                return Err(Error::InvalidDefinition("repeated index column"));
            }
        }
        Ok(())
    }
}

/// An index as recorded in its table's descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub(crate) id: IndexId,
    pub(crate) name: String,
    pub(crate) definition: IndexDefinition,
    pub(crate) state: IndexState,
    /// Created by a UNIQUE table constraint rather than `CREATE INDEX`.
    pub(crate) constraint: bool,
}

impl Index {
    pub fn id(&self) -> IndexId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn definition(&self) -> &IndexDefinition {
        &self.definition
    }
    pub fn columns(&self) -> &[usize] {
        &self.definition.columns
    }
    pub fn is_unique(&self) -> bool {
        self.definition.unique
    }
    pub fn state(&self) -> IndexState {
        self.state
    }
    /// Whether queries may use this index.
    pub fn is_ready(&self) -> bool {
        self.state == IndexState::Ready
    }
    /// Whether this index enforces a UNIQUE table constraint.
    pub fn is_constraint(&self) -> bool {
        self.constraint
    }
}

pub(crate) fn prefix(format: KeyFormat, id: IndexId) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(NAMESPACE_LEN + 16);
    key::put_namespace(format, &mut bytes, INDEX_TAG, id.0);
    bytes
}

/// The key of the unique-form entry whose components equal `equal`, one value per index
/// column, or `None` when no entry can have it: a value is NULL (comparisons never match NULL)
/// or the key is longer than any stored key. Such an entry stores its row's primary-key suffix
/// as its value, so a point read of this key finds the one row `bounds` would select.
pub(crate) fn unique_key(
    index: &Index,
    table: &TableDefinition,
    equal: &[ValueRef<'_>],
) -> Result<Option<Vec<u8>>> {
    let columns = index.columns();
    if !index.is_unique() || equal.len() != columns.len() {
        return Err(Error::FieldCount);
    }
    let format = table.key_format();
    let mut key = prefix(format, index.id);
    for (ordinal, (&position, &value)) in columns.iter().zip(equal).enumerate() {
        if matches!(value, ValueRef::Null) {
            return Ok(None);
        }
        table.columns()[position].validate_value(value)?;
        component_limited(
            format,
            framing(index, table, ordinal, false),
            &mut key,
            value,
            false,
        )?;
    }
    Ok((key.len() <= MAX_KEY_SIZE).then_some(key))
}

/// Exclusive end of every entry of the index.
pub(crate) fn fence(format: KeyFormat, id: IndexId) -> Vec<u8> {
    key::namespace_fence(format, INDEX_TAG, id.0)
}

/// How one entry component is framed.
#[derive(Clone, Copy)]
struct Framing {
    /// Carries the NULL / non-NULL tag. Format 2 omits it for NOT NULL columns.
    tagged: bool,
    /// Text and blob values end with 0x00 0x00. Format 2 omits the terminator of the last
    /// component of a unique entry, whose end is the end of the key.
    terminated: bool,
}

fn framing(index: &Index, table: &TableDefinition, ordinal: usize, null_before: bool) -> Framing {
    let position = index.columns()[ordinal];
    let column = &table.columns()[position];
    match table.key_format() {
        KeyFormat::V1 => Framing {
            tagged: true,
            terminated: true,
        },
        KeyFormat::V2 => Framing {
            tagged: column.is_nullable(),
            terminated: !(index.is_unique()
                && !null_before
                && ordinal + 1 == index.columns().len()
                && matches!(column.data_type(), DataType::Text | DataType::Blob)),
        },
    }
}

fn component(
    format: KeyFormat,
    framing: Framing,
    key: &mut Vec<u8>,
    value: ValueRef<'_>,
) -> Result<bool> {
    component_limited(format, framing, key, value, true)
}

/// As `component`, without the key limit for a search key when `limited` is false.
fn component_limited(
    format: KeyFormat,
    framing: Framing,
    key: &mut Vec<u8>,
    value: ValueRef<'_>,
    limited: bool,
) -> Result<bool> {
    if matches!(value, ValueRef::Null) {
        if !framing.tagged {
            return Err(Error::NullRequired);
        }
        key.push(NULL);
        return Ok(true);
    }
    if framing.tagged {
        key.push(PRESENT);
    }
    key::encode_value_limited(format, key, value, framing.terminated, limited)?;
    Ok(false)
}

/// The entry `(key, value)` of one row. `value` yields a row's column by position and
/// `primary` is the row key without its table namespace.
pub(crate) fn entry<'a>(
    index: &Index,
    table: &TableDefinition,
    value: impl Fn(usize) -> Result<ValueRef<'a>>,
    primary: &[u8],
) -> Result<(Vec<u8>, Vec<u8>)> {
    let format = table.key_format();
    let mut key = Vec::with_capacity(NAMESPACE_LEN + 16 + primary.len());
    key::put_namespace(format, &mut key, INDEX_TAG, index.id.0);
    let mut null = false;
    for (ordinal, &position) in index.columns().iter().enumerate() {
        let value = value(position)?;
        table.columns()[position].validate_value(value)?;
        let framing = framing(index, table, ordinal, null);
        null |= component(format, framing, &mut key, value)?;
    }
    let value = if index.is_unique() && !null {
        primary.to_vec()
    } else {
        key.extend_from_slice(primary);
        Vec::new()
    };
    if key.len() > MAX_KEY_SIZE {
        return Err(Error::KeyTooLarge);
    }
    Ok((key, value))
}

/// Whether the entry key would be the unique, primary-key-free form.
#[cfg(test)]
pub(crate) fn is_unique_form(index: &Index, key: &[u8], table: &TableDefinition) -> Result<bool> {
    if !index.is_unique() {
        return Ok(false);
    }
    let mut parts = Components::new(index, table, key)?;
    let mut null = false;
    for part in &mut parts {
        null |= matches!(part?, Component::Null);
    }
    Ok(!null)
}

/// One decoded index component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Component<'a> {
    Null,
    Value(ValueRef<'a>),
    /// A TEXT or BLOB value containing a 0x00 byte, which the encoding escapes. Read the
    /// value from the row instead.
    Escaped,
}

/// Walks the components of an entry key, validating their framing.
pub struct Components<'a, 'k> {
    kinds: std::slice::Iter<'a, usize>,
    table: &'a TableDefinition,
    rest: &'k [u8],
    /// The index whose entry this is; `None` for a primary-key suffix, whose components
    /// carry no NULL tag and are always terminated.
    index: Option<&'a Index>,
    ordinal: usize,
    null: bool,
}

impl<'a, 'k> Components<'a, 'k> {
    pub(crate) fn new(index: &'a Index, table: &'a TableDefinition, key: &'k [u8]) -> Result<Self> {
        let format = table.key_format();
        if !key::in_namespace(format, INDEX_TAG, index.id.0, key) {
            return Err(Error::Corrupt("index entry namespace"));
        }
        let len = key::namespace_len(format, index.id.0);
        Ok(Self {
            kinds: index.columns().iter(),
            table,
            rest: &key[len..],
            index: Some(index),
            ordinal: 0,
            null: false,
        })
    }

    /// Walks the components of a primary-key suffix (a row key without its namespace).
    pub(crate) fn primary(table: &'a TableDefinition, suffix: &'k [u8]) -> Self {
        Self {
            kinds: table.primary_key().iter(),
            table,
            rest: suffix,
            index: None,
            ordinal: 0,
            null: false,
        }
    }

    /// The bytes after the last component: the primary-key suffix, if the entry has one.
    pub(crate) fn rest(&self) -> &'k [u8] {
        self.rest
    }

    fn take(&mut self, n: usize) -> Result<&'k [u8]> {
        let (value, rest) = self
            .rest
            .split_at_checked(n)
            .ok_or_else(|| Error::Corrupt("truncated index component"))?;
        self.rest = rest;
        Ok(value)
    }

    fn variable(&mut self, terminated: bool) -> Result<(&'k [u8], bool)> {
        let bytes = self.rest;
        let mut at = 0;
        let mut escaped = false;
        if !terminated {
            // The value runs to the end of the key; only 0x00 0xFF escapes may appear.
            while at < bytes.len() {
                match bytes.get(at..at + 2) {
                    _ if bytes[at] != 0 => at += 1,
                    Some([0, 0xff]) => {
                        escaped = true;
                        at += 2;
                    }
                    _ => return Err(Error::Corrupt("invalid index escape")),
                }
            }
            self.rest = &[];
            return Ok((bytes, escaped));
        }
        loop {
            match bytes.get(at..at + 2) {
                Some([0, 0]) => break,
                Some([0, 0xff]) => {
                    escaped = true;
                    at += 2;
                }
                Some([0, _]) => return Err(Error::Corrupt("invalid index escape")),
                Some(_) => at += 1,
                None => return Err(Error::Corrupt("unterminated index component")),
            }
        }
        self.rest = &bytes[at + 2..];
        Ok((&bytes[..at], escaped))
    }

    fn decode(&mut self, kind: DataType, terminated: bool) -> Result<Component<'k>> {
        fn be<const N: usize>(bytes: &[u8]) -> [u8; N] {
            bytes.try_into().expect("width checked by take")
        }
        if self.table.key_format() == KeyFormat::V2 {
            let signed = |this: &mut Self| -> Result<i64> {
                let (value, rest) = key::take_svar(this.rest)?;
                this.rest = rest;
                Ok(value)
            };
            let narrow = |_| Error::Corrupt("index integer out of range");
            match kind {
                DataType::Int16 => {
                    return Ok(Component::Value(ValueRef::Int16(
                        i16::try_from(signed(self)?).map_err(narrow)?,
                    )));
                }
                DataType::Int32 => {
                    return Ok(Component::Value(ValueRef::Int32(
                        i32::try_from(signed(self)?).map_err(narrow)?,
                    )));
                }
                DataType::Int64 => return Ok(Component::Value(ValueRef::Int64(signed(self)?))),
                DataType::UInt64 => {
                    let (value, rest) = key::take_uvar(self.rest)?;
                    self.rest = rest;
                    return Ok(Component::Value(ValueRef::UInt64(value)));
                }
                _ => {}
            }
        }
        Ok(Component::Value(match kind {
            DataType::Boolean => match self.take(1)? {
                [0] => ValueRef::Boolean(false),
                [1] => ValueRef::Boolean(true),
                _ => return Err(Error::Corrupt("invalid index boolean")),
            },
            DataType::Int8 => ValueRef::Int8((self.take(1)?[0] ^ 0x80).cast_signed()),
            DataType::Int16 => {
                ValueRef::Int16((u16::from_be_bytes(be(self.take(2)?)) ^ 0x8000).cast_signed())
            }
            DataType::Int32 => {
                ValueRef::Int32((u32::from_be_bytes(be(self.take(4)?)) ^ 0x8000_0000).cast_signed())
            }
            DataType::Int64 => ValueRef::Int64(
                (u64::from_be_bytes(be(self.take(8)?)) ^ 0x8000_0000_0000_0000).cast_signed(),
            ),
            DataType::UInt64 => ValueRef::UInt64(u64::from_be_bytes(be(self.take(8)?))),
            DataType::Text => match self.variable(terminated)? {
                (_, true) => return Ok(Component::Escaped),
                (bytes, false) => ValueRef::Text(
                    std::str::from_utf8(bytes).map_err(|_| Error::Corrupt("invalid UTF-8"))?,
                ),
            },
            DataType::Blob => match self.variable(terminated)? {
                (_, true) => return Ok(Component::Escaped),
                (bytes, false) => ValueRef::Blob(bytes),
            },
            DataType::Float32 | DataType::Float64 => {
                return Err(Error::Corrupt("float index column"));
            }
        }))
    }
}

impl<'k> Iterator for Components<'_, 'k> {
    type Item = Result<Component<'k>>;

    fn next(&mut self) -> Option<Self::Item> {
        let &position = self.kinds.next()?;
        let kind = self.table.columns()[position].data_type();
        let Some(index) = self.index else {
            return Some(self.decode(kind, true));
        };
        let framing = framing(index, self.table, self.ordinal, self.null);
        self.ordinal += 1;
        if !framing.tagged {
            return Some(self.decode(kind, framing.terminated));
        }
        Some(match self.take(1) {
            Ok([NULL]) => {
                self.null = true;
                Ok(Component::Null)
            }
            Ok([PRESENT]) => self.decode(kind, framing.terminated),
            Ok(_) => Err(Error::Corrupt("invalid index null tag")),
            Err(error) => Err(error),
        })
    }
}

/// Returns the primary-key suffix of an entry, validating its framing.
pub(crate) fn primary<'k>(
    index: &Index,
    table: &TableDefinition,
    key: &'k [u8],
    value: &'k [u8],
) -> Result<&'k [u8]> {
    visit_primary(index, table, key, value, |_| {})
}

/// Locate the row key and pass each decoded index column to the caller.
/// The caller must wait for successful framing validation before using them.
pub(crate) fn visit_primary<'k>(
    index: &Index,
    table: &TableDefinition,
    key: &'k [u8],
    value: &'k [u8],
    mut visit: impl FnMut(Component<'k>),
) -> Result<&'k [u8]> {
    let mut parts = Components::new(index, table, key)?;
    let mut null = false;
    for part in &mut parts {
        let component = part?;
        null |= matches!(component, Component::Null);
        visit(component);
    }
    let suffix = parts.rest();
    let primary = if index.is_unique() && !null {
        if !suffix.is_empty() {
            return Err(Error::Corrupt("unique index entry has a key suffix"));
        }
        value
    } else {
        if !value.is_empty() {
            return Err(Error::Corrupt("index entry has an unexpected value"));
        }
        suffix
    };
    if primary.is_empty() {
        return Err(Error::Corrupt("index entry without a primary key"));
    }
    Ok(primary)
}

/// Most components of an entry [`IntegerEntries`] decodes.
pub(crate) const MAX_INTEGER_PARTS: usize = 8;

#[derive(Clone, Copy)]
struct IntegerPart {
    kind: DataType,
    /// Carries the NULL / non-NULL tag.
    tagged: bool,
}

/// Decodes format-2 entries made only of integers, with everything the descriptor decides
/// resolved once per scan. It accepts a subset of what [`visit_primary`] and
/// [`Components::primary`] accept, with equal values; any other entry, valid or damaged, is
/// left to them.
pub(crate) struct IntegerEntries {
    namespace: Vec<u8>,
    parts: [IntegerPart; MAX_INTEGER_PARTS],
    columns: usize,
    len: usize,
    unique: bool,
}

impl IntegerEntries {
    /// `None` when the entries need the general decoder.
    pub(crate) fn new(index: &Index, table: &TableDefinition) -> Option<Self> {
        let columns = index.columns().len();
        let len = columns + table.primary_key().len();
        if table.key_format() != KeyFormat::V2 || len > MAX_INTEGER_PARTS {
            return None;
        }
        let mut parts = [IntegerPart {
            kind: DataType::Int64,
            tagged: false,
        }; MAX_INTEGER_PARTS];
        let positions = index.columns().iter().chain(table.primary_key());
        for (ordinal, (part, &position)) in parts.iter_mut().zip(positions).enumerate() {
            let column = &table.columns()[position];
            let kind = column.data_type();
            if !matches!(
                kind,
                DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64
            ) {
                return None;
            }
            *part = IntegerPart {
                kind,
                tagged: ordinal < columns && column.is_nullable(),
            };
        }
        Some(Self {
            namespace: prefix(KeyFormat::V2, index.id),
            parts,
            columns,
            len,
            unique: index.is_unique(),
        })
    }

    /// Fills `values` with the index columns, then the primary key. `None`, with `values` in
    /// any state, sends the entry to the general decoder.
    #[inline]
    pub(crate) fn decode<'v>(
        &self,
        key: &[u8],
        value: &[u8],
        values: &'v mut [ValueRef<'static>; MAX_INTEGER_PARTS],
    ) -> Option<&'v [ValueRef<'static>]> {
        let mut rest = key.strip_prefix(self.namespace.as_slice())?;
        for (ordinal, (slot, part)) in values
            .iter_mut()
            .zip(&self.parts)
            .take(self.len)
            .enumerate()
        {
            if ordinal == self.columns && self.unique {
                // A unique entry without NULLs stores its primary key as the value.
                if !rest.is_empty() {
                    return None;
                }
                rest = value;
            }
            if part.tagged {
                // A NULL changes where a unique entry keeps its primary key.
                rest = rest.strip_prefix(&[PRESENT])?;
            }
            if part.kind == DataType::UInt64 {
                let (value, after) = key::take_uvar(rest).ok()?;
                *slot = ValueRef::UInt64(value);
                rest = after;
                continue;
            }
            let (value, after) = key::take_svar(rest).ok()?;
            *slot = match part.kind {
                DataType::Int16 => ValueRef::Int16(value.try_into().ok()?),
                DataType::Int32 => ValueRef::Int32(value.try_into().ok()?),
                _ => ValueRef::Int64(value),
            };
            rest = after;
        }
        // Bytes left over are for the general decoder to judge.
        (rest.is_empty() && (self.unique || value.is_empty())).then(|| &values[..self.len])
    }
}

/// Encoded bounds selecting the entries whose leading components equal `equal`, further
/// restricted on the next column by `lower` and `upper`.
///
/// Comparisons never match NULL, so a NULL in `equal` or a bound selects nothing (`None`),
/// and a one-sided bound excludes NULL values of the bounded column.
/// Encoded lower and upper key bounds.
pub(crate) type KeyRange = (Bound<Vec<u8>>, Bound<Vec<u8>>);

pub(crate) fn bounds(
    index: &Index,
    table: &TableDefinition,
    equal: &[ValueRef<'_>],
    lower: Bound<ValueRef<'_>>,
    upper: Bound<ValueRef<'_>>,
) -> Result<Option<KeyRange>> {
    let columns = index.columns();
    let ranged = !matches!((lower, upper), (Bound::Unbounded, Bound::Unbounded));
    if equal.len() > columns.len() || (ranged && equal.len() == columns.len()) {
        return Err(Error::FieldCount);
    }
    let check = |position: usize, value: ValueRef<'_>| -> Result<bool> {
        if matches!(value, ValueRef::Null) {
            return Ok(false);
        }
        table.columns()[position].validate_value(value)?;
        Ok(true)
    };
    let format = table.key_format();
    let floor = key::namespace_len(format, index.id.0);
    let mut base = prefix(format, index.id);
    for (ordinal, (&position, &value)) in columns.iter().zip(equal).enumerate() {
        if !check(position, value)? {
            return Ok(None);
        }
        component_limited(
            format,
            framing(index, table, ordinal, false),
            &mut base,
            value,
            false,
        )?;
    }
    // No stored entry is longer than the key limit, so none starts with a longer prefix.
    if base.len() > MAX_KEY_SIZE {
        return Ok(None);
    }
    // The smallest key after every key that starts with `bytes`. An unterminated last
    // component is not self-delimiting, so its "every extension" is instead every longer
    // value, and the bound past exactly `bytes` is `bytes` followed by 0x00.
    let past =
        |bytes: Vec<u8>| key::successor(bytes, floor).unwrap_or_else(|| fence(format, index.id));
    let next_after = |mut bytes: Vec<u8>| {
        bytes.push(0);
        bytes
    };
    if !ranged {
        let open = equal.len() == columns.len()
            && !framing(index, table, columns.len() - 1, false).terminated;
        let end = if open {
            next_after(base.clone())
        } else {
            past(base.clone())
        };
        return Ok(Some((Bound::Included(base), Bound::Excluded(end))));
    }
    let next = columns[equal.len()];
    let next_framing = framing(index, table, equal.len(), false);
    let past_value = |key: Vec<u8>| {
        if next_framing.terminated {
            past(key)
        } else {
            next_after(key)
        }
    };
    let at = |value: ValueRef<'_>| -> Result<Option<Vec<u8>>> {
        if !check(next, value)? {
            return Ok(None);
        }
        let mut key = base.clone();
        component_limited(format, next_framing, &mut key, value, false)?;
        Ok(Some(key))
    };
    let lower = match lower {
        Bound::Unbounded => {
            let mut key = base.clone();
            if next_framing.tagged {
                key.push(PRESENT);
            }
            Bound::Included(key)
        }
        Bound::Included(value) => match at(value)? {
            Some(key) => Bound::Included(key),
            None => return Ok(None),
        },
        Bound::Excluded(value) => match at(value)? {
            Some(key) => Bound::Included(past_value(key)),
            None => return Ok(None),
        },
    };
    let upper = match upper {
        Bound::Unbounded => Bound::Excluded(past(base)),
        Bound::Included(value) => match at(value)? {
            Some(key) => Bound::Excluded(past_value(key)),
            None => return Ok(None),
        },
        Bound::Excluded(value) => match at(value)? {
            Some(key) => Bound::Excluded(key),
            None => return Ok(None),
        },
    };
    Ok(Some((key::clamp_lower(lower), key::clamp_upper(upper))))
}

/// Fuzzing hooks for format-2 index entries: decode, validate framing, recover the primary
/// key, and require any accepted entry to re-encode to exactly the same bytes.
#[cfg(feature = "fuzzing")]
pub(crate) mod fuzz {
    use super::*;
    use crate::relational::{Column, Value};

    /// The index id every fuzzed entry uses; its namespace is `0x21 02 01 2C`.
    const INDEX: IndexId = IndexId(300);

    /// Index shapes over [`table`], by column position: every keyable type nullable and
    /// NOT NULL, and a mixed composite.
    const SHAPES: [&[usize]; 16] = [
        &[1],
        &[2],
        &[3],
        &[4],
        &[5],
        &[6],
        &[7],
        &[8],
        &[9],
        &[10],
        &[11],
        &[12],
        &[13],
        &[14],
        &[15],
        &[14, 6, 11, 15],
    ];

    /// `id INT64` primary key, columns 1..=8 nullable and 9..=16 NOT NULL.
    pub(crate) fn table() -> TableDefinition {
        let kinds = [
            DataType::Int8,
            DataType::Int16,
            DataType::Int32,
            DataType::UInt64,
            DataType::Boolean,
            DataType::Text,
            DataType::Blob,
            DataType::Int64,
        ];
        let mut columns = vec![Column::new("id", DataType::Int64)];
        for (n, kind) in kinds.into_iter().enumerate() {
            columns.push(Column::new(format!("c{n}"), kind).nullable());
        }
        for (n, kind) in kinds.into_iter().enumerate() {
            columns.push(Column::new(format!("n{n}"), kind));
        }
        TableDefinition::new(columns, vec![0])
            .expect("fixture table is valid")
            .with_key_format(KeyFormat::V2)
    }

    fn index(selector: u8) -> Index {
        let shape = SHAPES[usize::from(selector >> 1) % SHAPES.len()];
        Index {
            id: INDEX,
            name: "fuzz".into(),
            definition: IndexDefinition {
                columns: shape.to_vec(),
                unique: selector & 1 != 0,
            },
            state: IndexState::Ready,
            constraint: false,
        }
    }

    /// Input: `selector | split | bytes`. The low bit of `selector` makes the index unique
    /// and the next bits pick its shape. Unless bit 7 is set the namespace is prepended,
    /// so mutations reach the components. `bytes[..split]` is the key, the rest its value.
    pub(crate) fn run(data: &[u8]) -> bool {
        let table = table();
        let selector = data.first().copied().unwrap_or(0);
        let split = usize::from(data.get(1).copied().unwrap_or(0));
        let rest = data.get(2..).unwrap_or(&[]);
        let (body, value) = rest.split_at(split.min(rest.len()));
        let mut key = Vec::with_capacity(body.len() + 4);
        if selector & 0x80 == 0 {
            key.extend(prefix(KeyFormat::V2, INDEX));
        }
        key.extend_from_slice(body);
        let index = index(selector);
        varints(rest);
        decode(&index, &table, &key, value)
    }

    fn decode(index: &Index, table: &TableDefinition, key: &[u8], value: &[u8]) -> bool {
        let Ok(parts) =
            Components::new(index, table, key).and_then(|parts| parts.collect::<Result<Vec<_>>>())
        else {
            return false;
        };
        let Ok(primary) = super::primary(index, table, key, value) else {
            return false;
        };
        let mut row_key = Components::primary(table, primary);
        let Some(Ok(Component::Value(ValueRef::Int64(id)))) = row_key.next() else {
            return false;
        };
        if !row_key.rest().is_empty() {
            return false;
        }
        let mut canonical = Vec::new();
        key::encode_value(KeyFormat::V2, &mut canonical, ValueRef::Int64(id))
            .expect("int64 encodes");
        assert_eq!(canonical, primary, "primary key suffix is not canonical");
        if parts.contains(&Component::Escaped) {
            // The escaped bytes are only readable from the row; framing was validated.
            return true;
        }
        let lookup = |column: usize| -> Result<ValueRef<'_>> {
            let ordinal = index
                .columns()
                .iter()
                .position(|&c| c == column)
                .expect("entry asks only for indexed columns");
            Ok(match parts[ordinal] {
                Component::Value(value) => value,
                _ => ValueRef::Null,
            })
        };
        let (again, stored) =
            entry(index, table, lookup, primary).expect("an accepted entry re-encodes");
        assert_eq!(again, key, "index entry key is not canonical for {parts:?}");
        assert_eq!(
            stored, value,
            "index entry value is not canonical for {parts:?}"
        );
        true
    }

    /// Accepted varints re-encode to the bytes they consumed, and byte order of two
    /// accepted encodings equals value order.
    fn varints(bytes: &[u8]) {
        if let Ok((value, rest)) = key::take_uvar(bytes) {
            let mut again = Vec::new();
            key::put_uvar(&mut again, value);
            assert_eq!(
                again,
                bytes[..bytes.len() - rest.len()],
                "uvar is not canonical"
            );
            if let Ok((next, _)) = key::take_uvar(rest) {
                let mut other = Vec::new();
                key::put_uvar(&mut other, next);
                assert_eq!(again.cmp(&other), value.cmp(&next), "uvar order");
            }
        }
        if let Ok((value, rest)) = key::take_svar(bytes) {
            let mut again = Vec::new();
            key::put_svar(&mut again, value);
            assert_eq!(
                again,
                bytes[..bytes.len() - rest.len()],
                "svar is not canonical"
            );
            if let Ok((next, _)) = key::take_svar(rest) {
                let mut other = Vec::new();
                key::put_svar(&mut other, next);
                assert_eq!(again.cmp(&other), value.cmp(&next), "svar order");
            }
        }
    }

    /// Valid entries for every shape, unique and not, including NULLs, empty and
    /// zero-containing text and blobs, and integers at encoding-width boundaries.
    pub(crate) fn seeds() -> Vec<Vec<u8>> {
        let table = table();
        let ints = [
            0i64,
            -1,
            1,
            127,
            128,
            -128,
            -129,
            255,
            256,
            i64::MIN,
            i64::MAX,
        ];
        let texts: [&[u8]; 4] = [b"", b"a", b"ab\0c", b"\xff\0"];
        let mut seeds = Vec::new();
        for selector in 0..(SHAPES.len() as u8 * 2) {
            let index = index(selector);
            for (n, &int) in ints.iter().enumerate() {
                let bytes = texts[n % texts.len()];
                let row: Vec<Value> = table
                    .columns()
                    .iter()
                    .enumerate()
                    .map(|(position, column)| {
                        if position == 0 {
                            return Value::Int64(int);
                        }
                        if column.is_nullable() && n % 3 == 1 {
                            return Value::Null;
                        }
                        match column.data_type() {
                            DataType::Int8 => Value::Int8(int as i8),
                            DataType::Int16 => Value::Int16(int as i16),
                            DataType::Int32 => Value::Int32(int as i32),
                            DataType::Int64 => Value::Int64(int),
                            DataType::UInt64 => Value::UInt64(int.cast_unsigned()),
                            DataType::Boolean => Value::Boolean(int & 1 != 0),
                            DataType::Text => {
                                let text: Vec<u8> = bytes.iter().map(|b| b & 0x7f).collect();
                                Value::Text(String::from_utf8(text).expect("ascii"))
                            }
                            DataType::Blob => Value::Blob(bytes.to_vec()),
                            _ => unreachable!("fixture has no float columns"),
                        }
                    })
                    .collect();
                let mut primary = Vec::new();
                key::encode_value(KeyFormat::V2, &mut primary, ValueRef::Int64(int))
                    .expect("int64 encodes");
                let (key, value) = entry(&index, &table, |c| Ok(row[c].as_ref()), &primary)
                    .expect("seed entry encodes");
                let body = &key[namespace_len()..];
                let Ok(split) = u8::try_from(body.len()) else {
                    continue;
                };
                let mut seed = vec![selector, split];
                seed.extend_from_slice(body);
                seed.extend_from_slice(&value);
                seeds.push(seed);
            }
        }
        seeds
    }

    fn namespace_len() -> usize {
        key::namespace_len(KeyFormat::V2, INDEX.0)
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_v2;
