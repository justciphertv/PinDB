// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! PinDB: an embedded SQL database.
//!
//! Open a database from one path, connect, and run SQL:
//!
//! ```
//! use pindb::{Database, params};
//!
//! # fn main() -> pindb::Result<()> {
//! let db = Database::temporary()?; // or Database::open("app.pindb")
//! let conn = db.connect()?;
//! conn.execute_batch(
//!     "CREATE TABLE notes (id BIGINT PRIMARY KEY, body TEXT NOT NULL);",
//! )?;
//!
//! let tx = conn.transaction()?;
//! tx.execute("INSERT INTO notes VALUES (?, ?)", params![1, "first"])?;
//! tx.execute("INSERT INTO notes VALUES (?, ?)", params![2, "second"])?;
//! tx.commit()?; // dropping `tx` instead rolls both rows back
//!
//! let body: String = conn.query_one("SELECT body FROM notes WHERE id = ?", params![2])?;
//! assert_eq!(body, "second");
//! # drop(conn);
//! db.close()?;
//! # Ok(())
//! # }
//! ```
//!
//! # Handles
//!
//! * [`Database`] owns the files. It is `Send + Sync` and cheap to clone; share it between
//!   threads. [`Database::close`] reports whether the final checkpoint worked.
//! * [`Connection`] runs statements. It is `Send` but not `Sync`: one caller at a time. Give each
//!   thread its own connection.
//! * [`Transaction`] is an explicit `BEGIN`. Dropping it without [`Transaction::commit`] rolls back.
//! * [`Statement`] is a prepared statement, planned once and revalidated before each run.
//! * [`Rows`] holds one query's columns and rows.
//!
//! A connection cannot be shared between threads, and a statement cannot outlive its
//! connection:
//!
//! ```compile_fail
//! fn shared<T: Sync>() {}
//! shared::<pindb::Connection>();
//! ```
//!
//! ```compile_fail
//! let db = pindb::Database::temporary().unwrap();
//! let statement = {
//!     let conn = db.connect().unwrap();
//!     conn.prepare("SELECT 1").unwrap()
//! };
//! ```
//!
//! Without a transaction every statement commits on its own. A committed statement is durable
//! when the call returns.
//!
//! # Files
//!
//! A database at `app.pindb` keeps `app.pindb-wal`, `app.pindb-wal.boundary`,
//! `app.pindb-wal.alternate` and `app.pindb.clean` beside it. Copy or move all of them
//! together, and only while the database is closed. One process at a time may open a database.
//!
//! The crates `pincore` and `pinsql` underneath are internal: their APIs change without notice.
//! This crate is the supported surface, and it is pre-alpha too; see `docs/STABILITY.md`.

mod connection;
mod database;
mod error;
mod options;
mod rows;
mod value;

pub use connection::{CancelHandle, Connection, Statement, Transaction};
pub use database::{Database, Stats};
pub use error::{Error, ErrorKind, Result};
pub use options::{Durability, OpenOptions};
pub use rows::{OwnedRow, Row, RowIndex, RowRef, Rows};
pub use value::{FromValue, Params, ToValue};

/// A value stored in or read from a column, or passed as a statement parameter.
pub use pincore::relational::{DataType, Value, ValueRef};
/// SQL resource limits for a connection (statement size, result bytes, spill budget).
pub use pinsql::Limits;
/// The name, type and nullability of one result column.
pub use pinsql::ResultColumn as Column;
/// A result column's type: a column type, or `Null` for an expression that is always NULL.
pub use pinsql::binder::SqlType;

/// Builds statement parameters from Rust values: `params![1, "ada", None::<i64>]`.
///
/// Each argument is converted with [`ToValue`]. `params![]` is no parameters.
#[macro_export]
macro_rules! params {
    () => {{
        let none: [$crate::Value; 0] = [];
        none
    }};
    ($($value:expr),+ $(,)?) => {
        [$($crate::ToValue::to_value(&$value)),+]
    };
}
