// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Verified copy of a relational database into a new database with a chosen key format and row format.
//!
//! The source is only read, through one MVCC snapshot, so it is never modified and other
//! writers may keep using it. The destination must not exist. A marker file next to the
//! destination tree records that the copy is incomplete; it is removed only after every
//! schema, table, constraint, index and row has been verified against the snapshot, so an
//! interrupted or failed copy is always detectable ([`is_incomplete`]). The destination is
//! never swapped for the source: replacing files is the operator's decision
//! (`docs/KEY_FORMAT_MIGRATION.md`).
//!
//! Memory is bounded by one row plus one write batch: rows stream from a source cursor into
//! destination transactions of at most `batch_rows` rows, and verification streams both
//! databases side by side in key order (byte order equals value order in every key format).

use std::{
    collections::HashMap,
    fs,
    io::Write,
    ops::Bound::Included,
    path::{Path, PathBuf},
};

use super::{
    Column, Error, ForeignKeyDefinition, IndexDefinition, IndexState, KeyFormat, LeafFormat,
    RelationalDatabase, RelationalRead, Result, RowFormat, Table, TableConstraints,
    TableDefinition, TableId, Value, ValueRef,
};
use crate::{database::TransactionConfig, wal_file::WalStart};

/// Destination settings for [`copy_database`].
#[derive(Clone, Copy, Debug)]
pub struct MigrationOptions {
    /// Key format of the destination.
    pub key_format: KeyFormat,
    /// Row format of the destination. Row format 3 requires key format 2.
    pub row_format: RowFormat,
    /// Leaf format of the destination. Compact leaves require key format 2 and row format 3.
    pub leaf_format: LeafFormat,
    /// Page capacity of the destination tree.
    pub max_pages: usize,
    /// WAL start (and database identity) of the destination.
    pub start: WalStart,
    pub config: TransactionConfig,
    /// Rows per destination transaction. `0` derives it from `config.max_write_keys`.
    pub batch_rows: usize,
}

/// What a copy or a verification covered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MigrationReport {
    pub schemas: usize,
    pub tables: usize,
    pub rows: u64,
    /// Index entries in the destination, across every index (from `verify_indexes`).
    pub index_entries: u64,
    /// Destination transactions that inserted rows.
    pub batches: u64,
    /// Extra passes over tables with self-referencing foreign keys, whose rows can only be
    /// inserted after the rows they reference.
    pub extra_passes: u64,
}

/// The marker that exists while a copy into `tree` is incomplete.
pub fn marker_path(tree: &Path) -> PathBuf {
    let mut name = tree.as_os_str().to_owned();
    name.push(".migrating");
    PathBuf::from(name)
}

/// Whether a copy into `tree` started and did not finish verification. Such a destination
/// must be deleted, never opened as a replacement.
pub fn is_incomplete(tree: &Path) -> bool {
    marker_path(tree).exists()
}

struct Plan {
    schema: String,
    table: std::sync::Arc<Table>,
}

/// Copies `source` into a new database at `tree` and `wal`, rebuilding every key and index
/// entry in `options.key_format` and every row in `options.row_format`, then verifies the copy against the same snapshot.
///
/// Fails with `Error::Migration` when the destination exists, when an index of the source
/// is still being built, or when verification finds any difference; storage errors (for
/// example a full destination) are returned as they occur. On any failure the marker stays,
/// the source is untouched, and the destination files must be deleted.
pub fn copy_database(
    source: &RelationalDatabase,
    tree: &Path,
    wal: &Path,
    options: MigrationOptions,
) -> Result<MigrationReport> {
    let marker = marker_path(tree);
    if tree.exists() || wal.exists() || marker.exists() {
        return Err(Error::Migration("destination already exists"));
    }
    let snapshot = source.begin_read()?;
    let (schemas, plans) = catalog_plan(&snapshot)?;
    {
        let mut file = fs::File::create_new(&marker).map_err(|_| Error::Migration("marker"))?;
        writeln!(file, "pindb migration incomplete")
            .and_then(|()| file.sync_all())
            .map_err(|_| Error::Migration("marker"))?;
    }

    let dest = RelationalDatabase::create_with_all_formats(
        tree,
        wal,
        options.max_pages,
        options.start,
        options.config,
        options.key_format,
        options.row_format,
        options.leaf_format,
    )?;
    let mut report = MigrationReport::default();
    let mut tx = dest.begin_write()?;
    for schema in schemas.iter().filter(|schema| schema.as_str() != "public") {
        tx.create_schema(schema)?;
    }
    tx.commit()?;
    let names: HashMap<TableId, (&str, &str)> = plans
        .iter()
        .map(|plan| (plan.table.id(), (plan.schema.as_str(), plan.table.name())))
        .collect();
    for plan in &plans {
        let mut tx = dest.begin_write()?;
        tx.create_table_with(
            &plan.schema,
            plan.table.name(),
            plan.table.layout().definition().clone(),
            constraints(&plan.table, &names)?,
        )?;
        tx.commit()?;
    }
    for plan in &plans {
        // Indexes are made on the empty table, so every row's entries are written as the row
        // is copied, and an entry over the key limit fails with that row's name.
        for index in plan
            .table
            .indexes()
            .iter()
            .filter(|index| !index.is_constraint())
        {
            let mut definition = IndexDefinition::new(index.columns().to_vec());
            if index.is_unique() {
                definition = definition.unique();
            }
            dest.create_index(&plan.schema, plan.table.name(), index.name(), definition)?;
        }
        copy_rows(&snapshot, &dest, plan, &options, &mut report)?;
    }
    let verified = verify_snapshot(&snapshot, &dest)?;
    dest.shutdown()?;
    drop(snapshot);
    fs::remove_file(&marker).map_err(|_| Error::Migration("marker"))?;
    report.schemas = verified.schemas;
    report.tables = verified.tables;
    report.rows = verified.rows;
    report.index_entries = verified.index_entries;
    Ok(report)
}

/// Verifies that `dest` holds exactly the schemas, tables, constraints, indexes and rows of
/// `source`, whatever their key formats. Streams both; returns `Error::Migration` on the
/// first difference.
pub fn verify_copy(
    source: &RelationalDatabase,
    dest: &RelationalDatabase,
) -> Result<MigrationReport> {
    verify_snapshot(&source.begin_read()?, dest)
}

/// Schemas in name order and tables ordered so every foreign-key parent precedes its
/// children. Rejects sources with an index still being built.
fn catalog_plan(snapshot: &RelationalRead) -> Result<(Vec<String>, Vec<Plan>)> {
    let mut schemas = Vec::new();
    snapshot.visit_schemas(|name, _| {
        schemas.push(name.to_owned());
        Ok(())
    })?;
    let mut tables = Vec::new();
    for schema in &schemas {
        let mut names = Vec::new();
        snapshot.visit_tables(schema, |name, _| {
            names.push(name.to_owned());
            Ok(())
        })?;
        for name in names {
            let table = snapshot.open_table(schema, &name)?.descriptor().clone();
            if table
                .indexes()
                .iter()
                .any(|index| index.state() != IndexState::Ready)
            {
                return Err(Error::Migration("source index is still being built"));
            }
            tables.push(Plan {
                schema: schema.clone(),
                table,
            });
        }
    }
    // Foreign keys are checked immediately, so a parent always exists before its child
    // and the reference graph (self-references aside) is acyclic.
    let mut ordered: Vec<Plan> = Vec::with_capacity(tables.len());
    while !tables.is_empty() {
        let ready = tables.iter().position(|plan| {
            plan.table.foreign_keys().iter().all(|fk| {
                fk.parent() == plan.table.id()
                    || ordered.iter().any(|done| done.table.id() == fk.parent())
            })
        });
        let Some(ready) = ready else {
            return Err(Error::Migration("foreign keys reference a missing table"));
        };
        ordered.push(tables.remove(ready));
    }
    Ok((schemas, ordered))
}

/// The UNIQUE, CHECK and FOREIGN KEY constraints that recreate `table`'s.
fn constraints(table: &Table, names: &HashMap<TableId, (&str, &str)>) -> Result<TableConstraints> {
    let mut out = TableConstraints::new();
    let fk_indexes: Vec<_> = table.foreign_keys().iter().map(|fk| fk.index()).collect();
    for index in table.indexes() {
        if index.is_constraint() && !fk_indexes.contains(&index.id()) {
            out = out.unique(index.name(), index.columns().to_vec());
        }
    }
    for check in table.checks() {
        out = out.check(check.name(), check.expr().clone());
    }
    for fk in table.foreign_keys() {
        let &(schema, parent) = names
            .get(&fk.parent())
            .ok_or(Error::Migration("foreign key parent not found"))?;
        out = out.foreign_key(ForeignKeyDefinition {
            name: fk.name().to_owned(),
            columns: fk.columns().to_vec(),
            parent_schema: schema.to_owned(),
            parent_table: parent.to_owned(),
            on_delete: fk.on_delete(),
            on_update: fk.on_update(),
        });
    }
    Ok(out)
}

fn copy_rows(
    snapshot: &RelationalRead,
    dest: &RelationalDatabase,
    plan: &Plan,
    options: &MigrationOptions,
    report: &mut MigrationReport,
) -> Result<()> {
    let table = &plan.table;
    let name = table.name();
    let definition = table.layout().definition();
    let primary: Vec<usize> = definition.primary_key().to_vec();
    // Each row writes its key and one entry per index; leave room for the conflict keys
    // that constraint checks record.
    let per_row = 2 * (1 + table.indexes().len());
    let batch = if options.batch_rows > 0 {
        options.batch_rows
    } else {
        (options.config.max_write_keys / per_row).clamp(1, 1024)
    };
    // A batch also ends before its rows and entries could pass half the write-byte limit.
    let max_bytes = options.config.max_write_bytes / 2;
    let self_fks: Vec<Vec<usize>> = table
        .foreign_keys()
        .iter()
        .filter(|fk| fk.parent() == table.id())
        .map(|fk| fk.columns().to_vec())
        .collect();
    let mut pass = 0;
    loop {
        let source = snapshot.open_table(&plan.schema, name)?;
        let mut cursor = source.scan(Included(&[]), Included(&[]))?;
        let mut tx = dest.begin_write()?;
        let (mut pending, mut inserted, mut skipped) = (0, 0u64, 0u64);
        let mut pending_bytes = 0_usize;
        while let Some(row) = cursor.next_row()? {
            let values = row.to_owned()?;
            let refs: Vec<ValueRef<'_>> = values.iter().map(Value::as_ref).collect();
            let mut target = tx.open_table(&plan.schema, name)?;
            let key: Vec<ValueRef<'_>> = primary.iter().map(|&c| refs[c]).collect();
            if pass > 0 && target.get(&key)?.is_some() {
                continue;
            }
            let mut parents_present = true;
            for columns in &self_fks {
                let parent: Vec<ValueRef<'_>> = columns.iter().map(|&c| refs[c]).collect();
                if parent.iter().any(|value| matches!(value, ValueRef::Null)) {
                    continue;
                }
                // A row that refers to its own key is its own parent.
                if source.prepare_key(&parent)?.as_bytes() == source.prepare_key(&key)?.as_bytes() {
                    continue;
                }
                if target.get(&parent)?.is_none() {
                    parents_present = false;
                    break;
                }
            }
            if !parents_present {
                skipped += 1;
                continue;
            }
            let size = written_bytes(&values, per_row / 2);
            if pending > 0 && pending_bytes.saturating_add(size) > max_bytes {
                drop(target);
                tx.commit()?;
                report.batches += 1;
                tx = dest.begin_write()?;
                target = tx.open_table(&plan.schema, name)?;
                pending = 0;
                pending_bytes = 0;
            }
            target.insert(&refs).map_err(|error| match error {
                Error::KeyTooLarge | Error::RowTooLarge | Error::LimitExceeded => {
                    Error::MigrationRow {
                        table: format!("{}.{name}", plan.schema),
                        key: primary.iter().map(|&c| values[c].clone()).collect(),
                        error: Box::new(error),
                    }
                }
                other => other,
            })?;
            drop(target);
            inserted += 1;
            pending += 1;
            pending_bytes = pending_bytes.saturating_add(size);
            if pending >= batch {
                tx.commit()?;
                report.batches += 1;
                tx = dest.begin_write()?;
                pending = 0;
                pending_bytes = 0;
            }
        }
        if pending > 0 {
            tx.commit()?;
            report.batches += 1;
        }
        if skipped == 0 {
            return Ok(());
        }
        if inserted == 0 {
            // Every row left waits on another row left: the rows refer to each other in a
            // cycle (or hang off one). One batch checks references after staging all of them.
            return copy_cycle(&source_rows(snapshot, plan, dest)?, dest, plan, report);
        }
        pass += 1;
        report.extra_passes += 1;
    }
}

/// An upper bound on the bytes one row adds to a write set: its key and value, and each of its
/// `writes` entries (the row and one per index) holding at most every column again.
fn written_bytes(values: &[Value], writes: usize) -> usize {
    let row: usize = values
        .iter()
        .map(|value| match value {
            Value::Text(text) => 2 * text.len() + 2,
            Value::Blob(bytes) => 2 * bytes.len() + 2,
            _ => 10,
        })
        .sum();
    row.saturating_mul(2).saturating_mul(writes)
}

/// The rows of `plan`'s table in `snapshot` that `dest` does not have yet.
fn source_rows(
    snapshot: &RelationalRead,
    plan: &Plan,
    dest: &RelationalDatabase,
) -> Result<Vec<Vec<Value>>> {
    let primary = plan.table.layout().definition().primary_key();
    let source = snapshot.open_table(&plan.schema, plan.table.name())?;
    let copy = dest.begin_read()?;
    let target = copy.open_table(&plan.schema, plan.table.name())?;
    let mut cursor = source.scan(Included(&[]), Included(&[]))?;
    let mut rows = Vec::new();
    while let Some(row) = cursor.next_row()? {
        let values = row.to_owned()?;
        let key: Vec<ValueRef<'_>> = primary.iter().map(|&c| values[c].as_ref()).collect();
        if target.get(&key)?.is_none() {
            rows.push(values);
        }
    }
    Ok(rows)
}

/// Inserts `rows`, which refer to each other, in one transaction and one batch.
fn copy_cycle(
    rows: &[Vec<Value>],
    dest: &RelationalDatabase,
    plan: &Plan,
    report: &mut MigrationReport,
) -> Result<()> {
    let refs: Vec<Vec<ValueRef<'_>>> = rows
        .iter()
        .map(|row| row.iter().map(Value::as_ref).collect())
        .collect();
    let mut tx = dest.begin_write()?;
    let mut target = tx.open_table(&plan.schema, plan.table.name())?;
    match target.insert_batch(refs.iter().map(Vec::as_slice)) {
        Err(Error::LimitExceeded) => {
            return Err(Error::Migration(
                "rows that refer to each other do not fit in one transaction",
            ));
        }
        result => result?,
    }
    drop(target);
    tx.commit()?;
    report.batches += 1;
    report.extra_passes += 1;
    Ok(())
}

fn verify_snapshot(source: &RelationalRead, dest: &RelationalDatabase) -> Result<MigrationReport> {
    let copy = dest.begin_read()?;
    let (schemas, plans) = catalog_plan(source)?;
    let (copy_schemas, copy_plans) = catalog_plan(&copy)?;
    if schemas != copy_schemas {
        return Err(Error::Migration("schemas differ"));
    }
    if plans.len() != copy_plans.len() {
        return Err(Error::Migration("table count differs"));
    }
    let source_names: HashMap<TableId, (&str, &str)> = plans
        .iter()
        .map(|plan| (plan.table.id(), (plan.schema.as_str(), plan.table.name())))
        .collect();
    let copy_names: HashMap<TableId, (&str, &str)> = copy_plans
        .iter()
        .map(|plan| (plan.table.id(), (plan.schema.as_str(), plan.table.name())))
        .collect();
    let mut report = MigrationReport {
        schemas: schemas.len(),
        ..MigrationReport::default()
    };
    for plan in &plans {
        let name = plan.table.name();
        let theirs = copy
            .open_table(&plan.schema, name)
            .map_err(|error| match error {
                Error::NotFound => Error::Migration("table missing from the copy"),
                other => other,
            })?;
        let ours = source.open_table(&plan.schema, name)?;
        same_metadata(
            ours.definition(),
            theirs.definition(),
            &source_names,
            &copy_names,
        )?;
        let mut left = ours.scan(Included(&[]), Included(&[]))?;
        let mut right = theirs.scan(Included(&[]), Included(&[]))?;
        loop {
            let a = left.next_row()?.map(|row| row.to_owned()).transpose()?;
            let b = right.next_row()?.map(|row| row.to_owned()).transpose()?;
            match (a, b) {
                (None, None) => break,
                (Some(a), Some(b)) if same_row(&a, &b) => report.rows += 1,
                _ => return Err(Error::Migration("rows differ")),
            }
        }
        let check = theirs.verify_indexes()?;
        if !check.is_consistent() || check.unbuilt != 0 {
            return Err(Error::Migration("copy has inconsistent indexes"));
        }
        let source_check = ours.verify_indexes()?;
        if check.entries != source_check.entries {
            return Err(Error::Migration("index entry counts differ"));
        }
        report.index_entries += check.entries;
        report.tables += 1;
    }
    Ok(report)
}

fn same_metadata(
    ours: &Table,
    theirs: &Table,
    our_names: &HashMap<TableId, (&str, &str)>,
    their_names: &HashMap<TableId, (&str, &str)>,
) -> Result<()> {
    if !same_definition(ours.layout().definition(), theirs.layout().definition()) {
        return Err(Error::Migration("table definitions differ"));
    }
    let indexes = |table: &Table| {
        let mut list: Vec<_> = table
            .indexes()
            .iter()
            .map(|index| {
                (
                    index.name().to_owned(),
                    index.columns().to_vec(),
                    index.is_unique(),
                    index.is_constraint(),
                )
            })
            .collect();
        list.sort();
        list
    };
    if indexes(ours) != indexes(theirs) {
        return Err(Error::Migration("indexes differ"));
    }
    // Compared as written out, so a NaN literal equals itself.
    if format!("{:?}", ours.checks()) != format!("{:?}", theirs.checks()) {
        return Err(Error::Migration("check constraints differ"));
    }
    let fks = |table: &Table, names: &HashMap<TableId, (&str, &str)>| {
        table
            .foreign_keys()
            .iter()
            .map(|fk| {
                (
                    fk.name().to_owned(),
                    fk.columns().to_vec(),
                    names
                        .get(&fk.parent())
                        .copied()
                        .map(|(s, t)| (s.to_owned(), t.to_owned())),
                    fk.on_delete(),
                    fk.on_update(),
                )
            })
            .collect::<Vec<_>>()
    };
    if fks(ours, our_names) != fks(theirs, their_names) {
        return Err(Error::Migration("foreign keys differ"));
    }
    Ok(())
}

/// Definition equality with column defaults compared as [`same_row`] compares values, so a NaN
/// default equals itself.
pub(crate) fn same_definition(a: &TableDefinition, b: &TableDefinition) -> bool {
    let owned = |column: &Column| column.default_value().map(|value| value.to_owned());
    a.primary_key() == b.primary_key()
        && a.columns().len() == b.columns().len()
        && a.columns().iter().zip(b.columns()).all(|(x, y)| {
            x.name() == y.name()
                && x.data_type() == y.data_type()
                && x.is_nullable() == y.is_nullable()
                && match (owned(x), owned(y)) {
                    (None, None) => true,
                    (Some(x), Some(y)) => same_row(&[x], &[y]),
                    _ => false,
                }
        })
}

/// Row equality that compares floats by bit pattern, so NaN payloads and -0.0 must match.
fn same_row(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|pair| match pair {
            (Value::Float32(x), Value::Float32(y)) => x.to_bits() == y.to_bits(),
            (Value::Float64(x), Value::Float64(y)) => x.to_bits() == y.to_bits(),
            (x, y) => x == y,
        })
}

#[cfg(test)]
mod tests;
