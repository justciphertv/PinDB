// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::types::{MAX_COLUMNS, decode_value, identifier};
use super::{
    Column, DataType, Error, Result, RowLayout, TableDefinition, TableId, Value, ValueRef,
};
use crate::btree::MAX_VALUE_SIZE;

pub(crate) const META: &[u8] = &[0];
pub(crate) const SCHEMA_TAG: u8 = 1;
pub(crate) const NAME_TAG: u8 = 2;
pub(crate) const TABLE_TAG: u8 = 3;
pub(crate) const DROPPED_TAG: u8 = 4;
pub(crate) const PUBLIC: &str = "public";
const FORMAT: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaId(pub(crate) u64);

impl SchemaId {
    pub fn get(self) -> u64 {
        self.0
    }
}

/// An immutable table descriptor loaded from a transaction's catalog snapshot.
#[derive(Debug, Clone)]
pub struct Table {
    pub(crate) id: TableId,
    pub(crate) schema: SchemaId,
    pub(crate) name: String,
    pub(crate) layout: RowLayout,
}

impl Table {
    pub fn id(&self) -> TableId {
        self.id
    }
    pub fn schema_id(&self) -> SchemaId {
        self.schema
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn layout(&self) -> &RowLayout {
        &self.layout
    }
}

pub(crate) fn meta(identity: [u8; 16], next: u64) -> Vec<u8> {
    let mut bytes = b"PNRC".to_vec();
    bytes.extend(FORMAT.to_le_bytes());
    bytes.extend(identity);
    bytes.extend(next.to_le_bytes());
    bytes
}

pub(crate) fn next_id(bytes: &[u8], identity: [u8; 16]) -> Result<u64> {
    let mut input = Input(bytes);
    if input.take(4)? != b"PNRC" {
        return Err(Error::Corrupt("catalog magic"));
    }
    let version = input.u16()?;
    if version != FORMAT {
        return Err(Error::UnsupportedFormat(version));
    }
    if input.take(16)? != identity {
        return Err(Error::Corrupt("catalog database identity"));
    }
    let next = input.id()?;
    input.finish()?;
    if next < 2 {
        return Err(Error::Corrupt("catalog identifier sequence"));
    }
    Ok(next)
}

pub(crate) fn object_key(tag: u8, id: u64) -> Vec<u8> {
    let mut key = Vec::with_capacity(16);
    key.push(tag);
    key.extend(id.to_be_bytes());
    key
}

pub(crate) fn name_key(mut prefix: Vec<u8>, name: &str) -> Result<Vec<u8>> {
    identifier(name)?;
    prefix.extend(name.as_bytes());
    Ok(prefix)
}

pub(crate) fn catalog_name(bytes: &[u8]) -> Result<&str> {
    let name = std::str::from_utf8(bytes).map_err(|_| Error::Corrupt("identifier encoding"))?;
    identifier(name).map_err(|_| Error::Corrupt("stored identifier"))?;
    Ok(name)
}

pub(crate) fn id_value(bytes: &[u8]) -> Result<u64> {
    let mut input = Input(bytes);
    let id = input.id()?;
    input.finish()?;
    Ok(id)
}

pub(crate) fn schema_id(
    get: &impl Fn(&[u8]) -> Result<Option<Vec<u8>>>,
    name: &str,
) -> Result<SchemaId> {
    let key = name_key(vec![SCHEMA_TAG], name)?;
    let value = get(&key)?.ok_or(Error::NotFound)?;
    Ok(SchemaId(id_value(&value)?))
}

pub(crate) fn table(
    get: &impl Fn(&[u8]) -> Result<Option<Vec<u8>>>,
    schema: &str,
    name: &str,
) -> Result<Table> {
    let schema = schema_id(get, schema)?;
    let key = name_key(object_key(NAME_TAG, schema.0), name)?;
    let id = TableId(id_value(&get(&key)?.ok_or(Error::NotFound)?)?);
    let bytes =
        get(&object_key(TABLE_TAG, id.0))?.ok_or(Error::Corrupt("missing table definition"))?;
    let table = decode_table(&bytes)?;
    if table.id != id || table.schema != schema || table.name != name {
        return Err(Error::Corrupt("table name mapping"));
    }
    Ok(table)
}

pub(crate) fn encode_table(table: &Table) -> Result<Vec<u8>> {
    let mut out = vec![1];
    out.extend(table.id.0.to_le_bytes());
    out.extend(table.schema.0.to_le_bytes());
    write_name(&mut out, &table.name);
    let definition = table.layout.definition();
    out.push(definition.columns().len() as u8);
    out.push(definition.primary_key().len() as u8);
    out.extend(definition.primary_key().iter().map(|&n| n as u8));
    out.push(table.layout.schema_version());
    out.extend(table.layout.versions().iter().map(|&n| n as u8));
    for column in definition.columns() {
        write_name(&mut out, column.name());
        out.push(column.data_type() as u8);
        out.push(u8::from(column.is_nullable()));
        match column.default_value() {
            None => out.push(0),
            Some(ValueRef::Null) => out.push(1),
            Some(value) => {
                let len = value.encoded_len();
                if len > MAX_VALUE_SIZE {
                    return Err(Error::CatalogTooLarge);
                }
                out.push(2);
                out.extend((len as u16).to_le_bytes());
                let offset = out.len();
                out.resize(offset + len, 0);
                value.encode(&mut out[offset..]);
            }
        }
        if out.len() > MAX_VALUE_SIZE {
            return Err(Error::CatalogTooLarge);
        }
    }
    Ok(out)
}

fn write_name(out: &mut Vec<u8>, name: &str) {
    out.push(name.len() as u8);
    out.extend(name.as_bytes());
}

pub(crate) fn decode_table(bytes: &[u8]) -> Result<Table> {
    if bytes.len() > MAX_VALUE_SIZE {
        return Err(Error::Corrupt("table definition size"));
    }
    let mut input = Input(bytes);
    let format = input.u8()?;
    if format != 1 {
        return Err(Error::UnsupportedFormat(format.into()));
    }
    let id = TableId(input.id()?);
    let schema = SchemaId(input.id()?);
    let name = input.name()?.to_owned();
    let count = usize::from(input.u8()?);
    if !(1..=MAX_COLUMNS).contains(&count) || id.0 < 2 {
        return Err(Error::Corrupt("table definition header"));
    }
    let primary_len = usize::from(input.u8()?);
    let primary: Vec<_> = input
        .take(primary_len)?
        .iter()
        .copied()
        .map(usize::from)
        .collect();
    let version_len = usize::from(input.u8()?);
    let versions: Vec<_> = input
        .take(version_len)?
        .iter()
        .copied()
        .map(usize::from)
        .collect();
    let initial = *versions
        .first()
        .ok_or(Error::Corrupt("missing initial schema"))?;
    if initial == 0
        || versions.last() != Some(&count)
        || versions.windows(2).any(|w| w[0] + 1 != w[1])
        || primary.iter().any(|&index| index >= initial)
    {
        return Err(Error::Corrupt("schema version history"));
    }
    let mut columns = Vec::with_capacity(count);
    for index in 0..count {
        let name = input.name()?.to_owned();
        let kind = DataType::from_tag(input.u8()?)?;
        let mut column = Column::new(name, kind);
        match input.u8()? {
            0 => {}
            1 => column = column.nullable(),
            _ => return Err(Error::Corrupt("nullability tag")),
        }
        match input.u8()? {
            0 => {}
            1 => column = column.with_default(Value::Null),
            2 => {
                let len = usize::from(input.u16()?);
                column = column.with_default(decode_value(kind, input.take(len)?)?.to_owned());
            }
            _ => return Err(Error::Corrupt("default tag")),
        }
        if index >= initial {
            column
                .missing()
                .map_err(|_| Error::Corrupt("missing historical column default"))?;
        }
        columns.push(column);
    }
    input.finish()?;
    let definition =
        TableDefinition::new(columns, primary).map_err(|_| Error::Corrupt("table definition"))?;
    Ok(Table {
        id,
        schema,
        name,
        layout: RowLayout::with_versions(definition, versions),
    })
}

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (value, rest) = self
            .0
            .split_at_checked(n)
            .ok_or(Error::Corrupt("truncated catalog record"))?;
        self.0 = rest;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn id(&mut self) -> Result<u64> {
        let id = u64::from_le_bytes(self.take(8)?.try_into().unwrap());
        if id == 0 {
            return Err(Error::Corrupt("zero object identifier"));
        }
        Ok(id)
    }
    fn name(&mut self) -> Result<&'a str> {
        let len = self.u8()?;
        catalog_name(self.take(usize::from(len))?)
    }
    fn finish(&self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Corrupt("trailing catalog bytes"))
        }
    }
}
