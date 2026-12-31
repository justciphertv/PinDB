// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Typed relational data over the shared PinCore transaction manager.

use std::fmt;

use crate::database::DatabaseError;

mod catalog;
mod check;
mod constraint;
mod database;
pub(crate) mod index;
mod key;
pub mod migrate;
mod row;
pub(crate) mod row3;
mod statistics;
mod types;
mod write;
pub use catalog::LeafFormat;
pub(crate) use catalog::{META, is_catalog_key, is_reserved_key};
pub use catalog::{SchemaId, Table};
pub use check::{Check, CheckExpr, CheckOp, MAX_CHECK_DEPTH};
pub use constraint::{
    ForeignKey, ForeignKeyDefinition, Reference, ReferentialAction, TableConstraints,
};
pub use database::{
    IndexCheck, IndexCursor, IndexEntry, ReadTable, RelationalDatabase, RelationalRead, RowCursor,
    RowProbe,
};
pub use index::{
    Component, Components, Index, IndexDefinition, IndexId, IndexState, MAX_INDEX_COLUMNS,
    MAX_INDEXES,
};
pub use key::{KeyFormat, PrimaryKey, TableId};
pub use row::{RowFormat, RowLayout, RowRef};
pub use statistics::{
    Bucket, COMMON_VALUES, ColumnStatistics, HISTOGRAM_BUCKETS, KeyStatistics, SAMPLE_BYTES,
    SAMPLE_SIZE, TableStatistics,
};
pub use types::{Column, DataType, TableDefinition, Value, ValueRef};
pub use write::{IndexPage, RelationalWrite, WriteTable};

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Storage(DatabaseError),
    InvalidName,
    InvalidDefinition(&'static str),
    TypeMismatch,
    NullRequired,
    IntegerOverflow,
    FieldCount,
    ColumnOutOfRange,
    KeyTooLarge,
    RowTooLarge,
    CatalogTooLarge,
    DuplicateKey,
    AlreadyExists,
    NotFound,
    RawDatabase,
    Corrupt(&'static str),
    UnsupportedFormat(u16),
    IdExhausted,
    LimitExceeded,
    /// The caller asked a long operation, such as `ReadTable::analyze`, to stop.
    Cancelled,
    /// A unique index already holds the indexed values. Carries the index name.
    UniqueViolation(String),
    /// A row makes a CHECK constraint FALSE. Carries the constraint name.
    CheckViolation(String),
    /// A referencing row has no referenced row, or a referenced row is still referenced.
    /// Carries the foreign key name.
    ForeignKeyViolation(String),
    /// Integer division or remainder by zero while evaluating a CHECK constraint.
    DivisionByZero,
    /// A key-format migration could not start, or its copy differs from the source.
    Migration(&'static str),
    /// A key-format migration could not copy one row, such as a row whose key or entries no
    /// longer fit the limits in the new format. Names the table and the row's primary key.
    MigrationRow {
        table: String,
        key: Vec<Value>,
        error: Box<Error>,
    },
    /// An index build failed with `error`, and removing the unfinished index failed too with
    /// `cleanup`: the index named `index` is left `Building` until it is dropped or resumed.
    IndexLeftBuilding {
        index: String,
        error: Box<Error>,
        cleanup: Box<Error>,
    },
}

impl From<DatabaseError> for Error {
    fn from(error: DatabaseError) -> Self {
        Self::Storage(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => error.fmt(f),
            Self::InvalidName => f.write_str("invalid or reserved identifier"),
            Self::InvalidDefinition(reason) => write!(f, "invalid definition: {reason}"),
            Self::Corrupt(reason) => write!(f, "corrupt relational record: {reason}"),
            Self::UniqueViolation(index) => {
                write!(f, "unique index {index} already contains these values")
            }
            Self::CheckViolation(name) => write!(f, "row violates CHECK constraint {name}"),
            Self::ForeignKeyViolation(name) => {
                write!(f, "operation violates foreign key {name}")
            }
            Self::UnsupportedFormat(version) => {
                write!(f, "unsupported relational format {version}")
            }
            Self::Migration(reason) => write!(f, "key-format migration failed: {reason}"),
            Self::MigrationRow { table, key, error } => write!(
                f,
                "key-format migration failed: row {key:?} of {table} cannot be copied: {error}"
            ),
            Self::IndexLeftBuilding {
                index,
                error,
                cleanup,
            } => write!(
                f,
                "{error}; the unfinished index {index} could not be removed ({cleanup}) and must \
                 be dropped or resumed"
            ),
            other => f.write_str(match other {
                Self::TypeMismatch => "value has the wrong type",
                Self::NullRequired => "column requires a non-null value",
                Self::IntegerOverflow => "integer does not fit the requested type",
                Self::FieldCount => "incorrect row or key field count",
                Self::ColumnOutOfRange => "column does not exist",
                Self::KeyTooLarge => "encoded primary key exceeds the storage limit",
                Self::RowTooLarge => "encoded row exceeds the storage limit",
                Self::CatalogTooLarge => "encoded definition exceeds the storage limit",
                Self::DuplicateKey => "primary key already exists",
                Self::AlreadyExists => "catalog object already exists",
                Self::NotFound => "relational object or row does not exist",
                Self::RawDatabase => "relational catalog marker is missing",
                Self::IdExhausted => "catalog object identifiers exhausted",
                Self::LimitExceeded => "relational operation exceeds its configured limit",
                Self::DivisionByZero => "division by zero in a CHECK constraint",
                Self::Cancelled => "operation cancelled",
                _ => unreachable!(),
            }),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::MigrationRow { error, .. } | Self::IndexLeftBuilding { error, .. } => {
                Some(error.as_ref())
            }
            _ => None,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod row3_tests;

#[cfg(test)]
mod integration;

#[cfg(test)]
mod index_integration;

#[cfg(test)]
mod constraint_integration;
