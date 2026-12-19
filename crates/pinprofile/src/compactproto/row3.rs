// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prototype of Row Format 3 (see `docs/research/ROW_FORMAT_V3.md`). Isolated: nothing here is
//! used by the engine.
//!
//! ```text
//! row    := header nullbits [offsets] body
//! header := u8: bit 7 = offset table present, bits 0..6 = schema version (1..=127)
//! nullbits := ceil(nullable stored columns / 8) bytes, one bit per NULLABLE column (declaration
//!             order); reserved high bits are zero. NOT NULL columns have no bit.
//! offsets := (stored columns - 1) bytes: start of stored column j (j >= 1) relative to body;
//!            present only when the whole body is at most 255 bytes
//! body   := stored columns in declaration order; primary-key columns are not stored (they are
//!           decoded from the key); a NULL column occupies zero bytes
//! ```
//!
//! Column encodings: Boolean and Int8 one byte; Int16, Int32, Int64 zigzag LEB128; UInt64
//! LEB128; Float32 and Float64 little-endian IEEE; Text and Blob LEB128 length then bytes.

use pincore::relational::{DataType, ValueRef};

pub type Res<T> = Result<T, String>;

/// Null bitmap, optional offset table and body of a row.
type Parts<'a> = (&'a [u8], Option<&'a [u8]>, &'a [u8]);

pub fn fail<T>(message: &str) -> Res<T> {
    Err(message.to_owned())
}

pub fn put_uvar(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

pub fn uvar_len(mut value: u64) -> usize {
    let mut n = 1;
    while value >= 0x80 {
        value >>= 7;
        n += 1;
    }
    n
}

/// Canonical LEB128: no redundant trailing zero groups, at most 10 bytes, no overflow.
pub fn get_uvar(bytes: &[u8], at: &mut usize) -> Res<u64> {
    let mut value = 0u64;
    for index in 0..10 {
        let byte = *bytes.get(*at).ok_or("truncated varint")?;
        *at += 1;
        let low = u64::from(byte & 0x7f);
        if index == 9 && low > 1 {
            return fail("varint overflow");
        }
        value |= low << (7 * index);
        if byte & 0x80 == 0 {
            if index > 0 && byte == 0 {
                return fail("non-canonical varint");
            }
            return Ok(value);
        }
    }
    fail("varint too long")
}

fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}

fn unzigzag(value: u64) -> i64 {
    ((value >> 1) as i64) ^ -((value & 1) as i64)
}

#[derive(Clone, Copy, Debug)]
pub struct Col {
    pub kind: DataType,
    pub nullable: bool,
    /// Primary-key column: not stored in the row.
    pub key: bool,
}

#[derive(Clone, Debug)]
pub struct Schema {
    pub cols: Vec<Col>,
    version: u8,
    /// Write the field-offset table when the body is at most 255 bytes.
    pub offsets: bool,
    stored: Vec<usize>,
    /// Bit position in the null bitmap, per column.
    null_bit: Vec<Option<usize>>,
    null_bytes: usize,
}

impl Schema {
    pub fn new(cols: Vec<Col>, version: u8, offsets: bool) -> Res<Self> {
        if !(1..=127).contains(&version) {
            return fail("schema version must be 1..=127");
        }
        let stored: Vec<usize> = (0..cols.len()).filter(|&i| !cols[i].key).collect();
        let mut null_bit = vec![None; cols.len()];
        let mut bits = 0;
        for &i in &stored {
            if cols[i].nullable {
                null_bit[i] = Some(bits);
                bits += 1;
            }
        }
        Ok(Self {
            cols,
            version,
            offsets,
            stored,
            null_bit,
            null_bytes: bits.div_ceil(8),
        })
    }

    fn offset_count(&self) -> usize {
        self.stored.len().saturating_sub(1)
    }

    /// Encodes the stored columns of `values` (one per column; key columns are ignored).
    pub fn encode(&self, values: &[ValueRef<'_>], out: &mut Vec<u8>) -> Res<()> {
        if values.len() != self.cols.len() {
            return fail("wrong value count");
        }
        let mut nulls = vec![0u8; self.null_bytes];
        let mut body = Vec::new();
        let mut starts = Vec::with_capacity(self.stored.len());
        for &i in &self.stored {
            starts.push(body.len());
            let col = self.cols[i];
            match (values[i], col.kind) {
                (ValueRef::Null, _) if col.nullable => {
                    let bit = self.null_bit[i].ok_or("null bit")?;
                    nulls[bit / 8] |= 1 << (bit % 8);
                }
                (ValueRef::Null, _) => return fail("NULL in NOT NULL column"),
                (ValueRef::Boolean(v), DataType::Boolean) => body.push(u8::from(v)),
                (ValueRef::Int8(v), DataType::Int8) => body.push(v as u8),
                (ValueRef::Int16(v), DataType::Int16) => put_uvar(&mut body, zigzag(v.into())),
                (ValueRef::Int32(v), DataType::Int32) => put_uvar(&mut body, zigzag(v.into())),
                (ValueRef::Int64(v), DataType::Int64) => put_uvar(&mut body, zigzag(v)),
                (ValueRef::UInt64(v), DataType::UInt64) => put_uvar(&mut body, v),
                (ValueRef::Float32(v), DataType::Float32) => {
                    body.extend_from_slice(&v.to_le_bytes())
                }
                (ValueRef::Float64(v), DataType::Float64) => {
                    body.extend_from_slice(&v.to_le_bytes())
                }
                (ValueRef::Text(v), DataType::Text) => {
                    put_uvar(&mut body, v.len() as u64);
                    body.extend_from_slice(v.as_bytes());
                }
                (ValueRef::Blob(v), DataType::Blob) => {
                    put_uvar(&mut body, v.len() as u64);
                    body.extend_from_slice(v);
                }
                _ => return fail("value type does not match column"),
            }
        }
        let with_offsets = self.offsets && self.offset_count() > 0 && body.len() <= 255;
        out.clear();
        out.push(self.version | if with_offsets { 0x80 } else { 0 });
        out.extend_from_slice(&nulls);
        if with_offsets {
            out.extend(starts[1..].iter().map(|&s| s as u8));
        }
        out.extend_from_slice(&body);
        Ok(())
    }

    /// Parses the header; returns (null bitmap, offset table, body).
    fn parts<'a>(&self, bytes: &'a [u8]) -> Res<Parts<'a>> {
        let header = *bytes.first().ok_or("empty row")?;
        if header & 0x7f != self.version {
            return fail("unknown schema version");
        }
        let nulls = bytes
            .get(1..1 + self.null_bytes)
            .ok_or("short null bitmap")?;
        let mut at = 1 + self.null_bytes;
        let table = if header & 0x80 != 0 {
            let n = self.offset_count();
            let table = bytes.get(at..at + n).ok_or("short offset table")?;
            at += n;
            Some(table)
        } else {
            None
        };
        Ok((nulls, table, &bytes[at..]))
    }

    fn is_null(&self, nulls: &[u8], col: usize) -> bool {
        self.null_bit[col].is_some_and(|bit| nulls[bit / 8] & (1 << (bit % 8)) != 0)
    }

    /// Full validating decode of the stored columns into `out` (key columns are `Null`).
    /// Returns the number of bytes the row occupies, which must be all of `bytes` when the row
    /// is stored with an explicit length.
    pub fn decode<'a>(&self, bytes: &'a [u8], out: &mut Vec<ValueRef<'a>>) -> Res<usize> {
        let (nulls, table, body) = self.parts(bytes)?;
        let used_bits = self.null_bit.iter().flatten().count();
        if !used_bits.is_multiple_of(8) && nulls[nulls.len() - 1] >> (used_bits % 8) != 0 {
            return fail("reserved null bits set");
        }
        out.clear();
        out.resize(self.cols.len(), ValueRef::Null);
        let mut pos = 0;
        for (n, &i) in self.stored.iter().enumerate() {
            if n > 0
                && let Some(table) = table
                && usize::from(table[n - 1]) != pos
            {
                return fail("offset table disagrees with body");
            }
            if self.is_null(nulls, i) {
                continue;
            }
            out[i] = read_value(self.cols[i].kind, body, &mut pos)?;
        }
        if table.is_some() && pos > 255 {
            return fail("offset table on a body over 255 bytes");
        }
        let header_len = bytes.len() - body.len();
        Ok(header_len + pos)
    }

    /// Length of the row at the start of `bytes` (the rest may belong to other records).
    pub fn row_len(&self, bytes: &[u8]) -> Res<usize> {
        let mut scratch = Vec::new();
        self.decode(bytes, &mut scratch)
    }

    /// Decodes one stored column without validating the others. With the offset table this is
    /// a direct jump; without it the preceding columns are skipped.
    pub fn column<'a>(&self, bytes: &'a [u8], col: usize) -> Res<ValueRef<'a>> {
        let (nulls, table, body) = self.parts(bytes)?;
        let n = self
            .stored
            .iter()
            .position(|&i| i == col)
            .ok_or("key column")?;
        if self.is_null(nulls, col) {
            return Ok(ValueRef::Null);
        }
        let mut pos = match (table, n) {
            (_, 0) => 0,
            (Some(table), _) => usize::from(table[n - 1]),
            (None, _) => {
                let mut pos = 0;
                for &i in &self.stored[..n] {
                    if !self.is_null(nulls, i) {
                        skip_value(self.cols[i].kind, body, &mut pos)?;
                    }
                }
                pos
            }
        };
        read_value(self.cols[col].kind, body, &mut pos)
    }
}

fn take<'a>(body: &'a [u8], pos: &mut usize, n: usize) -> Res<&'a [u8]> {
    let end = pos.checked_add(n).ok_or("length overflow")?;
    let slice = body.get(*pos..end).ok_or("truncated column")?;
    *pos = end;
    Ok(slice)
}

fn skip_value(kind: DataType, body: &[u8], pos: &mut usize) -> Res<()> {
    match kind {
        DataType::Boolean | DataType::Int8 => *pos += 1,
        DataType::Int16 | DataType::Int32 | DataType::Int64 | DataType::UInt64 => {
            while body.get(*pos).ok_or("truncated varint")? & 0x80 != 0 {
                *pos += 1;
            }
            *pos += 1;
        }
        DataType::Float32 => *pos += 4,
        DataType::Float64 => *pos += 8,
        DataType::Text | DataType::Blob => {
            let n = get_uvar(body, pos)?;
            *pos += usize::try_from(n).map_err(|_| "length")?;
        }
    }
    if *pos > body.len() {
        return fail("truncated column");
    }
    Ok(())
}

fn read_value<'a>(kind: DataType, body: &'a [u8], pos: &mut usize) -> Res<ValueRef<'a>> {
    Ok(match kind {
        DataType::Boolean => match take(body, pos, 1)?[0] {
            0 => ValueRef::Boolean(false),
            1 => ValueRef::Boolean(true),
            _ => return fail("invalid boolean"),
        },
        DataType::Int8 => ValueRef::Int8(take(body, pos, 1)?[0] as i8),
        DataType::Int16 => ValueRef::Int16(
            i16::try_from(unzigzag(get_uvar(body, pos)?)).map_err(|_| "int16 range")?,
        ),
        DataType::Int32 => ValueRef::Int32(
            i32::try_from(unzigzag(get_uvar(body, pos)?)).map_err(|_| "int32 range")?,
        ),
        DataType::Int64 => ValueRef::Int64(unzigzag(get_uvar(body, pos)?)),
        DataType::UInt64 => ValueRef::UInt64(get_uvar(body, pos)?),
        DataType::Float32 => {
            ValueRef::Float32(f32::from_le_bytes(take(body, pos, 4)?.try_into().unwrap()))
        }
        DataType::Float64 => {
            ValueRef::Float64(f64::from_le_bytes(take(body, pos, 8)?.try_into().unwrap()))
        }
        DataType::Text | DataType::Blob => {
            let n = usize::try_from(get_uvar(body, pos)?).map_err(|_| "length")?;
            let bytes = take(body, pos, n)?;
            if kind == DataType::Text {
                ValueRef::Text(std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8")?)
            } else {
                ValueRef::Blob(bytes)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema(offsets: bool) -> Schema {
        Schema::new(
            vec![
                Col {
                    kind: DataType::Int64,
                    nullable: false,
                    key: true,
                },
                Col {
                    kind: DataType::Text,
                    nullable: true,
                    key: false,
                },
                Col {
                    kind: DataType::Int64,
                    nullable: false,
                    key: false,
                },
                Col {
                    kind: DataType::Float64,
                    nullable: true,
                    key: false,
                },
                Col {
                    kind: DataType::Boolean,
                    nullable: false,
                    key: false,
                },
                Col {
                    kind: DataType::Blob,
                    nullable: false,
                    key: false,
                },
            ],
            3,
            offsets,
        )
        .unwrap()
    }

    #[test]
    fn varints_are_canonical() {
        for value in [0u64, 1, 127, 128, 16383, 16384, u64::MAX, 1 << 63] {
            let mut bytes = Vec::new();
            put_uvar(&mut bytes, value);
            assert_eq!(bytes.len(), uvar_len(value));
            let mut at = 0;
            assert_eq!(get_uvar(&bytes, &mut at).unwrap(), value);
            assert_eq!(at, bytes.len());
        }
        assert!(get_uvar(&[0x80, 0x00], &mut 0).is_err());
        assert!(get_uvar(&[0xff; 10], &mut 0).is_err());
        assert!(get_uvar(&[0x80], &mut 0).is_err());
        for value in [i64::MIN, -1, 0, 1, i64::MAX] {
            assert_eq!(unzigzag(zigzag(value)), value);
        }
    }

    #[test]
    fn rows_round_trip_with_and_without_offsets_and_nulls() {
        for offsets in [false, true] {
            let schema = schema(offsets);
            let blob = vec![7u8; 300];
            let cases: Vec<Vec<ValueRef<'_>>> = vec![
                vec![
                    ValueRef::Int64(1),
                    ValueRef::Text("héllo"),
                    ValueRef::Int64(-5),
                    ValueRef::Float64(1.5),
                    ValueRef::Boolean(true),
                    ValueRef::Blob(b"ab"),
                ],
                vec![
                    ValueRef::Int64(2),
                    ValueRef::Null,
                    ValueRef::Int64(i64::MIN),
                    ValueRef::Null,
                    ValueRef::Boolean(false),
                    ValueRef::Blob(&blob),
                ],
            ];
            for values in cases {
                let mut bytes = Vec::new();
                schema.encode(&values, &mut bytes).unwrap();
                let mut out = Vec::new();
                assert_eq!(schema.decode(&bytes, &mut out).unwrap(), bytes.len());
                for i in 1..values.len() {
                    assert_eq!(out[i], values[i]);
                    assert_eq!(schema.column(&bytes, i).unwrap(), values[i]);
                }
                let mut again = Vec::new();
                schema.encode(&out, &mut again).unwrap();
                assert_eq!(again, bytes);
                assert!(schema.column(&bytes, 0).is_err());
                for cut in 0..bytes.len() {
                    assert!(schema.decode(&bytes[..cut], &mut out).is_err(), "cut {cut}");
                }
            }
        }
    }

    #[test]
    fn corruption_is_rejected() {
        let schema = schema(true);
        let values = [
            ValueRef::Int64(1),
            ValueRef::Text("a"),
            ValueRef::Int64(5),
            ValueRef::Float64(0.0),
            ValueRef::Boolean(true),
            ValueRef::Blob(b"xyz"),
        ];
        let mut bytes = Vec::new();
        schema.encode(&values, &mut bytes).unwrap();
        let mut out = Vec::new();
        let mut bad = bytes.clone();
        bad[0] = 4;
        assert!(schema.decode(&bad, &mut out).is_err());
        let mut bad = bytes.clone();
        bad[1] |= 0x80; // reserved null bits
        assert!(schema.decode(&bad, &mut out).is_err());
        let mut bad = bytes.clone();
        bad[2] += 1; // offset table disagrees with the body
        assert!(schema.decode(&bad, &mut out).is_err());
    }
}
