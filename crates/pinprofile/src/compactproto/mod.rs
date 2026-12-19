// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `pinprofile compactproto`: isolated prototype of compact persistent storage (Stage C2).
//!
//! Builds the `idxbench` fixture in key format 2 with the real engine, checkpoints it, and reads
//! the tree file page by page. The actual leaf records (row, index and catalog entries) are then
//! re-encoded under combinations of:
//!
//! - **Row Format 3** (`row3.rs`): schema-aware rows (no stored primary key, no null bitmap
//!   bits for NOT NULL columns, varint integers, one header byte), optionally with a field-offset
//!   table for direct projected-column decode;
//! - **Record Framing 2** (`leaf.rs`): self-delimiting records with a one-byte length header and
//!   2-byte directory entries, optionally with schema-derived value lengths;
//! - **leaf prefix compression** (`leaf.rs`): groups of up to N records with a restart (full
//!   key) at each group head and a 2-byte directory entry per group.
//!
//! Nothing here touches the engine's encoders. Every encoding is verified by decoding it back
//! and comparing byte for byte against the original records, and every packed page is a real
//! 8 KiB image with the engine's CRC32C. File sizes are estimates: leaves are packed at the
//! fill that reproduces the **measured** leaf page count of the current format per namespace
//! (so the model hits the real 24,510,464-byte file for the current encoding), and the same
//! per-namespace fill is applied to each candidate; 90% and 100% fills bracket it.
//!
//! Output: CSV `section,name,metric,value` on stdout. Timings are CPU-only micro-benchmarks
//! (no I/O); the fixture build itself touches the scratch drive (HDD in the recorded run).

mod bench;
pub mod leaf;
pub mod row3;

use std::{collections::HashMap, env, fs};

use pincore::{
    relational::{KeyFormat, RelationalDatabase, RowLayout, ValueRef},
    slotted::SlottedPage,
    wal_tree::WalTree,
};

use self::{
    leaf::{Framing, Oracle, capacity},
    row3::{Col, Res, Schema, fail},
};
use crate::{
    density::{self, PageKind, build, for_each_image, namespace_id, node_area},
    fixture::{BenchResult, config},
};

pub const SQLITE_BYTES: f64 = 17_055_744.0;
pub const ACTUAL_BYTES: u64 = 24_510_464;
pub const PAGE: usize = 8192;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Ns {
    Catalog,
    ItemsRow,
    PlainRow,
    ByEmail,
    ByGrpScore,
    ByScore,
}

impl Ns {
    pub fn name(self) -> &'static str {
        match self {
            Ns::Catalog => "catalog",
            Ns::ItemsRow => "items rows",
            Ns::PlainRow => "plain rows",
            Ns::ByEmail => "by_email",
            Ns::ByGrpScore => "by_grp_score",
            Ns::ByScore => "by_score",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rec {
    pub ns: Ns,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowKind {
    /// Row format 2 as written today.
    R2,
    /// Row format 3 without the offset table.
    R3,
    /// Row format 3 with the offset table (bodies up to 255 bytes).
    R3o,
}

#[derive(Clone, Copy, Debug)]
pub struct Variant {
    pub name: &'static str,
    pub row: RowKind,
    pub framing: Framing,
}

const P8: Framing = Framing::Prefix {
    derived: false,
    group: 8,
};
const P16: Framing = Framing::Prefix {
    derived: false,
    group: 16,
};
const P32: Framing = Framing::Prefix {
    derived: false,
    group: 32,
};
const P16D: Framing = Framing::Prefix {
    derived: true,
    group: 16,
};
const F2: Framing = Framing::F2 { derived: false };
const F2D: Framing = Framing::F2 { derived: true };

pub const VARIANTS: [Variant; 13] = [
    Variant {
        name: "current",
        row: RowKind::R2,
        framing: Framing::Current,
    },
    Variant {
        name: "R3",
        row: RowKind::R3,
        framing: Framing::Current,
    },
    Variant {
        name: "R3o",
        row: RowKind::R3o,
        framing: Framing::Current,
    },
    Variant {
        name: "F2+S2",
        row: RowKind::R2,
        framing: F2,
    },
    Variant {
        name: "F2d+S2",
        row: RowKind::R2,
        framing: F2D,
    },
    Variant {
        name: "P16",
        row: RowKind::R2,
        framing: P16,
    },
    Variant {
        name: "R3+F2",
        row: RowKind::R3,
        framing: F2,
    },
    Variant {
        name: "R3+F2d",
        row: RowKind::R3,
        framing: F2D,
    },
    Variant {
        name: "R3+P8",
        row: RowKind::R3,
        framing: P8,
    },
    Variant {
        name: "R3+P16",
        row: RowKind::R3,
        framing: P16,
    },
    Variant {
        name: "R3+P32",
        row: RowKind::R3,
        framing: P32,
    },
    Variant {
        name: "R3+P16d",
        row: RowKind::R3,
        framing: P16D,
    },
    Variant {
        name: "R3o+P16",
        row: RowKind::R3o,
        framing: P16,
    },
];

/// Schema-derived value lengths for the fixture's namespaces.
pub struct Registry {
    tables: HashMap<u64, ()>,
    email_index: u64,
    empty_indexes: HashMap<u64, ()>,
    row: RowKind,
    schema: Schema,
}

fn svar_len(rest: &[u8]) -> Res<usize> {
    let tag = *rest.first().ok_or("short pk reference")?;
    Ok(1 + usize::from(tag.abs_diff(0x80)))
}

impl Oracle for Registry {
    fn value_len(&self, key: &[u8], rest: &[u8]) -> Option<Res<usize>> {
        let id = namespace_id(KeyFormat::V2, key).ok()?;
        match key.first()? {
            0x20 if self.tables.contains_key(&id) => Some(match self.row {
                // Row format 2 of the fixture: 3 header bytes, 20 fixed bytes whose last two
                // are the end offset of the final variable column, then the payload.
                RowKind::R2 => rest
                    .get(21..23)
                    .map(|b| 23 + usize::from(u16::from_le_bytes([b[0], b[1]])))
                    .ok_or_else(|| "short row".to_owned()),
                _ => self.schema.row_len(rest),
            }),
            0x21 if id == self.email_index => Some(svar_len(rest)),
            0x21 if self.empty_indexes.contains_key(&id) => Some(Ok(0)),
            _ => None,
        }
    }
}

/// The fixture's rows and entries as actual leaves, in key order.
pub struct Fixture {
    pub leaves: Vec<Vec<Rec>>,
    pub layout: RowLayout,
    pub tables: HashMap<u64, &'static str>,
    pub email_index: u64,
    pub empty_indexes: Vec<u64>,
    pub interior_pages: usize,
    pub nonroot_interior_fill: f64,
    pub file_pages_outside: usize,
}

fn schema_of(layout: &RowLayout, offsets: bool) -> Res<Schema> {
    let definition = layout.definition();
    let cols = definition
        .columns()
        .iter()
        .enumerate()
        .map(|(i, c)| Col {
            kind: c.data_type(),
            nullable: c.is_nullable(),
            key: definition.primary_key().contains(&i),
        })
        .collect();
    Schema::new(cols, 1, offsets)
}

fn classify(built: &density::Built, names: &HashMap<u64, String>, key: &[u8]) -> BenchResult<Ns> {
    let id = namespace_id(KeyFormat::V2, key).unwrap_or(u64::MAX);
    Ok(match key.first() {
        Some(0x20) if built.tables.contains_key(&id) => match built.tables[&id] {
            "items" => Ns::ItemsRow,
            _ => Ns::PlainRow,
        },
        Some(0x21) if built.indexes.contains_key(&id) => match names[&id].as_str() {
            "by_email" => Ns::ByEmail,
            "by_grp_score" => Ns::ByGrpScore,
            _ => Ns::ByScore,
        },
        _ => Ns::Catalog,
    })
}

fn load(scratch: &std::path::Path, rows: u64) -> BenchResult<Fixture> {
    let built = build(scratch, rows, KeyFormat::V2)?;
    let tree = WalTree::open(
        &built.tree_path,
        &built.wal_path,
        built.max_pages,
        built.start,
    )?;
    let stats = tree.validate()?;
    drop(tree);
    let names: HashMap<u64, String> = built.indexes.clone();
    let mut leaves: Vec<Vec<Rec>> = Vec::new();
    let mut outside = 0;
    for_each_image(&built.tree_path, |_, image| {
        match node_area(image) {
            (PageKind::Leaf, Some(area)) => {
                let page = SlottedPage::decode(area)?;
                let mut recs = Vec::with_capacity(page.len());
                for record in page.iter() {
                    let klen = usize::from(u16::from_le_bytes([record[0], record[1]]));
                    let key = record[2..2 + klen].to_vec();
                    let value = record[2 + klen..].to_vec();
                    recs.push(Rec {
                        ns: classify(&built, &names, &key)?,
                        key,
                        value,
                    });
                }
                leaves.push(recs);
            }
            (PageKind::Interior, _) => {}
            _ => outside += 1,
        }
        Ok(())
    })?;
    leaves.sort_by(|a, b| a[0].key.cmp(&b[0].key));
    if leaves.len() != stats.leaf_pages {
        return Err("leaf count mismatch".into());
    }
    let records: Vec<&Rec> = leaves.iter().flatten().collect();
    if records.windows(2).any(|w| w[0].key >= w[1].key) {
        return Err("leaf records are not strictly ascending".into());
    }
    // Reopen the database to take the real row layout.
    let db = RelationalDatabase::open(
        &built.tree_path,
        &built.wal_path,
        built.max_pages,
        built.start,
        config(64),
    )?;
    let layout = db
        .begin_read()?
        .open_table("public", "items")?
        .definition()
        .layout()
        .clone();
    let email_index = *names
        .iter()
        .find(|(_, n)| n.as_str() == "by_email")
        .ok_or("by_email")?
        .0;
    let empty_indexes = names
        .iter()
        .filter(|(_, n)| n.as_str() != "by_email")
        .map(|(&id, _)| id)
        .collect();
    let tables = built.tables.clone();
    db.shutdown()?;
    fs::remove_dir_all(built.tree_path.parent().ok_or("scratch")?)?;
    Ok(Fixture {
        leaves,
        layout,
        tables,
        email_index,
        empty_indexes,
        interior_pages: stats.interior_pages,
        nonroot_interior_fill: stats.nonroot_interior_fill().unwrap_or(0.8),
        file_pages_outside: outside,
    })
}

// ---- row transcoding -------------------------------------------------------------------

fn pk_of(key: &[u8]) -> Res<i64> {
    let mut at = 1;
    let n = usize::from(*key.get(1).ok_or("short key")?);
    at += 1 + n;
    let tag = *key.get(at).ok_or("short key")?;
    let width = usize::from(tag.abs_diff(0x80));
    let body = key.get(at + 1..at + 1 + width).ok_or("short key")?;
    let mut value: u64 = body.iter().fold(0, |v, &b| v << 8 | u64::from(b));
    if tag < 0x80 {
        value |= u64::MAX << (8 * width);
    }
    Ok(value as i64)
}

fn row_values<'a>(layout: &'a RowLayout, key: &'a [u8], value: &'a [u8]) -> Res<Vec<ValueRef<'a>>> {
    let row = layout.decode(key, value).map_err(|e| format!("{e:?}"))?;
    (0..layout.definition().columns().len())
        .map(|i| row.get(i).map_err(|e| format!("{e:?}")))
        .collect()
}

/// R2 -> R3 for one record; also verifies R3 -> values -> R2 reproduces the original bytes.
fn transcode_row(layout: &RowLayout, schema: &Schema, key: &[u8], value: &[u8]) -> Res<Vec<u8>> {
    let values = row_values(layout, key, value)?;
    let mut encoded = Vec::new();
    schema.encode(&values, &mut encoded)?;
    let mut decoded = Vec::new();
    let used = schema.decode(&encoded, &mut decoded)?;
    if used != encoded.len() {
        return fail("row length mismatch");
    }
    for (i, col) in schema.cols.iter().enumerate() {
        if col.key {
            decoded[i] = match values[i] {
                ValueRef::Int64(_) => ValueRef::Int64(pk_of(key)?),
                other => other,
            };
        }
        if decoded[i] != values[i] {
            return Err(format!("column {i} differs after the R3 round trip"));
        }
    }
    let back = layout.encode(&decoded).map_err(|e| format!("{e:?}"))?;
    if back != value {
        return fail("R3 round trip does not reproduce the row-format-2 bytes");
    }
    Ok(encoded)
}

pub struct Dataset {
    pub recs: Vec<Rec>,
    /// Leaf boundaries of the actual tree (indexes into `recs`).
    pub leaf_starts: Vec<usize>,
    pub registry: Registry,
}

fn dataset(fixture: &Fixture, row: RowKind) -> Res<Dataset> {
    let schema = schema_of(&fixture.layout, row == RowKind::R3o)?;
    let mut recs = Vec::new();
    let mut leaf_starts = Vec::new();
    for leaf in &fixture.leaves {
        leaf_starts.push(recs.len());
        for rec in leaf {
            let value = match (row, rec.ns) {
                (RowKind::R2, _)
                | (_, Ns::Catalog | Ns::ByEmail | Ns::ByGrpScore | Ns::ByScore) => {
                    rec.value.clone()
                }
                _ => transcode_row(&fixture.layout, &schema, &rec.key, &rec.value)?,
            };
            recs.push(Rec {
                ns: rec.ns,
                key: rec.key.clone(),
                value,
            });
        }
    }
    Ok(Dataset {
        recs,
        leaf_starts,
        registry: Registry {
            tables: fixture.tables.keys().map(|&id| (id, ())).collect(),
            email_index: fixture.email_index,
            empty_indexes: fixture.empty_indexes.iter().map(|&id| (id, ())).collect(),
            row,
            schema,
        },
    })
}

// ---- packing model ---------------------------------------------------------------------

/// Greedy page ranges `[start, end)` over `recs` with at most `limit` directory+record bytes.
pub fn pack(
    framing: Framing,
    oracle: &dyn Oracle,
    recs: &[Rec],
    limit: usize,
) -> Vec<(usize, usize)> {
    let group_limit = match framing {
        Framing::Prefix { group, .. } => usize::from(group),
        _ => usize::MAX,
    };
    let mut pages = Vec::new();
    let (mut start, mut used, mut in_group) = (0usize, 0usize, 0usize);
    for (i, rec) in recs.iter().enumerate() {
        let previous = |i: usize, fresh: bool| -> Option<&[u8]> {
            if fresh || i == 0 {
                None
            } else {
                Some(recs[i - 1].key.as_slice())
            }
        };
        let mut fresh = in_group == 0 || in_group == group_limit;
        let mut cost = leaf::record_cost(
            framing,
            Some(oracle),
            previous(i, fresh),
            &rec.key,
            &rec.value,
        );
        if i > start && used + cost > limit {
            pages.push((start, i));
            start = i;
            used = 0;
            in_group = 0;
            fresh = true;
            cost = leaf::record_cost(framing, Some(oracle), None, &rec.key, &rec.value);
        }
        used += cost;
        in_group = if fresh { 1 } else { in_group + 1 };
    }
    if start < recs.len() {
        pages.push((start, recs.len()));
    }
    pages
}

/// Interior pages needed above `leaf_firsts` (first key of every leaf page, in order).
fn interior_pages(framing: Framing, firsts: &[&[u8]], limit: usize) -> usize {
    let cost = |key: &[u8]| match framing {
        Framing::Current => 2 + key.len() + 16 + 4,
        _ => row3::uvar_len((key.len() as u64) << 1) + key.len() + 16 + 2,
    };
    let mut level: Vec<&[u8]> = firsts.to_vec();
    let mut pages = 0;
    while level.len() > 1 {
        let mut next = Vec::new();
        let mut i = 0;
        while i < level.len() {
            next.push(level[i]);
            let mut used = 0;
            i += 1;
            while i < level.len() && used + cost(level[i]) <= limit {
                used += cost(level[i]);
                i += 1;
            }
        }
        pages += next.len();
        level = next;
    }
    pages
}

pub struct Group {
    pub ns: Ns,
    pub range: (usize, usize),
    pub actual_leaves: usize,
}

pub fn groups(data: &Dataset) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for (i, rec) in data.recs.iter().enumerate() {
        match groups.last_mut() {
            Some(g) if g.ns == rec.ns => g.range.1 = i + 1,
            _ => groups.push(Group {
                ns: rec.ns,
                range: (i, i + 1),
                actual_leaves: 0,
            }),
        }
    }
    for &start in &data.leaf_starts {
        if let Some(g) = groups
            .iter_mut()
            .find(|g| g.range.0 <= start && start < g.range.1)
        {
            g.actual_leaves += 1;
        }
    }
    groups
}

/// Smallest limit whose current-format packing needs no more pages than the actual tree used.
fn calibrate(oracle: &dyn Oracle, recs: &[Rec], actual_leaves: usize) -> usize {
    let cap = capacity(PAGE);
    let (mut low, mut high) = (cap / 2, cap);
    while low < high {
        let mid = (low + high) / 2;
        if pack(Framing::Current, oracle, recs, mid).len() <= actual_leaves {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    low
}

#[derive(Clone, Copy)]
enum Fill {
    Calibrated,
    Percent90,
    Full,
}

struct Estimate {
    leaf_pages: usize,
    interior_pages: usize,
    record_bytes: usize,
}

impl Estimate {
    fn file_bytes(&self, outside: usize) -> u64 {
        ((self.leaf_pages + self.interior_pages + outside) * PAGE) as u64
    }
}

fn estimate(
    fixture: &Fixture,
    data: &Dataset,
    groups: &[Group],
    limits: &[usize],
    variant: Variant,
    fill: Fill,
) -> Estimate {
    let cap = capacity(PAGE);
    let mut firsts: Vec<&[u8]> = Vec::new();
    let mut leaf_pages = 0;
    for (g, &calibrated) in groups.iter().zip(limits) {
        let limit = match fill {
            Fill::Calibrated => calibrated,
            Fill::Percent90 => cap * 9 / 10,
            Fill::Full => cap,
        };
        let recs = &data.recs[g.range.0..g.range.1];
        let pages = pack(variant.framing, &data.registry, recs, limit);
        leaf_pages += pages.len();
        firsts.extend(pages.iter().map(|&(s, _)| recs[s].key.as_slice()));
    }
    let interior_limit = match fill {
        Fill::Calibrated => (fixture.nonroot_interior_fill * cap as f64) as usize,
        Fill::Percent90 => cap * 9 / 10,
        Fill::Full => cap,
    };
    let interior = interior_pages(variant.framing, &firsts, interior_limit);
    let record_bytes = total_record_bytes(variant.framing, &data.registry, &data.recs, groups);
    Estimate {
        leaf_pages,
        interior_pages: interior,
        record_bytes,
    }
}

/// Directory and record bytes of every record when packed one group at a time without page
/// limits: the fill-independent size of the encoding.
fn total_record_bytes(
    framing: Framing,
    oracle: &dyn Oracle,
    recs: &[Rec],
    groups: &[Group],
) -> usize {
    let pages: usize = groups
        .iter()
        .map(|g| {
            pack(framing, oracle, &recs[g.range.0..g.range.1], usize::MAX / 2)
                .iter()
                .map(|&(s, e)| {
                    let slice = &recs[g.range.0 + s..g.range.0 + e];
                    slice_cost(framing, oracle, slice)
                })
                .sum::<usize>()
        })
        .sum();
    pages
}

fn slice_cost(framing: Framing, oracle: &dyn Oracle, recs: &[Rec]) -> usize {
    let group_limit = match framing {
        Framing::Prefix { group, .. } => usize::from(group),
        _ => usize::MAX,
    };
    let mut total = 0;
    let mut in_group = 0;
    for (i, rec) in recs.iter().enumerate() {
        let fresh = in_group == 0 || in_group == group_limit;
        let previous = if fresh || i == 0 {
            None
        } else {
            Some(recs[i - 1].key.as_slice())
        };
        total += leaf::record_cost(framing, Some(oracle), previous, &rec.key, &rec.value);
        in_group = if fresh { 1 } else { in_group + 1 };
    }
    total
}

// ---- verification ----------------------------------------------------------------------

#[derive(Default)]
struct Verified {
    pages: usize,
    records: usize,
    max_offset: usize,
}

/// Encodes `recs` into a page image and checks the codec: CRC, strict decode equal to the input,
/// re-encode byte-identical, cost model equal to encoded size, and for the current layout the
/// engine's own `SlottedPage::decode` accepts the area and returns the same records.
fn verify_page(
    variant: Variant,
    oracle: &dyn Oracle,
    recs: &[Rec],
    page_no: u64,
    out: &mut Verified,
) -> Res<()> {
    let refs: Vec<(&[u8], &[u8])> = recs
        .iter()
        .map(|r| (r.key.as_slice(), r.value.as_slice()))
        .collect();
    let area = leaf::encode_area(variant.framing, Some(oracle), PAGE, &refs)?;
    let image = leaf::image(PAGE, page_no, &area);
    let area_back = leaf::area_of(&image)?;
    let decoded = leaf::decode_area(area_back, Some(oracle))?;
    if decoded.len() != recs.len()
        || decoded
            .iter()
            .zip(recs)
            .any(|(d, r)| d.0 != r.key || d.1 != r.value)
    {
        return fail("decoded records differ from the originals");
    }
    let refs2: Vec<(&[u8], &[u8])> = decoded
        .iter()
        .map(|(k, v)| (k.as_slice(), v.as_slice()))
        .collect();
    let again = leaf::encode_area(variant.framing, Some(oracle), PAGE, &refs2)?;
    if again != area || leaf::image(PAGE, page_no, &again) != image {
        return fail("re-encoding is not byte-identical");
    }
    let tracked = slice_cost(variant.framing, oracle, recs);
    let heap = area.len() - usize::from(u16::from_le_bytes([area[2], area[3]]));
    let dir = usize::from(u16::from_le_bytes([area[0], area[1]])) * variant.framing.slot_bytes();
    if tracked != heap + dir {
        return Err(format!("cost model {tracked} != encoded {}", heap + dir));
    }
    if variant.framing == Framing::Current {
        // The engine accepts the area (it ignores nothing: layout byte 0 is today's format).
        let page = SlottedPage::decode(area_back).map_err(|e| format!("{e:?}"))?;
        for (record, rec) in page.iter().zip(recs) {
            let klen = usize::from(u16::from_le_bytes([record[0], record[1]]));
            if record[2..2 + klen] != rec.key[..] || record[2 + klen..] != rec.value[..] {
                return fail("engine decode differs");
            }
        }
    }
    // Largest offset any directory entry holds.
    let count = usize::from(u16::from_le_bytes([area[0], area[1]]));
    let slot = variant.framing.slot_bytes();
    for i in 0..count {
        let at = leaf::AREA_HEADER + i * slot;
        out.max_offset = out
            .max_offset
            .max(usize::from(u16::from_le_bytes([area[at], area[at + 1]])));
    }
    out.pages += 1;
    out.records += recs.len();
    Ok(())
}

/// Splits every byte of the modelled file for `variant` (calibrated fill) into categories.
/// The categories sum to the modelled file size.
fn account(
    fixture: &Fixture,
    data: &Dataset,
    groups: &[Group],
    limits: &[usize],
    variant: Variant,
) -> Res<()> {
    let cap = capacity(PAGE);
    let mut acc: Vec<(String, u64)> = Vec::new();
    let mut add = |name: &str, bytes: usize| match acc.iter_mut().find(|(n, _)| n == name) {
        Some((_, total)) => *total += bytes as u64,
        None => acc.push((name.to_owned(), bytes as u64)),
    };
    let framing = variant.framing;
    let oracle = &data.registry;
    let group_limit = match framing {
        Framing::Prefix { group, .. } => usize::from(group),
        _ => usize::MAX,
    };
    let mut leaf_pages = 0;
    let mut used_total = 0;
    let mut packable = 0usize;
    let mut firsts: Vec<&[u8]> = Vec::new();
    for (g, &limit) in groups.iter().zip(limits) {
        let recs = &data.recs[g.range.0..g.range.1];
        for (s, e) in pack(framing, oracle, recs, limit) {
            leaf_pages += 1;
            firsts.push(recs[s].key.as_slice());
            let mut in_group = 0;
            let mut page_used = 0;
            for i in s..e {
                let rec = &recs[i];
                let fresh = in_group == 0 || in_group == group_limit;
                let previous = if fresh || i == s {
                    None
                } else {
                    Some(recs[i - 1].key.as_slice())
                };
                let cost = leaf::record_cost(framing, Some(oracle), previous, &rec.key, &rec.value);
                let has = usize::from(!rec.value.is_empty());
                let vlen = if leaf::stores_length(framing, Some(oracle), &rec.key, &rec.value) {
                    row3::uvar_len(rec.value.len() as u64)
                } else {
                    0
                };
                let (dir, lengths, key_bytes) = match framing {
                    Framing::Current => (4, 2, rec.key.len()),
                    Framing::F2 { .. } => (
                        2,
                        row3::uvar_len(((rec.key.len() << 1) | has) as u64) + vlen,
                        rec.key.len(),
                    ),
                    Framing::Prefix { .. } => {
                        let shared = previous.map_or(0, |p| {
                            p.iter().zip(&rec.key).take_while(|(a, b)| a == b).count()
                        });
                        let suffix = rec.key.len() - shared;
                        // Estimate only: one header byte would hold shared < 15, suffix < 7 and
                        // the has-value bit.
                        packable += usize::from(shared < 15 && suffix < 7);
                        (
                            if fresh { 3 } else { 0 },
                            row3::uvar_len(shared as u64)
                                + row3::uvar_len(((suffix << 1) | has) as u64)
                                + vlen,
                            suffix,
                        )
                    }
                };
                let key_name = format!(
                    "{} key bytes: {}",
                    rec.ns.name(),
                    if fresh && matches!(framing, Framing::Prefix { .. }) {
                        "restart (full key)"
                    } else {
                        "stored suffix"
                    }
                );
                add(
                    if matches!(framing, Framing::Prefix { .. }) && dir == 3 {
                        "group header: count byte + 2-byte directory entry"
                    } else {
                        "directory entries"
                    },
                    dir,
                );
                add("record framing: lengths", lengths);
                add(&key_name, key_bytes);
                match (rec.ns, variant.row) {
                    (Ns::ItemsRow | Ns::PlainRow, RowKind::R3 | RowKind::R3o) => {
                        let mut out = Vec::new();
                        data.registry.schema.decode(&rec.value, &mut out)?;
                        let (mut text, mut text_len) = (0, 0);
                        for v in &out {
                            if let ValueRef::Text(t) = v {
                                text += t.len();
                                text_len += row3::uvar_len(t.len() as u64);
                            }
                        }
                        let offsets = if rec.value[0] & 0x80 != 0 {
                            out.len().saturating_sub(2)
                        } else {
                            0
                        };
                        add("row value: text payload", text);
                        add("row value: text length bytes", text_len);
                        add("row value: header byte", 1);
                        add("row value: field-offset table", offsets);
                        add(
                            "row value: integers (varint)",
                            rec.value.len() - text - text_len - 1 - offsets,
                        );
                    }
                    (Ns::ItemsRow | Ns::PlainRow, RowKind::R2) => {
                        add("row value (row format 2)", rec.value.len())
                    }
                    (Ns::Catalog, _) => add("catalog value", rec.value.len()),
                    _ => add("index entry value (primary-key reference)", rec.value.len()),
                }
                in_group = if fresh { 1 } else { in_group + 1 };
                page_used += cost;
            }
            used_total += page_used;
        }
    }
    let _ = &mut add;
    add(
        "leaf page headers (32 + 24 + 8 bytes per page)",
        leaf_pages * (PAGE - cap),
    );
    add("leaf free space", leaf_pages * cap - used_total);
    let interior = interior_pages(
        framing,
        &firsts,
        (fixture.nonroot_interior_fill * cap as f64) as usize,
    );
    add(
        "interior pages (separators, child references, headers, free)",
        interior * PAGE,
    );
    add("pages outside the tree", fixture.file_pages_outside * PAGE);
    if packable > 0 {
        emit(
            "account",
            variant.name,
            "estimate: records whose shared and suffix lengths fit one nibble-packed header byte",
            packable,
        );
    }
    let total: u64 = acc.iter().map(|(_, b)| b).sum();
    let expected = ((leaf_pages + interior + fixture.file_pages_outside) * PAGE) as u64;
    if total != expected {
        return Err(format!("accounted {total} of {expected}"));
    }
    for (name, bytes) in &acc {
        emit("account", variant.name, &name.replace(',', ";"), bytes);
    }
    emit("account", variant.name, "total", total);
    Ok(())
}

pub fn emit(section: &str, name: &str, metric: &str, value: impl std::fmt::Display) {
    println!("{section},{name},{metric},{value}");
}

pub fn run(scratch: &std::path::Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    println!("section,name,metric,value");
    let fixture = load(scratch, rows)?;
    let total_records: usize = fixture.leaves.iter().map(Vec::len).sum();
    emit("fixture", "rows_per_table", "rows", rows);
    emit("fixture", "tree", "leaf_pages", fixture.leaves.len());
    emit("fixture", "tree", "interior_pages", fixture.interior_pages);
    emit("fixture", "tree", "records", total_records);

    let datasets: Vec<Dataset> = [RowKind::R2, RowKind::R3, RowKind::R3o]
        .into_iter()
        .map(|row| dataset(&fixture, row))
        .collect::<Res<_>>()?;
    let by_row = |row: RowKind| &datasets[row as usize];
    // Row sizes.
    for (row, label) in [
        (RowKind::R2, "row2"),
        (RowKind::R3, "row3"),
        (RowKind::R3o, "row3_offsets"),
    ] {
        let bytes: usize = by_row(row)
            .recs
            .iter()
            .filter(|r| matches!(r.ns, Ns::ItemsRow | Ns::PlainRow))
            .map(|r| r.value.len())
            .sum();
        emit("rowsize", label, "bytes_total", bytes);
        emit(
            "rowsize",
            label,
            "bytes_per_row",
            format!("{:.3}", bytes as f64 / (2 * rows) as f64),
        );
    }
    let verified_rows = by_row(RowKind::R3)
        .recs
        .iter()
        .filter(|r| matches!(r.ns, Ns::ItemsRow | Ns::PlainRow))
        .count();
    emit(
        "verify",
        "row3",
        "rows_round_tripped_to_row2_bytes",
        verified_rows * 2,
    );

    // Calibrate per-namespace fill on the current encoding.
    let base = by_row(RowKind::R2);
    let groups = groups(base);
    let limits: Vec<usize> = groups
        .iter()
        .map(|g| {
            let limit = calibrate(
                &base.registry,
                &base.recs[g.range.0..g.range.1],
                g.actual_leaves,
            );
            let pages = pack(
                Framing::Current,
                &base.registry,
                &base.recs[g.range.0..g.range.1],
                limit,
            )
            .len();
            let used = slice_cost(
                Framing::Current,
                &base.registry,
                &base.recs[g.range.0..g.range.1],
            );
            let cap = capacity(PAGE);
            emit("fill", g.ns.name(), "records", g.range.1 - g.range.0);
            emit("fill", g.ns.name(), "actual_leaf_pages", g.actual_leaves);
            emit("fill", g.ns.name(), "model_leaf_pages", pages);
            emit("fill", g.ns.name(), "calibrated_limit_bytes", limit);
            emit(
                "fill",
                g.ns.name(),
                "measured_leaf_fill",
                format!("{:.4}", used as f64 / (g.actual_leaves * cap) as f64),
            );
            limit
        })
        .collect();

    // Estimates.
    let mut current_calibrated = 0;
    for variant in VARIANTS {
        let data = by_row(variant.row);
        for (fill, label) in [
            (Fill::Calibrated, "calibrated"),
            (Fill::Percent90, "fill90"),
            (Fill::Full, "fill100"),
        ] {
            let est = estimate(&fixture, data, &groups, &limits, variant, fill);
            let bytes = est.file_bytes(fixture.file_pages_outside);
            if variant.name == "current" && matches!(fill, Fill::Calibrated) {
                current_calibrated = bytes;
                emit(
                    "model",
                    "current",
                    "model_interior_pages",
                    est.interior_pages,
                );
                emit(
                    "model",
                    "current",
                    "actual_interior_pages",
                    fixture.interior_pages,
                );
                emit("model", "current", "model_file_bytes", bytes);
                emit("model", "current", "actual_file_bytes", ACTUAL_BYTES);
            }
            emit(
                "size",
                variant.name,
                &format!("{label}_leaf_pages"),
                est.leaf_pages,
            );
            emit(
                "size",
                variant.name,
                &format!("{label}_interior_pages"),
                est.interior_pages,
            );
            emit("size", variant.name, &format!("{label}_file_bytes"), bytes);
            emit(
                "size",
                variant.name,
                &format!("{label}_vs_sqlite"),
                format!("{:.4}", bytes as f64 / SQLITE_BYTES),
            );
            if matches!(fill, Fill::Calibrated) {
                emit(
                    "size",
                    variant.name,
                    "record_and_directory_bytes",
                    est.record_bytes,
                );
                emit(
                    "size",
                    variant.name,
                    "record_and_directory_bytes_per_row",
                    format!("{:.3}", est.record_bytes as f64 / (2 * rows) as f64),
                );
            }
        }
    }
    if current_calibrated != 0 {
        emit(
            "model",
            "current",
            "model_error_percent",
            format!(
                "{:.3}",
                (current_calibrated as f64 / ACTUAL_BYTES as f64 - 1.0) * 100.0
            ),
        );
    }

    for name in ["current", "R3+F2", "R3+P16", "R3+P16d"] {
        let variant = VARIANTS
            .iter()
            .copied()
            .find(|v| v.name == name)
            .ok_or(name)?;
        account(&fixture, by_row(variant.row), &groups, &limits, variant)?;
    }
    // Verification 1: every actual leaf re-encoded under every variant.
    // Verification 2: every packed page at the calibrated fill.
    for variant in VARIANTS {
        let data = by_row(variant.row);
        let mut leaf_check = Verified::default();
        for (n, &start) in data.leaf_starts.iter().enumerate() {
            let end = data
                .leaf_starts
                .get(n + 1)
                .copied()
                .unwrap_or(data.recs.len());
            if let Err(e) = verify_page(
                variant,
                &data.registry,
                &data.recs[start..end],
                n as u64,
                &mut leaf_check,
            ) {
                // A page that no longer fits is a model error for Current only; report others.
                return Err(format!("{}: actual leaf {n}: {e}", variant.name).into());
            }
        }
        let mut packed = Verified::default();
        let mut next = 0u64;
        for (g, &limit) in groups.iter().zip(&limits) {
            let recs = &data.recs[g.range.0..g.range.1];
            for (s, e) in pack(variant.framing, &data.registry, recs, limit) {
                verify_page(variant, &data.registry, &recs[s..e], next, &mut packed)
                    .map_err(|err| format!("{}: packed page {next}: {err}", variant.name))?;
                next += 1;
            }
        }
        emit(
            "verify",
            variant.name,
            "actual_leaves_roundtrip_ok",
            leaf_check.pages,
        );
        emit(
            "verify",
            variant.name,
            "actual_leaf_records_roundtrip_ok",
            leaf_check.records,
        );
        emit(
            "verify",
            variant.name,
            "packed_pages_roundtrip_ok",
            packed.pages,
        );
        emit(
            "verify",
            variant.name,
            "packed_records_roundtrip_ok",
            packed.records,
        );
        emit(
            "verify",
            variant.name,
            "max_directory_offset",
            leaf_check.max_offset.max(packed.max_offset),
        );
    }
    bench::run(&fixture, &datasets, &groups, &limits, rows)?;
    Ok(())
}
