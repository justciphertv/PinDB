// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The `accounts` fixture shared with `sqlbench`: `accounts(id BIGINT PRIMARY KEY, name TEXT,
//! balance BIGINT)`, plus a raw key-value copy of the same rows.

use std::{error::Error, fs, path::Path, path::PathBuf};

use pincore::{
    btree::BufferPoolConfig,
    database::{Database, TransactionConfig},
    relational::{Column, DataType, RelationalDatabase, TableDefinition, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};

pub type BenchResult<T> = Result<T, Box<dyn Error>>;

pub const ROWS: u64 = 100_000;

pub fn name_of(id: u64) -> String {
    format!("acct-{id:08}")
}

/// Whether `name` equals [`name_of`]`(id)`, without allocating: the check runs inside timed loops.
pub fn name_matches(id: u64, name: &[u8]) -> bool {
    let [b'a', b'c', b'c', b't', b'-', digits @ ..] = name else {
        return false;
    };
    let mut rest = id;
    let mut expected = [b'0'; 8];
    for slot in expected.iter_mut().rev() {
        *slot = b'0' + (rest % 10) as u8;
        rest /= 10;
    }
    rest == 0 && digits == expected
}

pub fn balance_of(id: u64) -> i64 {
    i64::try_from((id * 37) % 100_003).expect("small balance")
}

pub fn config(cache_mib: usize) -> TransactionConfig {
    TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: cache_mib << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    }
}

/// Tree and WAL paths in a new directory `name` under `base`.
pub fn files(base: &Path, name: &str) -> BenchResult<(PathBuf, PathBuf, WalStart)> {
    let directory = base.join(name);
    fs::create_dir(&directory)?;
    Ok((directory.join("tree"), directory.join("wal"), start()))
}

/// The WAL start every fixture is created with.
pub fn start() -> WalStart {
    WalStart {
        identity: WalIdentity {
            database_id: [0x5c; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    }
}

pub fn max_pages(rows: u64) -> usize {
    rows.div_ceil(32) as usize + 128
}

/// Raw fixture: big-endian id keys; value is id (BE), balance (LE), then the name bytes.
pub fn raw(base: &Path) -> BenchResult<Database> {
    let (tree, wal, start) = files(base, "raw")?;
    let db = Database::create(tree, wal, max_pages(ROWS), start, config(16))?;
    let mut id = 0;
    while id < ROWS {
        let end = (id + 1_000).min(ROWS);
        let mut tx = db.begin_write()?;
        for row in id..end {
            let mut value = Vec::with_capacity(32);
            value.extend_from_slice(&row.to_be_bytes());
            value.extend_from_slice(&balance_of(row).to_le_bytes());
            value.extend_from_slice(name_of(row).as_bytes());
            tx.put(&row.to_be_bytes(), &value)?;
        }
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}

/// Relational fixture with the same logical rows as [`raw`].
pub fn accounts(base: &Path) -> BenchResult<RelationalDatabase> {
    let (tree, wal, start) = files(base, "relational")?;
    let db = RelationalDatabase::create(tree, wal, max_pages(ROWS), start, config(16))?;
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
            Column::new("balance", DataType::Int64),
        ],
        vec![0],
    )?;
    let mut ddl = db.begin_write()?;
    ddl.create_table("public", "accounts", definition)?;
    ddl.commit()?;
    let mut id = 0;
    while id < ROWS {
        let end = (id + 1_000).min(ROWS);
        let names: Vec<String> = (id..end).map(name_of).collect();
        let rows: Vec<[ValueRef<'_>; 3]> = (id..end)
            .zip(&names)
            .map(|(row, name)| {
                [
                    ValueRef::Int64(i64::try_from(row).expect("row fits i64")),
                    ValueRef::Text(name),
                    ValueRef::Int64(balance_of(row)),
                ]
            })
            .collect();
        let mut tx = db.begin_write()?;
        tx.open_table("public", "accounts")?
            .insert_batch(rows.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        id = end;
    }
    db.checkpoint()?;
    Ok(db)
}
