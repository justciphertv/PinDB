// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{collections::BTreeMap, ops::Bound, sync::Arc};

use super::catalog::{
    self, DROPPED_TAG, DescriptorCache, META, NAME_TAG, SCHEMA_TAG, TABLE_TAG, name_key, object_key,
};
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
        self.tx_mut().apply(
            Writes::from([
                (name_key(object_key(NAME_TAG, table.schema.0), name)?, None),
                (object_key(TABLE_TAG, id.0), None),
                (object_key(DROPPED_TAG, id.0), Some(vec![])),
            ]),
            None,
        )?;
        Ok(id)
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

    /// Returns up to `limit` rows whose leading primary-key columns equal `values`.
    pub fn range_prefix(&self, values: &[ValueRef<'_>], limit: usize) -> Result<Vec<Vec<Value>>> {
        self.range(Bound::Included(values), Bound::Included(values), limit)
    }

    pub fn insert(&mut self, row: &[ValueRef<'_>]) -> Result<()> {
        let (key, value) = self.encode(row)?;
        if self.has(&key)? {
            return Err(Error::DuplicateKey);
        }
        self.tx
            .apply(Writes::from([(key, Some(value))]), Some(self.schema_key()))?;
        Ok(())
    }

    /// Inserts or replaces the entire row at its primary key.
    pub fn upsert(&mut self, row: &[ValueRef<'_>]) -> Result<()> {
        let (key, value) = self.encode(row)?;
        self.tx
            .apply(Writes::from([(key, Some(value))]), Some(self.schema_key()))?;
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
        if old_key != key {
            if self.has(&key)? {
                return Err(Error::DuplicateKey);
            }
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
        self.tx
            .apply(Writes::from([(key, None)]), Some(self.schema_key()))?;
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
