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
//!
//! Stage C2 refinement: the tree file is also walked page by page (raw images, CRC-checked by the
//! tree validation that precedes it) so that page headers, the three header layers, the slot
//! directory, free space versus zeroed fragments, interior separators and child references,
//! free pages and pages outside the tree are separate categories. `pinprofile compactproto`
//! reuses [`build`] and [`for_each_image`].

use std::{collections::HashMap, env, fs, path::PathBuf};

use pincore::{
    relational::{KeyFormat, RelationalDatabase, ValueRef},
    slotted::SlottedPage,
    wal_file::WalStart,
    wal_tree::WalTree,
};
use pinsql::Session;

use crate::fixture::{BenchResult, config, files};

pub const PAGE: usize = 8192;
/// Page header (magic, version, kind, id, generation, payload length, CRC32C).
pub const PAGE_HEADER: usize = 32;
/// B+ tree node header (kind, level, root count, link identifier and generation).
pub const NODE_HEADER: usize = 24;
/// Slotted-area header (slot count, heap start, reserved).
pub const AREA_HEADER: usize = 8;
/// Bytes of one slot directory entry in the current format.
const SLOT: u64 = 4;
const KEY_LENGTH: u64 = 2;
/// Child reference in an interior record: page identifier and allocation generation.
const CHILD: u64 = 16;
const NOTE: &str = "indexed-fixture-row-note";
const LOAD_BATCH: u64 = 800;

pub fn email_of(id: u64) -> String {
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

/// A checkpointed fixture: files, object ids and the file size. The caller removes the
/// scratch directory (`tree_path.parent()`).
pub struct Built {
    pub tree_path: PathBuf,
    pub wal_path: PathBuf,
    pub start: WalStart,
    pub max_pages: usize,
    pub tables: HashMap<u64, &'static str>,
    pub indexes: HashMap<u64, String>,
    pub file_bytes: u64,
}

/// Bytes of one integer key component.
fn int_len(format: KeyFormat, bytes: &[u8]) -> BenchResult<usize> {
    Ok(match format {
        KeyFormat::V1 => 8,
        _ => {
            let tag = *bytes.first().ok_or("short key")?;
            1 + usize::from(tag.abs_diff(0x80))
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

/// Length of the namespace: tag byte plus the object id (format 1: 8 bytes; format 2: length
/// byte and minimal big-endian bytes).
pub fn namespace_len(format: KeyFormat, key: &[u8]) -> BenchResult<usize> {
    Ok(match format {
        KeyFormat::V1 => 9,
        _ => 2 + usize::from(*key.get(1).ok_or("short key")?),
    })
}

pub fn namespace_id(format: KeyFormat, key: &[u8]) -> BenchResult<u64> {
    let n = namespace_len(format, key)?;
    let body = key
        .get(if format == KeyFormat::V1 { 1 } else { 2 }..n)
        .ok_or("short key")?;
    Ok(body.iter().fold(0, |id, &byte| id << 8 | u64::from(byte)))
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let formats: Vec<KeyFormat> = match env::var("PINPROFILE_FORMATS").as_deref() {
        Ok("2") => vec![KeyFormat::V2],
        _ => vec![KeyFormat::V1, KeyFormat::V2],
    };
    println!("format,category,bytes,bytes_per_row");
    for format in formats {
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

/// Builds and checkpoints the `idxbench` fixture exactly as `idxbench` loads it.
pub fn build(scratch: &std::path::Path, rows: u64, format: KeyFormat) -> BenchResult<Built> {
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
    Ok(Built {
        tree_path,
        wal_path,
        start,
        max_pages,
        tables,
        indexes,
        file_bytes,
    })
}

/// Calls `f` with every 8 KiB image of the tree file, in file order.
pub fn for_each_image(
    path: &std::path::Path,
    mut f: impl FnMut(usize, &[u8]) -> BenchResult<()>,
) -> BenchResult<()> {
    let bytes = fs::read(path)?;
    if bytes.len() % PAGE != 0 {
        return Err("tree file is not a whole number of pages".into());
    }
    for (index, image) in bytes.as_chunks::<PAGE>().0.iter().enumerate() {
        f(index, image)?;
    }
    Ok(())
}

/// Kind of one page image: `Free`, `Leaf`, `Interior` or `Other` (a live page that is not a
/// tree node, for example a metadata page).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageKind {
    Free,
    Leaf,
    Interior,
    Other,
}

/// The slotted area of a tree node and its page kind. The area is `None` for non-node pages.
pub fn node_area(image: &[u8]) -> (PageKind, Option<&[u8]>) {
    if &image[..4] != b"PINP" {
        return (PageKind::Other, None);
    }
    if image[6] == 2 {
        return (PageKind::Free, None);
    }
    let length = u32::from_le_bytes([image[24], image[25], image[26], image[27]]) as usize;
    let Some(payload) = image.get(PAGE_HEADER..PAGE_HEADER + length) else {
        return (PageKind::Other, None);
    };
    match payload.first() {
        Some(1) if length > NODE_HEADER => (PageKind::Leaf, Some(&payload[NODE_HEADER..])),
        Some(2) if length > NODE_HEADER => (PageKind::Interior, Some(&payload[NODE_HEADER..])),
        _ => (PageKind::Other, None),
    }
}

fn measure(scratch: &std::path::Path, rows: u64, format: KeyFormat) -> BenchResult<Account> {
    let built = build(scratch, rows, format)?;
    let tree = WalTree::open(
        &built.tree_path,
        &built.wal_path,
        built.max_pages,
        built.start,
    )?;
    let stats = tree.validate()?;
    drop(tree);
    let mut account = Account::default();
    let mut counts = [0u64; 4];
    let mut leaf_records = 0u64;
    for_each_image(&built.tree_path, |_, image| {
        let (kind, area) = node_area(image);
        counts[kind as usize] += 1;
        match (kind, area) {
            (PageKind::Free, _) => account.add("free pages", PAGE as u64),
            (PageKind::Other, _) => account.add("pages outside the tree (not nodes)", PAGE as u64),
            (PageKind::Leaf, Some(area)) => {
                account.add("page header (32 B, CRC32C)", PAGE_HEADER as u64);
                account.add("node header (24 B)", NODE_HEADER as u64);
                account.add("slotted-area header (8 B)", AREA_HEADER as u64);
                let page = SlottedPage::decode(area)?;
                let heap_start = usize::from(u16::from_le_bytes([area[2], area[3]]));
                let mut live = 0u64;
                for record in page.iter() {
                    live += record.len() as u64;
                    leaf_records += 1;
                    account.add("slot directory", SLOT);
                    account.add("record framing: key length prefix", KEY_LENGTH);
                    let key_len = usize::from(u16::from_le_bytes([record[0], record[1]]));
                    let key = record.get(2..2 + key_len).ok_or("short record")?;
                    let value = &record[2 + key_len..];
                    classify(&mut account, format, &built, key, value)?;
                }
                let directory_end = (AREA_HEADER + page.len() * SLOT as usize) as u64;
                account.add(
                    "leaf free space (contiguous)",
                    heap_start as u64 - directory_end,
                );
                account.add(
                    "leaf free space (zeroed fragments)",
                    (area.len() - heap_start) as u64 - live,
                );
            }
            (PageKind::Interior, Some(area)) => {
                account.add("page header (32 B, CRC32C)", PAGE_HEADER as u64);
                account.add("node header (24 B)", NODE_HEADER as u64);
                account.add("slotted-area header (8 B)", AREA_HEADER as u64);
                let page = SlottedPage::decode(area)?;
                let mut live = 0u64;
                for record in page.iter() {
                    live += record.len() as u64;
                    let key_len = u64::from(u16::from_le_bytes([record[0], record[1]]));
                    account.add("interior: slot directory", SLOT);
                    account.add("interior: key length prefix", KEY_LENGTH);
                    account.add("interior: separator keys", key_len);
                    account.add("interior: child references (id + generation)", CHILD);
                }
                let directory_end = (AREA_HEADER + page.len() * SLOT as usize) as u64;
                account.add(
                    "interior free space",
                    (area.len() as u64 - directory_end) - live,
                );
            }
            _ => return Err("node page without an area".into()),
        }
        Ok(())
    })?;
    if leaf_records as usize != stats.entries
        || counts[PageKind::Leaf as usize] as usize != stats.leaf_pages
        || counts[PageKind::Interior as usize] as usize != stats.interior_pages
    {
        return Err(format!(
            "raw walk: {leaf_records} records, {} leaves, {} interiors; tree reports {} / {} / {}",
            counts[PageKind::Leaf as usize],
            counts[PageKind::Interior as usize],
            stats.entries,
            stats.leaf_pages,
            stats.interior_pages
        )
        .into());
    }
    if account.total() != built.file_bytes {
        return Err(format!(
            "accounted {} of {} bytes",
            account.total(),
            built.file_bytes
        )
        .into());
    }
    fs::remove_dir_all(built.tree_path.parent().ok_or("scratch")?)?;
    Ok(account)
}

fn classify(
    account: &mut Account,
    format: KeyFormat,
    built: &Built,
    key: &[u8],
    value: &[u8],
) -> BenchResult<()> {
    let v1 = format == KeyFormat::V1;
    let known = |key: &[u8]| -> BenchResult<bool> {
        Ok(match key.first() {
            Some(0x20) => built.tables.contains_key(&namespace_id(format, key)?),
            Some(0x21) => built.indexes.contains_key(&namespace_id(format, key)?),
            _ => false,
        })
    };
    if !known(key)? {
        account.add(
            "catalog records (framing excluded)",
            (key.len() + value.len()) as u64,
        );
        return Ok(());
    }
    // Namespace = tag byte + object id. Format 2: tag, length byte, id bytes.
    let namespace = namespace_len(format, key)?;
    let row = key[0] == 0x20;
    account.add(
        if row {
            "row key: tag byte"
        } else {
            "index key: tag byte"
        },
        1,
    );
    account.add(
        if row {
            "row key: object id (repeated per record)"
        } else {
            "index key: object id (repeated per record)"
        },
        (namespace - 1) as u64,
    );
    if row {
        account.add("row key: primary key", (key.len() - namespace) as u64);
        // Row: format and version, null bitmap (5 columns: 1 byte), fixed-width integers
        // (grp, score; id too unless elided), variable-column offsets, then email and note.
        let elided = value.first() == Some(&2);
        let fixed = if elided { 16 } else { 24 };
        let payload = (16 + NOTE.len()) as u64;
        let framing = (value.len() as u64)
            .checked_sub(3 + fixed + payload)
            .ok_or("short row")?;
        account.add("row value: format and schema-version bytes", 2);
        account.add("row value: NULL bitmap", 1);
        account.add("row value: fixed-width integers (8 B each)", fixed);
        account.add("row value: variable-column end offsets", framing);
        account.add("row value: text payload", payload);
        return Ok(());
    }
    let name = built
        .indexes
        .get(&namespace_id(format, key)?)
        .ok_or("unknown index")?;
    let mut rest = &key[namespace..];
    let tags = if v1 { 1 } else { 0 };
    match name.as_str() {
        "by_email" => {
            account.add("index key: NULL tags", tags as u64);
            rest = &rest[tags..];
            let (payload, framing, used) = text_len(rest, v1)?;
            account.add("index key: text component", payload as u64);
            account.add("index key: text escapes and terminators", framing as u64);
            rest = &rest[used..];
        }
        "by_grp_score" | "by_score" => {
            let parts = if name == "by_grp_score" { 2 } else { 1 };
            for _ in 0..parts {
                account.add("index key: NULL tags", tags as u64);
                rest = &rest[tags..];
                let n = int_len(format, rest)?;
                account.add("index key: integer components", n as u64);
                rest = &rest[n..];
            }
        }
        other => return Err(format!("unexpected index {other}").into()),
    }
    account.add(
        "index entry: primary-key reference (duplicates the row key)",
        (rest.len() + value.len()) as u64,
    );
    Ok(())
}
