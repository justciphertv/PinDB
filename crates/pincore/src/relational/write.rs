// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{collections::BTreeMap, ops::Bound, sync::Arc};

use super::catalog::{
    self, DROPPED_INDEX_TAG, DROPPED_TAG, DescriptorCache, INDEX_NAME_TAG, META, NAME_TAG,
    SCHEMA_TAG, TABLE_TAG, name_key, object_key,
};
use super::check;
use super::constraint::{ForeignKey, Reference, TableConstraints};
use super::index::{self, Index, IndexDefinition, IndexId, IndexState, MAX_INDEXES};
use super::row3;
use super::types::identifier;
use super::{
    Column, Error, PrimaryKey, Result, RowFormat, RowLayout, RowRef, SchemaId, Table,
    TableDefinition, TableId, Value, ValueRef, key,
};
use crate::database::{CommitReceipt, TransactionConfig, WriteTransaction, Writes};
use crate::profile::{self, Phase};

enum WriteHandle<'a> {
    Owned(Box<WriteTransaction>),
    Borrowed(&'a mut WriteTransaction),
}

/// A private transactional view of tables and catalog metadata.
pub struct RelationalWrite<'a> {
    handle: WriteHandle<'a>,
    identity: [u8; 16],
    config: TransactionConfig,
    cache: Arc<DescriptorCache>,
    resolved: ResolvedTables,
}

/// Tables a transaction can keep resolved at once.
const MAX_RESOLVED: usize = 4;

/// Tables this transaction opened, so that opening one again for the next row needs no catalog
/// read. The transaction's snapshot is fixed, so only its own catalog writes (or their rollback)
/// can change what a name means, and each of those moves
/// [`WriteTransaction::catalog_version`]. Entries from another version are discarded.
#[derive(Default)]
struct ResolvedTables {
    version: u64,
    /// Schema name and descriptor, oldest first.
    tables: Vec<(String, Arc<Table>)>,
}

impl ResolvedTables {
    fn get(&self, version: u64, schema: &str, name: &str) -> Option<Arc<Table>> {
        if self.version != version {
            return None;
        }
        self.tables
            .iter()
            .find(|(known, table)| table.name == name && known == schema)
            .map(|(_, table)| Arc::clone(table))
    }

    fn remember(&mut self, version: u64, schema: &str, table: &Arc<Table>) {
        if self.version != version {
            self.tables.clear();
            self.version = version;
        } else if self.tables.len() >= MAX_RESOLVED {
            self.tables.remove(0);
        }
        self.tables.push((schema.to_owned(), Arc::clone(table)));
    }
}

impl RelationalWrite<'static> {
    pub(crate) fn new(
        transaction: WriteTransaction,
        identity: [u8; 16],
        config: TransactionConfig,
        cache: Arc<DescriptorCache>,
    ) -> Self {
        Self {
            handle: WriteHandle::Owned(Box::new(transaction)),
            identity,
            config,
            cache,
            resolved: ResolvedTables::default(),
        }
    }

    pub fn commit(self) -> Result<CommitReceipt> {
        let WriteHandle::Owned(tx) = self.handle else {
            unreachable!("only top-level writes can commit")
        };
        Ok(tx.commit()?)
    }

    pub fn rollback(self) {}
}

impl RelationalWrite<'_> {
    /// Persistent identity of the database that owns this transaction.
    pub fn database_identity(&self) -> [u8; 16] {
        self.identity
    }

    /// Largest page of rows that a transactional range read can request.
    pub fn range_page_limit(&self) -> usize {
        self.config.max_write_keys
    }

    /// Writes `value` under `key` directly, bypassing every row check, so a test can store a
    /// damaged row.
    #[cfg(test)]
    pub(crate) fn put_raw_for_test(&mut self, key: &[u8], value: &[u8]) {
        self.tx_mut().put_reserved(key, value).unwrap();
    }

    #[cfg(test)]
    pub(crate) fn storage_format_for_test(&self) -> catalog::StorageFormat {
        self.cache.storage_format()
    }

    pub(crate) fn storage(&self) -> &WriteTransaction {
        self.tx()
    }

    #[cfg(test)]
    pub(crate) fn storage_mut_for_test(&mut self) -> &mut WriteTransaction {
        self.tx_mut()
    }

    fn tx(&self) -> &WriteTransaction {
        match &self.handle {
            WriteHandle::Owned(tx) => tx,
            WriteHandle::Borrowed(tx) => tx,
        }
    }

    fn tx_mut(&mut self) -> &mut WriteTransaction {
        match &mut self.handle {
            WriteHandle::Owned(tx) => tx,
            WriteHandle::Borrowed(tx) => tx,
        }
    }

    /// Keeps all changes on success, and restores the overlay on error or unwind.
    pub fn with_savepoint<T>(
        &mut self,
        run: impl FnOnce(&mut RelationalWrite<'_>) -> Result<T>,
    ) -> Result<T> {
        let (identity, config) = (self.identity, self.config);
        let cache = Arc::clone(&self.cache);
        // Lent to the inner view and taken back. A rollback that undoes catalog changes moves
        // the catalog version, so nothing resolved inside it survives.
        let resolved = std::mem::take(&mut self.resolved);
        let mut savepoint = self.tx_mut().savepoint();
        let mut inner = RelationalWrite {
            handle: WriteHandle::Borrowed(savepoint.transaction_mut()),
            identity,
            config,
            cache,
            resolved,
        };
        let result = run(&mut inner);
        let resolved = inner.resolved;
        if result.is_ok() {
            savepoint.release();
        } else {
            savepoint.rollback();
        }
        self.resolved = resolved;
        result
    }

    pub fn schema(&self, name: &str) -> Result<SchemaId> {
        catalog::schema_id(&|k| Ok(self.tx().get(k)?), name)
    }

    fn allocate(&self) -> Result<(u64, Vec<u8>)> {
        let id = self
            .tx()
            .with_value(META, |bytes| {
                catalog::next_id(bytes, self.identity, self.cache.storage_format())
            })?
            .ok_or(Error::Corrupt("catalog metadata missing"))??;
        let next = id.checked_add(1).ok_or(Error::IdExhausted)?;
        Ok((
            id,
            catalog::meta(self.cache.storage_format(), self.identity, next),
        ))
    }

    pub fn create_schema(&mut self, name: &str) -> Result<()> {
        let key = name_key(vec![SCHEMA_TAG], name)?;
        if self.tx().with_value(&key, |_| ())?.is_some() {
            return Err(Error::AlreadyExists);
        }
        let (id, meta) = self.allocate()?;
        self.tx_mut().apply(
            Writes::from([
                (META.to_vec(), Some(meta)),
                (key, Some(id.to_le_bytes().to_vec())),
            ]),
            None,
        )?;
        Ok(())
    }

    pub fn create_table(
        &mut self,
        schema: &str,
        name: &str,
        definition: TableDefinition,
    ) -> Result<()> {
        self.create_table_with(schema, name, definition, TableConstraints::new())
    }

    /// Creates a table together with its UNIQUE, CHECK and FOREIGN KEY constraints.
    ///
    /// UNIQUE constraints and foreign keys get constraint indexes named after the constraint.
    /// A foreign key must reference the parent's full primary key with columns of the same
    /// types; the parent's descriptor records the reference, so the parent cannot be dropped
    /// while the child exists. See `docs/CONSTRAINTS.md`.
    pub fn create_table_with(
        &mut self,
        schema: &str,
        name: &str,
        definition: TableDefinition,
        constraints: TableConstraints,
    ) -> Result<()> {
        let schema_id = self.schema(schema)?;
        let key = name_key(object_key(NAME_TAG, schema_id.0), name)?;
        if self.tx().with_value(&key, |_| ())?.is_some() {
            return Err(Error::AlreadyExists);
        }
        let TableConstraints {
            unique,
            checks,
            foreign_keys,
        } = constraints;
        // Constraint names share one namespace per table.
        let names = unique
            .iter()
            .map(|(name, _)| name.as_str())
            .chain(checks.iter().map(|check| check.name.as_str()))
            .chain(foreign_keys.iter().map(|fk| fk.name.as_str()));
        let mut seen = std::collections::HashSet::new();
        for constraint in names {
            identifier(constraint)?;
            if !seen.insert(constraint) {
                return Err(Error::InvalidDefinition("duplicate constraint name"));
            }
        }
        if unique.len() + foreign_keys.len() > MAX_INDEXES {
            return Err(Error::LimitExceeded);
        }
        for check in &checks {
            check.expr.validate(&definition)?;
        }

        // One identifier for the table, then one per constraint index.
        let (id, _) = self.allocate()?;
        let count = (unique.len() + foreign_keys.len()) as u64;
        let next = id
            .checked_add(count)
            .and_then(|last| last.checked_add(1))
            .ok_or(Error::IdExhausted)?;
        let table_id = TableId(id);
        let mut writes = Writes::from([
            (
                META.to_vec(),
                Some(catalog::meta(
                    self.cache.storage_format(),
                    self.identity,
                    next,
                )),
            ),
            (key, Some(id.to_le_bytes().to_vec())),
        ]);
        let mut indexes = Vec::with_capacity(count as usize);
        let mut index_id = id;
        let mut add_index = |writes: &mut Writes,
                             tx: &WriteTransaction,
                             name: &str,
                             index_definition: IndexDefinition|
         -> Result<IndexId> {
            index_definition.validate(&definition)?;
            index_id += 1;
            let record = name_key(object_key(INDEX_NAME_TAG, schema_id.0), name)?;
            if tx.with_value(&record, |_| ())?.is_some() || writes.contains_key(&record) {
                return Err(Error::AlreadyExists);
            }
            writes.insert(
                record,
                Some(catalog::index_name_value(table_id, IndexId(index_id))),
            );
            indexes.push(Index {
                id: IndexId(index_id),
                name: name.to_owned(),
                definition: index_definition,
                state: IndexState::Ready,
                constraint: true,
            });
            Ok(IndexId(index_id))
        };
        for (constraint, columns) in &unique {
            add_index(
                &mut writes,
                self.tx(),
                constraint,
                IndexDefinition::new(columns.clone()).unique(),
            )?;
        }

        let mut keys = Vec::with_capacity(foreign_keys.len());
        let mut self_references = Vec::new();
        let mut parents: BTreeMap<u64, Table> = BTreeMap::new();
        for fk in &foreign_keys {
            let self_reference = fk.parent_schema == schema && fk.parent_table == name;
            let (parent_definition, parent_id) = if self_reference {
                (definition.clone(), table_id)
            } else {
                let parent = match parents.values().find(|parent| {
                    parent.name == fk.parent_table
                        && self.schema(&fk.parent_schema).ok() == Some(parent.schema)
                }) {
                    Some(parent) => parent.clone(),
                    None => Arc::unwrap_or_clone(self.table(&fk.parent_schema, &fk.parent_table)?),
                };
                let layout_definition = parent.layout.definition().clone();
                let parent_id = parent.id;
                parents.entry(parent_id.0).or_insert(parent);
                (layout_definition, parent_id)
            };
            let parent_key = parent_definition.primary_key();
            if fk.columns.len() != parent_key.len() {
                return Err(Error::InvalidDefinition(
                    "foreign key must list one column per referenced primary-key column",
                ));
            }
            for (&child, &parent) in fk.columns.iter().zip(parent_key) {
                let child = definition
                    .columns()
                    .get(child)
                    .ok_or(Error::ColumnOutOfRange)?;
                if child.data_type() != parent_definition.columns()[parent].data_type() {
                    return Err(Error::InvalidDefinition(
                        "foreign key column types must match the referenced primary key",
                    ));
                }
            }
            let index = add_index(
                &mut writes,
                self.tx(),
                &fk.name,
                IndexDefinition::new(fk.columns.clone()),
            )?;
            if self_reference {
                self_references.push(fk.name.clone());
            } else {
                // The table found above, by schema and name. Two schemas can each have a
                // table with this name.
                parents
                    .get_mut(&parent_id.0)
                    .ok_or(Error::NotFound)?
                    .constraints
                    .referenced_by
                    .push(Reference {
                        child: table_id,
                        name: fk.name.clone(),
                    });
            }
            keys.push(ForeignKey {
                name: fk.name.clone(),
                columns: fk.columns.clone(),
                parent: parent_id,
                index,
                on_delete: fk.on_delete,
                on_update: fk.on_update,
            });
        }

        let mut table = Table {
            id: table_id,
            schema: schema_id,
            name: name.to_owned(),
            indexes,
            constraints: Default::default(),
            layout: RowLayout::new(
                definition
                    .with_key_format(self.cache.key_format())
                    .with_row_format(self.cache.row_format()),
            ),
        };
        table.constraints.checks = checks;
        table.constraints.foreign_keys = keys;
        table.constraints.referenced_by = self_references
            .into_iter()
            .map(|name| Reference {
                child: table_id,
                name,
            })
            .collect();
        writes.insert(
            object_key(TABLE_TAG, id),
            Some(catalog::encode_table(&table)?),
        );
        for parent in parents.values() {
            writes.insert(
                object_key(TABLE_TAG, parent.id.0),
                Some(catalog::encode_table(parent)?),
            );
        }
        self.tx_mut().apply(writes, None)?;
        Ok(())
    }

    pub(crate) fn table(&self, schema: &str, name: &str) -> Result<Arc<Table>> {
        catalog::table_cached(self.tx(), &self.cache, schema, name)
    }

    /// The statistics `ANALYZE` gathered for `table`, if they still describe its columns. As
    /// for [`super::RelationalRead::statistics`], they guide plans, never results.
    pub fn statistics(&self, table: &Table) -> Option<Arc<super::TableStatistics>> {
        self.cache.statistics.get(table)
    }

    pub fn open_table(&mut self, schema: &str, name: &str) -> Result<WriteTable<'_>> {
        let version = self.tx().catalog_version();
        let table = match self.resolved.get(version, schema, name) {
            Some(table) => table,
            None => {
                // With no catalog write of its own, this transaction sees its snapshot's catalog,
                // so a descriptor this thread validated with no catalog commit since still holds.
                let sequence = self.tx().snapshot_sequence();
                let (changed, instance) = self.tx().catalog_changed();
                let recent = (version == 0)
                    .then(|| {
                        super::database::recent_table(instance, schema, name, sequence, changed)
                    })
                    .flatten();
                let table = match recent {
                    Some(table) => table,
                    None => {
                        let table = self.table(schema, name)?;
                        if version == 0 {
                            super::database::remember_table(
                                instance, schema, name, sequence, &table,
                            );
                        }
                        table
                    }
                };
                self.resolved.remember(version, schema, &table);
                table
            }
        };
        let cache = Arc::clone(&self.cache);
        Ok(WriteTable {
            table,
            identity: self.identity,
            config: self.config,
            cache,
            tx: self.tx_mut(),
        })
    }

    pub fn rename_table(&mut self, schema: &str, name: &str, new_name: &str) -> Result<()> {
        // Shared descriptors are immutable: DDL edits an owned copy.
        let mut table = Arc::unwrap_or_clone(self.table(schema, name)?);
        let from = name_key(object_key(NAME_TAG, table.schema.0), name)?;
        let to = name_key(object_key(NAME_TAG, table.schema.0), new_name)?;
        if from == to {
            return Ok(());
        }
        if self.tx().with_value(&to, |_| ())?.is_some() {
            return Err(Error::AlreadyExists);
        }
        table.name = new_name.to_owned();
        self.tx_mut().apply(
            Writes::from([
                (from, None),
                (to, Some(table.id.0.to_le_bytes().to_vec())),
                (
                    object_key(TABLE_TAG, table.id.0),
                    Some(catalog::encode_table(&table)?),
                ),
            ]),
            None,
        )?;
        Ok(())
    }

    /// Appends a column with a constant default or nullable historical projection.
    pub fn add_column(&mut self, schema: &str, name: &str, column: Column) -> Result<()> {
        // Shared descriptors are immutable: DDL edits an owned copy.
        let mut table = Arc::unwrap_or_clone(self.table(schema, name)?);
        column.missing()?;
        let mut extra = table.layout.definition().clone();
        extra.columns.push(column);
        let definition = TableDefinition::new(extra.columns, extra.primary)?
            .with_key_format(self.cache.key_format())
            .with_row_format(self.cache.row_format());
        let mut versions = table.layout.versions().to_vec();
        if definition.row_format() == RowFormat::V3 && versions.len() >= row3::MAX_VERSIONS {
            // The 7-bit header field names 127 versions; a verified copy rebuilds the table.
            return Err(Error::LimitExceeded);
        }
        versions.push(definition.columns().len());
        table.layout = RowLayout::with_versions(definition, versions);
        self.tx_mut().apply(
            Writes::from([(
                object_key(TABLE_TAG, table.id.0),
                Some(catalog::encode_table(&table)?),
            )]),
            None,
        )?;
        Ok(())
    }

    /// Drops the catalog entry atomically. Retired rows may be purged in later transactions.
    ///
    /// A table referenced by another table's foreign key cannot be dropped. Dropping a child
    /// removes its references from the parents' descriptors.
    pub fn drop_table(&mut self, schema: &str, name: &str) -> Result<TableId> {
        let table = self.table(schema, name)?;
        let id = table.id;
        if let Some(reference) = table
            .constraints
            .referenced_by
            .iter()
            .find(|reference| reference.child != id)
        {
            return Err(Error::ForeignKeyViolation(reference.name.clone()));
        }
        let mut parents: BTreeMap<u64, Table> = BTreeMap::new();
        for fk in table
            .constraints
            .foreign_keys
            .iter()
            .filter(|fk| fk.parent != id)
        {
            let parent = match parents.entry(fk.parent.0) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(Arc::unwrap_or_clone(self.table_by_id(fk.parent)?))
                }
            };
            parent
                .constraints
                .referenced_by
                .retain(|reference| !(reference.child == id && reference.name == fk.name));
        }
        let mut writes = Writes::from([
            (name_key(object_key(NAME_TAG, table.schema.0), name)?, None),
            (object_key(TABLE_TAG, id.0), None),
            (object_key(DROPPED_TAG, id.0), Some(vec![])),
        ]);
        for index in &table.indexes {
            writes.insert(
                name_key(object_key(INDEX_NAME_TAG, table.schema.0), &index.name)?,
                None,
            );
            writes.insert(object_key(DROPPED_INDEX_TAG, index.id.0), Some(vec![]));
        }
        for parent in parents.values() {
            writes.insert(
                object_key(TABLE_TAG, parent.id.0),
                Some(catalog::encode_table(parent)?),
            );
        }
        self.tx_mut().apply(writes, None)?;
        // The table's statistics go now, not at commit: a rolled-back drop only leaves the
        // table to be analyzed again, and a committed one no longer keeps them in memory.
        self.cache.statistics.remove(id.0);
        Ok(id)
    }

    fn table_by_id(&self, id: TableId) -> Result<Arc<Table>> {
        catalog::table_by_id(self.tx(), &self.cache, id)
    }

    /// Resolves an index name in a schema to its table and index identifiers.
    pub fn index_location(&self, schema: &str, name: &str) -> Result<(TableId, IndexId)> {
        let schema = self.schema(schema)?;
        let key = name_key(object_key(INDEX_NAME_TAG, schema.0), name)?;
        self.tx()
            .with_value(&key, catalog::decode_index_name_value)?
            .ok_or(Error::NotFound)?
    }

    /// The name of the table that owns index `name` in `schema`, or `None` if no such index is
    /// visible.
    pub fn index_table(&self, schema: &str, name: &str) -> Result<Option<String>> {
        match self.index_location(schema, name) {
            Ok((table, _)) => Ok(Some(self.table_by_id(table)?.name.clone())),
            Err(Error::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The table of the index `name` in `schema` and its state, as
    /// [`RelationalRead::index_status`](super::RelationalRead::index_status) reports them.
    pub fn index_status(&self, schema: &str, name: &str) -> Result<Option<(String, IndexState)>> {
        let (table, index) = match self.index_location(schema, name) {
            Ok(location) => location,
            Err(Error::NotFound) => return Ok(None),
            Err(error) => return Err(error),
        };
        let descriptor = self.table_by_id(table)?;
        let state = descriptor
            .index_by_id(index)
            .map(|index| index.state)
            .ok_or(Error::Corrupt("index name names no index of its table"))?;
        Ok(Some((descriptor.name.clone(), state)))
    }

    /// Creates an index and fills it from every visible row in this transaction.
    ///
    /// The whole build must fit the transaction's write limits; larger tables use
    /// [`RelationalDatabase::create_index`](super::RelationalDatabase::create_index), which
    /// builds in bounded steps. The commit fails with `Conflict` if any row of the table
    /// changed after this transaction's snapshot, so the published index never misses a row.
    pub fn create_index(
        &mut self,
        schema: &str,
        table: &str,
        name: &str,
        definition: IndexDefinition,
    ) -> Result<IndexId> {
        // The index is registered `Ready` before it is filled, so a failure part way must
        // take the registration back too. Otherwise a caller that commits anyway publishes
        // an index that misses rows.
        self.with_savepoint(|tx| {
            let (table_id, id) =
                tx.register_index(schema, table, name, definition, false, IndexState::Ready)?;
            let table = tx.table_by_id(table_id)?;
            let index = table.index_by_id(id).ok_or(Error::NotFound)?.clone();
            let limit = tx.config.max_write_keys;
            let mut after = None;
            loop {
                let (_, next) = tx.backfill(&table, &index, after, limit, usize::MAX)?;
                match next {
                    Some(key) => after = Some(key),
                    None => break,
                }
            }
            tx.tx_mut()
                .check_range(table.row_prefix(), table.row_fence())?;
            Ok(id)
        })
    }

    /// Adds an index to its table's descriptor without filling it. `Building` indexes are
    /// maintained by writers but never used to answer queries.
    pub(crate) fn register_index(
        &mut self,
        schema: &str,
        table: &str,
        name: &str,
        definition: IndexDefinition,
        constraint: bool,
        state: IndexState,
    ) -> Result<(TableId, IndexId)> {
        let mut owned = Arc::unwrap_or_clone(self.table(schema, table)?);
        let name_record = name_key(object_key(INDEX_NAME_TAG, owned.schema.0), name)?;
        if self.tx().with_value(&name_record, |_| ())?.is_some() {
            return Err(Error::AlreadyExists);
        }
        if owned.indexes.len() >= MAX_INDEXES {
            return Err(Error::LimitExceeded);
        }
        definition.validate(owned.layout.definition())?;
        let (id, meta) = self.allocate()?;
        let id = IndexId(id);
        owned.indexes.push(Index {
            id,
            name: name.to_owned(),
            definition,
            state,
            constraint,
        });
        self.tx_mut().apply(
            Writes::from([
                (META.to_vec(), Some(meta)),
                (name_record, Some(catalog::index_name_value(owned.id, id))),
                (
                    object_key(TABLE_TAG, owned.id.0),
                    Some(catalog::encode_table(&owned)?),
                ),
            ]),
            None,
        )?;
        Ok((owned.id, id))
    }

    /// Writes the entries of at most `limit` rows after `after`, in primary-key order, and
    /// returns how many rows it read and the key to resume from (`None` at the end).
    ///
    /// Entries that writers already maintain are kept. A unique entry held by another row
    /// fails with `UniqueViolation`. The step checks its descriptor dependency and the row
    /// range it read, so a concurrent change to either makes its commit conflict.
    pub(crate) fn backfill(
        &mut self,
        table: &Table,
        index: &Index,
        after: Option<Vec<u8>>,
        limit: usize,
        max_bytes: usize,
    ) -> Result<(usize, Option<Vec<u8>>)> {
        let lower = after.map_or_else(|| Bound::Included(table.row_prefix()), Bound::Excluded);
        let fence = table.row_fence();
        let rows = self
            .tx()
            .range(key::as_slice(&lower), Bound::Excluded(&fence), limit)?;
        let definition = table.layout.definition();
        let mut writes = Writes::new();
        // The step ends early, after at least one row, once its entries reach `max_bytes`.
        let (mut staged, mut taken) = (0_usize, 0_usize);
        for (row_key, bytes) in &rows {
            let row = table.layout.decode(row_key, bytes)?;
            let (key, value) = index::entry(
                index,
                definition,
                |c| row.get(c),
                &row_key[table.row_prefix_len()..],
            )?;
            let size = key.len() + value.len();
            if taken > 0 && staged.saturating_add(size) > max_bytes {
                break;
            }
            staged = staged.saturating_add(size);
            taken += 1;
            if !value.is_empty() {
                let existing = match writes.get(&key) {
                    Some(staged) => staged.clone(),
                    None => self.tx().get(&key)?,
                };
                match existing {
                    Some(other) if other == value => continue,
                    Some(_) => return Err(Error::UniqueViolation(index.name.clone())),
                    None => {}
                }
            }
            writes.insert(key, Some(value));
        }
        let next = (taken < rows.len() || rows.len() == limit)
            .then(|| rows[..taken].last().map(|(key, _)| key.clone()))
            .flatten();
        let start = match &lower {
            Bound::Included(key) => key.clone(),
            Bound::Excluded(key) => immediate_successor(key),
            Bound::Unbounded => unreachable!("backfill lower bounds are always bounded"),
        };
        let end = next.as_deref().map_or(fence, immediate_successor);
        self.tx_mut().check_range(start, end)?;
        self.tx_mut()
            .apply(writes, Some(object_key(TABLE_TAG, table.id.0)))?;
        Ok((taken, next))
    }

    /// Publishes a fully built index for queries.
    pub(crate) fn finish_index(&mut self, table: TableId, id: IndexId) -> Result<()> {
        let mut owned = Arc::unwrap_or_clone(self.table_by_id(table)?);
        let index = owned
            .indexes
            .iter_mut()
            .find(|index| index.id == id)
            .ok_or(Error::NotFound)?;
        if index.state == IndexState::Ready {
            return Ok(());
        }
        index.state = IndexState::Ready;
        self.tx_mut().apply(
            Writes::from([(
                object_key(TABLE_TAG, owned.id.0),
                Some(catalog::encode_table(&owned)?),
            )]),
            None,
        )?;
        Ok(())
    }

    /// Removes an index from the catalog. Its entries stay readable by older snapshots and
    /// are retired by [`purge_dropped_index`](Self::purge_dropped_index).
    ///
    /// An index that enforces a UNIQUE table constraint cannot be dropped on its own.
    pub fn drop_index(&mut self, schema: &str, name: &str) -> Result<IndexId> {
        let (table, id) = self.index_location(schema, name)?;
        let index = self
            .table_by_id(table)?
            .index_by_id(id)
            .ok_or(Error::Corrupt("index name mapping"))?
            .clone();
        if index.constraint {
            return Err(Error::InvalidDefinition(
                "index enforces a table constraint",
            ));
        }
        self.remove_index(table, id)?;
        Ok(id)
    }

    /// Removes any index, including a constraint's or one still being built.
    pub(crate) fn remove_index(&mut self, table: TableId, id: IndexId) -> Result<()> {
        let mut owned = Arc::unwrap_or_clone(self.table_by_id(table)?);
        let position = owned
            .indexes
            .iter()
            .position(|index| index.id == id)
            .ok_or(Error::NotFound)?;
        let index = owned.indexes.remove(position);
        self.tx_mut().apply(
            Writes::from([
                (
                    name_key(object_key(INDEX_NAME_TAG, owned.schema.0), &index.name)?,
                    None,
                ),
                (
                    object_key(TABLE_TAG, owned.id.0),
                    Some(catalog::encode_table(&owned)?),
                ),
                (object_key(DROPPED_INDEX_TAG, id.0), Some(vec![])),
            ]),
            None,
        )?;
        Ok(())
    }

    /// Visits retired index identifiers with a bounded result size.
    pub fn dropped_indexes(&self, after: Option<IndexId>, limit: usize) -> Result<Vec<IndexId>> {
        let lower = after.map_or(Bound::Included(vec![DROPPED_INDEX_TAG]), |id| {
            Bound::Excluded(object_key(DROPPED_INDEX_TAG, id.0))
        });
        self.tx()
            .range(
                key::as_slice(&lower),
                Bound::Excluded(&[DROPPED_INDEX_TAG + 1]),
                limit,
            )?
            .into_iter()
            .map(|(key, _)| {
                let id = key
                    .get(1..)
                    .and_then(|b| b.try_into().ok())
                    .map(u64::from_be_bytes)
                    .filter(|id| *id >= 2)
                    .ok_or(Error::Corrupt("retired index identifier"))?;
                Ok(IndexId(id))
            })
            .collect()
    }

    /// Retires at most `limit` entries of a dropped index. A later empty step removes the
    /// marker.
    pub fn purge_dropped_index(&mut self, id: IndexId, limit: usize) -> Result<usize> {
        if limit == 0 {
            return Err(Error::LimitExceeded);
        }
        let marker = object_key(DROPPED_INDEX_TAG, id.0);
        match self.tx().with_value(&marker, <[u8]>::is_empty)? {
            Some(true) => {}
            Some(false) => return Err(Error::Corrupt("invalid retired index marker")),
            None => return Err(Error::NotFound),
        }
        let entries = self.tx().range(
            Bound::Included(&index::prefix(self.cache.key_format(), id)),
            Bound::Excluded(&index::fence(self.cache.key_format(), id)),
            limit,
        )?;
        let count = entries.len();
        if count == 0 {
            self.tx_mut().delete_reserved(&marker)?;
        } else {
            self.tx_mut().apply(
                entries.into_iter().map(|(key, _)| (key, None)).collect(),
                Some(marker),
            )?;
        }
        Ok(count)
    }

    /// Visits pending drop identifiers with a bounded result size.
    pub fn dropped_tables(&self, after: Option<TableId>, limit: usize) -> Result<Vec<TableId>> {
        let lower = after.map_or(Bound::Included(vec![DROPPED_TAG]), |id| {
            Bound::Excluded(object_key(DROPPED_TAG, id.0))
        });
        self.tx()
            .range(
                key::as_slice(&lower),
                Bound::Excluded(&[DROPPED_TAG + 1]),
                limit,
            )?
            .into_iter()
            .map(|(key, _)| {
                let id = key
                    .get(1..)
                    .and_then(|b| b.try_into().ok())
                    .map(u64::from_be_bytes)
                    .filter(|id| *id >= 2)
                    .ok_or(Error::Corrupt("retired table identifier"))?;
                Ok(TableId(id))
            })
            .collect()
    }

    /// Retires at most limit row keys. A subsequent empty step removes the marker.
    pub fn purge_dropped(&mut self, id: TableId, limit: usize) -> Result<usize> {
        if limit == 0 {
            return Err(Error::LimitExceeded);
        }
        let marker = object_key(DROPPED_TAG, id.0);
        match self.tx().with_value(&marker, <[u8]>::is_empty)? {
            Some(true) => {}
            Some(false) => return Err(Error::Corrupt("invalid retired table marker")),
            None => return Err(Error::NotFound),
        }
        let rows = self.tx().range(
            Bound::Included(&key::prefix(self.cache.key_format(), id)),
            Bound::Excluded(&key::fence(self.cache.key_format(), id)),
            limit,
        )?;
        let count = rows.len();
        if count == 0 {
            self.tx_mut().delete_reserved(&marker)?;
        } else {
            self.tx_mut().apply(
                rows.into_iter().map(|(key, _)| (key, None)).collect(),
                Some(marker),
            )?;
        }
        Ok(count)
    }
}

pub struct WriteTable<'tx> {
    table: Arc<Table>,
    identity: [u8; 16],
    config: TransactionConfig,
    cache: Arc<DescriptorCache>,
    tx: &'tx mut WriteTransaction,
}

impl WriteTable<'_> {
    pub fn definition(&self) -> &Table {
        &self.table
    }

    /// Immutable table metadata independent of the lifetime of this transaction.
    pub fn descriptor(&self) -> &Arc<Table> {
        &self.table
    }

    fn schema_key(&self) -> Vec<u8> {
        object_key(TABLE_TAG, self.table.id.0)
    }

    fn key(&self, values: &[ValueRef<'_>]) -> Result<PrimaryKey> {
        key::encode(
            self.table.id,
            self.identity,
            self.table.layout.definition(),
            values.iter().copied().map(Ok),
        )
    }

    fn encode(&self, values: &[ValueRef<'_>]) -> Result<(Vec<u8>, Vec<u8>)> {
        let layout = &self.table.layout;
        let bytes = {
            let _scope = profile::scope(Phase::RowEncode);
            layout.encode(values)?
        };
        let definition = layout.definition();
        let _scope = profile::scope(Phase::KeyEncode);
        let key = key::encode(
            self.table.id,
            self.identity,
            definition,
            definition
                .primary_key()
                .iter()
                .map(|&i| match values.get(i) {
                    Some(value) => Ok(*value),
                    None => definition.columns()[i].missing(),
                }),
        )?;
        Ok((key.0, bytes))
    }

    /// Whether the unique entry at `key`, staged or stored, exists and names a row other than
    /// the one `value` names.
    fn held_by_other(&self, key: &[u8], value: &[u8], writes: &Writes) -> Result<bool> {
        match writes.get(key) {
            Some(staged) => Ok(staged.as_deref().is_some_and(|staged| staged != value)),
            None => Ok(self.tx.with_value(key, |stored| stored != value)? == Some(true)),
        }
    }

    fn has(&self, key: &[u8]) -> Result<bool> {
        let _scope = profile::scope(Phase::DupCheck);
        Ok(self.tx.with_value(key, |_| ())?.is_some())
    }

    /// The stored bytes of a row, read only when the table has indexes to maintain or is
    /// referenced by a foreign key.
    fn prior(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        if self.table.indexes.is_empty() && self.table.constraints.referenced_by.is_empty() {
            return Ok(None);
        }
        Ok(self.tx.get(key)?)
    }

    /// Rejects a row that makes a CHECK constraint FALSE. `values` may omit trailing columns,
    /// which take their defaults.
    fn check_row(&self, values: &[ValueRef<'_>]) -> Result<()> {
        let _scope = profile::scope(Phase::Constraint);
        let definition = self.table.layout.definition();
        for constraint in &self.table.constraints.checks {
            let column = |c: usize| match values.get(c) {
                Some(value) => Ok(*value),
                None => definition
                    .columns()
                    .get(c)
                    .ok_or(Error::ColumnOutOfRange)?
                    .missing(),
            };
            if !check::satisfied(&constraint.expr, &column)? {
                return Err(Error::CheckViolation(constraint.name.clone()));
            }
        }
        Ok(())
    }

    /// The descriptor of a table this one references or is referenced by.
    fn related(&self, id: TableId) -> Result<Arc<Table>> {
        if id == self.table.id {
            return Ok(Arc::clone(&self.table));
        }
        catalog::table_by_id(&*self.tx, &self.cache, id)
    }

    /// Child side of the foreign keys: every foreign key whose referencing values are all
    /// non-NULL, and changed from `old`, must find its referenced row in this transaction's
    /// view (or among `writes`). The referenced row's key becomes a commit-time dependency, so
    /// a concurrent delete or re-key of the parent makes one of the two commits conflict.
    fn check_parents(
        &mut self,
        writes: &Writes,
        old: Option<(&[u8], &[u8])>,
        new: &[ValueRef<'_>],
    ) -> Result<()> {
        if self.table.constraints.foreign_keys.is_empty() {
            return Ok(());
        }
        let _scope = profile::scope(Phase::Constraint);
        let layout = &self.table.layout;
        let definition = layout.definition();
        let old = old
            .map(|(key, bytes)| layout.decode(key, bytes))
            .transpose()?;
        let mut dependencies = Vec::new();
        for fk in &self.table.constraints.foreign_keys {
            let values = fk
                .columns
                .iter()
                .map(|&c| match new.get(c) {
                    Some(value) => Ok(*value),
                    None => definition.columns()[c].missing(),
                })
                .collect::<Result<Vec<_>>>()?;
            if values.iter().any(|value| matches!(value, ValueRef::Null)) {
                continue;
            }
            if let Some(row) = &old {
                let mut unchanged = true;
                for (&c, value) in fk.columns.iter().zip(&values) {
                    unchanged &= row.get(c)? == *value;
                }
                if unchanged {
                    continue;
                }
            }
            let parent = self.related(fk.parent)?;
            let key = key::encode(
                parent.id,
                self.identity,
                parent.layout.definition(),
                values.iter().copied().map(Ok),
            )?
            .0;
            let exists = match writes.get(&key) {
                Some(staged) => staged.is_some(),
                None => self.has(&key)?,
            };
            if !exists {
                return Err(Error::ForeignKeyViolation(fk.name.clone()));
            }
            if !writes.contains_key(&key) {
                dependencies.push(key);
            }
        }
        for key in dependencies {
            self.tx.check_key(key)?;
        }
        Ok(())
    }

    /// Parent side of the foreign keys: a row removed or re-keyed by `writes` must not be
    /// referenced by any visible row. Each referencing index range becomes a commit-time phantom
    /// check, so a concurrent insert of a referencing row makes one of the two commits
    /// conflict.
    fn check_children(&mut self, writes: &Writes, old_key: &[u8], old_bytes: &[u8]) -> Result<()> {
        if self.table.constraints.referenced_by.is_empty() {
            return Ok(());
        }
        let row = self.table.layout.decode(old_key, old_bytes)?;
        let primary = self
            .table
            .layout
            .definition()
            .primary_key()
            .iter()
            .map(|&c| row.get(c))
            .collect::<Result<Vec<_>>>()?;
        let mut ranges = Vec::new();
        for reference in &self.table.constraints.referenced_by {
            let child = self.related(reference.child)?;
            let fk = child
                .foreign_key(&reference.name)
                .ok_or(Error::Corrupt("dangling foreign key reference"))?;
            let index = child
                .index_by_id(fk.index)
                .ok_or(Error::Corrupt("missing foreign key index"))?;
            let found = match index::bounds(
                index,
                child.layout.definition(),
                &primary,
                Bound::Unbounded,
                Bound::Unbounded,
            ) {
                // A prefix over the key limit: no entry is that long, so no row refers to it.
                Ok(None) | Err(Error::KeyTooLarge) => continue,
                found => found?,
            };
            let Some((Bound::Included(lower), Bound::Excluded(upper))) = found else {
                return Err(Error::Corrupt("foreign key index range"));
            };
            let range = (
                Bound::Included(lower.as_slice()),
                Bound::Excluded(upper.as_slice()),
            );
            // Entries this operation deletes do not count; entries it adds do.
            let mut removed = 0;
            for (_, staged) in writes.range::<[u8], _>(range) {
                if staged.is_some() {
                    return Err(Error::ForeignKeyViolation(fk.name.clone()));
                }
                removed += 1;
            }
            let referenced = self
                .tx
                .range(range.0, range.1, removed + 1)?
                .iter()
                .any(|(entry, _)| !matches!(writes.get(entry), Some(None)));
            if referenced {
                return Err(Error::ForeignKeyViolation(fk.name.clone()));
            }
            ranges.push((lower, upper));
        }
        for (lower, upper) in ranges {
            self.tx.check_range(lower, upper)?;
        }
        Ok(())
    }

    /// Stages the index entries that change when a row goes from `old` (its key and stored
    /// bytes) to `new` (its key and values), checking unique indexes against `writes` and the
    /// transaction. Unchanged entries are not rewritten.
    fn stage_indexes(
        &mut self,
        writes: &mut Writes,
        old: Option<(&[u8], &[u8])>,
        new: Option<(&[u8], &[ValueRef<'_>])>,
    ) -> Result<()> {
        if self.table.indexes.is_empty() {
            return Ok(());
        }
        let _scope = profile::scope(Phase::IndexEntry);
        let layout = &self.table.layout;
        let definition = layout.definition();
        let old = old
            .map(|(key, bytes)| layout.decode(key, bytes).map(|row| (key, row)))
            .transpose()?;
        for index in &self.table.indexes {
            let before = old
                .as_ref()
                .map(|(key, row)| {
                    index::entry(
                        index,
                        definition,
                        |c| row.get(c),
                        &key[self.table.row_prefix_len()..],
                    )
                })
                .transpose()?;
            let after = new
                .map(|(key, values)| {
                    index::entry(
                        index,
                        definition,
                        |c| match values.get(c) {
                            Some(value) => Ok(*value),
                            None => definition.columns()[c].missing(),
                        },
                        &key[self.table.row_prefix_len()..],
                    )
                })
                .transpose()?;
            if before == after {
                continue;
            }
            if let Some((key, value)) = before {
                // While a unique index is being built, a row it has not reached yet has no
                // entry, and the entry for its old value can belong to another row. Deleting
                // a missing entry is kept: that write makes a concurrent build step that adds
                // it conflict. An entry left to the other row is read instead: if that row
                // lets it go and a build step gives it to this row's old value before this
                // commit, the commit conflicts rather than leave the entry naming this row.
                let other = !value.is_empty()
                    && index.state != IndexState::Ready
                    && self.held_by_other(&key, &value, writes)?;
                if other {
                    self.tx.check_key(key)?;
                } else {
                    writes.insert(key, None);
                }
            }
            if let Some((key, value)) = after {
                if !value.is_empty() {
                    let taken = match writes.get(&key) {
                        Some(staged) => staged.is_some(),
                        None => self.has(&key)?,
                    };
                    if taken {
                        return Err(Error::UniqueViolation(index.name.clone()));
                    }
                }
                writes.insert(key, Some(value));
            }
        }
        Ok(())
    }

    /// The entries a new row adds: one per index, then the row itself. Each index and the table
    /// have their own key namespace, so the keys are distinct.
    fn new_entries(
        &mut self,
        key: Vec<u8>,
        value: Vec<u8>,
        row: &[ValueRef<'_>],
    ) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
        let _scope = profile::scope(Phase::IndexEntry);
        let definition = self.table.layout.definition();
        let mut entries = self.tx.take_entries();
        entries.reserve(self.table.indexes.len() + 1);
        for index in &self.table.indexes {
            let (entry, primary) = index::entry(
                index,
                definition,
                |c| match row.get(c) {
                    Some(value) => Ok(*value),
                    None => definition.columns()[c].missing(),
                },
                &key[self.table.row_prefix_len()..],
            )?;
            // Only an entry of a unique index has a value. Consecutive rows often have nearby
            // values, so the check reuses the leaves earlier checks searched.
            if !primary.is_empty() && self.tx.contains_near(&entry)? {
                return Err(Error::UniqueViolation(index.name.clone()));
            }
            entries.push((entry, primary));
        }
        entries.push((key, value));
        Ok(entries)
    }

    pub fn with_row<T>(
        &self,
        key: &[ValueRef<'_>],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let primary = match self.key(key) {
            // No stored key is longer than the key limit, so no row has this one.
            Err(Error::KeyTooLarge) => return Ok(None),
            primary => primary?,
        };
        self.tx
            .with_value(primary.as_bytes(), |value| {
                use_row(self.table.layout.decode(primary.as_bytes(), value)?)
            })?
            .transpose()
    }

    pub fn get(&self, key: &[ValueRef<'_>]) -> Result<Option<Vec<Value>>> {
        self.with_row(key, |row| row.to_owned())
    }

    /// Returns up to `limit` rows between two bounds in primary-key order, including this
    /// transaction's uncommitted inserts, updates, and deletes.
    ///
    /// Bounds follow `ReadTable::scan`: each may name a full key or a leading prefix of its
    /// primary-key columns, and an empty tuple is unbounded on its side.
    pub fn range(
        &self,
        lower: key::KeyBound<'_>,
        upper: key::KeyBound<'_>,
        limit: usize,
    ) -> Result<Vec<Vec<Value>>> {
        let (lower, upper) = key::bounds(
            self.table.id,
            self.identity,
            self.table.layout.definition(),
            lower,
            upper,
        )?;
        self.tx
            .range(key::as_slice(&lower), key::as_slice(&upper), limit)?
            .into_iter()
            .map(|(key, value)| self.table.layout.decode(&key, &value)?.to_owned())
            .collect()
    }

    /// Returns up to `limit` rows from a ready index, in index order, including this
    /// transaction's own changes, plus the entry key to resume after when the page is full.
    ///
    /// Bounds follow [`ReadTable::scan_index`](super::ReadTable::scan_index). `after` resumes
    /// a previous page.
    pub fn index_range(
        &self,
        id: IndexId,
        equal: &[ValueRef<'_>],
        lower: Bound<ValueRef<'_>>,
        upper: Bound<ValueRef<'_>>,
        after: Option<&[u8]>,
        limit: usize,
    ) -> Result<IndexPage> {
        let index = self.table.index_by_id(id).ok_or(Error::NotFound)?;
        if !index.is_ready() {
            return Err(Error::InvalidDefinition("index is still being built"));
        }
        let definition = self.table.layout.definition();
        let Some((lower, upper)) = index::bounds(index, definition, equal, lower, upper)? else {
            return Ok((Vec::new(), None));
        };
        let lower = match after {
            Some(key) => Bound::Excluded(key.to_vec()),
            None => lower,
        };
        let entries = self
            .tx
            .range(key::as_slice(&lower), key::as_slice(&upper), limit)?;
        let mut rows = Vec::with_capacity(entries.len());
        let mut row_key = self.table.row_prefix();
        for (entry, value) in &entries {
            let primary = index::primary(index, definition, entry, value)?;
            row_key.truncate(self.table.row_prefix_len());
            row_key.extend_from_slice(primary);
            let row = self
                .tx
                .with_value(&row_key, |bytes| {
                    self.table.layout.decode(&row_key, bytes)?.to_owned()
                })?
                .ok_or(Error::Corrupt("index entry without a row"))??;
            rows.push(row);
        }
        let next = (entries.len() == limit)
            .then(|| entries.last().map(|(key, _)| key.clone()))
            .flatten();
        Ok((rows, next))
    }

    /// Returns up to `limit` rows whose leading primary-key columns equal `values`.
    pub fn range_prefix(&self, values: &[ValueRef<'_>], limit: usize) -> Result<Vec<Vec<Value>>> {
        self.range(Bound::Included(values), Bound::Included(values), limit)
    }

    pub fn insert(&mut self, row: &[ValueRef<'_>]) -> Result<()> {
        let _scope = profile::scope(Phase::Overlay);
        let (key, value) = self.encode(row)?;
        self.check_row(row)?;
        let duplicate = {
            let _scope = profile::scope(Phase::DupCheck);
            self.tx.contains_near(&key)?
        };
        if duplicate {
            return Err(Error::DuplicateKey);
        }
        if self.table.constraints.foreign_keys.is_empty() {
            let mut check = [TABLE_TAG; 9];
            check[1..].copy_from_slice(&self.table.id.0.to_be_bytes());
            if self.table.indexes.is_empty() {
                return Ok(self.tx.apply_row(key, value, &check)?);
            }
            let entries = self.new_entries(key, value, row)?;
            return Ok(self.tx.apply_entries(entries, &check)?);
        }
        let mut writes = Writes::new();
        self.stage_indexes(&mut writes, None, Some((&key, row)))?;
        writes.insert(key, Some(value));
        self.check_parents(&writes, None, row)?;
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    /// Inserts or replaces the entire row at its primary key.
    pub fn upsert(&mut self, row: &[ValueRef<'_>]) -> Result<()> {
        let _scope = profile::scope(Phase::Overlay);
        let (key, value) = self.encode(row)?;
        self.check_row(row)?;
        let mut writes = Writes::new();
        let prior = self.prior(&key)?;
        self.stage_indexes(
            &mut writes,
            prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
            Some((&key, row)),
        )?;
        writes.insert(key.clone(), Some(value));
        self.check_parents(
            &writes,
            prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
            row,
        )?;
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    /// Replaces an existing row and atomically moves it if its key changes.
    pub fn update(&mut self, old_key: &[ValueRef<'_>], row: &[ValueRef<'_>]) -> Result<()> {
        let _scope = profile::scope(Phase::Overlay);
        let old_key = match self.key(old_key) {
            // No stored key is longer than the key limit, so no row has this one, as for `get`.
            Err(Error::KeyTooLarge) => return Err(Error::NotFound),
            key => key?.0,
        };
        let (key, value) = self.encode(row)?;
        self.check_row(row)?;
        if !self.has(&old_key)? {
            return Err(Error::NotFound);
        }
        let mut writes = BTreeMap::new();
        if old_key != key && self.has(&key)? {
            return Err(Error::DuplicateKey);
        }
        let prior = self.prior(&old_key)?;
        self.stage_indexes(
            &mut writes,
            prior.as_deref().map(|bytes| (old_key.as_slice(), bytes)),
            Some((&key, row)),
        )?;
        let moved = old_key != key;
        if moved {
            writes.insert(old_key.clone(), None);
        }
        writes.insert(key, Some(value));
        let old = prior.as_deref().map(|bytes| (old_key.as_slice(), bytes));
        self.check_parents(&writes, old, row)?;
        if moved && let Some((old_key, bytes)) = old {
            self.check_children(&writes, old_key, bytes)?;
        }
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    pub fn delete(&mut self, values: &[ValueRef<'_>]) -> Result<bool> {
        let _scope = profile::scope(Phase::Overlay);
        let key = match self.key(values) {
            // No stored key is longer than the key limit, so no row has this one, as for `get`.
            Err(Error::KeyTooLarge) => return Ok(false),
            key => key?.0,
        };
        if !self.has(&key)? {
            return Ok(false);
        }
        let mut writes = Writes::new();
        let prior = self.prior(&key)?;
        self.stage_indexes(
            &mut writes,
            prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
            None,
        )?;
        writes.insert(key.clone(), None);
        if let Some(bytes) = prior.as_deref() {
            self.check_children(&writes, &key, bytes)?;
        }
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(true)
    }

    /// Deletes the rows with these primary keys as one statement and returns how many existed.
    /// References to the deleted rows are checked once every row is gone, so the order of the
    /// keys does not decide whether rows that refer to each other can be deleted together. On
    /// an error some rows may already be deleted: run it inside a savepoint to undo them.
    pub fn delete_batch<'a>(
        &mut self,
        keys: impl IntoIterator<Item = &'a [ValueRef<'a>]>,
    ) -> Result<u64> {
        let _scope = profile::scope(Phase::Overlay);
        let mut deleted = Vec::new();
        for values in keys {
            let key = match self.key(values) {
                Err(Error::KeyTooLarge) => continue,
                key => key?.0,
            };
            if !self.has(&key)? {
                continue;
            }
            let mut writes = Writes::new();
            let prior = self.prior(&key)?;
            self.stage_indexes(
                &mut writes,
                prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
                None,
            )?;
            writes.insert(key.clone(), None);
            self.tx.apply(writes, Some(self.schema_key()))?;
            deleted.push((key, prior));
        }
        let count = deleted.len() as u64;
        for (key, prior) in deleted {
            if let Some(bytes) = prior {
                self.check_children(&Writes::new(), &key, &bytes)?;
            }
        }
        Ok(count)
    }

    /// Validates and stages the entire batch or leaves the overlay untouched.
    pub fn insert_batch<'a>(
        &mut self,
        rows: impl IntoIterator<Item = &'a [ValueRef<'a>]>,
    ) -> Result<()> {
        self.batch(rows, false)
    }

    /// Replaces existing rows in place, identified by the primary keys in the input.
    pub fn update_batch<'a>(
        &mut self,
        rows: impl IntoIterator<Item = &'a [ValueRef<'a>]>,
    ) -> Result<()> {
        self.batch(rows, true)
    }

    fn batch<'a>(
        &mut self,
        rows: impl IntoIterator<Item = &'a [ValueRef<'a>]>,
        update: bool,
    ) -> Result<()> {
        let _scope = profile::scope(Phase::Overlay);
        let mut writes = BTreeMap::new();
        let mut bytes = 0_usize;
        let rows: Vec<&[ValueRef<'_>]> = rows.into_iter().collect();
        let mut priors = Vec::new();
        for &row in &rows {
            let (key, value) = self.encode(row)?;
            self.check_row(row)?;
            if writes.contains_key(&key) {
                return Err(Error::DuplicateKey);
            }
            match (update, self.has(&key)?) {
                (false, true) => return Err(Error::DuplicateKey),
                (true, false) => return Err(Error::NotFound),
                _ => {}
            }
            let prior = if update { self.prior(&key)? } else { None };
            self.stage_indexes(
                &mut writes,
                prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
                Some((&key, row)),
            )?;
            if !self.table.constraints.foreign_keys.is_empty() {
                priors.push((key.clone(), prior));
            }
            bytes = bytes
                .checked_add(key.len() + value.len())
                .ok_or(Error::LimitExceeded)?;
            if bytes > self.config.max_write_bytes || writes.len() >= self.config.max_write_keys {
                return Err(Error::LimitExceeded);
            }
            writes.insert(key, Some(value));
        }
        // Referenced rows may be inserted by the same batch, so parents are checked last.
        for (&row, (key, prior)) in rows.iter().zip(&priors) {
            let old = prior.as_deref().map(|bytes| (key.as_slice(), bytes));
            self.check_parents(&writes, old, row)?;
        }
        if !writes.is_empty() {
            self.tx.apply(writes, Some(self.schema_key()))?;
        }
        Ok(())
    }
}

/// A page of rows read through an index and the entry key to resume after, if any.
pub type IndexPage = (Vec<Vec<Value>>, Option<Vec<u8>>);

/// The smallest key that sorts after `key`.
fn immediate_successor(key: &[u8]) -> Vec<u8> {
    let mut next = Vec::with_capacity(key.len() + 1);
    next.extend_from_slice(key);
    next.push(0);
    next
}
