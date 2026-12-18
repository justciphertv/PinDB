// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `pinprofile compactidx`: isolated prototype of compact index and row-key encodings.
//!
//! Builds the `idxbench` fixture (table `items(id, email, grp, score, note)` with indexes
//! `by_email` unique, `by_grp_score`, `by_score`) as raw entries in one shared B+ tree, the way
//! PinDB stores a table and its indexes, using the **real** `pincore` B+ tree over a counting
//! in-memory pager. Only the entry bytes differ between candidates, so splits, fill factors and
//! the pages each 500-row transaction changes are measured, not modelled.
//!
//! Candidates (keys must keep byte order equal to logical order):
//! - `c0` current encoding (`INDEX_KEY_ENCODING.md`, `KEY_ENCODING.md`, `ROW_FORMAT.md`).
//! - `c1` schema-aware: no NULL/non-NULL tag for NOT NULL columns; namespace ids as one byte.
//! - `c2` c1 plus order-preserving variable-length integers (length byte then minimal
//!   big-endian bytes) for integer components and primary-key suffixes.
//! - `c3` c2 plus an unterminated trailing TEXT component in a unique index key.
//!
//! Structural changes the tree cannot express without a page-format change (a 1-byte key
//! length, 2-byte slots, in-leaf prefix compression) are reported as estimates from the
//! measured layout, never as measurements.
//!
//! Environment: `PINPROFILE_ROWS` (default 100000), `PINPROFILE_BATCHES` (default 10). Output:
//! CSV on stdout.

use std::{collections::HashSet, error::Error};

use pincore::{
    btree::BTree,
    pager::{MemoryPager, PageRef, TreePager},
};

type BenchResult<T> = Result<T, Box<dyn Error>>;

const INSERT_BATCH: u64 = 500;

/// A memory pager that remembers every page written, allocated or freed since `reset`.
struct Counting {
    inner: MemoryPager,
    touched: HashSet<u64>,
}

impl Counting {
    fn reset(&mut self) -> usize {
        let count = self.touched.len();
        self.touched.clear();
        count
    }
}

impl TreePager for Counting {
    type Error = <MemoryPager as TreePager>::Error;

    fn allocated_pages(&self) -> usize {
        TreePager::allocated_pages(&self.inner)
    }
    fn free_pages(&self) -> usize {
        TreePager::free_pages(&self.inner)
    }
    fn allocate(&mut self, payload: &[u8]) -> Result<PageRef, Self::Error> {
        let page = TreePager::allocate(&mut self.inner, payload)?;
        self.touched.insert(page.id().get());
        Ok(page)
    }
    fn read(&self, page: PageRef) -> Result<std::borrow::Cow<'_, [u8]>, Self::Error> {
        TreePager::read(&self.inner, page)
    }
    fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<(), Self::Error> {
        self.touched.insert(page.id().get());
        TreePager::write(&mut self.inner, page, payload)
    }
    fn free(&mut self, page: PageRef) -> Result<(), Self::Error> {
        self.touched.insert(page.id().get());
        TreePager::free(&mut self.inner, page)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Candidate {
    C0,
    C1,
    C2,
    C3,
}

/// Signed integers: sign bit flipped, big endian (the current key encoding).
fn fixed(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&((value as u64) ^ (1 << 63)).to_be_bytes());
}

/// Order-preserving variable-length integer for non-negative values: one length byte, then
/// the minimal big-endian bytes. A longer length byte means a larger value. (A production
/// format must also order negative values; see `COMPACT_INDEX_FORMAT.md`.)
fn varint(out: &mut Vec<u8>, value: i64) {
    let value = value as u64;
    let bytes = value.to_be_bytes();
    let skip = bytes.iter().take_while(|&&b| b == 0).count();
    out.push((8 - skip) as u8);
    out.extend_from_slice(&bytes[skip..]);
}

fn text(out: &mut Vec<u8>, value: &str, terminate: bool) {
    for &byte in value.as_bytes() {
        out.push(byte);
        if byte == 0 {
            out.push(0xff);
        }
    }
    if terminate {
        out.extend_from_slice(&[0, 0]);
    }
}

struct Fixture {
    rows: u64,
    groups: u64,
}

/// Loaded rows take a scattered score; the measured inserts take `score = id`, exactly as the
/// insert phases of `idxbench` and `pinprofile walproto` do.
const MEASURED: u64 = 1 << 62;

impl Fixture {
    fn email(id: u64) -> String {
        format!("u{id:08}@x.test")
    }
    fn grp(&self, id: u64) -> i64 {
        (id % self.groups) as i64
    }
    fn score(&self, id: u64) -> i64 {
        if id >= MEASURED {
            (id - MEASURED) as i64
        } else {
            (id * 7919 % self.rows) as i64
        }
    }
}

const NOTE: &str = "indexed-fixture-row-note";

/// The four (key, value) entries of one row, in `KINDS` order.
fn entries(candidate: Candidate, fx: &Fixture, tagged_id: u64) -> [(Vec<u8>, Vec<u8>); 4] {
    let score_value = fx.score(tagged_id);
    let id = tagged_id & !MEASURED;
    let tagged = candidate == Candidate::C0;
    let int = |out: &mut Vec<u8>, value: i64| {
        if matches!(candidate, Candidate::C0 | Candidate::C1) {
            fixed(out, value)
        } else {
            varint(out, value)
        }
    };
    let namespace = |out: &mut Vec<u8>, tag: u8, id: u64| {
        out.push(tag);
        if tagged {
            out.extend_from_slice(&id.to_be_bytes());
        } else {
            out.push(id as u8);
        }
    };
    let pk = id as i64;

    let mut row_key = Vec::new();
    namespace(&mut row_key, 0x20, 1);
    int(&mut row_key, pk);
    // Row format 2 (ROW_FORMAT.md): header 2, bitmap 1, fixed slots (id elided, email 2,
    // grp 8, score 8, note 2), then the email and note bytes.
    let mut row = vec![2, 1, 0];
    row.extend_from_slice(&[0; 2]);
    row.extend_from_slice(&fx.grp(id).to_le_bytes());
    row.extend_from_slice(&score_value.to_le_bytes());
    row.extend_from_slice(&[0; 2]);
    row.extend_from_slice(Fixture::email(id).as_bytes());
    row.extend_from_slice(NOTE.as_bytes());

    let tag = |out: &mut Vec<u8>| {
        if tagged {
            out.push(1);
        }
    };
    let mut email = Vec::new();
    namespace(&mut email, 0x21, 1);
    tag(&mut email);
    text(&mut email, &Fixture::email(id), candidate != Candidate::C3);
    let mut email_value = Vec::new();
    int(&mut email_value, pk);

    let mut grp_score = Vec::new();
    namespace(&mut grp_score, 0x21, 2);
    tag(&mut grp_score);
    int(&mut grp_score, fx.grp(id));
    tag(&mut grp_score);
    int(&mut grp_score, score_value);
    int(&mut grp_score, pk);

    let mut score = Vec::new();
    namespace(&mut score, 0x21, 3);
    tag(&mut score);
    int(&mut score, score_value);
    int(&mut score, pk);

    [
        (row_key, row),
        (email, email_value),
        (grp_score, Vec::new()),
        (score, Vec::new()),
    ]
}

/// Mean length of the longest common prefix with the sorted predecessor, per kind: the bytes
/// in-leaf prefix compression could drop (before its own per-record length byte).
fn shared_prefix(candidate: Candidate, fx: &Fixture) -> [f64; 4] {
    let mut out = [0.0; 4];
    for (kind, slot) in out.iter_mut().enumerate() {
        let mut keys: Vec<Vec<u8>> = (0..fx.rows)
            .map(|id| entries(candidate, fx, id)[kind].0.clone())
            .collect();
        keys.sort_unstable();
        let total: usize = keys
            .windows(2)
            .map(|pair| {
                pair[0]
                    .iter()
                    .zip(&pair[1])
                    .take_while(|(a, b)| a == b)
                    .count()
            })
            .sum();
        *slot = total as f64 / (keys.len().max(2) - 1) as f64;
    }
    out
}

pub fn run() -> BenchResult<()> {
    let rows: u64 = std::env::var("PINPROFILE_ROWS")
        .ok()
        .map(|v| v.parse())
        .transpose()?
        .unwrap_or(100_000);
    let batches: u64 = std::env::var("PINPROFILE_BATCHES")
        .ok()
        .map(|v| v.parse())
        .transpose()?
        .unwrap_or(10);
    let groups: u64 = std::env::var("PINPROFILE_GROUPS")
        .ok()
        .map(|v| v.parse())
        .transpose()?
        .unwrap_or(rows / 16);
    let fx = Fixture { rows, groups };
    println!(
        "# compactidx rows={rows} groups={groups} batches={batches}x{INSERT_BATCH} (real pincore B+ tree, memory pager)"
    );
    println!(
        "candidate,row_record,email_record,grp_score_record,score_record,bytes_per_row,leaf_pages,interior_pages,height,tree_pages,pages_per_txn_median,pages_per_txn_min,pages_per_txn_max,prefix_row,prefix_email,prefix_grp_score,prefix_score"
    );
    for candidate in [Candidate::C0, Candidate::C1, Candidate::C2, Candidate::C3] {
        let pages = usize::try_from(rows / 8 + 20_000)?;
        let mut pager = Counting {
            inner: MemoryPager::new(pages)?,
            touched: HashSet::new(),
        };
        let tree = BTree::create(&mut pager)?;
        for id in 0..rows {
            for (key, value) in entries(candidate, &fx, id) {
                tree.insert(&mut pager, &key, &value)?;
            }
        }
        pager.reset();
        let mut per_txn = Vec::new();
        let mut next = rows * 2;
        for _ in 0..batches {
            for _ in 0..INSERT_BATCH {
                for (key, value) in entries(candidate, &fx, next | MEASURED) {
                    tree.insert(&mut pager, &key, &value)?;
                }
                next += 1;
            }
            per_txn.push(pager.reset());
        }
        per_txn.sort_unstable();
        let stats = tree.validate(&pager)?;
        // Record bytes as stored in a leaf: 2-byte key length + key + value, plus a 4-byte slot.
        let sample = entries(candidate, &fx, rows / 2);
        let record: Vec<usize> = sample
            .iter()
            .map(|(k, v)| 2 + k.len() + v.len() + 4)
            .collect();
        let prefix = shared_prefix(candidate, &fx);
        println!(
            "{candidate:?},{},{},{},{},{},{},{},{},{},{},{},{},{:.1},{:.1},{:.1},{:.1}",
            record[0],
            record[1],
            record[2],
            record[3],
            record.iter().sum::<usize>(),
            stats.leaf_pages,
            stats.interior_pages,
            stats.height,
            pager.allocated_pages(),
            per_txn[per_txn.len() / 2],
            per_txn[0],
            per_txn[per_txn.len() - 1],
            prefix[0],
            prefix[1],
            prefix[2],
            prefix[3],
        );
    }
    Ok(())
}
