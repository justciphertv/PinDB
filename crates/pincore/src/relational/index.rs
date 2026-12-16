// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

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

use std::ops::Bound;

use super::key::{self, NAMESPACE_LEN};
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
                .ok_or(Error::ColumnOutOfRange)?;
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

pub(crate) fn prefix(id: IndexId) -> [u8; NAMESPACE_LEN] {
    let mut bytes = [INDEX_TAG; NAMESPACE_LEN];
    bytes[1..].copy_from_slice(&id.0.to_be_bytes());
    bytes
}

/// Exclusive end of every entry of the index.
pub(crate) fn fence(id: IndexId) -> Vec<u8> {
    id.0.checked_add(1).map_or_else(
        || vec![INDEX_TAG + 1],
        |next| prefix(IndexId(next)).to_vec(),
    )
}

fn component(key: &mut Vec<u8>, value: ValueRef<'_>) -> Result<bool> {
    if matches!(value, ValueRef::Null) {
        key.push(NULL);
        return Ok(true);
    }
    key.push(PRESENT);
    key::encode_value(key, value)?;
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
    let mut key = Vec::with_capacity(NAMESPACE_LEN + 16 + primary.len());
    key.extend(prefix(index.id));
    let mut null = false;
    for &position in index.columns() {
        let value = value(position)?;
        table.columns()[position].validate_value(value)?;
        null |= component(&mut key, value)?;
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
    /// Index components carry a NULL tag; primary-key components do not.
    tagged: bool,
}

impl<'a, 'k> Components<'a, 'k> {
    pub(crate) fn new(index: &'a Index, table: &'a TableDefinition, key: &'k [u8]) -> Result<Self> {
        if key.get(..NAMESPACE_LEN) != Some(&prefix(index.id)[..]) {
            return Err(Error::Corrupt("index entry namespace"));
        }
        Ok(Self {
            kinds: index.columns().iter(),
            table,
            rest: &key[NAMESPACE_LEN..],
            tagged: true,
        })
    }

    /// Walks the components of a primary-key suffix (a row key without its namespace).
    pub(crate) fn primary(table: &'a TableDefinition, suffix: &'k [u8]) -> Self {
        Self {
            kinds: table.primary_key().iter(),
            table,
            rest: suffix,
            tagged: false,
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
            .ok_or(Error::Corrupt("truncated index component"))?;
        self.rest = rest;
        Ok(value)
    }

    fn variable(&mut self) -> Result<(&'k [u8], bool)> {
        let bytes = self.rest;
        let mut at = 0;
        let mut escaped = false;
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

    fn decode(&mut self, kind: DataType) -> Result<Component<'k>> {
        fn be<const N: usize>(bytes: &[u8]) -> [u8; N] {
            bytes.try_into().expect("width checked by take")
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
            DataType::Text => match self.variable()? {
                (_, true) => return Ok(Component::Escaped),
                (bytes, false) => ValueRef::Text(
                    std::str::from_utf8(bytes).map_err(|_| Error::Corrupt("invalid UTF-8"))?,
                ),
            },
            DataType::Blob => match self.variable()? {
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
        if !self.tagged {
            return Some(self.decode(kind));
        }
        Some(match self.take(1) {
            Ok([NULL]) => Ok(Component::Null),
            Ok([PRESENT]) => self.decode(kind),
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
    let mut parts = Components::new(index, table, key)?;
    let mut null = false;
    for part in &mut parts {
        null |= matches!(part?, Component::Null);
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
    let mut base = prefix(index.id).to_vec();
    for (&position, &value) in columns.iter().zip(equal) {
        if !check(position, value)? {
            return Ok(None);
        }
        component(&mut base, value)?;
    }
    let past = |bytes: Vec<u8>| key::successor(bytes).unwrap_or_else(|| fence(index.id));
    if !ranged {
        return Ok(Some((
            Bound::Included(base.clone()),
            Bound::Excluded(past(base)),
        )));
    }
    let next = columns[equal.len()];
    let at = |value: ValueRef<'_>| -> Result<Option<Vec<u8>>> {
        if !check(next, value)? {
            return Ok(None);
        }
        let mut key = base.clone();
        component(&mut key, value)?;
        Ok(Some(key))
    };
    let lower = match lower {
        Bound::Unbounded => {
            let mut key = base.clone();
            key.push(PRESENT);
            Bound::Included(key)
        }
        Bound::Included(value) => match at(value)? {
            Some(key) => Bound::Included(key),
            None => return Ok(None),
        },
        Bound::Excluded(value) => match at(value)? {
            Some(key) => Bound::Included(past(key)),
            None => return Ok(None),
        },
    };
    let upper = match upper {
        Bound::Unbounded => Bound::Excluded(past(base)),
        Bound::Included(value) => match at(value)? {
            Some(key) => Bound::Excluded(past(key)),
            None => return Ok(None),
        },
        Bound::Excluded(value) => match at(value)? {
            Some(key) => Bound::Excluded(key),
            None => return Ok(None),
        },
    };
    Ok(Some((lower, upper)))
}

#[cfg(test)]
mod tests;
