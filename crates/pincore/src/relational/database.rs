// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

// Errors on the read path are built only when they happen (`ok_or_else`): an eagerly built
// `Error` is dropped on every call that succeeds, and some variants own heap data.
#![allow(clippy::unnecessary_lazy_evaluations)]

use std::{
    ops::{Bound, ControlFlow},
    path::Path,
    sync::Arc,
};

use super::catalog::{self, DescriptorCache, META, NAME_TAG, PUBLIC, SCHEMA_TAG, StorageFormat};
use super::index::{self, Component, Components, Index, IndexDefinition, IndexId, IndexState};
use super::{
    Error, KeyFormat, LeafFormat, PrimaryKey, Result, RowFormat, RowRef, SchemaId, Table, TableId,
    TableStatistics, Value, ValueRef, key, statistics,
};
use crate::btree::LeafSet;
use crate::database::{
    Database, DatabaseError, ReadCursor, ReadTransaction, TransactionConfig, TransactionStats,
};
use crate::wal_file::{CutTail, WalCheckpoint, WalStart};

/// A shared database with a persistent relational catalog.
#[derive(Clone)]
pub struct RelationalDatabase {
    storage: Database,
    identity: [u8; 16],
    config: TransactionConfig,
    cache: Arc<DescriptorCache>,
}

impl RelationalDatabase {
    /// Creates new storage and commits its catalog in one durable transaction.
    pub fn create(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self> {
        Self::create_with_formats(
            tree,
            wal,
            max_pages,
            start,
            config,
            KeyFormat::DEFAULT_NEW,
            RowFormat::DEFAULT_NEW,
        )
    }

    /// As [`Self::create`], recording `key_format` for every row key and index entry the
    /// database will hold. A database's key format never changes; converting one is a
    /// verified copy into a new database (see `docs/KEY_FORMAT_MIGRATION.md`).
    pub fn create_with_key_format(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
        key_format: KeyFormat,
    ) -> Result<Self> {
        // Row format 3 needs key format 2; otherwise the default row format applies.
        let row_format = if key_format == KeyFormat::V2 {
            RowFormat::DEFAULT_NEW
        } else {
            RowFormat::Current
        };
        Self::create_with_formats(tree, wal, max_pages, start, config, key_format, row_format)
    }

    /// As [`Self::create_with_key_format`], also recording the row format. Row format 3
    /// requires key format 2 (`InvalidDefinition` otherwise). Neither format changes in
    /// place; converting is a verified copy (`relational::migrate::copy_database`). Key format
    /// 2 with row format 3 takes the default leaf format, [`LeafFormat::DEFAULT_NEW`].
    pub fn create_with_formats(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
        key_format: KeyFormat,
        row_format: RowFormat,
    ) -> Result<Self> {
        let leaf_format = if row_format == RowFormat::V3 {
            LeafFormat::DEFAULT_NEW
        } else {
            LeafFormat::V1
        };
        Self::create_with_all_formats(
            tree,
            wal,
            max_pages,
            start,
            config,
            key_format,
            row_format,
            leaf_format,
        )
    }

    /// As [`Self::create_with_formats`], also naming the leaf format. Compact leaves (leaf
    /// format 2) require key format 2 and row format 3 (`InvalidDefinition` otherwise).
    #[allow(clippy::too_many_arguments)]
    pub fn create_with_all_formats(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
        key_format: KeyFormat,
        row_format: RowFormat,
        leaf_format: LeafFormat,
    ) -> Result<Self> {
        let format = StorageFormat::with_leaves(key_format, row_format, leaf_format)?;
        let storage = Database::create_with_leaves(
            tree,
            wal,
            max_pages,
            start,
            config,
            leaf_format == LeafFormat::V2,
        )?;
        Self::initialize(storage, start, config, |storage, identity| {
            write_bootstrap(storage, identity, format)?;
            storage.mark_relational();
            Ok(())
        })
    }

    /// Opens a database whose `create` may have been interrupted, completing its bootstrap.
    ///
    /// Like every open here, this cuts off a torn final record that was never acknowledged. If META is present this is exactly a normal open. If META is absent and the
    /// committed tree holds no keys at all (the state an interrupted `create` leaves behind),
    /// the same bootstrap writes as `create` are committed. A non-empty raw database is never
    /// converted: any key without META returns `Error::RawDatabase` and writes nothing.
    /// Plain `open` and `open_repairing_tail` do not complete a bootstrap: they return
    /// `Error::RawDatabase` when META is absent.
    pub fn open_completing_bootstrap(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self> {
        let storage = Database::open_repairing_tail(tree, wal, max_pages, start, config)?;
        Self::initialize(storage, start, config, |storage, identity| {
            let has_meta = {
                let read = storage.begin_read()?;
                if read.with_value(META, |_| ())?.is_some() {
                    true
                } else {
                    let mut cursor = read.scan(Bound::Unbounded, Bound::Unbounded)?;
                    if cursor.next_entry()?.is_some() {
                        return Err(Error::RawDatabase);
                    }
                    false
                }
            };
            if !has_meta {
                // The interrupted create left a layout 0 root, so its leaves stay layout 0.
                write_bootstrap(
                    storage,
                    identity,
                    StorageFormat::new(KeyFormat::DEFAULT_NEW, RowFormat::DEFAULT_NEW)?,
                )?;
                storage.mark_relational();
            }
            Self::verify(storage, identity)
        })
    }

    pub fn open(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self> {
        Self::initialize(
            Database::open(tree, wal, max_pages, start, config)?,
            start,
            config,
            Self::verify,
        )
    }

    /// Wraps a storage database the caller opened itself (for example with
    /// [`Database::from_tree_profiled`]), after the same catalog checks as [`Self::open`].
    /// `config` must be the configuration `storage` was started with.
    pub fn from_storage(
        storage: Database,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self> {
        Self::initialize(storage, start, config, Self::verify)
    }

    /// The same as [`Self::open`], which repairs a provably unacknowledged WAL tail itself.
    pub fn open_repairing_tail(
        tree: impl AsRef<Path>,
        wal: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
        config: TransactionConfig,
    ) -> Result<Self> {
        Self::initialize(
            Database::open_repairing_tail(tree, wal, max_pages, start, config)?,
            start,
            config,
            Self::verify,
        )
    }

    fn initialize(
        storage: Database,
        start: WalStart,
        config: TransactionConfig,
        initialize: impl FnOnce(&Database, [u8; 16]) -> Result<()>,
    ) -> Result<Self> {
        let identity = start.identity.database_id;
        let format = initialize(&storage, identity).and_then(|()| {
            storage
                .begin_read()?
                .with_value(META, catalog::meta_format)?
                .ok_or_else(|| Error::RawDatabase)?
        });
        let key_format = match format {
            Ok(format) => format,
            Err(error) => {
                // A failed open still releases its exclusive file lock before returning.
                storage.shutdown()?;
                return Err(error);
            }
        };
        Ok(Self {
            storage,
            identity,
            config,
            cache: Arc::new(DescriptorCache::new(key_format)),
        })
    }

    /// The key format recorded when the database was created.
    pub fn key_format(&self) -> KeyFormat {
        self.cache.key_format()
    }

    /// The leaf format recorded when the database was created.
    pub fn leaf_format(&self) -> LeafFormat {
        self.cache.leaf_format()
    }

    /// The row format recorded when the database was created.
    pub fn row_format(&self) -> RowFormat {
        self.cache.row_format()
    }

    fn verify(storage: &Database, identity: [u8; 16]) -> Result<()> {
        let read = storage.begin_read()?;
        read.with_value(META, |bytes| {
            let format = catalog::meta_format(bytes)?;
            catalog::next_id(bytes, identity, format)
        })?
        .ok_or_else(|| Error::RawDatabase)??;
        match catalog::schema_id(&|k| Ok(read.get(k)?), PUBLIC) {
            Ok(SchemaId(1)) => Ok(()),
            Ok(_) | Err(Error::NotFound) => Err(Error::Corrupt("default schema")),
            Err(error) => Err(error),
        }
    }

    pub fn identity(&self) -> [u8; 16] {
        self.identity
    }

    pub fn begin_read(&self) -> Result<RelationalRead> {
        Ok(RelationalRead {
            transaction: self.storage.begin_read()?,
            identity: self.identity,
            cache: Arc::clone(&self.cache),
        })
    }

    /// Gathers statistics for `schema.name` from a fresh read snapshot and keeps them for the
    /// planner, replacing earlier ones. They are held by this handle and its clones only, in
    /// memory: nothing is written to the database. See [`ReadTable::analyze`].
    pub fn analyze(
        &self,
        schema: &str,
        name: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Arc<TableStatistics>> {
        let read = self.begin_read()?;
        let table = read.open_table(schema, name)?;
        let stats = Arc::new(table.analyze(cancelled)?);
        self.cache
            .statistics
            .put(table.definition(), Arc::clone(&stats));
        Ok(stats)
    }

    /// Drops every statistic gathered for `table`, so plans no longer use it.
    pub fn forget_statistics(&self, table: TableId) {
        self.cache.statistics.remove(table.0);
    }

    pub fn begin_write(&self) -> Result<super::RelationalWrite<'static>> {
        Ok(super::RelationalWrite::new(
            self.storage.begin_write()?,
            self.identity,
            self.config,
            Arc::clone(&self.cache),
        ))
    }

    #[cfg(test)]
    pub(crate) fn descriptor_cache(&self) -> &DescriptorCache {
        &self.cache
    }

    #[cfg(test)]
    pub(crate) fn storage(&self) -> &Database {
        &self.storage
    }

    pub fn checkpoint(&self) -> Result<Option<WalCheckpoint>> {
        Ok(self.storage.checkpoint()?)
    }

    pub fn rotate_wal(&self) -> Result<Option<WalStart>> {
        Ok(self.storage.rotate_wal()?)
    }

    /// What opening cut off behind the last complete WAL record; `None` if nothing was cut or
    /// the database was newly created. An application that wants to log a repaired crash
    /// should check [`CutTail::torn_record`].
    pub fn cut_tail(&self) -> Option<CutTail> {
        self.storage.cut_tail()
    }

    pub fn stats(&self) -> Result<TransactionStats> {
        Ok(self.storage.stats()?)
    }

    pub fn shutdown(self) -> Result<()> {
        Ok(self.storage.shutdown()?)
    }

    /// Creates an index over an existing table in bounded autocommit steps.
    ///
    /// The first step publishes the index in the `Building` state: from then on every writer
    /// maintains its entries, but queries ignore it. Each later step fills the entries of at
    /// most `batch` rows and conflicts with any concurrent change to those rows, so it is
    /// retried. The last step marks the index `Ready`. A step that fails for any other reason
    /// (including `UniqueViolation`) removes the index before returning the error. If the
    /// process stops mid-build, the index stays `Building` until
    /// [`resume_index`](Self::resume_index) completes it or it is dropped.
    pub fn create_index(
        &self,
        schema: &str,
        table: &str,
        name: &str,
        definition: IndexDefinition,
    ) -> Result<IndexId> {
        self.create_index_with(schema, table, name, definition, false, None, &|| false)
    }

    /// [`create_index`](Self::create_index) for a definition worked out against the table with
    /// id `table_id` ([`TableId::get`]): if the name now belongs to another table, one that
    /// replaced it since, nothing is created and the call fails with `Conflict`, so the caller
    /// can look the table up again. Column numbers mean nothing across such a replacement.
    pub fn create_index_on(
        &self,
        schema: &str,
        table: &str,
        table_id: u64,
        name: &str,
        definition: IndexDefinition,
    ) -> Result<IndexId> {
        self.create_index_with(
            schema,
            table,
            name,
            definition,
            false,
            Some(table_id),
            &|| false,
        )
    }

    /// [`create_index_on`](Self::create_index_on) that stops between its steps once
    /// `cancelled` returns true: the unfinished index is removed and the call fails with
    /// [`Error::Cancelled`].
    pub fn create_index_on_cancellable(
        &self,
        schema: &str,
        table: &str,
        table_id: u64,
        name: &str,
        definition: IndexDefinition,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<IndexId> {
        self.create_index_with(
            schema,
            table,
            name,
            definition,
            false,
            Some(table_id),
            cancelled,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create_index_with(
        &self,
        schema: &str,
        table: &str,
        name: &str,
        definition: IndexDefinition,
        constraint: bool,
        expected: Option<u64>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<IndexId> {
        // Registering conflicts with any schema change on the table committed meanwhile, such
        // as another index's, and is retried like the later steps. The table's id is checked
        // in the transaction that registers the index: a replacement committed after its
        // snapshot rewrites the descriptor it writes, so one of the two commits conflicts.
        let registered = retry_conflicts(|| {
            let mut tx = self.begin_write()?;
            if let Some(expected) = expected
                && tx.table(schema, table)?.id.get() != expected
            {
                return Ok(None);
            }
            let ids = tx.register_index(
                schema,
                table,
                name,
                definition.clone(),
                constraint,
                IndexState::Building,
            )?;
            tx.commit()?;
            Ok(Some(ids))
        })?;
        // A replaced table: the caller looks it up again.
        let (table_id, id) = registered.ok_or(Error::Storage(DatabaseError::Conflict))?;
        if let Err(error) = self.complete_index(table_id, id, cancelled) {
            if let Err(cleanup) = self.abandon_index(table_id, id) {
                return Err(Error::IndexLeftBuilding {
                    index: name.to_owned(),
                    error: Box::new(error),
                    cleanup: Box::new(cleanup),
                });
            }
            return Err(error);
        }
        Ok(id)
    }

    /// Completes an index left `Building` by an interrupted
    /// [`create_index`](Self::create_index). Entries that already exist are kept.
    pub fn resume_index(&self, schema: &str, name: &str) -> Result<IndexId> {
        let (table, id) = self.begin_write()?.index_location(schema, name)?;
        self.complete_index(table, id, &|| false)?;
        Ok(id)
    }

    fn complete_index(
        &self,
        table: TableId,
        id: IndexId,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<()> {
        let batch = (self.config.max_write_keys / 2).clamp(1, 1024);
        // Half the write set, as for the key count, leaves room for the step's other keys.
        let max_bytes = (self.config.max_write_bytes / 2).max(1);
        let mut after: Option<Vec<u8>> = None;
        loop {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            let mut attempt = 0;
            let next = loop {
                let mut tx = self.begin_write()?;
                let descriptor = catalog::table_by_id(tx.storage(), &self.cache, table)?;
                let index = descriptor
                    .index_by_id(id)
                    .ok_or_else(|| Error::NotFound)?
                    .clone();
                if index.state == IndexState::Ready {
                    return Ok(());
                }
                let step = tx
                    .backfill(&descriptor, &index, after.clone(), batch, max_bytes)
                    .and_then(|(_, next)| Ok((next, tx.commit()?)));
                match step {
                    Ok((next, _)) => break next,
                    Err(Error::Storage(DatabaseError::Conflict)) if attempt + 1 < ATTEMPTS => {
                        attempt += 1;
                    }
                    Err(error) => return Err(error),
                }
            };
            match next {
                Some(key) => after = Some(key),
                None => break,
            }
        }
        // Like each fill step, the last step and the cleanup are retried when another schema
        // change, such as a second index on the table, commits first.
        retry_conflicts(|| {
            let mut tx = self.begin_write()?;
            tx.finish_index(table, id)?;
            tx.commit()?;
            Ok(())
        })
    }

    fn abandon_index(&self, table: TableId, id: IndexId) -> Result<()> {
        retry_conflicts(|| {
            let mut tx = self.begin_write()?;
            match tx.remove_index(table, id) {
                // Already gone: a concurrent DROP removed it.
                Err(Error::NotFound) => return Ok(()),
                other => other?,
            }
            tx.commit()?;
            Ok(())
        })
    }
}

/// Attempts at one step of an index build that conflicts with concurrent changes.
const ATTEMPTS: usize = 64;

/// Runs `step` again while it fails with `Conflict`, at most [`ATTEMPTS`] times.
fn retry_conflicts<T>(mut step: impl FnMut() -> Result<T>) -> Result<T> {
    let mut attempt = 0;
    loop {
        match step() {
            Err(Error::Storage(DatabaseError::Conflict)) if attempt + 1 < ATTEMPTS => attempt += 1,
            other => return other,
        }
    }
}

/// Commits the META record and the `public` schema name in one transaction.
/// Shared by `create` and `open_completing_bootstrap` so the two cannot drift.
fn write_bootstrap(storage: &Database, identity: [u8; 16], format: StorageFormat) -> Result<()> {
    let mut bootstrap = storage.begin_write()?;
    bootstrap.put_reserved(META, &catalog::meta(format, identity, 2))?;
    bootstrap.put_reserved(
        &catalog::name_key(vec![SCHEMA_TAG], PUBLIC)?,
        &1_u64.to_le_bytes(),
    )?;
    bootstrap.commit()?;
    Ok(())
}

/// A read-only MVCC snapshot. Opened tables share validated descriptors with the database.
/// Tables this thread opened recently, with the commit sequence each was validated at, so a
/// statement can skip reading the catalog when no commit has changed it since (see
/// `ReadTransaction::catalog_changed`). Entries are per database instance.
struct RecentTable {
    instance: u64,
    schema: Box<str>,
    name: Box<str>,
    validated: u64,
    table: Arc<Table>,
}

const RECENT_TABLES: usize = 16;

thread_local! {
    static RECENT: std::cell::RefCell<Vec<RecentTable>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The descriptor this thread validated for `schema.name`, if no catalog change has been
/// committed between that validation and this snapshot.
pub(super) fn recent_table(
    instance: u64,
    schema: &str,
    name: &str,
    sequence: u64,
    changed: u64,
) -> Option<Arc<Table>> {
    RECENT
        .try_with(|recent| {
            let recent = recent.try_borrow().ok()?;
            let entry = recent.iter().find(|entry| {
                entry.instance == instance && *entry.name == *name && *entry.schema == *schema
            })?;
            (changed <= entry.validated && changed <= sequence).then(|| Arc::clone(&entry.table))
        })
        .ok()
        .flatten()
}

pub(super) fn remember_table(
    instance: u64,
    schema: &str,
    name: &str,
    sequence: u64,
    table: &Arc<Table>,
) {
    let _ = RECENT.try_with(|recent| {
        let Ok(mut recent) = recent.try_borrow_mut() else {
            return;
        };
        recent.retain(|entry| {
            !(entry.instance == instance && *entry.name == *name && *entry.schema == *schema)
        });
        if recent.len() == RECENT_TABLES {
            recent.remove(0);
        }
        recent.push(RecentTable {
            instance,
            schema: schema.into(),
            name: name.into(),
            validated: sequence,
            table: Arc::clone(table),
        });
    });
}

/// Empties this thread's recent tables, so a test reaches the shared descriptor cache.
#[cfg(test)]
pub(crate) fn forget_recent_tables() {
    let _ = RECENT.try_with(|recent| recent.borrow_mut().clear());
}

pub struct RelationalRead {
    transaction: ReadTransaction,
    identity: [u8; 16],
    cache: Arc<DescriptorCache>,
}

impl RelationalRead {
    /// Persistent identity of the database that owns this snapshot.
    pub fn database_identity(&self) -> [u8; 16] {
        self.identity
    }

    pub fn commit_sequence(&self) -> u64 {
        self.transaction.commit_sequence()
    }

    /// The statistics `ANALYZE` gathered for `table`, if any and if they still describe its
    /// columns. They may be older than this snapshot: they guide plans, never results.
    pub fn statistics(&self, table: &Table) -> Option<Arc<TableStatistics>> {
        self.cache.statistics.get(table)
    }

    pub fn schema(&self, name: &str) -> Result<SchemaId> {
        catalog::schema_id(&|k| Ok(self.transaction.get(k)?), name)
    }

    pub fn open_table(&self, schema: &str, name: &str) -> Result<ReadTable<'_>> {
        let sequence = self.transaction.commit_sequence();
        let (changed, instance) = self.transaction.catalog_changed();
        let table = match recent_table(instance, schema, name, sequence, changed) {
            Some(table) => table,
            None => {
                let table = catalog::table_cached(&self.transaction, &self.cache, schema, name)?;
                remember_table(instance, schema, name, sequence, &table);
                table
            }
        };
        Ok(ReadTable {
            table,
            transaction: &self.transaction,
            identity: self.identity,
        })
    }

    /// The name of the table that owns index `name` in `schema`, or `None` if no such index is
    /// visible in this snapshot.
    pub fn index_table(&self, schema: &str, name: &str) -> Result<Option<String>> {
        let schema = self.schema(schema)?;
        let key = catalog::name_key(catalog::object_key(catalog::INDEX_NAME_TAG, schema.0), name)?;
        let Some(location) = self
            .transaction
            .with_value(&key, catalog::decode_index_name_value)?
        else {
            return Ok(None);
        };
        let (table, _) = location?;
        Ok(Some(
            catalog::table_by_id(&self.transaction, &self.cache, table)?
                .name
                .clone(),
        ))
    }

    /// The table of the index `name` in `schema` and whether the index is finished: an index whose
    /// build was interrupted, or is still running in another session, exists but is not
    /// `Ready`. `None` if there is no such index.
    pub fn index_status(&self, schema: &str, name: &str) -> Result<Option<(String, IndexState)>> {
        let schema = self.schema(schema)?;
        let key = catalog::name_key(catalog::object_key(catalog::INDEX_NAME_TAG, schema.0), name)?;
        let Some(location) = self
            .transaction
            .with_value(&key, catalog::decode_index_name_value)?
        else {
            return Ok(None);
        };
        let (table, index) = location?;
        let descriptor = catalog::table_by_id(&self.transaction, &self.cache, table)?;
        let state = descriptor
            .index_by_id(index)
            .map(|index| index.state)
            .ok_or(Error::Corrupt("index name names no index of its table"))?;
        Ok(Some((descriptor.name.clone(), state)))
    }

    /// Visits schemas in name order without accumulating an unbounded list.
    pub fn visit_schemas(&self, mut visit: impl FnMut(&str, SchemaId) -> Result<()>) -> Result<()> {
        let mut cursor = self
            .transaction
            .scan(Bound::Included(&[SCHEMA_TAG]), Bound::Excluded(&[NAME_TAG]))?;
        while let Some((key, value)) = cursor.next_entry()? {
            visit(
                catalog::catalog_name(&key[1..])?,
                SchemaId(catalog::id_value(value)?),
            )?;
        }
        Ok(())
    }

    /// Visits table names in one schema's snapshot.
    pub fn visit_tables(
        &self,
        schema: &str,
        mut visit: impl FnMut(&str, super::TableId) -> Result<()>,
    ) -> Result<()> {
        let id = self.schema(schema)?;
        let start = catalog::object_key(NAME_TAG, id.0);
        let end = catalog::object_key(
            NAME_TAG,
            id.0.checked_add(1)
                .ok_or_else(|| Error::Corrupt("schema identifier"))?,
        );
        let mut cursor = self
            .transaction
            .scan(Bound::Included(&start), Bound::Excluded(&end))?;
        while let Some((key, value)) = cursor.next_entry()? {
            let name = key
                .get(start.len()..)
                .ok_or_else(|| Error::Corrupt("table name key"))?;
            visit(
                catalog::catalog_name(name)?,
                super::TableId(catalog::id_value(value)?),
            )?;
        }
        Ok(())
    }
}

/// Point reads of one table that reuse the leaves earlier reads visited. See
/// [`ReadTable::probe`].
pub struct RowProbe<'table, 'tx> {
    table: &'table ReadTable<'tx>,
    near: LeafSet,
}

impl RowProbe<'_, '_> {
    /// [`ReadTable::with_row`] through the visited leaves.
    pub fn with_row<T>(
        &mut self,
        values: &[ValueRef<'_>],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let table = self.table;
        let definition = table.table.layout.definition();
        let prepared;
        let single;
        let key: &[u8] = if let ([position], [value @ ValueRef::Int64(number)]) =
            (definition.primary_key(), values)
        {
            definition.columns()[*position].validate_value(*value)?;
            single = key::single_i64(table.table.key_format(), table.table.id, *number);
            &single
        } else {
            prepared = match table.prepare_key(values) {
                // No stored key is longer than the key limit, so no row has this one.
                Err(Error::KeyTooLarge) => return Ok(None),
                key => key?,
            };
            prepared.as_bytes()
        };
        table
            .transaction
            .with_value_near(&mut self.near, key, |value| {
                use_row(table.table.layout.decode(key, value)?)
            })?
            .transpose()
    }
}

pub struct ReadTable<'tx> {
    table: Arc<Table>,
    transaction: &'tx ReadTransaction,
    identity: [u8; 16],
}

impl ReadTable<'_> {
    pub fn definition(&self) -> &Table {
        &self.table
    }

    /// Immutable table metadata independent of the lifetime of this snapshot.
    pub fn descriptor(&self) -> &Arc<Table> {
        &self.table
    }

    pub fn prepare_key(&self, values: &[ValueRef<'_>]) -> Result<PrimaryKey> {
        key::encode(
            self.table.id,
            self.identity,
            self.table.layout.definition(),
            values.iter().copied().map(Ok),
        )
    }

    pub fn with_row<T>(
        &self,
        values: &[ValueRef<'_>],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let definition = self.table.layout.definition();
        if let ([position], [value @ ValueRef::Int64(number)]) = (definition.primary_key(), values)
        {
            definition.columns()[*position].validate_value(*value)?;
            return self.with_encoded(
                &key::single_i64(self.table.key_format(), self.table.id, *number),
                use_row,
            );
        }
        match self.prepare_key(values) {
            // No stored key is longer than the key limit, so no row has this one.
            Err(Error::KeyTooLarge) => Ok(None),
            key => self.with_key(&key?, use_row),
        }
    }

    /// Lends a row for the callback while its immutable storage is pinned.
    ///
    /// ```compile_fail
    /// use pincore::relational::{ReadTable, ValueRef};
    /// fn escape<'a>(table: &'a ReadTable<'_>) -> &'a str {
    ///     table.with_row(&[ValueRef::Int64(1)], |row| {
    ///         let ValueRef::Text(text) = row.get(1)? else { unreachable!() };
    ///         Ok(text)
    ///     }).unwrap().unwrap()
    /// }
    /// ```
    pub fn with_key<T>(
        &self,
        key: &PrimaryKey,
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        if key.1 != self.identity
            || !key::in_namespace(
                self.table.key_format(),
                key::ROW_TAG,
                self.table.id.0,
                &key.0,
            )
        {
            return Err(Error::InvalidDefinition(
                "primary key belongs to another table",
            ));
        }
        self.with_encoded(key.as_bytes(), use_row)
    }

    fn with_encoded<T>(
        &self,
        key: &[u8],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        self.transaction
            .with_value(key, |value| use_row(self.table.layout.decode(key, value)?))?
            .transpose()
    }

    pub fn get(&self, values: &[ValueRef<'_>]) -> Result<Option<Vec<Value>>> {
        self.with_row(values, |row| row.to_owned())
    }

    /// A handle for many point reads of this table, as a join's probe side makes. It remembers
    /// the leaves its reads visited (at most 64, with the interior nodes around them) and
    /// searches only the visited leaf that covers a later key, skipping the walk from the root.
    /// It reads this table's snapshot, which never changes, and frees the leaves when dropped.
    pub fn probe(&self) -> RowProbe<'_, '_> {
        RowProbe {
            table: self,
            near: LeafSet::default(),
        }
    }

    /// Cross-checks every index of this table against its rows in this snapshot, with
    /// memory bounded by one row and one entry at a time.
    ///
    /// Structural problems (an undecodable entry or row) are returned as `Corrupt`. Logical
    /// table/index disagreements are counted in the report instead.
    pub fn verify_indexes(&self) -> Result<IndexCheck> {
        let definition = self.table.layout.definition();
        let mut report = IndexCheck::default();
        let mut rows = self.transaction.scan(
            Bound::Included(&self.table.row_prefix()),
            Bound::Excluded(&self.table.row_fence()),
        )?;
        let primary = definition.primary_key();
        while let Some((row_key, bytes)) = rows.next_entry()? {
            report.rows += 1;
            let row = self.table.layout.decode(row_key, bytes)?;
            // A row's own key columns must encode to the key it is stored under.
            let own = key::encode(
                self.table.id,
                self.identity,
                definition,
                primary.iter().map(|&c| row.get(c)),
            );
            if !own.is_ok_and(|own| own.as_bytes() == row_key) {
                report.misplaced += 1;
            }
            for index in &self.table.indexes {
                let (key, value) = index::entry(
                    index,
                    definition,
                    |c| row.get(c),
                    &row_key[self.table.row_prefix_len()..],
                )?;
                match self
                    .transaction
                    .with_value(&key, |stored| stored == value)?
                {
                    Some(true) => {}
                    // While a unique index is built, two rows can hold one value, and its entry
                    // names only one of them until the build checks it.
                    Some(false) if !index.is_ready() => report.unbuilt += 1,
                    Some(false) => report.mismatched += 1,
                    None if index.is_ready() => report.missing += 1,
                    None => report.unbuilt += 1,
                }
            }
        }
        drop(rows);
        let mut row_key = self.table.row_prefix();
        for index in &self.table.indexes {
            let mut entries = self.transaction.scan(
                Bound::Included(&index::prefix(self.table.key_format(), index.id)),
                Bound::Excluded(&index::fence(self.table.key_format(), index.id)),
            )?;
            while let Some((key, value)) = entries.next_entry()? {
                report.entries += 1;
                let primary = index::primary(index, definition, key, value)?;
                row_key.truncate(self.table.row_prefix_len());
                row_key.extend_from_slice(primary);
                let expected = self.transaction.with_value(&row_key, |bytes| {
                    let row = self.table.layout.decode(&row_key, bytes)?;
                    index::entry(index, definition, |c| row.get(c), primary)
                })?;
                match expected.transpose()? {
                    Some((want, _)) if want == key => {}
                    // An unfinished index may still hold entries the build has not checked.
                    _ if !index.is_ready() => report.unbuilt += 1,
                    Some(_) => report.mismatched += 1,
                    None => report.unexpected += 1,
                }
            }
        }
        Ok(report)
    }

    /// Reads every row of this snapshot once and returns the table's statistics (see
    /// [`TableStatistics`]). Memory stays bounded whatever the table size. `cancelled` is
    /// polled once per leaf; when it returns true the pass stops with `Error::Cancelled`.
    pub fn analyze(&self, cancelled: &dyn Fn() -> bool) -> Result<TableStatistics> {
        let mut collector = statistics::Collector::new(&self.table);
        let mut rows = self.scan(Bound::Unbounded, Bound::Unbounded)?;
        let mut seen = 0_u32;
        let fault = rows.visit_rows(|row| {
            seen = seen.wrapping_add(1);
            if seen % 1024 == 0 && cancelled() {
                return ControlFlow::Break(Error::Cancelled);
            }
            match collector.add(&row) {
                Ok(()) => ControlFlow::Continue(()),
                Err(error) => ControlFlow::Break(error),
            }
        })?;
        if let Some(error) = fault {
            return Err(error);
        }
        Ok(collector.finish(self.transaction.commit_sequence()))
    }

    /// Scans every row whose leading primary-key columns equal `values`.
    pub fn scan_prefix(&self, values: &[ValueRef<'_>]) -> Result<RowCursor<'_>> {
        self.scan(Bound::Included(values), Bound::Included(values))
    }

    /// Scans rows between two bounds in primary-key order.
    ///
    /// Each bound may name a full primary key or a leading prefix of its columns. A prefix
    /// bound matches every row whose leading columns equal those values: `Included` and
    /// `Excluded` apply to the whole group, not to one row. An empty tuple is unbounded.
    /// Tuples longer than the key, or values of the wrong type, are rejected.
    /// Scans a ready index: entries whose leading columns equal `equal`, further restricted
    /// on the next index column by `lower` and `upper`, in index order. Comparisons never
    /// match NULL. Returns `None` when the bounds select nothing.
    pub fn scan_index(
        &self,
        id: IndexId,
        equal: &[ValueRef<'_>],
        lower: Bound<ValueRef<'_>>,
        upper: Bound<ValueRef<'_>>,
    ) -> Result<Option<IndexCursor<'_>>> {
        let index = self.ready_index(id)?;
        let definition = self.table.layout.definition();
        let Some((lower, upper)) = index::bounds(index, definition, equal, lower, upper)? else {
            return Ok(None);
        };
        let mut row_key = Vec::with_capacity(32);
        row_key.extend(self.table.row_prefix());
        Ok(Some(IndexCursor {
            cursor: self.transaction.scan_owned(key::as_slice(&lower), upper)?,
            table: &self.table,
            index,
            transaction: self.transaction,
            row_key,
            integers: index::IntegerEntries::new(index, definition),
        }))
    }

    /// A ready index of this table.
    fn ready_index(&self, id: IndexId) -> Result<&Index> {
        let index = self
            .table
            .indexes
            .iter()
            .find(|index| index.id == id)
            .ok_or_else(|| Error::NotFound)?;
        if !index.is_ready() {
            return Err(Error::InvalidDefinition("index is still being built"));
        }
        Ok(index)
    }

    /// Lends `use_row` the row whose entry in the ready unique index `id` equals `equal`, one
    /// value per index column: the row [`ReadTable::scan_index`] with these values and no range
    /// would return, found by two point reads (the entry, then its row) instead of a cursor.
    /// `None` when there is no such row; a NULL in `equal` matches nothing.
    pub fn with_unique_row<T>(
        &self,
        id: IndexId,
        equal: &[ValueRef<'_>],
        use_row: impl FnOnce(RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let index = self.ready_index(id)?;
        let definition = self.table.layout.definition();
        let Some(mut row_key) = index::unique_key(index, definition, equal)? else {
            return Ok(None);
        };
        // The entry was found by its exact key, so its components are the ones just encoded
        // and only its value, the row's primary-key suffix, needs a look. A short suffix (a
        // BIGINT key takes at most 9 bytes) waits on the stack while the entry's buffer is
        // rewritten as the row key.
        let mut short = [0_u8; 32];
        let found = self
            .transaction
            .with_value(&row_key, |value| match value.len() {
                0 => Err(Error::Corrupt("index entry without a primary key")),
                len if len <= short.len() => {
                    short[..len].copy_from_slice(value);
                    Ok((len, None))
                }
                len => Ok((len, Some(value.to_vec()))),
            })?;
        let (len, long) = match found {
            None => return Ok(None),
            Some(suffix) => suffix?,
        };
        row_key.clear();
        key::put_namespace(
            self.table.key_format(),
            &mut row_key,
            key::ROW_TAG,
            self.table.id.0,
        );
        row_key.extend_from_slice(long.as_deref().unwrap_or(&short[..len]));
        let layout = &self.table.layout;
        self.transaction
            .with_value(&row_key, |bytes| use_row(layout.decode(&row_key, bytes)?))?
            .ok_or_else(|| Error::Corrupt("index entry without a row"))?
            .map(Some)
    }

    pub fn scan(
        &self,
        lower: key::KeyBound<'_>,
        upper: key::KeyBound<'_>,
    ) -> Result<RowCursor<'_>> {
        let (lower, upper) = key::bounds(
            self.table.id,
            self.identity,
            self.table.layout.definition(),
            lower,
            upper,
        )?;
        Ok(RowCursor {
            cursor: self.transaction.scan_owned(key::as_slice(&lower), upper)?,
            layout: &self.table.layout,
            table: self.table.id.0,
        })
    }
}

/// A lending cursor over rows in primary-key order.
pub struct RowCursor<'a> {
    cursor: ReadCursor<'a>,
    layout: &'a super::RowLayout,
    /// The table's id: the namespace of its row keys.
    table: u64,
}

impl RowCursor<'_> {
    #[inline]
    pub fn next_row(&mut self) -> Result<Option<RowRef<'_>>> {
        let Some((key, value)) = self.cursor.next_entry()? else {
            return Ok(None);
        };
        self.layout.decode(key, value).map(Some)
    }

    /// Offers the remaining rows to `visit` a leaf at a time, until it breaks or the range
    /// ends, and returns what it broke with. Faster than [`RowCursor::next_row`] in a loop: the
    /// cursor checks the range end once per leaf and hands out a leaf's rows in one loop. A row
    /// that does not decode stops the visit with its error.
    pub fn visit_rows<B>(
        &mut self,
        mut visit: impl FnMut(RowRef<'_>) -> std::ops::ControlFlow<B>,
    ) -> Result<Option<B>> {
        let layout = self.layout;
        let (format, table) = (layout.definition().key_format(), self.table);
        let mut fault = None;
        // A leaf whose rows of this table all decode is marked, and later visits under this
        // layout read its rows without checking them again: the snapshot's nodes never change,
        // and a node taken for change loses its mark. Rows of other tables are not ours to check.
        let outcome = self.cursor.visit_entries_marked(
            layout.mark(),
            |key, value| {
                !key::in_namespace(format, key::ROW_TAG, table, key)
                    || layout.decode(key, value).is_ok()
            },
            |key, value, checked| {
                // Only rows of this table were checked; another table's rows never are.
                let row = if checked && key::in_namespace(format, key::ROW_TAG, table, key) {
                    layout.decode_checked(key, value)
                } else {
                    layout.decode(key, value)
                };
                match row {
                    Ok(row) => visit(row).map_break(Some),
                    Err(error) => {
                        fault = Some(error);
                        std::ops::ControlFlow::Break(None)
                    }
                }
            },
        )?;
        if let Some(error) = fault {
            return Err(error);
        }
        Ok(outcome.flatten())
    }
}

/// One index entry: its components and the primary key of its row.
pub struct IndexEntry<'a> {
    key: &'a [u8],
    primary: &'a [u8],
    index: &'a Index,
    table: &'a Table,
}

impl<'a> IndexEntry<'a> {
    /// The indexed values in index-column order.
    pub fn components(&self) -> impl Iterator<Item = Result<Component<'a>>> + use<'a> {
        let definition = self.table.layout.definition();
        Components::new(self.index, definition, self.key)
            .expect("namespace validated when the entry was read")
    }

    /// The primary-key values in key order.
    pub fn primary_components(&self) -> impl Iterator<Item = Result<Component<'a>>> + use<'a> {
        Components::primary(self.table.layout.definition(), self.primary)
    }

    /// The row key without its table namespace.
    pub fn primary_suffix(&self) -> &'a [u8] {
        self.primary
    }
}

/// A snapshot-consistent cursor over one index.
pub struct IndexCursor<'a> {
    cursor: ReadCursor<'a>,
    table: &'a Table,
    index: &'a Index,
    transaction: &'a ReadTransaction,
    row_key: Vec<u8>,
    integers: Option<index::IntegerEntries>,
}

impl IndexCursor<'_> {
    pub fn index(&self) -> &Index {
        self.index
    }

    /// The next entry, without reading its row.
    pub fn next_entry(&mut self) -> Result<Option<IndexEntry<'_>>> {
        let Some((key, value)) = self.cursor.next_entry()? else {
            return Ok(None);
        };
        let definition = self.table.layout.definition();
        let primary = index::primary(self.index, definition, key, value)?;
        Ok(Some(IndexEntry {
            key,
            primary,
            index: self.index,
            table: self.table,
        }))
    }

    /// Visit index columns followed by primary-key columns, decoding each
    /// component once. Escaped text or blobs require the original row instead.
    /// Both callbacks borrow data from the same snapshot.
    pub fn next_covered_values<S, T>(
        &mut self,
        state: &mut S,
        covered: impl FnOnce(&mut S, &[ValueRef<'_>]) -> Result<T>,
        with_row: impl FnOnce(&mut S, RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let Some((key, value)) = self.cursor.next_entry()? else {
            return Ok(None);
        };
        if let Some(integers) = &self.integers {
            let mut values = [ValueRef::Null; index::MAX_INTEGER_PARTS];
            if let Some(values) = integers.decode(key, value, &mut values) {
                return covered(state, values).map(Some);
            }
        }
        let definition = self.table.layout.definition();
        let width = self.index.columns().len() + definition.primary_key().len();
        let mut inline = [ValueRef::Null; 8];
        let mut spill;
        let values = if width <= inline.len() {
            &mut inline[..width]
        } else {
            spill = vec![ValueRef::Null; width];
            &mut spill[..]
        };
        let mut escaped = false;
        let mut slots = values.iter_mut();
        let mut collect = |part| {
            *slots.next().expect("one slot per component") = match part {
                Component::Null => ValueRef::Null,
                Component::Value(value) => value,
                Component::Escaped => {
                    escaped = true;
                    ValueRef::Null
                }
            };
        };
        let primary = index::visit_primary(self.index, definition, key, value, &mut collect)?;
        for component in Components::primary(definition, primary) {
            collect(component?);
        }
        if !escaped {
            return covered(state, values).map(Some);
        }
        self.row_key.truncate(self.table.row_prefix_len());
        self.row_key.extend_from_slice(primary);
        let layout = &self.table.layout;
        let row_key = &self.row_key;
        self.transaction
            .with_value(row_key, |bytes| {
                with_row(state, layout.decode(row_key, bytes)?)
            })?
            .ok_or_else(|| Error::Corrupt("index entry without a row"))?
            .map(Some)
    }

    /// Index-only (covering) step: offers the next entry to `covered` without reading its row.
    /// When `covered` returns `Ok(None)`, for example because a component it needs is
    /// [`Component::Escaped`](super::Component::Escaped), the row is read from the same snapshot
    /// and passed to `with_row` instead. `state` is shared by both callbacks.
    ///
    /// An entry without a visible row means the index and table disagree, reported as
    /// `Corrupt`.
    pub fn next_covered<S, T>(
        &mut self,
        state: &mut S,
        covered: impl FnOnce(&mut S, &IndexEntry<'_>) -> Result<Option<T>>,
        with_row: impl FnOnce(&mut S, &IndexEntry<'_>, RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let Some((key, value)) = self.cursor.next_entry()? else {
            return Ok(None);
        };
        let definition = self.table.layout.definition();
        let primary = index::primary(self.index, definition, key, value)?;
        let entry = IndexEntry {
            key,
            primary,
            index: self.index,
            table: self.table,
        };
        if let Some(done) = covered(state, &entry)? {
            return Ok(Some(done));
        }
        self.row_key.truncate(self.table.row_prefix_len());
        self.row_key.extend_from_slice(primary);
        let layout = &self.table.layout;
        let row_key = &self.row_key;
        self.transaction
            .with_value(row_key, |bytes| {
                with_row(state, &entry, layout.decode(row_key, bytes)?)
            })?
            .ok_or_else(|| Error::Corrupt("index entry without a row"))?
            .map(Some)
    }

    /// Reads the next entry's row from the same snapshot and passes both to `visit`.
    ///
    /// An entry without a visible row means the index and table disagree, reported as
    /// `Corrupt`.
    pub fn next_row<T>(
        &mut self,
        visit: impl FnOnce(&IndexEntry<'_>, RowRef<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let Some((key, value)) = self.cursor.next_entry()? else {
            return Ok(None);
        };
        let definition = self.table.layout.definition();
        let primary = index::primary(self.index, definition, key, value)?;
        let entry = IndexEntry {
            key,
            primary,
            index: self.index,
            table: self.table,
        };
        self.row_key.truncate(self.table.row_prefix_len());
        self.row_key.extend_from_slice(primary);
        let layout = &self.table.layout;
        let row_key = &self.row_key;
        self.transaction
            .with_value(row_key, |bytes| {
                visit(&entry, layout.decode(row_key, bytes)?)
            })?
            .ok_or_else(|| Error::Corrupt("index entry without a row"))?
            .map(Some)
    }
}

/// The result of [`ReadTable::verify_indexes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexCheck {
    /// Rows visited.
    pub rows: u64,
    /// Index entries visited, across every index.
    pub entries: u64,
    /// Rows without their entry in a ready index.
    pub missing: u64,
    /// Rows without their entry, or entries that disagree with their row, in an index still
    /// being built (expected while building).
    pub unbuilt: u64,
    /// Entries whose stored value or key disagrees with their row.
    pub mismatched: u64,
    /// Entries whose row does not exist.
    pub unexpected: u64,
    /// Rows whose own primary-key columns do not match the key they are stored under.
    pub misplaced: u64,
}

impl IndexCheck {
    /// Whether every ready index exactly matches the table.
    pub fn is_consistent(&self) -> bool {
        self.missing == 0 && self.mismatched == 0 && self.unexpected == 0 && self.misplaced == 0
    }
}
