// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{collections::BTreeMap, ops::Bound, sync::Arc};

use super::catalog::{
    self, DROPPED_INDEX_TAG, DROPPED_TAG, DescriptorCache, INDEX_NAME_TAG, META, NAME_TAG,
    SCHEMA_TAG, TABLE_TAG, name_key, object_key,
};
use super::index::{self, Index, IndexDefinition, IndexId, IndexState, MAX_INDEXES};
use super::key::NAMESPACE_LEN;
use super::{
    Column, Error, PrimaryKey, Result, RowLayout, RowRef, SchemaId, Table, TableDefinition,
    TableId, Value, ValueRef, key,
};
use crate::database::{CommitReceipt, TransactionConfig, WriteTransaction, Writes};

enum WriteHandle<'a> {
    Owned(WriteTransaction),
    Borrowed(&'a mut WriteTransaction),
}

/// A private transactional view of tables and catalog metadata.
pub struct RelationalWrite<'a> {
    handle: WriteHandle<'a>,
    identity: [u8; 16],
    config: TransactionConfig,
    cache: Arc<DescriptorCache>,
}

impl RelationalWrite<'static> {
    pub(crate) fn new(
        transaction: WriteTransaction,
        identity: [u8; 16],
        config: TransactionConfig,
        cache: Arc<DescriptorCache>,
    ) -> Self {
        Self {
            handle: WriteHandle::Owned(transaction),
            identity,
            config,
            cache,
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

    pub(crate) fn storage(&self) -> &WriteTransaction {
        self.tx()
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
        let mut savepoint = self.tx_mut().savepoint();
        let result = run(&mut RelationalWrite {
            handle: WriteHandle::Borrowed(savepoint.transaction_mut()),
            identity,
            config,
            cache,
        });
        if result.is_ok() {
            savepoint.release();
        }
        result
    }

    pub fn schema(&self, name: &str) -> Result<SchemaId> {
        catalog::schema_id(&|k| Ok(self.tx().get(k)?), name)
    }

    fn allocate(&self) -> Result<(u64, Vec<u8>)> {
        let id = self
            .tx()
            .with_value(META, |bytes| catalog::next_id(bytes, self.identity))?
            .ok_or(Error::Corrupt("catalog metadata missing"))??;
        let next = id.checked_add(1).ok_or(Error::IdExhausted)?;
        Ok((id, catalog::meta(self.identity, next)))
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
        let schema = self.schema(schema)?;
        let key = name_key(object_key(NAME_TAG, schema.0), name)?;
        if self.tx().with_value(&key, |_| ())?.is_some() {
            return Err(Error::AlreadyExists);
        }
        let (id, meta) = self.allocate()?;
        let table = Table {
            id: TableId(id),
            schema,
            name: name.to_owned(),
            indexes: Vec::new(),
            layout: RowLayout::new(definition),
        };
        self.tx_mut().apply(
            Writes::from([
                (META.to_vec(), Some(meta)),
                (key, Some(id.to_le_bytes().to_vec())),
                (
                    object_key(TABLE_TAG, id),
                    Some(catalog::encode_table(&table)?),
                ),
            ]),
            None,
        )?;
        Ok(())
    }

    fn table(&self, schema: &str, name: &str) -> Result<Arc<Table>> {
        catalog::table_cached(self.tx(), &self.cache, schema, name)
    }

    pub fn open_table(&mut self, schema: &str, name: &str) -> Result<WriteTable<'_>> {
        let table = self.table(schema, name)?;
        Ok(WriteTable {
            table,
            identity: self.identity,
            config: self.config,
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
        let definition = TableDefinition::new(extra.columns, extra.primary)?;
        let mut versions = table.layout.versions().to_vec();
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
    pub fn drop_table(&mut self, schema: &str, name: &str) -> Result<TableId> {
        let table = self.table(schema, name)?;
        let id = table.id;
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
        self.tx_mut().apply(writes, None)?;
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
        let (table_id, id) =
            self.register_index(schema, table, name, definition, false, IndexState::Ready)?;
        let table = self.table_by_id(table_id)?;
        let index = table.index_by_id(id).ok_or(Error::NotFound)?.clone();
        let limit = self.config.max_write_keys;
        let mut after = None;
        loop {
            let (_, next) = self.backfill(&table, &index, after, limit)?;
            match next {
                Some(key) => after = Some(key),
                None => break,
            }
        }
        self.tx_mut()
            .check_range(key::prefix(table_id), key::fence(table_id))?;
        Ok(id)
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
    ) -> Result<(usize, Option<Vec<u8>>)> {
        let lower = after.map_or_else(|| Bound::Included(key::prefix(table.id)), Bound::Excluded);
        let fence = key::fence(table.id);
        let rows = self
            .tx()
            .range(key::as_slice(&lower), Bound::Excluded(&fence), limit)?;
        let definition = table.layout.definition();
        let mut writes = Writes::new();
        for (row_key, bytes) in &rows {
            let row = table.layout.decode(row_key, bytes)?;
            let (key, value) =
                index::entry(index, definition, |c| row.get(c), &row_key[NAMESPACE_LEN..])?;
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
        let next = (rows.len() == limit)
            .then(|| rows.last().map(|(key, _)| key.clone()))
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
        Ok((rows.len(), next))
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
            Bound::Included(&index::prefix(id)),
            Bound::Excluded(&index::fence(id)),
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
            Bound::Included(&key::prefix(id)),
            Bound::Excluded(&key::fence(id)),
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
        let bytes = layout.encode(values)?;
        let definition = layout.definition();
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

    fn has(&self, key: &[u8]) -> Result<bool> {
        Ok(self.tx.with_value(key, |_| ())?.is_some())
    }

    /// The stored bytes of a row, read only when the table has indexes to maintain.
    fn prior(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        if self.table.indexes.is_empty() {
            return Ok(None);
        }
        Ok(self.tx.get(key)?)
    }

    /// Stages the index entries that change when a row goes from `old` (its key and stored
    /// bytes) to `new` (its key and values), checking unique indexes against `writes` and the
    /// transaction. Unchanged entries are not rewritten.
    fn stage_indexes(
        &self,
        writes: &mut Writes,
        old: Option<(&[u8], &[u8])>,
        new: Option<(&[u8], &[ValueRef<'_>])>,
    ) -> Result<()> {
        if self.table.indexes.is_empty() {
            return Ok(());
        }
        let layout = &self.table.layout;
        let definition = layout.definition();
        let old = old
            .map(|(key, bytes)| layout.decode(key, bytes).map(|row| (key, row)))
            .transpose()?;
        for index in &self.table.indexes {
            let before = old
                .as_ref()
                .map(|(key, row)| {
                    index::entry(index, definition, |c| row.get(c), &key[NAMESPACE_LEN..])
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
                        &key[NAMESPACE_LEN..],
                    )
                })
                .transpose()?;
            if before == after {
                continue;
            }
            if let Some((key, _)) = before {
                writes.insert(key, None);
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

    pub fn with_row<T>(
        &self,
        key: &[ValueRef<'_>],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let primary = self.key(key)?;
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
        let mut row_key = key::prefix(self.table.id);
        for (entry, value) in &entries {
            let primary = index::primary(index, definition, entry, value)?;
            row_key.truncate(NAMESPACE_LEN);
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
        let (key, value) = self.encode(row)?;
        if self.has(&key)? {
            return Err(Error::DuplicateKey);
        }
        let mut writes = Writes::new();
        self.stage_indexes(&mut writes, None, Some((&key, row)))?;
        writes.insert(key, Some(value));
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    /// Inserts or replaces the entire row at its primary key.
    pub fn upsert(&mut self, row: &[ValueRef<'_>]) -> Result<()> {
        let (key, value) = self.encode(row)?;
        let mut writes = Writes::new();
        let prior = self.prior(&key)?;
        self.stage_indexes(
            &mut writes,
            prior.as_deref().map(|bytes| (key.as_slice(), bytes)),
            Some((&key, row)),
        )?;
        writes.insert(key, Some(value));
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    /// Replaces an existing row and atomically moves it if its key changes.
    pub fn update(&mut self, old_key: &[ValueRef<'_>], row: &[ValueRef<'_>]) -> Result<()> {
        let old_key = self.key(old_key)?.0;
        let (key, value) = self.encode(row)?;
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
        if old_key != key {
            writes.insert(old_key, None);
        }
        writes.insert(key, Some(value));
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(())
    }

    pub fn delete(&mut self, values: &[ValueRef<'_>]) -> Result<bool> {
        let key = self.key(values)?.0;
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
        writes.insert(key, None);
        self.tx.apply(writes, Some(self.schema_key()))?;
        Ok(true)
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
        let mut writes = BTreeMap::new();
        let mut bytes = 0_usize;
        for row in rows {
            let (key, value) = self.encode(row)?;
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
            bytes = bytes
                .checked_add(key.len() + value.len())
                .ok_or(Error::LimitExceeded)?;
            if bytes > self.config.max_write_bytes || writes.len() >= self.config.max_write_keys {
                return Err(Error::LimitExceeded);
            }
            writes.insert(key, Some(value));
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
