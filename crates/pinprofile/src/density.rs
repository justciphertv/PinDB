// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Byte-level storage accounting of the `idxbench` fixture (Phase 13.6D, stage C).
//!
//! Builds `items` (three secondary indexes) and `plain` (none), each with `PINPROFILE_ROWS` rows
//! (default 100000) exactly as `crates/pinsql/examples/idxbench.rs` loads them, in key format 1
//! and key format 2, checkpoints, then accounts for every byte of the tree file: per-record
//! framing, namespaces, primary-key components, row header, null bitmap, fixed columns, offsets
//! and payload, index tags, integer and text components and primary-key references; and per
//! page headers, interior records, unused space and pages not reachable from the tree. The
//! categories must sum to the file size.
//!
//! Output: `format,category,bytes,bytes_per_row` (rows = both tables' rows).

use std::{collections::HashMap, env, fs, ops::Bound::Unbounded};

use pincore::{
    database::Database,
    relational::{KeyFormat, RelationalDatabase, ValueRef},
    wal_tree::WalTree,
};
use pinsql::Session;

use crate::fixture::{BenchResult, config, files};

const PAGE: u64 = 8192;
/// Page header, node header and slotted-area header.
const PAGE_OVERHEAD: u64 = 32 + 24 + 8;
const NODE_CAPACITY: u64 = 8192 - 32 - 24 - 8;
const SLOT: u64 = 4;
const KEY_LENGTH: u64 = 2;
const NOTE: &str = "indexed-fixture-row-note";
const LOAD_BATCH: u64 = 800;

fn email_of(id: u64) -> String {
    format!("u{id:08}@x.test")
}

#[derive(Default)]
struct Account(Vec<(&'static str, u64)>);

impl Account {
    fn add(&mut self, category: &'static str, bytes: u64) {
        match self.0.iter_mut().find(|(name, _)| *name == category) {
            Some((_, total)) => *total += bytes,
            None => self.0.push((category, bytes)),
        }
    }
    fn total(&self) -> u64 {
        self.0.iter().map(|(_, bytes)| bytes).sum()
    }
}

/// Bytes of one integer key component.
fn int_len(format: KeyFormat, bytes: &[u8]) -> BenchResult<usize> {
    Ok(match format {
        KeyFormat::V1 => 8,
        _ => {
            let tag = *bytes.first().ok_or("short key")?;
            1 + usize::from(if tag >= 0x80 { tag - 0x80 } else { 0x80 - tag })
        }
    })
}

/// (payload bytes, escape and terminator bytes, consumed) of a text component.
fn text_len(bytes: &[u8], terminated: bool) -> BenchResult<(usize, usize, usize)> {
    if !terminated {
        let escapes = bytes.windows(2).filter(|pair| pair == &[0, 0xff]).count();
        return Ok((bytes.len() - escapes, escapes, bytes.len()));
    }
    let mut at = 0;
    let mut escapes = 0;
    loop {
        match bytes.get(at..at + 2) {
            Some([0, 0]) => return Ok((at - escapes, escapes + 2, at + 2)),
            Some([0, 0xff]) => {
                escapes += 1;
                at += 2;
            }
            Some(_) | None if at < bytes.len() => at += 1,
            _ => return Err("unterminated text".into()),
        }
    }
}

fn namespace_len(format: KeyFormat, key: &[u8]) -> BenchResult<usize> {
    Ok(match format {
        KeyFormat::V1 => 9,
        _ => 2 + usize::from(*key.get(1).ok_or("short key")?),
    })
}

fn namespace_id(format: KeyFormat, key: &[u8]) -> BenchResult<u64> {
    let n = namespace_len(format, key)?;
    let body = key
        .get(if format == KeyFormat::V1 { 1 } else { 2 }..n)
        .ok_or("short key")?;
    Ok(body.iter().fold(0, |id, &byte| id << 8 | u64::from(byte)))
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    println!("format,category,bytes,bytes_per_row");
    for format in [KeyFormat::V1, KeyFormat::V2] {
        let account = measure(scratch, rows, format)?;
        let label = if format == KeyFormat::V1 { 1 } else { 2 };
        for (category, bytes) in &account.0 {
            println!(
                "{label},{category},{bytes},{:.2}",
                *bytes as f64 / (2 * rows) as f64
            );
        }
        let total = account.total();
        println!(
            "{label},total,{total},{:.2}",
            total as f64 / (2 * rows) as f64
        );
    }
    Ok(())
}

fn measure(scratch: &std::path::Path, rows: u64, format: KeyFormat) -> BenchResult<Account> {
    let (tree_path, wal_path, start) = files(scratch, &format!("density-{}", format.version()))?;
    let max_pages = usize::try_from(rows / 4 + 4096)?;
    let cfg = config(64);
    let db = RelationalDatabase::create_with_key_format(
        &tree_path, &wal_path, max_pages, start, cfg, format,
    )?;
    let columns = "(id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, \
                   score BIGINT NOT NULL, note TEXT NOT NULL)";
    {
        let mut s = Session::new(&db);
        s.execute(&format!("CREATE TABLE items {columns}"), &[])?;
        s.execute(&format!("CREATE TABLE plain {columns}"), &[])?;
        s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
        s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
        s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    }
    let groups = rows / 16;
    for table in ["items", "plain"] {
        let mut id = 0;
        while id < rows {
            let end = (id + LOAD_BATCH).min(rows);
            let emails: Vec<String> = (id..end).map(email_of).collect();
            let batch: Vec<[ValueRef<'_>; 5]> = (id..end)
                .zip(&emails)
                .map(|(row, email)| {
                    [
                        ValueRef::Int64(row as i64),
                        ValueRef::Text(email),
                        ValueRef::Int64((row % groups) as i64),
                        ValueRef::Int64((row * 7919 % rows) as i64),
                        ValueRef::Text(NOTE),
                    ]
                })
                .collect();
            let mut tx = db.begin_write()?;
            tx.open_table("public", table)?
                .insert_batch(batch.iter().map(|row| row.as_slice()))?;
            tx.commit()?;
            id = end;
        }
    }
    // Namespace ids of the tables and indexes.
    let mut tables = HashMap::new();
    let mut indexes = HashMap::new();
    {
        let read = db.begin_read()?;
        for table in ["items", "plain"] {
            let open = read.open_table("public", table)?;
            tables.insert(open.definition().id().get(), table);
            for index in open.definition().indexes() {
                indexes.insert(index.id().get(), index.name().to_owned());
            }
        }
    }
    db.checkpoint()?;
    db.shutdown()?;

    let file_bytes = fs::metadata(&tree_path)?.len();
    let tree = WalTree::open(&tree_path, &wal_path, max_pages, start)?;
    let stats = tree.validate()?;
    let storage = Database::from_tree(tree, cfg)?;
    let mut account = Account::default();
    {
        let read = storage.begin_read()?;
        let mut cursor = read.scan(Unbounded, Unbounded)?;
        let mut leaf_records = 0u64;
        while let Some((key, value)) = cursor.next_entry()? {
            leaf_records += 1;
            account.add("slot directory", SLOT);
            account.add("key length prefixes", KEY_LENGTH);
            classify(&mut account, format, &tables, &indexes, key, value)?;
        }
        if leaf_records as usize != stats.entries {
            return Err(format!("scanned {leaf_records} of {} entries", stats.entries).into());
        }
    }
    storage.shutdown()?;
    let tree_pages = (stats.leaf_pages + stats.interior_pages) as u64;
    account.add("page headers", tree_pages * PAGE_OVERHEAD);
    account.add(
        "unused leaf space",
        stats.leaf_pages as u64 * NODE_CAPACITY - stats.leaf_bytes as u64,
    );
    account.add("interior records", stats.interior_bytes as u64);
    account.add(
        "unused interior space",
        stats.interior_pages as u64 * NODE_CAPACITY - stats.interior_bytes as u64,
    );
    let file_pages = file_bytes / PAGE;
    account.add(
        "pages outside the tree",
        file_pages.saturating_sub(tree_pages) * PAGE,
    );
    if account.total() != file_bytes {
        return Err(format!("accounted {} of {file_bytes} bytes", account.total()).into());
    }
    fs::remove_dir_all(tree_path.parent().ok_or("scratch")?)?;
    Ok(account)
}

fn classify(
    account: &mut Account,
    format: KeyFormat,
    tables: &HashMap<u64, &str>,
    indexes: &HashMap<u64, String>,
    key: &[u8],
    value: &[u8],
) -> BenchResult<()> {
    let v1 = format == KeyFormat::V1;
    match key.first() {
        Some(0x20) if tables.contains_key(&namespace_id(format, key)?) => {
            let ns = namespace_len(format, key)?;
            account.add("row namespace", ns as u64);
            account.add("row primary key", (key.len() - ns) as u64);
            // Row: format and version, null bitmap (5 columns: 1 byte), fixed-width integers
            // (grp, score; id too unless elided), variable-column offsets, then email and note.
            let elided = value.first() == Some(&2);
            let fixed = if elided { 16 } else { 24 };
            let payload = (16 + NOTE.len()) as u64;
            let framing = (value.len() as u64)
                .checked_sub(3 + fixed + payload)
                .ok_or("short row")?;
            account.add("row header and null bitmap", 3);
            account.add("row fixed-width columns", fixed);
            account.add("row variable-column offsets", framing);
            account.add("row text payload", payload);
        }
        Some(0x21) => {
            let ns = namespace_len(format, key)?;
            let name = indexes
                .get(&namespace_id(format, key)?)
                .ok_or("unknown index")?;
            account.add("index namespace", ns as u64);
            let mut rest = &key[ns..];
            let tags = if v1 { 1 } else { 0 };
            match name.as_str() {
                "by_email" => {
                    account.add("index NULL tags", tags as u64);
                    rest = &rest[tags..];
                    let (payload, framing, used) = text_len(rest, v1)?;
                    account.add("index text components", payload as u64);
                    account.add("index text escapes and terminators", framing as u64);
                    rest = &rest[used..];
                }
                "by_grp_score" | "by_score" => {
                    let parts = if name == "by_grp_score" { 2 } else { 1 };
                    for _ in 0..parts {
                        account.add("index NULL tags", tags as u64);
                        rest = &rest[tags..];
                        let n = int_len(format, rest)?;
                        account.add("index integer components", n as u64);
                        rest = &rest[n..];
                    }
                }
                other => return Err(format!("unexpected index {other}").into()),
            }
            account.add(
                "index primary-key references",
                (rest.len() + value.len()) as u64,
            );
        }
        _ => account.add("catalog records", (key.len() + value.len()) as u64),
    }
    Ok(())
}
