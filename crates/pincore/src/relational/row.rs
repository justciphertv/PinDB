// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::{Error, Result, TableDefinition, Value, ValueRef, types::decode_value};
use crate::btree::MAX_VALUE_SIZE;

const FORMAT: u8 = 1;
const HEADER: usize = 2; // format and table-local append-only schema version

#[derive(Clone, Debug)]
struct Slot {
    offset: usize,
    end: usize,
    previous_var: Option<usize>,
    variable: bool,
}

#[derive(Clone, Debug)]
pub struct RowLayout {
    definition: TableDefinition,
    versions: Vec<usize>,
    slots: Vec<Slot>,
}

impl RowLayout {
    pub fn new(definition: TableDefinition) -> Self {
        let count = definition.columns.len();
        Self::with_versions(definition, vec![count])
    }

    pub(crate) fn with_versions(definition: TableDefinition, versions: Vec<usize>) -> Self {
        let mut offset = 0;
        let mut previous_var = None;
        let slots = definition
            .columns
            .iter()
            .map(|column| {
                let width = column.data_type().width();
                let slot = Slot {
                    offset,
                    end: offset + width.unwrap_or(2),
                    previous_var,
                    variable: width.is_none(),
                };
                if slot.variable {
                    previous_var = Some(offset);
                }
                offset = slot.end;
                slot
            })
            .collect();
        Self {
            definition,
            versions,
            slots,
        }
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

    pub fn encode(&self, values: &[ValueRef<'_>]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.encode_into(values, &mut bytes)?;
        Ok(bytes)
    }

    /// Encodes a prefix of columns and supplies defaults for omitted trailing columns.
    /// On error the reusable output buffer retains its previous contents.
    pub fn encode_into(&self, values: &[ValueRef<'_>], bytes: &mut Vec<u8>) -> Result<()> {
        let count = self.slots.len();
        if values.len() > count {
            return Err(Error::FieldCount);
        }
        let fixed_start = HEADER + count.div_ceil(8);
        let payload_start = fixed_start + self.slots[count - 1].end;
        let mut total = payload_start;
        for (index, column) in self.definition.columns.iter().enumerate() {
            let value = match values.get(index) {
                Some(value) => *value,
                None => column.missing()?,
            };
            column.validate_value(value)?;
            if self.slots[index].variable {
                total = total
                    .checked_add(value.encoded_len())
                    .ok_or(Error::RowTooLarge)?;
            }
        }
        if total > MAX_VALUE_SIZE {
            return Err(Error::RowTooLarge);
        }

        bytes.clear();
        bytes.resize(total, 0);
        bytes[..HEADER].copy_from_slice(&[FORMAT, self.schema_version()]);
        let mut end = 0;
        for (index, (column, slot)) in self.definition.columns.iter().zip(&self.slots).enumerate() {
            let value = match values.get(index) {
                Some(value) => *value,
                None => column.missing()?,
            };
            if value == ValueRef::Null {
                bytes[HEADER + index / 8] |= 1 << (index % 8);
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
    pub fn decode<'a>(&'a self, bytes: &'a [u8]) -> Result<RowRef<'a>> {
        if bytes.len() > MAX_VALUE_SIZE {
            return Err(Error::Corrupt("oversized row"));
        }
        let [format, version] = bytes
            .first_chunk::<HEADER>()
            .copied()
            .ok_or(Error::Corrupt("short row header"))?;
        if format != FORMAT {
            return Err(Error::UnsupportedFormat(u16::from(format)));
        }
        let slot = version
            .checked_sub(1)
            .ok_or(Error::Corrupt("zero row schema version"))?;
        let count = *self
            .versions
            .get(usize::from(slot))
            .ok_or(Error::Corrupt("unknown row schema version"))?;
        let fixed_start = HEADER + count.div_ceil(8);
        let body_end = fixed_start + self.slots[count - 1].end;
        let fixed = bytes
            .get(fixed_start..body_end)
            .ok_or(Error::Corrupt("truncated fixed region"))?;
        let nulls = &bytes[HEADER..fixed_start];
        let payload = &bytes[body_end..];
        let unused = count % 8;
        if unused != 0 && nulls[nulls.len() - 1] >> unused != 0 {
            return Err(Error::Corrupt("reserved null bits"));
        }
        let mut prior = 0;
        for (index, slot) in self.slots[..count].iter().enumerate() {
            let null = nulls[index / 8] & (1 << (index % 8)) != 0;
            if null && !self.definition.columns[index].is_nullable() {
                return Err(Error::Corrupt("NULL in required column"));
            }
            if slot.variable {
                let end = offset(fixed, slot.offset);
                if end < prior || end > payload.len() || (null && end != prior) {
                    return Err(Error::Corrupt("out-of-bounds variable offset"));
                }
                prior = end;
            }
        }
        if prior != payload.len() {
            return Err(Error::Corrupt("trailing row bytes"));
        }
        Ok(RowRef {
            layout: self,
            count,
            version,
            nulls,
            fixed,
            payload,
        })
    }
}

fn offset(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]))
}

pub struct RowRef<'a> {
    layout: &'a RowLayout,
    count: usize,
    version: u8,
    nulls: &'a [u8],
    fixed: &'a [u8],
    payload: &'a [u8],
}

impl<'a> RowRef<'a> {
    pub fn stored_schema_version(&self) -> u8 {
        self.version
    }

    pub fn get(&self, index: usize) -> Result<ValueRef<'a>> {
        let column = self
            .layout
            .definition
            .columns
            .get(index)
            .ok_or(Error::ColumnOutOfRange)?;
        if index >= self.count {
            return column.missing();
        }
        if self.nulls[index / 8] & (1 << (index % 8)) != 0 {
            return Ok(ValueRef::Null);
        }
        let slot = &self.layout.slots[index];
        let bytes = if slot.variable {
            let start = slot.previous_var.map_or(0, |at| offset(self.fixed, at));
            &self.payload[start..offset(self.fixed, slot.offset)]
        } else {
            &self.fixed[slot.offset..slot.end]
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
