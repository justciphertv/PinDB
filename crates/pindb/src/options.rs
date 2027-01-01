// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use pincore::{btree::BufferPoolConfig, database::TransactionConfig, recovery_boundary::AnchorLag};
use pinsql::Limits;

use crate::{Error, ErrorKind, Result};

/// How a commit reaches the disk.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Durability {
    /// Two flushes per commit: the log, then its recorded commit boundary. The default.
    #[default]
    Full,
    /// One flush per commit, with the boundary recorded a few commits behind (ADR 0028).
    /// Experimental. An acknowledged commit is still durable after a crash.
    OneFlush,
}

/// How [`Database::open_with`](crate::Database::open_with) opens or creates a database.
///
/// ```
/// use pindb::{Durability, OpenOptions};
///
/// let options = OpenOptions::new()
///     .create(true)
///     .durability(Durability::Full)
///     .max_size_bytes(4 << 30);
/// # let _ = options;
/// ```
#[derive(Clone, Debug)]
pub struct OpenOptions {
    pub(crate) create: bool,
    pub(crate) create_new: bool,
    pub(crate) durability: Durability,
    pub(crate) cache_bytes: Option<usize>,
    pub(crate) max_size_bytes: u64,
    pub(crate) max_transaction_rows: usize,
    pub(crate) max_transaction_bytes: usize,
    pub(crate) strict_recovery: bool,
    pub(crate) limits: Limits,
}

/// The default file size limit: 1 GiB.
pub const DEFAULT_MAX_SIZE_BYTES: u64 = 1 << 30;
/// The default number of changed keys one transaction may hold. Each inserted, updated or
/// deleted row is one key, plus one for every index entry it changes.
pub const DEFAULT_MAX_TRANSACTION_ROWS: usize = 65_536;
/// The default bytes of changes one transaction may hold. A commit also has to fit its changed
/// pages in one log batch of 1,024 pages (8 MiB), so a larger limit rarely helps.
pub const DEFAULT_MAX_TRANSACTION_BYTES: usize = 8 << 20;

/// The largest number of changed keys a transaction can be allowed.
const MAX_TRANSACTION_ROWS: usize = 65_536;
const PAGE_BYTES: u64 = 8192;

impl Default for OpenOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl OpenOptions {
    /// Creates the database if it is missing, with full durability, a 1 GiB size limit and the
    /// default transaction limits.
    pub fn new() -> Self {
        Self {
            create: true,
            create_new: false,
            durability: Durability::Full,
            cache_bytes: None,
            max_size_bytes: DEFAULT_MAX_SIZE_BYTES,
            max_transaction_rows: DEFAULT_MAX_TRANSACTION_ROWS,
            max_transaction_bytes: DEFAULT_MAX_TRANSACTION_BYTES,
            strict_recovery: false,
            limits: Limits::DEFAULT,
        }
    }

    /// Whether a missing database is created (default `true`). With `false`, opening a missing
    /// database fails with [`ErrorKind::NotFound`].
    pub fn create(mut self, create: bool) -> Self {
        self.create = create;
        self
    }

    /// Whether only a new database may be opened (default `false`). With `true`, an existing
    /// file fails the open with [`ErrorKind::Io`] (`AlreadyExists`).
    pub fn create_new(mut self, create_new: bool) -> Self {
        self.create_new = create_new;
        self
    }

    /// How commits reach the disk; see [`Durability`].
    pub fn durability(mut self, durability: Durability) -> Self {
        self.durability = durability;
        self
    }

    /// The memory budget for cached pages. The default is the engine's.
    pub fn cache_bytes(mut self, bytes: usize) -> Self {
        self.cache_bytes = Some(bytes);
        self
    }

    /// The largest the database file may grow (default 1 GiB). Opening costs about 2 MiB of
    /// memory per GiB of this limit, so raise it only as far as needed. An existing database
    /// larger than the limit fails to open with [`ErrorKind::LimitExceeded`].
    pub fn max_size_bytes(mut self, bytes: u64) -> Self {
        self.max_size_bytes = bytes;
        self
    }

    /// The most changed keys one transaction may hold: rows plus index entries (default and
    /// maximum 65,536). A larger transaction fails with [`ErrorKind::LimitExceeded`] and
    /// changes nothing.
    pub fn max_transaction_rows(mut self, rows: usize) -> Self {
        self.max_transaction_rows = rows;
        self
    }

    /// The most bytes of changes one transaction may hold (default 8 MiB). Whatever this says,
    /// the pages one commit changes must fit in one log batch of 1,024 pages (8 MiB); a
    /// transaction over that fails at commit with [`ErrorKind::LimitExceeded`] and changes
    /// nothing. Split larger work into several transactions.
    pub fn max_transaction_bytes(mut self, bytes: usize) -> Self {
        self.max_transaction_bytes = bytes;
        self
    }

    /// With `true`, an open refuses a torn last log record ([`ErrorKind::RecoveryRequired`])
    /// instead of cutting it off. Default `false`: a torn record that was never acknowledged is
    /// cut off, as a crash during its write leaves it.
    pub fn strict_recovery(mut self, strict: bool) -> Self {
        self.strict_recovery = strict;
        self
    }

    /// SQL resource limits for every connection.
    pub fn limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    pub(crate) fn max_pages(&self) -> Result<usize> {
        let pages = self.max_size_bytes / PAGE_BYTES;
        if pages < 16 {
            return Err(Error::new(
                ErrorKind::Misuse,
                "max_size_bytes must be at least 128 KiB",
            ));
        }
        usize::try_from(pages)
            .map_err(|_| Error::new(ErrorKind::Misuse, "max_size_bytes is too large"))
    }

    pub(crate) fn transaction_config(&self) -> Result<TransactionConfig> {
        if !(1..=MAX_TRANSACTION_ROWS).contains(&self.max_transaction_rows) {
            return Err(Error::new(
                ErrorKind::Misuse,
                format!("max_transaction_rows must be 1 to {MAX_TRANSACTION_ROWS}"),
            ));
        }
        if self.max_transaction_bytes == 0 {
            return Err(Error::new(
                ErrorKind::Misuse,
                "max_transaction_bytes must not be zero",
            ));
        }
        let mut config = TransactionConfig::default();
        if let Some(bytes) = self.cache_bytes {
            config.buffer_pool = BufferPoolConfig {
                memory_budget_bytes: bytes,
                ..config.buffer_pool
            };
        }
        config.max_write_keys = self.max_transaction_rows;
        config.max_write_bytes = self.max_transaction_bytes;
        if self.durability == Durability::OneFlush {
            config.one_flush_commit = Some(AnchorLag::DEFAULT);
        }
        Ok(config)
    }
}
