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
    let mut key = prefix(id);
    let mut values = values.into_iter();
    for &position in definition.primary_key() {
        let value = values.next().ok_or(Error::FieldCount)??;
        definition.columns()[position].validate_value(value)?;
        match value {
            ValueRef::Boolean(n) => key.push(u8::from(n)),
            ValueRef::Int8(n) => key.push(n.cast_unsigned() ^ 0x80),
            ValueRef::Int16(n) => key.extend((n.cast_unsigned() ^ 0x8000).to_be_bytes()),
            ValueRef::Int32(n) => key.extend((n.cast_unsigned() ^ 0x8000_0000).to_be_bytes()),
            ValueRef::Int64(n) => key.extend(ordered_i64(n)),
            ValueRef::UInt64(n) => key.extend(n.to_be_bytes()),
            ValueRef::Text(s) => variable(&mut key, s.as_bytes())?,
            ValueRef::Blob(bytes) => variable(&mut key, bytes)?,
            _ => return Err(Error::TypeMismatch),
        }
        if key.len() > MAX_KEY_SIZE {
            return Err(Error::KeyTooLarge);
        }
    }
    if values.next().is_some() {
        return Err(Error::FieldCount);
    }
    Ok(PrimaryKey(key, database_id))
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

pub(crate) fn bounds(
    id: TableId,
    database_id: [u8; 16],
    definition: &TableDefinition,
    lower: KeyBound<'_>,
    upper: KeyBound<'_>,
) -> Result<(EncodedBound, EncodedBound)> {
    let encode = |values: &[ValueRef<'_>]| {
        self::encode(id, database_id, definition, values.iter().copied().map(Ok)).map(|key| key.0)
    };
    let lower = match lower {
        Bound::Included(values) => Bound::Included(encode(values)?),
        Bound::Excluded(values) => Bound::Excluded(encode(values)?),
        Bound::Unbounded => Bound::Included(prefix(id)),
    };
    let upper = match upper {
        Bound::Included(values) => Bound::Included(encode(values)?),
        Bound::Excluded(values) => Bound::Excluded(encode(values)?),
        Bound::Unbounded => Bound::Excluded(fence(id)),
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
