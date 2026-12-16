// SPDX-License-Identifier: MPL-2.0

use super::{Error, Result, TableDefinition, ValueRef};
use crate::btree::MAX_KEY_SIZE;
use std::ops::Bound;

const ROW_TAG: u8 = 0x20;
/// Table tag plus the big-endian table identifier.
pub(crate) const NAMESPACE_LEN: usize = 9;

/// A stable catalog object identifier, scoped to one database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableId(pub(crate) u64);

impl TableId {
    pub fn get(self) -> u64 {
        self.0
    }
}

fn namespace(id: TableId) -> [u8; NAMESPACE_LEN] {
    let mut bytes = [ROW_TAG; NAMESPACE_LEN];
    bytes[1..].copy_from_slice(&id.0.to_be_bytes());
    bytes
}

pub(crate) fn prefix(id: TableId) -> Vec<u8> {
    let mut key = Vec::with_capacity(24);
    key.extend(namespace(id));
    key
}

fn ordered_i64(value: i64) -> [u8; 8] {
    (value.cast_unsigned() ^ 0x8000_0000_0000_0000).to_be_bytes()
}

/// Encodes the same key as `encode` for a validated single INT64 column.
pub(crate) fn single_i64(id: TableId, value: i64) -> [u8; 17] {
    let mut bytes = [0; 17];
    bytes[..NAMESPACE_LEN].copy_from_slice(&namespace(id));
    bytes[9..].copy_from_slice(&ordered_i64(value));
    bytes
}

pub(crate) fn fence(id: TableId) -> Vec<u8> {
    id.0.checked_add(1)
        .map_or_else(|| vec![ROW_TAG + 1], |next| prefix(TableId(next)))
}

/// An encoded primary key reusable for lookups against its table descriptor.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PrimaryKey(pub(crate) Vec<u8>, pub(crate) [u8; 16]);

impl PrimaryKey {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

pub(crate) fn encode<'a>(
    id: TableId,
    database_id: [u8; 16],
    definition: &TableDefinition,
    values: impl IntoIterator<Item = Result<ValueRef<'a>>>,
) -> Result<PrimaryKey> {
    let (key, count) = encode_prefix(id, definition, values)?;
    if count != definition.primary_key().len() {
        return Err(Error::FieldCount);
    }
    Ok(PrimaryKey(key, database_id))
}

/// Encodes the leading components of a primary key, returning the namespace-qualified
/// bytes and how many components were encoded.
///
/// Fails with `FieldCount` only when more values are supplied than the key has columns;
/// callers that need a complete key check the returned count.
fn encode_prefix<'a>(
    id: TableId,
    definition: &TableDefinition,
    values: impl IntoIterator<Item = Result<ValueRef<'a>>>,
) -> Result<(Vec<u8>, usize)> {
    let mut key = prefix(id);
    let mut values = values.into_iter();
    let mut count = 0;
    for &position in definition.primary_key() {
        let Some(value) = values.next() else {
            break;
        };
        let value = value?;
        definition.columns()[position].validate_value(value)?;
        encode_value(&mut key, value)?;
        count += 1;
    }
    if values.next().is_some() {
        return Err(Error::FieldCount);
    }
    Ok((key, count))
}

/// Appends the order-preserving, self-delimiting encoding of one non-null keyable value.
///
/// Fixed-width integers are big-endian with the sign bit flipped; booleans are one byte.
/// Text and blobs escape each 0x00 byte as 0x00 0xFF and end with 0x00 0x00, so a shorter
/// value sorts before every extension of it. Fails with `KeyTooLarge` past the key limit.
pub(crate) fn encode_value(key: &mut Vec<u8>, value: ValueRef<'_>) -> Result<()> {
    match value {
        ValueRef::Boolean(n) => key.push(u8::from(n)),
        ValueRef::Int8(n) => key.push(n.cast_unsigned() ^ 0x80),
        ValueRef::Int16(n) => key.extend((n.cast_unsigned() ^ 0x8000).to_be_bytes()),
        ValueRef::Int32(n) => key.extend((n.cast_unsigned() ^ 0x8000_0000).to_be_bytes()),
        ValueRef::Int64(n) => key.extend(ordered_i64(n)),
        ValueRef::UInt64(n) => key.extend(n.to_be_bytes()),
        ValueRef::Text(s) => variable(key, s.as_bytes())?,
        ValueRef::Blob(bytes) => variable(key, bytes)?,
        _ => return Err(Error::TypeMismatch),
    }
    if key.len() > MAX_KEY_SIZE {
        return Err(Error::KeyTooLarge);
    }
    Ok(())
}

fn variable(key: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_KEY_SIZE - key.len() {
        return Err(Error::KeyTooLarge);
    }
    for &byte in bytes {
        key.push(byte);
        if byte == 0 {
            key.push(0xff);
        }
    }
    key.extend([0, 0]);
    Ok(())
}

pub(crate) type KeyBound<'a> = Bound<&'a [ValueRef<'a>]>;

type EncodedBound = Bound<Vec<u8>>;

/// Encodes a bound tuple, reporting whether it names every primary-key column.
fn encode_bound(
    id: TableId,
    definition: &TableDefinition,
    values: &[ValueRef<'_>],
) -> Result<(Vec<u8>, bool)> {
    let (key, count) = encode_prefix(id, definition, values.iter().copied().map(Ok))?;
    Ok((key, count == definition.primary_key().len()))
}

/// The shortest byte string sorting after every key that starts with `bytes`.
///
/// Trailing 0xFF bytes cannot be incremented, so they are stripped first. Stripping never
/// enters the table namespace: if every component byte is 0xFF, no successor exists below
/// the table, and `None` is returned so the caller can use `fence`.
pub(crate) fn successor(mut bytes: Vec<u8>) -> Option<Vec<u8>> {
    while bytes.len() > NAMESPACE_LEN && bytes.last() == Some(&0xff) {
        bytes.pop();
    }
    if bytes.len() == NAMESPACE_LEN {
        return None;
    }
    *bytes.last_mut()? += 1;
    Some(bytes)
}

/// Exclusive end of every key that starts with the encoded prefix `bytes`.
fn past_prefix(id: TableId, bytes: Vec<u8>) -> Vec<u8> {
    successor(bytes).unwrap_or_else(|| fence(id))
}

/// Converts caller bounds into encoded key bounds for one table.
///
/// A bound tuple may name any leading subset of the primary key. Full tuples bound exact
/// keys; shorter tuples bound every key that starts with those values. An empty tuple is
/// unbounded on its side. `_database_id` is accepted for call-site symmetry with `encode`.
pub(crate) fn bounds(
    id: TableId,
    _database_id: [u8; 16],
    definition: &TableDefinition,
    lower: KeyBound<'_>,
    upper: KeyBound<'_>,
) -> Result<(EncodedBound, EncodedBound)> {
    let lower = match lower {
        Bound::Included(values) if !values.is_empty() => {
            Bound::Included(encode_bound(id, definition, values)?.0)
        }
        Bound::Excluded(values) if !values.is_empty() => {
            match encode_bound(id, definition, values)? {
                (key, true) => Bound::Excluded(key),
                (key, false) => Bound::Included(past_prefix(id, key)),
            }
        }
        _ => Bound::Included(prefix(id)),
    };
    let upper = match upper {
        Bound::Included(values) if !values.is_empty() => {
            match encode_bound(id, definition, values)? {
                (key, true) => Bound::Included(key),
                (key, false) => Bound::Excluded(past_prefix(id, key)),
            }
        }
        Bound::Excluded(values) if !values.is_empty() => {
            Bound::Excluded(encode_bound(id, definition, values)?.0)
        }
        _ => Bound::Excluded(fence(id)),
    };
    Ok((lower, upper))
}

pub(crate) fn as_slice(bound: &Bound<Vec<u8>>) -> Bound<&[u8]> {
    bound.as_ref().map(Vec::as_slice)
}

#[cfg(feature = "fuzzing")]
impl PrimaryKey {
    /// Fuzzing hook: encodes a primary key from its components in key order.
    pub(crate) fn fuzz_encode(
        id: TableId,
        database_id: [u8; 16],
        definition: &TableDefinition,
        components: &[ValueRef<'_>],
    ) -> Result<Self> {
        encode(
            id,
            database_id,
            definition,
            components.iter().copied().map(Ok),
        )
    }
}
