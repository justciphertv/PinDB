// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use super::check::{Check, CheckExpr};
use super::constraint::{ForeignKey, Reference, ReferentialAction};
use super::index::{self, ENCODING, INDEX_TAG, Index, IndexDefinition, IndexId, IndexState};
use super::types::{MAX_COLUMNS, decode_value, identifier};
use super::{
    Column, DataType, Error, KeyFormat, Result, RowFormat, RowLayout, TableDefinition, TableId,
    Value, ValueRef,
};
use crate::btree::MAX_VALUE_SIZE;
use crate::database::{ReadTransaction, WriteTransaction};

/// Retained descriptors per table id. Older definitions are evicted first.
pub(crate) const MAX_VERSIONS_PER_TABLE: usize = 4;
/// Retained descriptors across all tables. Reaching the bound clears the cache.
pub(crate) const MAX_CACHED_DESCRIPTORS: usize = 1024;

pub(crate) const META: &[u8] = &[0];
pub(crate) const SCHEMA_TAG: u8 = 1;
pub(crate) const NAME_TAG: u8 = 2;
pub(crate) const TABLE_TAG: u8 = 3;
pub(crate) const DROPPED_TAG: u8 = 4;
/// Big-endian schema ID, then index name -> little-endian table ID and index ID.
pub(crate) const INDEX_NAME_TAG: u8 = 5;
/// Big-endian retired index ID -> empty tombstone until its entries are purged.
pub(crate) const DROPPED_INDEX_TAG: u8 = 6;
/// Highest catalog record tag.
pub(crate) const LAST_CATALOG_TAG: u8 = DROPPED_INDEX_TAG;
/// First byte of every row key (`key::prefix`). Must match `key.rs`.
pub(crate) const ROW_TAG: u8 = 0x20;
pub(crate) const PUBLIC: &str = "public";

/// Whether `key` holds a catalog record, as opposed to a row or an index entry.
pub(crate) fn is_catalog_key(key: &[u8]) -> bool {
    matches!(key.first(), Some(&tag) if tag <= LAST_CATALOG_TAG)
}

/// Whether a key is owned by the relational layer: any catalog record
/// (tags `0..=LAST_CATALOG_TAG`), any row key (`ROW_TAG`) or any index entry (`INDEX_TAG`).
/// Other bytes and empty keys are not reserved.
pub(crate) fn is_reserved_key(key: &[u8]) -> bool {
    matches!(key.first(), Some(&tag) if tag <= LAST_CATALOG_TAG || tag == ROW_TAG || tag == INDEX_TAG)
}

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
    /// Secondary indexes in creation order, including ones still being built.
    pub(crate) indexes: Vec<Index>,
    pub(crate) constraints: Constraints,
}

/// CHECK constraints, foreign keys, and the foreign keys that reference the table.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Constraints {
    pub(crate) checks: Vec<Check>,
    pub(crate) foreign_keys: Vec<ForeignKey>,
    pub(crate) referenced_by: Vec<Reference>,
}

impl Constraints {
    fn is_empty(&self) -> bool {
        self.checks.is_empty() && self.foreign_keys.is_empty() && self.referenced_by.is_empty()
    }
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
    /// Every secondary index, in creation order. Includes indexes still being built, which
    /// writers maintain but queries must not use.
    pub fn indexes(&self) -> &[Index] {
        &self.indexes
    }
    pub fn index(&self, name: &str) -> Option<&Index> {
        self.indexes.iter().find(|index| index.name == name)
    }
    pub fn index_by_id(&self, id: IndexId) -> Option<&Index> {
        self.indexes.iter().find(|index| index.id == id)
    }
    /// CHECK constraints, in declaration order.
    pub fn checks(&self) -> &[Check] {
        &self.constraints.checks
    }
    /// Foreign keys of this table, in declaration order.
    pub fn foreign_keys(&self) -> &[ForeignKey] {
        &self.constraints.foreign_keys
    }
    pub fn foreign_key(&self, name: &str) -> Option<&ForeignKey> {
        self.constraints
            .foreign_keys
            .iter()
            .find(|fk| fk.name == name)
    }
    pub(crate) fn key_format(&self) -> KeyFormat {
        self.layout.definition().key_format()
    }

    /// The namespace every row key of this table starts with.
    pub(crate) fn row_prefix(&self) -> Vec<u8> {
        super::key::prefix(self.key_format(), self.id)
    }

    pub(crate) fn row_prefix_len(&self) -> usize {
        super::key::prefix_len(self.key_format(), self.id)
    }

    /// Exclusive end of this table's row keys.
    pub(crate) fn row_fence(&self) -> Vec<u8> {
        super::key::fence(self.key_format(), self.id)
    }

    /// Foreign keys, of any table, that reference this table.
    pub fn referenced_by(&self) -> &[Reference] {
        &self.constraints.referenced_by
    }
}

/// How a database lays out the records of its leaf pages (`docs/specs/btree-node.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LeafFormat {
    /// Layout 0: 4-byte slots and a 2-byte key length in every record.
    #[default]
    V1,
    /// Compact leaves (layout 1, ADR 0033): each leaf stores the key prefix its records share
    /// once, 2-byte slots and self-delimiting records. Requires key format 2 and row format 3.
    /// Builds without it reject the database with `UnsupportedFormat(4)`.
    V2,
}

impl LeafFormat {
    /// The format `RelationalDatabase::create` records when none is named: compact leaves
    /// (ADR 0034), or layout 0 under the qualification-only `test-legacy-formats` feature.
    pub const DEFAULT_NEW: Self = if cfg!(feature = "test-legacy-formats") {
        Self::V1
    } else {
        Self::V2
    };
}

/// The key, row and leaf formats of one database, recorded together as the catalog meta
/// version.
///
/// | version | key format | row format | leaf format |
/// |---|---|---|---|
/// | 1 | 1 | current | 1 |
/// | 2 | 2 | current | 1 |
/// | 3 | 2 | row format 3 | 1 |
/// | 4 | 2 | row format 3 | 2 (compact leaves) |
///
/// Builds that predate a version reject it with `UnsupportedFormat(version)` before reading
/// any row or index entry: [`KeyFormat::from_version`] knows only 1 and 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StorageFormat {
    pub(crate) key: KeyFormat,
    pub(crate) row: RowFormat,
    pub(crate) leaf: LeafFormat,
}

impl StorageFormat {
    /// Row format 3 requires key format 2.
    pub(crate) fn new(key: KeyFormat, row: RowFormat) -> Result<Self> {
        Self::with_leaves(key, row, LeafFormat::V1)
    }

    /// Row format 3 requires key format 2, and compact leaves require both.
    pub(crate) fn with_leaves(key: KeyFormat, row: RowFormat, leaf: LeafFormat) -> Result<Self> {
        if row == RowFormat::V3 && key != KeyFormat::V2 {
            return Err(Error::InvalidDefinition(
                "row format 3 requires key format 2",
            ));
        }
        if leaf == LeafFormat::V2 && row != RowFormat::V3 {
            return Err(Error::InvalidDefinition(
                "leaf format 2 requires key format 2 and row format 3",
            ));
        }
        Ok(Self { key, row, leaf })
    }

    pub(crate) fn version(self) -> u16 {
        match (self.row, self.leaf) {
            (RowFormat::Current, _) => self.key.version(),
            (RowFormat::V3, LeafFormat::V1) => 3,
            (RowFormat::V3, LeafFormat::V2) => 4,
        }
    }

    pub(crate) fn from_version(version: u16) -> Result<Self> {
        match version {
            3 => Self::new(KeyFormat::V2, RowFormat::V3),
            4 => Self::with_leaves(KeyFormat::V2, RowFormat::V3, LeafFormat::V2),
            other => Ok(Self {
                key: KeyFormat::from_version(other)?,
                row: RowFormat::Current,
                leaf: LeafFormat::V1,
            }),
        }
    }
}

impl From<KeyFormat> for StorageFormat {
    fn from(key: KeyFormat) -> Self {
        Self {
            key,
            row: RowFormat::Current,
            leaf: LeafFormat::V1,
        }
    }
}

/// The catalog meta record. Its version is the database's [`StorageFormat`].
pub(crate) fn meta(format: impl Into<StorageFormat>, identity: [u8; 16], next: u64) -> Vec<u8> {
    let mut bytes = b"PNRC".to_vec();
    bytes.extend(format.into().version().to_le_bytes());
    bytes.extend(identity);
    bytes.extend(next.to_le_bytes());
    bytes
}

/// The formats a catalog meta record declares.
pub(crate) fn meta_format(bytes: &[u8]) -> Result<StorageFormat> {
    let mut input = Input(bytes);
    if input.take(4)? != b"PNRC" {
        return Err(Error::Corrupt("catalog magic"));
    }
    StorageFormat::from_version(input.u16()?)
}

pub(crate) fn next_id(
    bytes: &[u8],
    identity: [u8; 16],
    format: impl Into<StorageFormat>,
) -> Result<u64> {
    let format = format.into();
    let mut input = Input(bytes);
    if input.take(4)? != b"PNRC" {
        return Err(Error::Corrupt("catalog magic"));
    }
    if StorageFormat::from_version(input.u16()?)? != format {
        return Err(Error::Corrupt("catalog storage format changed"));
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

/// Read access to one MVCC snapshot or write overlay, without copying values.
pub(crate) trait CatalogSnapshot {
    fn value_with<T>(&self, key: &[u8], read: impl FnOnce(&[u8]) -> T) -> Result<Option<T>>;
}

impl CatalogSnapshot for ReadTransaction {
    fn value_with<T>(&self, key: &[u8], read: impl FnOnce(&[u8]) -> T) -> Result<Option<T>> {
        Ok(self.with_value(key, read)?)
    }
}

impl CatalogSnapshot for WriteTransaction {
    fn value_with<T>(&self, key: &[u8], read: impl FnOnce(&[u8]) -> T) -> Result<Option<T>> {
        Ok(self.with_value(key, read)?)
    }
}

/// Validated, immutable table descriptors. A cached entry is used only when its
/// stored bytes are exactly the TABLE_TAG record visible to the caller, so the
/// result is always what `decode_table` would produce for that snapshot.
///
/// It also remembers which table id a `(schema, table)` name resolved to. That mapping is only a
/// hint: [`table_cached`] uses it to read the hinted table's TABLE_TAG record from the caller's
/// snapshot, and accepts it only when those bytes match a cached descriptor whose schema and name
/// are the ones requested. See the function for why that is equivalent to the full lookup.
/// Remembered `schema -> table name -> (schema id, table id)` resolutions.
type NameHints = HashMap<String, HashMap<String, (SchemaId, TableId)>>;

#[derive(Default)]
pub(crate) struct DescriptorCache {
    /// Formats of the owning database; every descriptor decoded here carries them.
    format: StorageFormat,
    entries: RwLock<HashMap<u64, Vec<Entry>>>,
    names: RwLock<NameHints>,
    /// `ANALYZE` results, in memory only; see `statistics.rs`.
    pub(crate) statistics: super::statistics::StatisticsStore,
}

struct Entry {
    bytes: Box<[u8]>,
    table: Arc<Table>,
}

enum Probe {
    Hit(Arc<Table>),
    Miss(Vec<u8>),
}

impl DescriptorCache {
    pub(crate) fn new(format: impl Into<StorageFormat>) -> Self {
        Self {
            format: format.into(),
            ..Self::default()
        }
    }

    pub(crate) fn key_format(&self) -> KeyFormat {
        self.format.key
    }

    pub(crate) fn row_format(&self) -> RowFormat {
        self.format.row
    }

    pub(crate) fn leaf_format(&self) -> LeafFormat {
        self.format.leaf
    }

    pub(crate) fn storage_format(&self) -> StorageFormat {
        self.format
    }

    /// A poisoned lock is treated as a miss.
    fn lookup(&self, id: u64, bytes: &[u8]) -> Option<Arc<Table>> {
        let entries = self.entries.read().ok()?;
        entries
            .get(&id)?
            .iter()
            .find(|entry| *entry.bytes == *bytes)
            .map(|entry| Arc::clone(&entry.table))
    }

    /// A poisoned lock is treated as a skipped insert.
    fn insert(&self, id: u64, bytes: &[u8], table: &Arc<Table>) {
        let Ok(mut entries) = self.entries.write() else {
            return;
        };
        if entries
            .get(&id)
            .is_some_and(|list| list.iter().any(|entry| *entry.bytes == *bytes))
        {
            return;
        }
        if entries.values().map(Vec::len).sum::<usize>() >= MAX_CACHED_DESCRIPTORS {
            entries.clear();
        }
        let list = entries.entry(id).or_default();
        if list.len() >= MAX_VERSIONS_PER_TABLE {
            list.remove(0);
        }
        list.push(Entry {
            bytes: bytes.into(),
            table: Arc::clone(table),
        });
    }

    /// The table a name last resolved to, if remembered. A poisoned lock is treated as a miss.
    fn resolution(&self, schema: &str, name: &str) -> Option<(SchemaId, TableId)> {
        let names = self.names.read().ok()?;
        names.get(schema)?.get(name).copied()
    }

    /// Remembers a validated resolution. A poisoned lock is treated as a skipped insert.
    fn remember(&self, schema: &str, name: &str, table: &Table) {
        let Ok(mut names) = self.names.write() else {
            return;
        };
        let target = (table.schema, table.id);
        if names
            .get(schema)
            .and_then(|tables| tables.get(name))
            .is_some_and(|known| *known == target)
        {
            return;
        }
        if names.values().map(HashMap::len).sum::<usize>() >= MAX_CACHED_DESCRIPTORS {
            names.clear();
        }
        names
            .entry(schema.to_owned())
            .or_default()
            .insert(name.to_owned(), target);
    }

    #[cfg(test)]
    pub(crate) fn resolutions(&self) -> usize {
        self.names
            .read()
            .map_or(0, |names| names.values().map(HashMap::len).sum())
    }

    #[cfg(test)]
    pub(crate) fn versions(&self, id: u64) -> usize {
        self.entries
            .read()
            .map_or(0, |entries| entries.get(&id).map_or(0, Vec::len))
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries
            .read()
            .map_or(0, |entries| entries.values().map(Vec::len).sum())
    }

    #[cfg(test)]
    pub(crate) fn insert_for_test(&self, id: u64, bytes: &[u8], table: Arc<Table>) {
        self.insert(id, bytes, &table);
    }

    #[cfg(test)]
    pub(crate) fn poison_for_test(&self) {
        let cache = std::panic::AssertUnwindSafe(&self.entries);
        let _ = std::panic::catch_unwind(move || {
            let _guard = cache.write();
            panic!("poison descriptor cache");
        });
    }
}

/// Resolves a table name to a validated descriptor, reusing a cached one when
/// the snapshot's TABLE_TAG bytes match exactly.
///
/// The full lookup reads three records: the schema name, the table name and the table
/// definition. When the cache remembers which table the name resolved to, one read suffices:
/// the hinted table's TABLE_TAG record in this snapshot. It is accepted only when its bytes
/// equal a cached descriptor that names the requested schema and table. That is equivalent to
/// the full lookup because
///
/// * table ids are allocated from a counter and never reused, so a record under the hinted id
///   is the hinted table in every snapshot that has it;
/// * every DDL statement writes a table's name record and its TABLE_TAG record (which encodes
///   the id, schema id and name) in one transaction, so a visible record naming `name` in schema
///   `schema` means the name maps to that id in this snapshot. A drop deletes the record, and a
///   rename rewrites it with the new name, so either one sends the lookup down the full path;
/// * schemas are only ever created, never renamed or dropped, so a remembered schema id stays
///   the schema of that name; a snapshot older than the schema has no table record under it.
///
/// Anything else, including a snapshot that predates the table, takes the full path.
pub(crate) fn table_cached<S: CatalogSnapshot>(
    snapshot: &S,
    cache: &DescriptorCache,
    schema: &str,
    name: &str,
) -> Result<Arc<Table>> {
    if let Some((schema_id, id)) = cache.resolution(schema, name) {
        let mut key = [TABLE_TAG; 9];
        key[1..].copy_from_slice(&id.0.to_be_bytes());
        let hit = snapshot
            .value_with(&key, |bytes| cache.lookup(id.0, bytes))?
            .flatten()
            .filter(|table| table.id == id && table.schema == schema_id && table.name == name);
        if let Some(table) = hit {
            return Ok(table);
        }
    }
    let table = table_resolved(snapshot, cache, schema, name)?;
    cache.remember(schema, name, &table);
    Ok(table)
}

/// Loads a table descriptor by identifier, reusing a cached descriptor for identical bytes.
pub(crate) fn table_by_id<S: CatalogSnapshot>(
    snapshot: &S,
    cache: &DescriptorCache,
    id: TableId,
) -> Result<Arc<Table>> {
    let probe = snapshot
        .value_with(&object_key(TABLE_TAG, id.0), |bytes| {
            cache
                .lookup(id.0, bytes)
                .map_or_else(|| Probe::Miss(bytes.to_vec()), Probe::Hit)
        })?
        .ok_or(Error::NotFound)?;
    let table = match probe {
        Probe::Hit(table) => table,
        Probe::Miss(bytes) => {
            let table = Arc::new(decode_table(&bytes, cache.storage_format())?);
            cache.insert(id.0, &bytes, &table);
            table
        }
    };
    if table.id != id {
        return Err(Error::Corrupt("table identifier mapping"));
    }
    Ok(table)
}

/// Encodes an index name record value: the owning table and the index.
pub(crate) fn index_name_value(table: TableId, index: IndexId) -> Vec<u8> {
    let mut value = table.0.to_le_bytes().to_vec();
    value.extend(index.0.to_le_bytes());
    value
}

pub(crate) fn decode_index_name_value(bytes: &[u8]) -> Result<(TableId, IndexId)> {
    let mut input = Input(bytes);
    let table = TableId(input.id()?);
    let index = IndexId(input.id()?);
    input.finish()?;
    Ok((table, index))
}

/// The full lookup: schema name, table name, then the table definition.
fn table_resolved<S: CatalogSnapshot>(
    snapshot: &S,
    cache: &DescriptorCache,
    schema: &str,
    name: &str,
) -> Result<Arc<Table>> {
    let schema = SchemaId(
        snapshot
            .value_with(&name_key(vec![SCHEMA_TAG], schema)?, id_value)?
            .ok_or(Error::NotFound)??,
    );
    let key = name_key(object_key(NAME_TAG, schema.0), name)?;
    let id = TableId(
        snapshot
            .value_with(&key, id_value)?
            .ok_or(Error::NotFound)??,
    );
    let probe = snapshot
        .value_with(&object_key(TABLE_TAG, id.0), |bytes| {
            cache
                .lookup(id.0, bytes)
                .map_or_else(|| Probe::Miss(bytes.to_vec()), Probe::Hit)
        })?
        .ok_or(Error::Corrupt("missing table definition"))?;
    let (table, fresh) = match probe {
        Probe::Hit(table) => (table, None),
        Probe::Miss(bytes) => (
            Arc::new(decode_table(&bytes, cache.storage_format())?),
            Some(bytes),
        ),
    };
    if table.id != id || table.schema != schema || table.name != name {
        return Err(Error::Corrupt("table name mapping"));
    }
    if let Some(bytes) = fresh {
        cache.insert(id.0, &bytes, &table);
    }
    Ok(table)
}

/// Descriptor section holding the secondary indexes (format 2).
const SECTION_INDEXES: u8 = 1;
/// CHECK constraints.
const SECTION_CHECKS: u8 = 2;
/// Foreign keys of the table.
const SECTION_FOREIGN_KEYS: u8 = 3;
/// Foreign keys that reference the table.
const SECTION_REFERENCES: u8 = 4;
const FLAG_UNIQUE: u8 = 1;
const FLAG_BUILDING: u8 = 2;
const FLAG_CONSTRAINT: u8 = 4;

/// Format 1 is written while a table has no format-2 sections, so databases that never
/// create an index or constraint stay readable by earlier releases. A reader that meets a
/// section it does not know reports `UnsupportedFormat` rather than misreading the table.
pub(crate) fn encode_table(table: &Table) -> Result<Vec<u8>> {
    let format = if table.indexes.is_empty() && table.constraints.is_empty() {
        1
    } else {
        2
    };
    let mut out = vec![format];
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
    if !table.indexes.is_empty() {
        let mut section = vec![table.indexes.len() as u8];
        for index in &table.indexes {
            section.extend(index.id.0.to_le_bytes());
            write_name(&mut section, &index.name);
            let mut flags = 0;
            if index.is_unique() {
                flags |= FLAG_UNIQUE;
            }
            if index.state == IndexState::Building {
                flags |= FLAG_BUILDING;
            }
            if index.constraint {
                flags |= FLAG_CONSTRAINT;
            }
            section.push(flags);
            section.push(ENCODING);
            section.push(index.columns().len() as u8);
            section.extend(index.columns().iter().map(|&n| n as u8));
        }
        write_section(&mut out, SECTION_INDEXES, &section)?;
    }
    let constraints = &table.constraints;
    if !constraints.checks.is_empty() {
        let mut section =
            vec![u8::try_from(constraints.checks.len()).map_err(|_| Error::CatalogTooLarge)?];
        for check in &constraints.checks {
            write_name(&mut section, &check.name);
            let mut expr = Vec::new();
            check.expr.encode(&mut expr)?;
            let len = u16::try_from(expr.len()).map_err(|_| Error::CatalogTooLarge)?;
            section.extend(len.to_le_bytes());
            section.extend(expr);
        }
        write_section(&mut out, SECTION_CHECKS, &section)?;
    }
    if !constraints.foreign_keys.is_empty() {
        let mut section =
            vec![u8::try_from(constraints.foreign_keys.len()).map_err(|_| Error::CatalogTooLarge)?];
        for fk in &constraints.foreign_keys {
            write_name(&mut section, &fk.name);
            section.push(fk.columns.len() as u8);
            section.extend(fk.columns.iter().map(|&n| n as u8));
            section.extend(fk.parent.0.to_le_bytes());
            section.extend(fk.index.0.to_le_bytes());
            section.push(fk.on_delete as u8);
            section.push(fk.on_update as u8);
        }
        write_section(&mut out, SECTION_FOREIGN_KEYS, &section)?;
    }
    if !constraints.referenced_by.is_empty() {
        let mut section = vec![
            u8::try_from(constraints.referenced_by.len()).map_err(|_| Error::CatalogTooLarge)?,
        ];
        for reference in &constraints.referenced_by {
            section.extend(reference.child.0.to_le_bytes());
            write_name(&mut section, &reference.name);
        }
        write_section(&mut out, SECTION_REFERENCES, &section)?;
    }
    if out.len() > MAX_VALUE_SIZE {
        return Err(Error::CatalogTooLarge);
    }
    Ok(out)
}

fn write_section(out: &mut Vec<u8>, tag: u8, payload: &[u8]) -> Result<()> {
    let len = u16::try_from(payload.len()).map_err(|_| Error::CatalogTooLarge)?;
    out.push(tag);
    out.extend(len.to_le_bytes());
    out.extend_from_slice(payload);
    Ok(())
}

fn decode_indexes(payload: &[u8], definition: &TableDefinition) -> Result<Vec<Index>> {
    let mut input = Input(payload);
    let count = usize::from(input.u8()?);
    if count == 0 || count > index::MAX_INDEXES {
        return Err(Error::Corrupt("index count"));
    }
    let mut indexes: Vec<Index> = Vec::with_capacity(count);
    for _ in 0..count {
        let id = IndexId(input.id()?);
        let name = input.name()?.to_owned();
        let flags = input.u8()?;
        if flags & !(FLAG_UNIQUE | FLAG_BUILDING | FLAG_CONSTRAINT) != 0 {
            return Err(Error::Corrupt("index flags"));
        }
        let encoding = input.u8()?;
        if encoding != ENCODING {
            return Err(Error::UnsupportedFormat(encoding.into()));
        }
        let len = usize::from(input.u8()?);
        let columns = input.take(len)?.iter().copied().map(usize::from).collect();
        let mut index_definition = IndexDefinition::new(columns);
        index_definition.unique = flags & FLAG_UNIQUE != 0;
        index_definition
            .validate(definition)
            .map_err(|_| Error::Corrupt("index definition"))?;
        if id.0 < 2
            || indexes
                .iter()
                .any(|other| other.id == id || other.name == name)
        {
            return Err(Error::Corrupt("duplicate index"));
        }
        indexes.push(Index {
            id,
            name,
            definition: index_definition,
            state: if flags & FLAG_BUILDING != 0 {
                IndexState::Building
            } else {
                IndexState::Ready
            },
            constraint: flags & FLAG_CONSTRAINT != 0,
        });
    }
    input.finish()?;
    Ok(indexes)
}

fn decode_checks(payload: &[u8], definition: &TableDefinition) -> Result<Vec<Check>> {
    let mut input = Input(payload);
    let count = usize::from(input.u8()?);
    if count == 0 {
        return Err(Error::Corrupt("check count"));
    }
    let mut checks: Vec<Check> = Vec::with_capacity(count);
    for _ in 0..count {
        let name = input.name()?.to_owned();
        let len = usize::from(input.u16()?);
        let mut bytes = input.take(len)?;
        let expr = CheckExpr::decode(&mut bytes, 1)?;
        if !bytes.is_empty() {
            return Err(Error::Corrupt("trailing check expression bytes"));
        }
        expr.validate(definition)
            .map_err(|_| Error::Corrupt("check expression type"))?;
        if checks.iter().any(|other| other.name == name) {
            return Err(Error::Corrupt("duplicate check"));
        }
        checks.push(Check { name, expr });
    }
    input.finish()?;
    Ok(checks)
}

fn decode_foreign_keys(
    payload: &[u8],
    definition: &TableDefinition,
    indexes: &[Index],
) -> Result<Vec<ForeignKey>> {
    let mut input = Input(payload);
    let count = usize::from(input.u8()?);
    if count == 0 {
        return Err(Error::Corrupt("foreign key count"));
    }
    let mut keys: Vec<ForeignKey> = Vec::with_capacity(count);
    for _ in 0..count {
        let name = input.name()?.to_owned();
        let len = usize::from(input.u8()?);
        let columns: Vec<usize> = input.take(len)?.iter().copied().map(usize::from).collect();
        let parent = TableId(input.id()?);
        let index = IndexId(input.id()?);
        let on_delete =
            ReferentialAction::from_tag(input.u8()?).ok_or(Error::Corrupt("referential action"))?;
        let on_update =
            ReferentialAction::from_tag(input.u8()?).ok_or(Error::Corrupt("referential action"))?;
        let valid_index = indexes
            .iter()
            .any(|i| i.id == index && i.constraint && i.columns() == columns.as_slice());
        if columns.is_empty()
            || columns.iter().any(|&c| c >= definition.columns().len())
            || !valid_index
            || keys.iter().any(|other| other.name == name)
        {
            return Err(Error::Corrupt("foreign key definition"));
        }
        keys.push(ForeignKey {
            name,
            columns,
            parent,
            index,
            on_delete,
            on_update,
        });
    }
    input.finish()?;
    Ok(keys)
}

fn decode_references(payload: &[u8]) -> Result<Vec<Reference>> {
    let mut input = Input(payload);
    let count = usize::from(input.u8()?);
    if count == 0 {
        return Err(Error::Corrupt("reference count"));
    }
    let mut references: Vec<Reference> = Vec::with_capacity(count);
    for _ in 0..count {
        let child = TableId(input.id()?);
        let name = input.name()?.to_owned();
        let reference = Reference { child, name };
        if references.contains(&reference) {
            return Err(Error::Corrupt("duplicate reference"));
        }
        references.push(reference);
    }
    input.finish()?;
    Ok(references)
}

fn write_name(out: &mut Vec<u8>, name: &str) {
    out.push(name.len() as u8);
    out.extend(name.as_bytes());
}

pub(crate) fn decode_table(bytes: &[u8], format: impl Into<StorageFormat>) -> Result<Table> {
    let storage = format.into();
    if bytes.len() > MAX_VALUE_SIZE {
        return Err(Error::Corrupt("table definition size"));
    }
    let mut input = Input(bytes);
    let format = input.u8()?;
    if format != 1 && format != 2 {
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
        || (storage.row == RowFormat::V3 && versions.len() > super::row3::MAX_VERSIONS)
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
    let definition =
        TableDefinition::new(columns, primary).map_err(|_| Error::Corrupt("table definition"))?;
    let mut indexes = Vec::new();
    let mut constraints = Constraints::default();
    if format == 2 {
        // Sections appear once each, in increasing tag order, and at least one is present.
        let mut last = 0;
        while !input.0.is_empty() {
            let tag = input.u8()?;
            let len = usize::from(input.u16()?);
            let payload = input.take(len)?;
            if tag <= last {
                return Err(Error::Corrupt("descriptor section order"));
            }
            last = tag;
            match tag {
                SECTION_INDEXES => indexes = decode_indexes(payload, &definition)?,
                SECTION_CHECKS => constraints.checks = decode_checks(payload, &definition)?,
                SECTION_FOREIGN_KEYS => {
                    constraints.foreign_keys = decode_foreign_keys(payload, &definition, &indexes)?;
                }
                SECTION_REFERENCES => constraints.referenced_by = decode_references(payload)?,
                _ => return Err(Error::UnsupportedFormat(u16::from(tag) << 8 | 2)),
            }
        }
        if last == 0 {
            return Err(Error::Corrupt("empty format 2 descriptor"));
        }
    }
    input.finish()?;
    Ok(Table {
        id,
        schema,
        name,
        layout: RowLayout::with_versions(
            definition
                .with_key_format(storage.key)
                .with_row_format(storage.row),
            versions,
        ),
        indexes,
        constraints,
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
