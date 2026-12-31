// SPDX-License-Identifier: MPL-2.0

// Errors on the read path are built only when they happen (`ok_or_else`): an eagerly built
// `Error` is dropped on every call that succeeds, and some variants own heap data.
#![allow(clippy::unnecessary_lazy_evaluations)]

use super::{Error, Result, TableDefinition, ValueRef};
use crate::btree::MAX_KEY_SIZE;
use std::ops::Bound;

pub(crate) const ROW_TAG: u8 = 0x20;
/// Table tag plus the big-endian table identifier, in key format 1.
pub(crate) const NAMESPACE_LEN: usize = 9;

/// The byte layout of row keys and index entries, fixed for a whole database.
///
/// Recorded in the catalog meta record. Format 2 ([`KEY_FORMAT_V2.md`]) uses varint object
/// ids, drops the NULL tag of NOT NULL index components, encodes 16-, 32- and 64-bit
/// integers as order-preserving varints and leaves the last text or blob component of a
/// unique entry unterminated. Byte order equals value order in both formats.
///
/// [`KEY_FORMAT_V2.md`]: https://github.com/justciphertv/PinDB/blob/main/docs/KEY_FORMAT_V2.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KeyFormat {
    /// Fixed-width integers and 8-byte object ids. Readable by every build.
    #[default]
    V1,
    /// Compact, schema-aware keys. Builds before this format reject the database.
    V2,
}

impl KeyFormat {
    /// The format `RelationalDatabase::create` records when none is named: format 1, or
    /// format 2 under the qualification-only `test-key-format-2` and `test-row-format-3` features
    /// (row format 3 requires key format 2).
    pub const DEFAULT_NEW: Self = if cfg!(any(
        feature = "test-key-format-2",
        feature = "test-row-format-3",
        feature = "test-leaf-format-2"
    )) {
        Self::V2
    } else {
        Self::V1
    };

    /// The catalog meta version that records this key format.
    pub fn version(self) -> u16 {
        match self {
            Self::V1 => 1,
            Self::V2 => 2,
        }
    }

    pub(crate) fn from_version(version: u16) -> Result<Self> {
        match version {
            1 => Ok(Self::V1),
            2 => Ok(Self::V2),
            other => Err(Error::UnsupportedFormat(other)),
        }
    }
}

/// A stable catalog object identifier, scoped to one database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableId(pub(crate) u64);

impl TableId {
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Minimal big-endian width of `value` (0 for zero).
fn width(value: u64) -> usize {
    8 - (value.leading_zeros() / 8) as usize
}

/// Appends the order-preserving unsigned varint: a length byte then the minimal
/// big-endian bytes.
pub(crate) fn put_uvar(key: &mut Vec<u8>, value: u64) {
    let n = width(value);
    key.push(n as u8);
    key.extend_from_slice(&value.to_be_bytes()[8 - n..]);
}

/// Appends the order-preserving signed varint: `0x80 + n` then the minimal bytes of a
/// non-negative value, or `0x80 - n` then the low `n` two's-complement bytes of a negative
/// value.
pub(crate) fn put_svar(key: &mut Vec<u8>, value: i64) {
    let tag = svar_tag(value);
    let n = usize::from(tag.abs_diff(0x80));
    key.push(tag);
    key.extend_from_slice(&value.to_be_bytes()[8 - n..]);
}

/// The length byte of `put_svar(value)`: `0x80 + n` for a non-negative value of `n` minimal
/// bytes, `0x80 - n` for a negative value whose low `n` bytes sign-extend to it.
fn svar_tag(value: i64) -> u8 {
    if value >= 0 {
        0x80 + width(value.cast_unsigned()) as u8
    } else {
        // Smallest n whose sign extension reproduces the value.
        let bits = 64 - (!value).cast_unsigned().leading_zeros() as usize;
        0x80 - ((bits + 8) / 8) as u8
    }
}

/// Decode a length-checked big-endian body. Fixed-width loads avoid a
/// variable-size copy for short namespace IDs and integer index components.
#[inline]
fn varint_bits(body: &[u8], pad: u8) -> u64 {
    let bytes = match body {
        [] => [pad; 8],
        &[a] => [pad, pad, pad, pad, pad, pad, pad, a],
        &[a, b] => [pad, pad, pad, pad, pad, pad, a, b],
        &[a, b, c] => [pad, pad, pad, pad, pad, a, b, c],
        &[a, b, c, d] => [pad, pad, pad, pad, a, b, c, d],
        _ => {
            let mut bytes = [pad; 8];
            bytes[8 - body.len()..].copy_from_slice(body);
            bytes
        }
    };
    u64::from_be_bytes(bytes)
}

/// Decodes a canonical `put_uvar` encoding, returning the value and the bytes after it.
#[inline]
pub(crate) fn take_uvar(bytes: &[u8]) -> Result<(u64, &[u8])> {
    let (&n, rest) = bytes
        .split_first()
        .ok_or_else(|| Error::Corrupt("truncated varint"))?;
    let n = usize::from(n);
    if n > 8 {
        return Err(Error::Corrupt("invalid varint length"));
    }
    let (body, rest) = rest
        .split_at_checked(n)
        .ok_or_else(|| Error::Corrupt("truncated varint"))?;
    if body.first() == Some(&0) {
        return Err(Error::Corrupt("non-canonical varint"));
    }
    Ok((varint_bits(body, 0), rest))
}

/// Decodes a canonical `put_svar` encoding.
#[inline]
pub(crate) fn take_svar(bytes: &[u8]) -> Result<(i64, &[u8])> {
    let (&tag, rest) = bytes
        .split_first()
        .ok_or_else(|| Error::Corrupt("truncated varint"))?;
    if !(0x78..=0x88).contains(&tag) {
        return Err(Error::Corrupt("invalid varint length"));
    }
    let negative = tag < 0x80;
    let n = usize::from(if negative { 0x80 - tag } else { tag - 0x80 });
    let (body, rest) = rest
        .split_at_checked(n)
        .ok_or_else(|| Error::Corrupt("truncated varint"))?;
    let value = varint_bits(body, if negative { 0xff } else { 0 }).cast_signed();
    // Canonical: the value needs exactly n bytes and has the sign its tag claims.
    if svar_tag(value) != tag {
        return Err(Error::Corrupt("non-canonical varint"));
    }
    Ok((value, rest))
}

/// Appends the namespace of object `id` under `tag`.
pub(crate) fn put_namespace(format: KeyFormat, key: &mut Vec<u8>, tag: u8, id: u64) {
    key.push(tag);
    match format {
        KeyFormat::V1 => key.extend(id.to_be_bytes()),
        KeyFormat::V2 => put_uvar(key, id),
    }
}

/// Whether `key` starts with the namespace of object `id` under `tag`, without allocating.
pub(crate) fn in_namespace(format: KeyFormat, tag: u8, id: u64, key: &[u8]) -> bool {
    let Some((&first, rest)) = key.split_first() else {
        return false;
    };
    first == tag
        && match format {
            KeyFormat::V1 => rest.get(..8) == Some(&id.to_be_bytes()[..]),
            KeyFormat::V2 => take_uvar(rest).is_ok_and(|(found, _)| found == id),
        }
}

/// Length of the namespace of object `id`.
pub(crate) fn namespace_len(format: KeyFormat, id: u64) -> usize {
    match format {
        KeyFormat::V1 => NAMESPACE_LEN,
        KeyFormat::V2 => 2 + width(id),
    }
}

/// Exclusive end of every key in the namespace of `id` under `tag`.
pub(crate) fn namespace_fence(format: KeyFormat, tag: u8, id: u64) -> Vec<u8> {
    id.checked_add(1).map_or_else(
        || vec![tag + 1],
        |next| {
            let mut key = Vec::with_capacity(10);
            put_namespace(format, &mut key, tag, next);
            key
        },
    )
}

pub(crate) fn prefix(format: KeyFormat, id: TableId) -> Vec<u8> {
    let mut key = Vec::with_capacity(24);
    put_namespace(format, &mut key, ROW_TAG, id.0);
    key
}

pub(crate) fn prefix_len(format: KeyFormat, id: TableId) -> usize {
    namespace_len(format, id.0)
}

fn ordered_i64(value: i64) -> [u8; 8] {
    (value.cast_unsigned() ^ 0x8000_0000_0000_0000).to_be_bytes()
}

/// A short key held inline, for single-integer point lookups without allocation.
pub(crate) struct ShortKey {
    bytes: [u8; 24],
    len: usize,
}

impl std::ops::Deref for ShortKey {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

/// Encodes the same key as `encode` for a validated single INT64 column.
pub(crate) fn single_i64(format: KeyFormat, id: TableId, value: i64) -> ShortKey {
    let mut out = ShortKey {
        bytes: [0; 24],
        len: 0,
    };
    let mut put = |bytes: &[u8]| {
        out.bytes[out.len..out.len + bytes.len()].copy_from_slice(bytes);
        out.len += bytes.len();
    };
    put(&[ROW_TAG]);
    match format {
        KeyFormat::V1 => {
            put(&id.0.to_be_bytes());
            put(&ordered_i64(value));
        }
        KeyFormat::V2 => {
            let mut tail = Vec::with_capacity(18);
            put_uvar(&mut tail, id.0);
            put_svar(&mut tail, value);
            put(&tail);
        }
    }
    out
}

pub(crate) fn fence(format: KeyFormat, id: TableId) -> Vec<u8> {
    namespace_fence(format, ROW_TAG, id.0)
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
    encode_prefix_limited(id, definition, values, true)
}

fn encode_prefix_limited<'a>(
    id: TableId,
    definition: &TableDefinition,
    values: impl IntoIterator<Item = Result<ValueRef<'a>>>,
    limited: bool,
) -> Result<(Vec<u8>, usize)> {
    let format = definition.key_format();
    let mut key = prefix(format, id);
    let mut values = values.into_iter();
    let mut count = 0;
    for &position in definition.primary_key() {
        let Some(value) = values.next() else {
            break;
        };
        let value = value?;
        definition.columns()[position].validate_value(value)?;
        encode_value_limited(format, &mut key, value, true, limited)?;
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
/// value sorts before every extension of it. Format 2 encodes 16-, 32- and 64-bit integers
/// as order-preserving varints. Fails with `KeyTooLarge` past the key limit.
#[cfg(any(test, feature = "fuzzing"))]
pub(crate) fn encode_value(
    format: KeyFormat,
    key: &mut Vec<u8>,
    value: ValueRef<'_>,
) -> Result<()> {
    encode_value_limited(format, key, value, true, true)
}

/// Appends one value as `encode_value` does. `terminated: false` omits the 0x00 0x00 end of
/// a text or blob, which only the last component of a format-2 unique entry may do.
/// `limited: false` drops the key limit, for a search bound, which no stored key can equal
/// once it is longer than the limit (see [`clamp_lower`]).
pub(crate) fn encode_value_limited(
    format: KeyFormat,
    key: &mut Vec<u8>,
    value: ValueRef<'_>,
    terminated: bool,
    limited: bool,
) -> Result<()> {
    match (format, value) {
        (_, ValueRef::Boolean(n)) => key.push(u8::from(n)),
        (_, ValueRef::Int8(n)) => key.push(n.cast_unsigned() ^ 0x80),
        (KeyFormat::V1, ValueRef::Int16(n)) => {
            key.extend((n.cast_unsigned() ^ 0x8000).to_be_bytes());
        }
        (KeyFormat::V1, ValueRef::Int32(n)) => {
            key.extend((n.cast_unsigned() ^ 0x8000_0000).to_be_bytes());
        }
        (KeyFormat::V1, ValueRef::Int64(n)) => key.extend(ordered_i64(n)),
        (KeyFormat::V1, ValueRef::UInt64(n)) => key.extend(n.to_be_bytes()),
        (KeyFormat::V2, ValueRef::Int16(n)) => put_svar(key, n.into()),
        (KeyFormat::V2, ValueRef::Int32(n)) => put_svar(key, n.into()),
        (KeyFormat::V2, ValueRef::Int64(n)) => put_svar(key, n),
        (KeyFormat::V2, ValueRef::UInt64(n)) => put_uvar(key, n),
        (_, ValueRef::Text(s)) => variable(key, s.as_bytes(), terminated, limited)?,
        (_, ValueRef::Blob(bytes)) => variable(key, bytes, terminated, limited)?,
        _ => return Err(Error::TypeMismatch),
    }
    if limited && key.len() > MAX_KEY_SIZE {
        return Err(Error::KeyTooLarge);
    }
    Ok(())
}

fn variable(key: &mut Vec<u8>, bytes: &[u8], terminated: bool, limited: bool) -> Result<()> {
    if limited && bytes.len() > MAX_KEY_SIZE.saturating_sub(key.len()) {
        return Err(Error::KeyTooLarge);
    }
    for &byte in bytes {
        key.push(byte);
        if byte == 0 {
            key.push(0xff);
        }
    }
    if terminated {
        key.extend([0, 0]);
    }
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
    let (key, count) =
        encode_prefix_limited(id, definition, values.iter().copied().map(Ok), false)?;
    Ok((key, count == definition.primary_key().len()))
}

/// A lower search bound that no stored key can equal, as one within the key limit. Stored keys
/// are at most `MAX_KEY_SIZE` bytes, so a key is above a longer bound exactly when it is above
/// that bound's first `MAX_KEY_SIZE` bytes, and below it exactly when it is at most those.
pub(crate) fn clamp_lower(bound: Bound<Vec<u8>>) -> Bound<Vec<u8>> {
    match bound {
        Bound::Included(mut key) | Bound::Excluded(mut key) if key.len() > MAX_KEY_SIZE => {
            key.truncate(MAX_KEY_SIZE);
            Bound::Excluded(key)
        }
        bound => bound,
    }
}

/// The upper counterpart of [`clamp_lower`].
pub(crate) fn clamp_upper(bound: Bound<Vec<u8>>) -> Bound<Vec<u8>> {
    match bound {
        Bound::Included(mut key) | Bound::Excluded(mut key) if key.len() > MAX_KEY_SIZE => {
            key.truncate(MAX_KEY_SIZE);
            Bound::Included(key)
        }
        bound => bound,
    }
}

/// The shortest byte string sorting after every key that starts with `bytes`.
///
/// Trailing 0xFF bytes cannot be incremented, so they are stripped first. Stripping never
/// enters the table namespace: if every component byte is 0xFF, no successor exists below
/// the table, and `None` is returned so the caller can use `fence`.
pub(crate) fn successor(mut bytes: Vec<u8>, floor: usize) -> Option<Vec<u8>> {
    while bytes.len() > floor && bytes.last() == Some(&0xff) {
        bytes.pop();
    }
    if bytes.len() <= floor {
        return None;
    }
    *bytes.last_mut()? += 1;
    Some(bytes)
}

/// Exclusive end of every key that starts with the encoded prefix `bytes`.
fn past_prefix(format: KeyFormat, id: TableId, bytes: Vec<u8>) -> Vec<u8> {
    successor(bytes, prefix_len(format, id)).unwrap_or_else(|| fence(format, id))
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
    let format = definition.key_format();
    let lower = match lower {
        Bound::Included(values) if !values.is_empty() => {
            Bound::Included(encode_bound(id, definition, values)?.0)
        }
        Bound::Excluded(values) if !values.is_empty() => {
            match encode_bound(id, definition, values)? {
                (key, true) => Bound::Excluded(key),
                (key, false) => Bound::Included(past_prefix(format, id, key)),
            }
        }
        _ => Bound::Included(prefix(format, id)),
    };
    let upper = match upper {
        Bound::Included(values) if !values.is_empty() => {
            match encode_bound(id, definition, values)? {
                (key, true) => Bound::Included(key),
                (key, false) => Bound::Excluded(past_prefix(format, id, key)),
            }
        }
        Bound::Excluded(values) if !values.is_empty() => {
            Bound::Excluded(encode_bound(id, definition, values)?.0)
        }
        _ => Bound::Excluded(fence(format, id)),
    };
    Ok((clamp_lower(lower), clamp_upper(upper)))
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
