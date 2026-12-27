// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Internal storage primitives for the PinDB prototype.

pub mod btree;
mod clean_close;
pub mod database;
pub mod file_pager;
pub mod file_pages;
pub mod format;
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub mod fuzzing;
pub mod pager;
pub mod profile;
pub mod recovery_boundary;
pub mod relational;
mod release_memory;
pub mod slotted;
pub mod wal;
mod wal_delta;
pub mod wal_file;
pub mod wal_queue;
pub(crate) mod wal_salt;
pub mod wal_tree;
pub mod wal_v2;
mod write_back;
pub use write_back::{StagingCounters, staging_counters};
