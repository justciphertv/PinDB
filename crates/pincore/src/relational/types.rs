// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

// Errors on the read path are built only when they happen (`ok_or_else`): an eagerly built
// `Error` is dropped on every call that succeeds, and some variants own heap data.
#![allow(clippy::unnecessary_lazy_evaluations)]

use std::cmp::Ordering;

use super::{Error, KeyFormat, Result, RowFormat};

pub(crate) const MAX_COLUMNS: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DataType {
    Boolean = 1,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Text,
    Blob,
}

impl DataType {
    pub fn from_tag(tag: u8) -> Result<Self> {
        match tag {
            1 => Ok(Self::Boolean),
            2 => Ok(Self::Int8),
            3 => Ok(Self::Int16),
            4 => Ok(Self::Int32),
            5 => Ok(Self::Int64),
            6 => Ok(Self::UInt64),
            7 => Ok(Self::Float32),
            8 => Ok(Self::Float64),
            9 => Ok(Self::Text),
            10 => Ok(Self::Blob),
            _ => Err(Error::Corrupt("unknown column type")),
        }
    }

    pub(crate) fn width(self) -> Option<usize> {
        match self {
            Self::Boolean | Self::Int8 => Some(1),
            Self::Int16 => Some(2),
            Self::Int32 | Self::Float32 => Some(4),
            Self::Int64 | Self::UInt64 | Self::Float64 => Some(8),
            Self::Text | Self::Blob => None,
        }
    }

    pub fn can_key(self) -> bool {
        !matches!(self, Self::Float32 | Self::Float64)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Boolean(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt64(u64),
    Float32(f32),
    Float64(f64),
    Text(String),
    Blob(Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValueRef<'a> {
    Null,
    Boolean(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt64(u64),
    Float32(f32),
    Float64(f64),
    Text(&'a str),
    Blob(&'a [u8]),
}

impl Value {
    pub fn as_ref(&self) -> ValueRef<'_> {
        match self {
            Self::Null => ValueRef::Null,
            Self::Boolean(v) => ValueRef::Boolean(*v),
            Self::Int8(v) => ValueRef::Int8(*v),
            Self::Int16(v) => ValueRef::Int16(*v),
            Self::Int32(v) => ValueRef::Int32(*v),
            Self::Int64(v) => ValueRef::Int64(*v),
            Self::UInt64(v) => ValueRef::UInt64(*v),
            Self::Float32(v) => ValueRef::Float32(*v),
            Self::Float64(v) => ValueRef::Float64(*v),
            Self::Text(v) => ValueRef::Text(v),
            Self::Blob(v) => ValueRef::Blob(v),
        }
    }
}

impl<'a> ValueRef<'a> {
    pub fn to_owned(self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Boolean(v) => Value::Boolean(v),
            Self::Int8(v) => Value::Int8(v),
            Self::Int16(v) => Value::Int16(v),
            Self::Int32(v) => Value::Int32(v),
            Self::Int64(v) => Value::Int64(v),
            Self::UInt64(v) => Value::UInt64(v),
            Self::Float32(v) => Value::Float32(v),
            Self::Float64(v) => Value::Float64(v),
            Self::Text(v) => Value::Text(v.to_owned()),
            Self::Blob(v) => Value::Blob(v.to_vec()),
        }
    }

    pub fn data_type(self) -> Option<DataType> {
        Some(match self {
            Self::Null => return None,
            Self::Boolean(_) => DataType::Boolean,
            Self::Int8(_) => DataType::Int8,
            Self::Int16(_) => DataType::Int16,
            Self::Int32(_) => DataType::Int32,
            Self::Int64(_) => DataType::Int64,
            Self::UInt64(_) => DataType::UInt64,
            Self::Float32(_) => DataType::Float32,
            Self::Float64(_) => DataType::Float64,
            Self::Text(_) => DataType::Text,
            Self::Blob(_) => DataType::Blob,
        })
    }

    /// Compares two non-null values of the same type. Floats use IEEE total order.
    pub fn compare(self, other: ValueRef<'a>) -> Result<Ordering> {
        Ok(match (self, other) {
            (Self::Boolean(a), Self::Boolean(b)) => a.cmp(&b),
            (Self::Int8(a), Self::Int8(b)) => a.cmp(&b),
            (Self::Int16(a), Self::Int16(b)) => a.cmp(&b),
            (Self::Int32(a), Self::Int32(b)) => a.cmp(&b),
            (Self::Int64(a), Self::Int64(b)) => a.cmp(&b),
            (Self::UInt64(a), Self::UInt64(b)) => a.cmp(&b),
            (Self::Float32(a), Self::Float32(b)) => a.total_cmp(&b),
            (Self::Float64(a), Self::Float64(b)) => a.total_cmp(&b),
            (Self::Text(a), Self::Text(b)) => a.as_bytes().cmp(b.as_bytes()),
            (Self::Blob(a), Self::Blob(b)) => a.cmp(b),
            _ => return Err(Error::TypeMismatch),
        })
    }

    /// Checked integer-to-integer conversion. No implicit casts are applied to rows.
    pub fn cast_integer(self, target: DataType) -> Result<Value> {
        let integer = match self {
            Self::Int8(v) => i128::from(v),
            Self::Int16(v) => i128::from(v),
            Self::Int32(v) => i128::from(v),
            Self::Int64(v) => i128::from(v),
            Self::UInt64(v) => i128::from(v),
            _ => return Err(Error::TypeMismatch),
        };
        match target {
            DataType::Int8 => i8::try_from(integer).map(Value::Int8),
            DataType::Int16 => i16::try_from(integer).map(Value::Int16),
            DataType::Int32 => i32::try_from(integer).map(Value::Int32),
            DataType::Int64 => i64::try_from(integer).map(Value::Int64),
            DataType::UInt64 => u64::try_from(integer).map(Value::UInt64),
            _ => return Err(Error::TypeMismatch),
        }
        .map_err(|_| Error::IntegerOverflow)
    }

    pub(crate) fn encoded_len(self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            Self::Blob(bytes) => bytes.len(),
            _ => self.data_type().and_then(DataType::width).unwrap_or(0),
        }
    }

    pub(crate) fn encode(self, out: &mut [u8]) {
        match self {
            Self::Null => (),
            Self::Boolean(v) => out[0] = u8::from(v),
            Self::Int8(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Int16(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Int32(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Int64(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::UInt64(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Float32(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Float64(v) => out.copy_from_slice(&v.to_le_bytes()),
            Self::Text(v) => out.copy_from_slice(v.as_bytes()),
            Self::Blob(v) => out.copy_from_slice(v),
        }
    }
}

#[inline]
pub(crate) fn decode_value(kind: DataType, bytes: &[u8]) -> Result<ValueRef<'_>> {
    fn array<const N: usize>(bytes: &[u8]) -> Result<[u8; N]> {
        bytes
            .try_into()
            .map_err(|_| Error::Corrupt("invalid value width"))
    }
    Ok(match kind {
        DataType::Boolean => match bytes {
            [0] => ValueRef::Boolean(false),
            [1] => ValueRef::Boolean(true),
            _ => return Err(Error::Corrupt("invalid boolean")),
        },
        DataType::Int8 => ValueRef::Int8(i8::from_le_bytes(array(bytes)?)),
        DataType::Int16 => ValueRef::Int16(i16::from_le_bytes(array(bytes)?)),
        DataType::Int32 => ValueRef::Int32(i32::from_le_bytes(array(bytes)?)),
        DataType::Int64 => ValueRef::Int64(i64::from_le_bytes(array(bytes)?)),
        DataType::UInt64 => ValueRef::UInt64(u64::from_le_bytes(array(bytes)?)),
        DataType::Float32 => ValueRef::Float32(f32::from_le_bytes(array(bytes)?)),
        DataType::Float64 => ValueRef::Float64(f64::from_le_bytes(array(bytes)?)),
        DataType::Text => {
            ValueRef::Text(std::str::from_utf8(bytes).map_err(|_| Error::Corrupt("invalid UTF-8"))?)
        }
        DataType::Blob => ValueRef::Blob(bytes),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    name: String,
    kind: DataType,
    nullable: bool,
    default: Option<Value>,
}

impl Column {
    pub fn new(name: impl Into<String>, kind: DataType) -> Self {
        Self {
            name: name.into(),
            kind,
            nullable: false,
            default: None,
        }
    }
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }
    pub fn with_default(mut self, value: Value) -> Self {
        self.default = Some(value);
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn data_type(&self) -> DataType {
        self.kind
    }
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }
    pub fn default_value(&self) -> Option<ValueRef<'_>> {
        self.default.as_ref().map(Value::as_ref)
    }
    pub(crate) fn missing(&self) -> Result<ValueRef<'_>> {
        self.default_value()
            .or_else(|| self.nullable.then_some(ValueRef::Null))
            .ok_or_else(|| Error::NullRequired)
    }
    pub(crate) fn validate_value(&self, value: ValueRef<'_>) -> Result<()> {
        match value.data_type() {
            None if !self.nullable => Err(Error::NullRequired),
            Some(kind) if kind != self.kind => Err(Error::TypeMismatch),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TableDefinition {
    pub(crate) columns: Vec<Column>,
    pub(crate) primary: Vec<usize>,
    /// The owning database's key format. Set by the catalog when the definition is stored
    /// or loaded; a caller-built definition starts at format 1. Not part of the schema, so
    /// equality ignores it.
    pub(crate) key_format: KeyFormat,
    /// The owning database's row format; set and ignored like `key_format`.
    pub(crate) row_format: RowFormat,
}

impl PartialEq for TableDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.columns == other.columns && self.primary == other.primary
    }
}

impl TableDefinition {
    /// Primary-key positions are zero-based, in comparison order.
    pub fn new(columns: Vec<Column>, primary: Vec<usize>) -> Result<Self> {
        if columns.is_empty()
            || columns.len() > MAX_COLUMNS
            || primary.is_empty()
            || primary.len() > columns.len()
        {
            return Err(Error::InvalidDefinition(
                "invalid column or primary-key count",
            ));
        }
        for (index, column) in columns.iter().enumerate() {
            identifier(column.name())?;
            if columns[..index]
                .iter()
                .any(|prior| prior.name == column.name)
            {
                return Err(Error::InvalidDefinition("duplicate column"));
            }
            if let Some(value) = column.default_value() {
                column.validate_value(value)?;
                if value.encoded_len() > crate::btree::MAX_VALUE_SIZE {
                    return Err(Error::CatalogTooLarge);
                }
            }
        }
        for (index, &position) in primary.iter().enumerate() {
            let column = columns
                .get(position)
                .ok_or_else(|| Error::ColumnOutOfRange)?;
            if column.nullable || !column.kind.can_key() || primary[..index].contains(&position) {
                return Err(Error::InvalidDefinition(
                    "nullable, unsupported, or repeated primary key",
                ));
            }
        }
        Ok(Self {
            columns,
            primary,
            key_format: KeyFormat::V1,
            row_format: RowFormat::Current,
        })
    }
    /// The key format of the database this definition was loaded from.
    pub fn key_format(&self) -> KeyFormat {
        self.key_format
    }
    pub(crate) fn with_key_format(mut self, format: KeyFormat) -> Self {
        self.key_format = format;
        self
    }
    /// The row format of the database this definition was loaded from.
    pub fn row_format(&self) -> RowFormat {
        self.row_format
    }
    pub(crate) fn with_row_format(mut self, format: RowFormat) -> Self {
        self.row_format = format;
        self
    }
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }
    pub fn primary_key(&self) -> &[usize] {
        &self.primary
    }
    pub fn column_position(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }
}

pub(crate) fn identifier(name: &str) -> Result<()> {
    let bytes = name.as_bytes();
    if bytes.is_empty()
        || bytes.len() > 63
        || name.starts_with("pin_")
        || !(bytes[0].is_ascii_lowercase() || bytes[0] == b'_')
        || bytes
            .iter()
            .any(|&b| !b.is_ascii_lowercase() && !b.is_ascii_digit() && b != b'_')
    {
        return Err(Error::InvalidName);
    }
    Ok(())
}

#[cfg(feature = "fuzzing")]
impl DataType {
    /// Fuzzing hook: decodes one stored value of this type.
    pub(crate) fn fuzz_decode(self, bytes: &[u8]) -> Result<ValueRef<'_>> {
        decode_value(self, bytes)
    }
}
