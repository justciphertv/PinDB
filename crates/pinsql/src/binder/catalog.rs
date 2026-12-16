// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Catalog access for the binder: a trait, adapters over the `pincore` relational API, and an
//! in-memory implementation for tests.

use std::collections::{BTreeMap, BTreeSet};

use pincore::relational::{Column, RelationalRead, RelationalWrite, TableDefinition};

use super::types::{BoundTableRef, ObjectId, SchemaStamp};
use crate::{Error, ErrorKind, Result};

/// The name lookups the binder needs. Lookups take `&mut self` because `pincore`'s write
/// transactions open tables through a mutable borrow.
pub trait Catalog {
    /// Whether the schema exists.
    fn schema_exists(&mut self, schema: &str) -> Result<bool>;

    /// Resolves `schema.name`, or returns `Ok(None)` if either does not exist.
    fn table(&mut self, schema: &str, name: &str) -> Result<Option<BoundTableRef>>;

    /// The table that owns index `name` in `schema`, or `Ok(None)` if no such index exists.
    /// Catalogs without indexes keep the default.
    fn index_table(&mut self, schema: &str, name: &str) -> Result<Option<String>> {
        let _ = (schema, name);
        Ok(None)
    }

    /// A persistent database identity when this catalog is tied to a database.
    fn database_identity(&self) -> Option<[u8; 16]> {
        None
    }

    /// Checks one snapshot-visible table's stamp or its expected absence.
    fn matches_table_stamp(
        &mut self,
        schema: &str,
        name: &str,
        expected: Option<&SchemaStamp>,
    ) -> Result<bool> {
        let actual = self.table(schema, name)?;
        Ok(actual.as_ref().map(|table| &table.stamp) == expected)
    }
}

fn is_not_found(error: &pincore::relational::Error) -> bool {
    matches!(error, pincore::relational::Error::NotFound)
}

impl Catalog for RelationalRead {
    fn schema_exists(&mut self, schema: &str) -> Result<bool> {
        match RelationalRead::schema(self, schema) {
            Ok(_) => Ok(true),
            Err(error) if is_not_found(&error) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn table(&mut self, schema: &str, name: &str) -> Result<Option<BoundTableRef>> {
        match RelationalRead::open_table(self, schema, name) {
            Ok(table) => Ok(Some(BoundTableRef::from_descriptor(
                schema,
                table.descriptor(),
            ))),
            Err(error) if is_not_found(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn index_table(&mut self, schema: &str, name: &str) -> Result<Option<String>> {
        match RelationalRead::index_table(self, schema, name) {
            Err(error) if is_not_found(&error) => Ok(None),
            other => Ok(other?),
        }
    }

    fn database_identity(&self) -> Option<[u8; 16]> {
        Some(RelationalRead::database_identity(self))
    }

    fn matches_table_stamp(
        &mut self,
        schema: &str,
        name: &str,
        expected: Option<&SchemaStamp>,
    ) -> Result<bool> {
        match RelationalRead::open_table(self, schema, name) {
            Ok(table) => {
                Ok(expected.is_some_and(|stamp| stamp.matches_definition(table.definition())))
            }
            Err(error) if is_not_found(&error) => Ok(expected.is_none()),
            Err(error) => Err(error.into()),
        }
    }
}

impl Catalog for RelationalWrite<'_> {
    fn schema_exists(&mut self, schema: &str) -> Result<bool> {
        match RelationalWrite::schema(self, schema) {
            Ok(_) => Ok(true),
            Err(error) if is_not_found(&error) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn table(&mut self, schema: &str, name: &str) -> Result<Option<BoundTableRef>> {
        match RelationalWrite::open_table(self, schema, name) {
            Ok(table) => Ok(Some(BoundTableRef::from_descriptor(
                schema,
                table.descriptor(),
            ))),
            Err(error) if is_not_found(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn index_table(&mut self, schema: &str, name: &str) -> Result<Option<String>> {
        match RelationalWrite::index_table(self, schema, name) {
            Err(error) if is_not_found(&error) => Ok(None),
            other => Ok(other?),
        }
    }

    fn database_identity(&self) -> Option<[u8; 16]> {
        Some(RelationalWrite::database_identity(self))
    }

    fn matches_table_stamp(
        &mut self,
        schema: &str,
        name: &str,
        expected: Option<&SchemaStamp>,
    ) -> Result<bool> {
        match RelationalWrite::open_table(self, schema, name) {
            Ok(table) => {
                Ok(expected.is_some_and(|stamp| stamp.matches_definition(table.definition())))
            }
            Err(error) if is_not_found(&error) => Ok(expected.is_none()),
            Err(error) => Err(error.into()),
        }
    }
}

/// A catalog held in memory. It mirrors the storage semantics the binder relies on: each table
/// gets a fresh id when created, and renaming or adding a column keeps the id.
#[derive(Clone, Debug)]
pub struct MemoryCatalog {
    schemas: BTreeSet<String>,
    tables: BTreeMap<(String, String), (ObjectId, TableDefinition)>,
    next_id: u64,
}

impl Default for MemoryCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryCatalog {
    /// A catalog with only the `public` schema.
    pub fn new() -> Self {
        Self {
            schemas: BTreeSet::from([super::DEFAULT_SCHEMA.to_owned()]),
            tables: BTreeMap::new(),
            // Storage starts at 2 because identifier 1 is the `public` schema.
            next_id: 2,
        }
    }

    pub fn create_schema(&mut self, name: &str) -> Result<()> {
        if !self.schemas.insert(name.to_owned()) {
            return Err(Error::new(
                ErrorKind::Semantic,
                format!("schema `{name}` already exists"),
            ));
        }
        Ok(())
    }

    /// Creates a table and returns its new identifier.
    pub fn create_table(
        &mut self,
        schema: &str,
        name: &str,
        definition: TableDefinition,
    ) -> Result<ObjectId> {
        if !self.schemas.contains(schema) {
            return Err(Error::new(
                ErrorKind::UnknownTable,
                format!("schema `{schema}` does not exist"),
            ));
        }
        let key = (schema.to_owned(), name.to_owned());
        if self.tables.contains_key(&key) {
            return Err(Error::new(
                ErrorKind::Semantic,
                format!("table `{name}` already exists"),
            ));
        }
        let id = ObjectId::new(self.next_id);
        self.next_id += 1;
        self.tables.insert(key, (id, definition));
        Ok(id)
    }

    /// Drops a table. Its identifier is never reused, so a recreated table has a new stamp.
    pub fn drop_table(&mut self, schema: &str, name: &str) -> Result<()> {
        self.tables
            .remove(&(schema.to_owned(), name.to_owned()))
            .map(|_| ())
            .ok_or_else(|| missing(schema, name))
    }

    pub fn rename_table(&mut self, schema: &str, name: &str, new_name: &str) -> Result<()> {
        let key = (schema.to_owned(), name.to_owned());
        let target = (schema.to_owned(), new_name.to_owned());
        if self.tables.contains_key(&target) {
            return Err(Error::new(
                ErrorKind::Semantic,
                format!("table `{new_name}` already exists"),
            ));
        }
        let entry = self
            .tables
            .remove(&key)
            .ok_or_else(|| missing(schema, name))?;
        self.tables.insert(target, entry);
        Ok(())
    }

    /// Appends a column. Existing column positions do not change.
    pub fn add_column(&mut self, schema: &str, name: &str, column: Column) -> Result<()> {
        let entry = self
            .tables
            .get_mut(&(schema.to_owned(), name.to_owned()))
            .ok_or_else(|| missing(schema, name))?;
        let mut columns = entry.1.columns().to_vec();
        columns.push(column);
        let primary = entry.1.primary_key().to_vec();
        entry.1 = TableDefinition::new(columns, primary)?;
        Ok(())
    }
}

fn missing(schema: &str, name: &str) -> Error {
    Error::new(
        ErrorKind::UnknownTable,
        format!("table `{schema}.{name}` does not exist"),
    )
}

impl Catalog for MemoryCatalog {
    fn schema_exists(&mut self, schema: &str) -> Result<bool> {
        Ok(self.schemas.contains(schema))
    }

    fn table(&mut self, schema: &str, name: &str) -> Result<Option<BoundTableRef>> {
        Ok(self
            .tables
            .get(&(schema.to_owned(), name.to_owned()))
            .map(|(id, definition)| BoundTableRef::new(schema, name, *id, definition)))
    }
}
