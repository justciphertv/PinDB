// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Decoder entry points for the fuzzing harness (`crates/pinfuzz`) and the
//! corruption regression suite.
//!
//! Each target feeds attacker-controlled bytes to a real decoder. A decoder
//! rejecting its input with `Err` is the expected outcome and returns normally.
//! Panics are bugs. So are failed round-trip assertions: when a decoder accepts
//! bytes, re-encoding the decoded value must reproduce them or a canonical form.
//!
//! Only built with the `fuzzing` feature. Nothing here is a stable API.

use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering as AtomicOrdering},
    },
};

use pindb_types::{PageGeneration, PageId};

use crate::{
    btree::{BTree, Node, decode_ref, encode_ref},
    format::{
        MAX_PAYLOAD_SIZE, PAGE_SIZE, PageImage, crc32c, decode_page, decode_slot, encode_free_slot,
        encode_page, page_checksum,
    },
    pager::{MemoryPager, PageRef},
    recovery_boundary::{RecoveryBoundary, RecoveryJournal},
    relational::{
        Column, DataType, PrimaryKey, RowLayout, SchemaId, Table, TableDefinition, TableId, Value,
        ValueRef,
    },
    slotted::SlottedPage,
    wal::{
        self, BatchMetadata, BatchRead, PageFrame, WalIdentity, decode_batch, decode_batch_header,
        encode_batch, validate_batch_header_prefix,
    },
    wal_delta::{self, Anchors},
    wal_file::{
        FILE_HEADER_SIZE, WalFile, WalFileError, WalPosition, WalStart, WalState,
        encode_generation_header,
    },
    wal_salt::Salt,
    wal_v2::{self, WalFormat},
};

/// Every fuzz target, by the name the harness and tests use.
#[allow(clippy::type_complexity)]
pub const TARGETS: &[(&str, fn(&[u8]))] = &[
    ("page", page),
    ("slotted", slotted),
    ("btree_node", btree_node),
    ("row", row),
    ("value", value),
    ("primary_key", primary_key),
    ("compact_key", compact_key),
    ("row_v3", row_v3),
    ("catalog_table", catalog_table),
    ("wal_batch", wal_batch),
    ("wal_compact", wal_compact),
    ("wal_v2", wal_v2),
    ("wal_file", wal_file),
    ("wal_reuse", wal_reuse),
    ("clean_close", clean_close),
];

const DATABASE_ID: [u8; 16] = [7; 16];
const WAL_IDENTITY: WalIdentity = WalIdentity {
    database_id: DATABASE_ID,
    epoch: 3,
};
const WAL_START: WalStart = WalStart {
    identity: WAL_IDENTITY,
    position: WalPosition {
        first_lsn: 1,
        commit_sequence: 1,
    },
};
/// Metadata for a seed batch that starts at `WAL_START`.
const BATCH: BatchMetadata = BatchMetadata {
    identity: WAL_IDENTITY,
    transaction_id: 11,
    commit_sequence: 1,
    first_lsn: 1,
};
/// Metadata for the compact-record seeds. Matches `COMPACT_FIRST_LSN` and
/// `COMPACT_SEQUENCE`, which the compact prefix validator is called with.
const COMPACT: BatchMetadata = BatchMetadata {
    identity: WAL_IDENTITY,
    transaction_id: 2,
    commit_sequence: 2,
    first_lsn: 3,
};
const COMPACT_FIRST_LSN: u64 = 3;
const COMPACT_SEQUENCE: u64 = 2;
const CATALOG_IDENTITY: [u8; 16] = DATABASE_ID;
const BASE_PAGE: u64 = 4;
const BASE_PAYLOAD: &[u8] = b"anchor payload shared by the compact WAL seeds and target";
const WAL_BATCH_HEADER: usize = wal::HEADER_SIZE;
const FRAME_LEN: usize = 8 + PAGE_SIZE;
const COMMIT_LEN: usize = 8;

/// Runs the page decoders on an 8 KiB page image.
pub fn page(data: &[u8]) {
    run_page(data);
}

/// Runs the slotted-area decoder on a record area.
pub fn slotted(data: &[u8]) {
    run_slotted(data);
}

/// Runs the B+ tree node decoder on a page payload.
pub fn btree_node(data: &[u8]) {
    run_btree_node(data);
}

/// Runs row decoding for every fixture layout, both formats, and every column.
pub fn row(data: &[u8]) {
    run_row(data);
}

/// Runs the scalar value decoder for every data type.
pub fn value(data: &[u8]) {
    run_value(data);
}

/// Runs primary-key row decoding and the key ordering and injectivity property.
pub fn primary_key(data: &[u8]) {
    run_primary_key(data);
}

/// Runs the key format 2 index-entry and varint decoders and their canonical re-encoding.
pub fn compact_key(data: &[u8]) {
    crate::relational::index::fuzz::run(data);
}

/// Runs the Row Format 3 decoder and its canonical re-encoding on every fixture layout.
pub fn row_v3(data: &[u8]) {
    crate::relational::row3::fuzz::run(data);
}

/// Runs catalog table, identifier, and sequence decoders.
pub fn catalog_table(data: &[u8]) {
    run_catalog_table(data);
}

/// Runs WAL batch decoding and the full-batch header validators.
pub fn wal_batch(data: &[u8]) {
    run_wal_batch(data);
}

/// Runs compact WAL record reconstruction against a seeded anchor.
pub fn wal_compact(data: &[u8]) {
    run_wal_compact(data);
}

/// Runs WAL v2 header, prefix and batch expansion against a seeded anchor.
pub fn wal_v2(data: &[u8]) {
    run_wal_v2(data);
}

/// Opens the bytes as a WAL file and as a recovery journal in a temp dir.
pub fn wal_file(data: &[u8]) {
    run_wal_file(data);
}

/// Finds the end of a salted WAL generation followed by arbitrary older bytes.
pub fn wal_reuse(data: &[u8]) {
    run_wal_reuse(data);
}

/// Clean-close record decoder: an accepted record re-encodes to the same bytes, and the
/// allocator bounds check never panics on what it accepted.
pub fn clean_close(data: &[u8]) {
    run_clean_close(data);
}

fn run_clean_close(data: &[u8]) -> bool {
    let Some(record) = crate::clean_close::CleanClose::decode(data) else {
        return false;
    };
    assert_eq!(record.encode(), data, "clean-close record is not canonical");
    for slots in [0, 2, record.tree_page_count, u64::MAX] {
        let _ = record.allocator_fits(slots);
    }
    true
}

fn clean_close_seeds() -> Vec<Vec<u8>> {
    let free = |entries: &[(u64, u64)]| {
        entries
            .iter()
            .map(|&(id, generation)| {
                PageRef::from_parts(page_id(id), PageGeneration::new(generation).unwrap())
            })
            .collect::<Vec<_>>()
    };
    let record = |free| crate::clean_close::CleanClose {
        database_id: DATABASE_ID,
        journal_generation: 4,
        journal_slot_crc: 0x0bad_cafe,
        wal_epoch: 3,
        wal_first_lsn: 1,
        wal_commit_sequence: 1,
        wal_salt: [0; 16],
        wal_end: 4096,
        checkpoint_sequence: 9,
        tree_page_count: 12,
        live_pages: 6,
        root_crc: 0x1357_9bdf,
        free,
    };
    vec![
        record(Vec::new()).encode(),
        record(free(&[(3, 1), (7, 4), (12, 2)])).encode(),
    ]
}

/// Runs a target and reports whether its primary decoder accepted the input.
/// Returns `None` for an unknown target. Panics on invariant violations, the
/// same as the target function.
pub fn accepts(target: &str, data: &[u8]) -> Option<bool> {
    Some(match target {
        "page" => run_page(data),
        "slotted" => run_slotted(data),
        "btree_node" => run_btree_node(data),
        "row" => run_row(data),
        "value" => run_value(data),
        "primary_key" => run_primary_key(data),
        "compact_key" => crate::relational::index::fuzz::run(data),
        "row_v3" => crate::relational::row3::fuzz::run(data),
        "catalog_table" => run_catalog_table(data),
        "wal_batch" => run_wal_batch(data),
        "wal_compact" => run_wal_compact(data),
        "wal_v2" => run_wal_v2(data),
        "wal_file" => run_wal_file(data),
        "wal_reuse" => run_wal_reuse(data),
        "clean_close" => run_clean_close(data),
        _ => return None,
    })
}

/// Valid encodings for a target, built through the real encoders and APIs.
/// Every seed is accepted by `accepts` for the same target.
pub fn seeds(target: &str) -> Vec<Vec<u8>> {
    match target {
        "page" => page_seeds(),
        "slotted" => slotted_seeds(),
        "btree_node" => btree_node_seeds(),
        "row" => row_seeds(),
        "value" => value_seeds(),
        "primary_key" => primary_key_seeds(),
        "compact_key" => crate::relational::index::fuzz::seeds(),
        "row_v3" => crate::relational::row3::fuzz::seeds(),
        "catalog_table" => catalog_seeds(),
        "wal_batch" => wal_batch_seeds(),
        "wal_compact" => wal_compact_seeds(),
        "wal_v2" => wal_v2_seeds(),
        "wal_file" => wal_file_seeds(),
        "wal_reuse" => wal_reuse_seeds(),
        "clean_close" => clean_close_seeds(),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Deterministic PRNG and mutator, shared by the harness and the regression suite.
// ---------------------------------------------------------------------------

/// xorshift64* generator. The same seed always produces the same sequence.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A value in `0..bound`, or 0 when `bound` is 0.
    pub fn below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            0
        } else {
            usize::try_from(self.next_u64() % (bound as u64)).unwrap_or(0)
        }
    }
}

/// Applies one to eight random edits, then truncates to `max_len`.
pub fn mutate(rng: &mut Rng, input: &mut Vec<u8>, corpus: &[Vec<u8>], max_len: usize) {
    for _ in 0..=rng.below(8) {
        match rng.below(10) {
            0 => flip_bit(rng, input),
            1 => set_byte(rng, input),
            2 | 3 => write_interesting(rng, input, max_len),
            4 => {
                let length = rng.below(input.len() + 1);
                input.truncate(length);
            }
            5 => extend(rng, input, max_len),
            6 => delete_chunk(rng, input),
            7 => duplicate_chunk(rng, input, max_len),
            8 => splice(rng, input, corpus, max_len),
            _ => write_small_field(rng, input, max_len),
        }
    }
    input.truncate(max_len);
}

fn flip_bit(rng: &mut Rng, input: &mut [u8]) {
    if !input.is_empty() {
        let index = rng.below(input.len());
        input[index] ^= 1 << rng.below(8);
    }
}

fn set_byte(rng: &mut Rng, input: &mut [u8]) {
    if !input.is_empty() {
        let index = rng.below(input.len());
        input[index] = rng.next_u64().to_le_bytes()[0];
    }
}

fn write_interesting(rng: &mut Rng, input: &mut Vec<u8>, max_len: usize) {
    let length = input.len() as u64;
    let candidates = [
        0,
        1,
        0x7f,
        0x80,
        0xff,
        u64::from(u16::MAX),
        u64::from(u16::MAX - 1),
        u64::from(u32::MAX),
        u64::from(u32::MAX - 1),
        u64::MAX,
        u64::MAX - 1,
        i64::MIN.cast_unsigned(),
        length.wrapping_sub(1),
        length,
        length.wrapping_add(1),
    ];
    let value = candidates[rng.below(candidates.len())];
    let width = [1, 2, 4, 8][rng.below(4)];
    let bytes = if rng.below(2) == 0 {
        value.to_le_bytes()[..width].to_vec()
    } else {
        value.to_be_bytes()[8 - width..].to_vec()
    };
    let offset = rng.below(input.len().max(1));
    write_at(input, offset, &bytes, max_len);
}

fn write_small_field(rng: &mut Rng, input: &mut Vec<u8>, max_len: usize) {
    let width = [2, 4, 8][rng.below(3)];
    let value = rng.below(65) as u64;
    let offset = rng.below(input.len().max(1));
    write_at(input, offset, &value.to_le_bytes()[..width], max_len);
}

fn write_at(input: &mut Vec<u8>, offset: usize, bytes: &[u8], max_len: usize) {
    let end = offset + bytes.len();
    if end > max_len {
        return;
    }
    if end > input.len() {
        input.resize(end, 0);
    }
    input[offset..end].copy_from_slice(bytes);
}

fn extend(rng: &mut Rng, input: &mut Vec<u8>, max_len: usize) {
    let count = 1 + rng.below(64);
    if input.len() + count <= max_len {
        input.extend((0..count).map(|_| rng.next_u64().to_le_bytes()[0]));
    }
}

fn chunk(rng: &mut Rng, input: &[u8]) -> Option<(usize, usize)> {
    if input.is_empty() {
        return None;
    }
    let start = rng.below(input.len());
    let count = 1 + rng.below(64.min(input.len() - start));
    Some((start, count))
}

fn delete_chunk(rng: &mut Rng, input: &mut Vec<u8>) {
    if let Some((start, count)) = chunk(rng, input) {
        input.drain(start..start + count);
    }
}

fn duplicate_chunk(rng: &mut Rng, input: &mut Vec<u8>, max_len: usize) {
    if let Some((start, count)) = chunk(rng, input)
        && input.len() + count <= max_len
    {
        let copy = input[start..start + count].to_vec();
        let destination = rng.below(input.len() + 1);
        let tail = input.split_off(destination);
        input.extend(copy);
        input.extend(tail);
    }
}

fn splice(rng: &mut Rng, input: &mut Vec<u8>, corpus: &[Vec<u8>], max_len: usize) {
    if corpus.is_empty() {
        return;
    }
    let other = &corpus[rng.below(corpus.len())];
    if other.is_empty() {
        return;
    }
    let cut = rng.below(input.len() + 1);
    let from = rng.below(other.len());
    input.truncate(cut);
    input.extend_from_slice(&other[from..]);
    input.truncate(max_len);
}

// ---------------------------------------------------------------------------
// Targets. Each `run_*` returns whether the primary decoder accepted the input.
// ---------------------------------------------------------------------------

fn byte(data: &[u8], index: usize) -> u8 {
    data.get(index).copied().unwrap_or(0)
}

fn word(data: &[u8], offset: usize) -> u64 {
    data.get(offset..offset + 8)
        .and_then(|bytes| <[u8; 8]>::try_from(bytes).ok())
        .map_or(0, u64::from_le_bytes)
}

/// Rewrites a page image's checksum so mutated pages reach the fields after it.
fn fix_page_checksum(image: &mut [u8]) {
    if let Ok(page) = <&PageImage>::try_from(&*image) {
        let checksum = page_checksum(page);
        image[28..32].copy_from_slice(&checksum.to_le_bytes());
    }
}

fn run_page(data: &[u8]) -> bool {
    let selector = byte(data, 0);
    let mut image = data.to_vec();
    if selector & 2 != 0 {
        fix_page_checksum(&mut image);
    }
    // Expected identity comes from the image itself or from the input bytes,
    // so the fuzzer can reach both the match and the mismatch paths.
    let (id_raw, generation_raw) = if selector & 4 != 0 {
        (word(&image, 1), word(&image, 9))
    } else {
        (word(&image, 8), word(&image, 16))
    };
    let id = PageId::new(id_raw).unwrap_or_else(|| PageId::new(1).expect("1 is nonzero"));
    let generation = PageGeneration::new(generation_raw).unwrap_or(PageGeneration::INITIAL);
    // A free slot is a valid slot but not a live page, so acceptance is slot-level.
    let _ = decode_page(&image, id, generation);
    match decode_slot(&image, id) {
        Ok(slot) => {
            let rebuilt = match slot.payload {
                Some(payload) => encode_page(id, slot.generation, payload),
                None => encode_free_slot(id, slot.generation),
            }
            .expect("decoded slot fits a page");
            assert_eq!(rebuilt[..], image[..], "page encoding is not canonical");
            true
        }
        Err(_) => false,
    }
}

fn run_slotted(data: &[u8]) -> bool {
    let Ok(page) = SlottedPage::decode(data) else {
        return false;
    };
    assert_eq!(page.as_bytes(), data, "decode must not alter the area");
    let records: Vec<&[u8]> = page.iter().collect();
    for (slot, record) in records.iter().enumerate() {
        assert_eq!(page.get(slot).expect("decoded slot"), *record);
    }
    let _ = (
        page.free_space(),
        page.fragmented_space(),
        page.contiguous_free_space(),
    );
    // Rebuilding from the decoded records must preserve them.
    let mut rebuilt = SlottedPage::new(data.len()).expect("decoded area size is valid");
    for record in &records {
        rebuilt
            .push(record)
            .expect("records fit the area they came from");
    }
    let rebuilt_records: Vec<&[u8]> = rebuilt.iter().collect();
    assert_eq!(
        rebuilt_records, records,
        "compaction changed record contents"
    );
    assert_eq!(
        SlottedPage::decode(rebuilt.as_bytes()).expect("rebuilt area decodes"),
        rebuilt
    );
    true
}

fn run_btree_node(data: &[u8]) -> bool {
    let payload = if byte(data, 0) & 1 != 0 {
        // Node payloads are always MAX_PAYLOAD_SIZE bytes; pad or cut the input.
        let mut padded = vec![0; MAX_PAYLOAD_SIZE];
        let count = data.len().min(MAX_PAYLOAD_SIZE);
        padded[..count].copy_from_slice(&data[..count]);
        padded
    } else {
        data.to_vec()
    };
    let accepted = match Node::decode(&payload) {
        Ok(node) => {
            assert_eq!(node.encode(), payload, "node encoding is not canonical");
            true
        }
        Err(_) => false,
    };
    if let Some(reference) = data.first_chunk::<16>()
        && let Ok(decoded) = decode_ref(reference)
    {
        assert_eq!(
            encode_ref(decoded),
            *reference,
            "page reference is not canonical"
        );
    }
    accepted
}

/// One row layout, with a valid sample row for seeds and canonical keys.
struct RowFixture {
    layout: RowLayout,
    sample: Vec<Value>,
}

fn definition(columns: Vec<Column>, primary: Vec<usize>) -> TableDefinition {
    TableDefinition::new(columns, primary).expect("fixture definition is valid")
}

fn row_fixtures() -> &'static [RowFixture] {
    static FIXTURES: OnceLock<Vec<RowFixture>> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        vec![
            // Leading fixed-width key elided in format 2.
            RowFixture {
                layout: RowLayout::new(definition(
                    vec![
                        Column::new("id", DataType::Int64),
                        Column::new("name", DataType::Text),
                        Column::new("note", DataType::Text).nullable(),
                        Column::new("flag", DataType::Boolean).nullable(),
                        Column::new("score", DataType::Float64).nullable(),
                        Column::new("count", DataType::UInt64).with_default(Value::UInt64(7)),
                    ],
                    vec![0],
                )),
                sample: vec![
                    Value::Int64(42),
                    Value::Text("alpha".to_owned()),
                    Value::Text("n".to_owned()),
                    Value::Boolean(true),
                    Value::Float64(1.5),
                    Value::UInt64(9),
                ],
            },
            // Composite key: three fixed-width components elided, Text stored.
            RowFixture {
                layout: RowLayout::new(definition(
                    vec![
                        Column::new("a", DataType::Int32),
                        Column::new("b", DataType::UInt64),
                        Column::new("c", DataType::Boolean),
                        Column::new("d", DataType::Text),
                        Column::new("e", DataType::Blob),
                        Column::new("f", DataType::Int16).nullable(),
                    ],
                    vec![0, 1, 2, 3],
                )),
                sample: vec![
                    Value::Int32(-3),
                    Value::UInt64(9),
                    Value::Boolean(false),
                    Value::Text("pk".to_owned()),
                    Value::Blob(vec![0, 1, 2]),
                    Value::Int16(5),
                ],
            },
            // Text key: no fixed-width prefix, so only format 1 exists.
            RowFixture {
                layout: RowLayout::new(definition(
                    vec![
                        Column::new("name", DataType::Text),
                        Column::new("v", DataType::Int32).nullable(),
                    ],
                    vec![0],
                )),
                sample: vec![Value::Text("zeta".to_owned()), Value::Int32(7)],
            },
            // Two schema versions: version 1 has two columns, version 2 has four.
            RowFixture {
                layout: RowLayout::with_versions(
                    definition(
                        vec![
                            Column::new("id", DataType::Int16),
                            Column::new("a", DataType::Text),
                            Column::new("b", DataType::Int8).with_default(Value::Int8(7)),
                            Column::new("c", DataType::Blob).nullable(),
                        ],
                        vec![0],
                    ),
                    vec![2, 4],
                ),
                sample: vec![
                    Value::Int16(-2),
                    Value::Text("row".to_owned()),
                    Value::Int8(3),
                    Value::Blob(vec![9]),
                ],
            },
            // Two elided key components, Text and nullable Float32 stored.
            RowFixture {
                layout: RowLayout::new(definition(
                    vec![
                        Column::new("k1", DataType::UInt64),
                        Column::new("k2", DataType::Int64),
                        Column::new("t", DataType::Text),
                        Column::new("f", DataType::Float32).nullable(),
                    ],
                    vec![0, 1],
                )),
                sample: vec![
                    Value::UInt64(5),
                    Value::Int64(-5),
                    Value::Text("v".to_owned()),
                    Value::Float32(2.5),
                ],
            },
        ]
    })
}

fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

fn canonical_key(fixture: &RowFixture) -> Vec<u8> {
    let definition = fixture.layout.definition();
    let components: Vec<ValueRef<'_>> = definition
        .primary_key()
        .iter()
        .map(|&position| fixture.sample[position].as_ref())
        .collect();
    PrimaryKey::fuzz_encode(TableId(7), DATABASE_ID, definition, &components)
        .expect("fixture key encodes")
        .as_bytes()
        .to_vec()
}

/// Input layout: `[layout, key mode, (key length, key bytes)?, row bytes...]`.
/// Mode bit 0 set means the key comes from the input. Otherwise the key is the
/// fixture's canonical key and the row bytes start at index 2.
fn run_row(data: &[u8]) -> bool {
    let fixtures = row_fixtures();
    let fixture = &fixtures[usize::from(byte(data, 0)) % fixtures.len()];
    let layout = &fixture.layout;
    let (key, row): (Vec<u8>, &[u8]) = if byte(data, 1) & 1 != 0 {
        let rest = data.get(3..).unwrap_or(&[]);
        let key_length = usize::from(byte(data, 2)).min(rest.len());
        (rest[..key_length].to_vec(), &rest[key_length..])
    } else {
        (canonical_key(fixture), data.get(2..).unwrap_or(&[]))
    };
    let Ok(decoded) = layout.decode(&key, row) else {
        return false;
    };
    for index in 0..layout.definition().columns().len() {
        let _ = decoded.get(index);
    }
    let Ok(values) = decoded.to_owned() else {
        return false;
    };
    // The row must re-encode, and re-decode under the key its own primary-key
    // values imply. Format 2 takes those values from the key, so the input key
    // is not the right one to reuse when the row was stored in format 1.
    // Compare bytes, not values, so NaN payloads in Float columns do not count.
    let canonical = layout
        .encode(&refs(&values))
        .expect("decoded values re-encode");
    let pk_values: Vec<ValueRef<'_>> = layout
        .definition()
        .primary_key()
        .iter()
        .map(|&position| values[position].as_ref())
        .collect();
    if let Ok(own_key) =
        PrimaryKey::fuzz_encode(TableId(7), DATABASE_ID, layout.definition(), &pk_values)
    {
        let reread = layout
            .decode(own_key.as_bytes(), &canonical)
            .expect("canonical row decodes under its own key")
            .to_owned()
            .expect("canonical row reads");
        let again = layout
            .encode(&refs(&reread))
            .expect("canonical values re-encode");
        assert_eq!(again, canonical, "row encoding is not a fixed point");
    }
    true
}

const KINDS: [DataType; 10] = [
    DataType::Boolean,
    DataType::Int8,
    DataType::Int16,
    DataType::Int32,
    DataType::Int64,
    DataType::UInt64,
    DataType::Float32,
    DataType::Float64,
    DataType::Text,
    DataType::Blob,
];

/// The first byte selects the type that decides acceptance. Every type is run
/// over the same bytes so each decoder's canonical-form check gets exercised.
fn run_value(data: &[u8]) -> bool {
    let kind = KINDS[usize::from(byte(data, 0)) % KINDS.len()];
    let bytes = data.get(1..).unwrap_or(&[]);
    for candidate in KINDS {
        if let Ok(decoded) = candidate.fuzz_decode(bytes) {
            let mut out = vec![0; decoded.encoded_len()];
            decoded.encode(&mut out);
            assert_eq!(out, bytes, "{candidate:?} value is not canonical");
        }
    }
    kind.fuzz_decode(bytes).is_ok()
}

fn composite_definition() -> TableDefinition {
    definition(
        vec![
            Column::new("a", DataType::Int32),
            Column::new("b", DataType::UInt64),
            Column::new("c", DataType::Boolean),
            Column::new("d", DataType::Text),
            Column::new("e", DataType::Blob),
        ],
        vec![0, 1, 2, 3, 4],
    )
}

fn composite_sample() -> Vec<Value> {
    vec![
        Value::Int32(-3),
        Value::UInt64(9),
        Value::Boolean(false),
        Value::Text("pk".to_owned()),
        Value::Blob(vec![0, 1, 2]),
    ]
}

fn composite_key(definition: &TableDefinition, values: &[Value]) -> PrimaryKey {
    PrimaryKey::fuzz_encode(TableId(7), DATABASE_ID, definition, &refs(values))
        .expect("composite key encodes")
}

/// Byte cursor that yields zeros once the input is exhausted.
struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn byte(&mut self) -> u8 {
        let value = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        value
    }

    fn array<const N: usize>(&mut self) -> [u8; N] {
        let mut out = [0; N];
        for slot in &mut out {
            *slot = self.byte();
        }
        out
    }

    fn vec(&mut self, length: usize) -> Vec<u8> {
        (0..length).map(|_| self.byte()).collect()
    }

    /// One tuple matching `composite_definition`. Text is kept valid UTF-8 by
    /// lossy conversion, and both strings are short so keys stay small.
    fn tuple(&mut self) -> Vec<Value> {
        let a = i32::from_le_bytes(self.array());
        let b = u64::from_le_bytes(self.array());
        let c = self.byte() & 1 == 1;
        let text_length = usize::from(self.byte() % 12);
        let d = String::from_utf8_lossy(&self.vec(text_length)).into_owned();
        let blob_length = usize::from(self.byte() % 12);
        let e = self.vec(blob_length);
        vec![
            Value::Int32(a),
            Value::UInt64(b),
            Value::Boolean(c),
            Value::Text(d),
            Value::Blob(e),
        ]
    }
}

fn compare_tuples(a: &[Value], b: &[Value]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        match x
            .as_ref()
            .compare(y.as_ref())
            .expect("same column types compare")
        {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// Part A decodes rows whose key is fuzzed or canonical. Part B checks that the
/// composite key encoding orders like the tuples and is injective.
fn run_primary_key(data: &[u8]) -> bool {
    let definition = composite_definition();
    let layout = RowLayout::new(definition.clone());
    let sample = composite_sample();
    let rest = data.get(1..).unwrap_or(&[]);
    let accepted = if byte(data, 0) & 1 != 0 {
        let row = layout.encode(&refs(&sample)).expect("sample row encodes");
        layout
            .decode(rest, &row)
            .is_ok_and(|decoded| decoded.to_owned().is_ok())
    } else {
        let key = composite_key(&definition, &sample);
        layout
            .decode(key.as_bytes(), rest)
            .is_ok_and(|decoded| decoded.to_owned().is_ok())
    };

    let mut cursor = Cursor { data, at: 0 };
    let first = cursor.tuple();
    let second = cursor.tuple();
    let first_key = composite_key(&definition, &first);
    let second_key = composite_key(&definition, &second);
    let logical = compare_tuples(&first, &second);
    assert_eq!(
        first_key.as_bytes().cmp(second_key.as_bytes()),
        logical,
        "encoded order disagrees with value order for {first:?} and {second:?}"
    );
    assert_eq!(
        first_key.as_bytes() == second_key.as_bytes(),
        logical == Ordering::Equal,
        "primary-key encoding is not injective for {first:?} and {second:?}"
    );
    accepted
}

fn run_catalog_table(data: &[u8]) -> bool {
    let mut accepted = false;
    if let Ok(table) = Table::fuzz_decode(data) {
        let bytes = table.fuzz_encode().expect("decoded table encodes");
        assert_eq!(bytes, data, "table definition encoding is not canonical");
        accepted = true;
    }
    if let Ok(next) = Table::fuzz_next_id(data, CATALOG_IDENTITY) {
        assert_eq!(
            Table::fuzz_meta(CATALOG_IDENTITY, next),
            data,
            "catalog metadata encoding is not canonical"
        );
        accepted = true;
    }
    if let Ok(name) = Table::fuzz_name(data) {
        assert_eq!(name.as_bytes(), data, "catalog name is not canonical");
        accepted = true;
    }
    if let Ok(id) = Table::fuzz_id_value(data) {
        assert_eq!(
            id.to_le_bytes().as_slice(),
            data,
            "id encoding is not canonical"
        );
        accepted = true;
    }
    accepted
}

/// Clears the header checksum and, when the marker fits, the commit marker.
fn fix_batch(bytes: &mut [u8]) {
    if bytes.len() < WAL_BATCH_HEADER {
        return;
    }
    let checksum = crc32c(&bytes[..60]);
    bytes[60..64].copy_from_slice(&checksum.to_le_bytes());
    let count = u32::from_le_bytes([bytes[56], bytes[57], bytes[58], bytes[59]]) as usize;
    if !(1..=wal::MAX_BATCH_PAGES).contains(&count) {
        return;
    }
    let marker = WAL_BATCH_HEADER + count * FRAME_LEN;
    if bytes.len() >= marker + COMMIT_LEN {
        let checksum = crc32c(&bytes[..marker]);
        bytes[marker..marker + 4].copy_from_slice(b"PNWC");
        bytes[marker + 4..marker + 8].copy_from_slice(&checksum.to_le_bytes());
    }
}

fn run_wal_batch(data: &[u8]) -> bool {
    let mut bytes = data.to_vec();
    if byte(data, 0) & 2 != 0 {
        fix_batch(&mut bytes);
    }
    let accepted = match decode_batch(&bytes, WAL_IDENTITY) {
        Ok(BatchRead::Complete(batch)) => {
            let frames: Vec<PageFrame<'_>> = batch.frames().collect();
            let rebuilt =
                encode_batch(batch.metadata(), &frames).expect("decoded batch re-encodes");
            assert_eq!(
                rebuilt,
                bytes[..batch.encoded_len()],
                "WAL batch encoding is not canonical"
            );
            true
        }
        _ => false,
    };
    if let Some(header) = bytes.first_chunk::<{ WAL_BATCH_HEADER }>() {
        let _ = decode_batch_header(header, WAL_IDENTITY);
    }
    let prefix = &bytes[..bytes.len().min(WAL_BATCH_HEADER)];
    let _ = validate_batch_header_prefix(prefix, WAL_IDENTITY, 1, 1);
    accepted
}

fn base_image() -> PageImage {
    encode_page(
        PageId::new(BASE_PAGE).expect("base page is nonzero"),
        PageGeneration::INITIAL,
        BASE_PAYLOAD,
    )
    .expect("base payload fits a page")
}

/// Anchors holding the base image that every compact seed and target uses.
fn base_anchors() -> Anchors {
    let mut anchors = Anchors::default();
    let base = base_image();
    anchors.remember(
        [PageFrame {
            id: PageId::new(BASE_PAGE).expect("base page is nonzero"),
            image: &base,
        }]
        .into_iter(),
    );
    anchors
}

fn fix_header_checksum(bytes: &mut [u8]) {
    let checksum = crc32c(&bytes[..60]);
    bytes[60..64].copy_from_slice(&checksum.to_le_bytes());
}

fn run_wal_compact(data: &[u8]) -> bool {
    let anchors = base_anchors();
    let selector = byte(data, 0);
    let mut bytes = data.to_vec();
    if selector & 2 != 0 && bytes.len() >= WAL_BATCH_HEADER {
        fix_header_checksum(&mut bytes);
    }
    let _ = wal_delta::validate_prefix(&bytes, WAL_IDENTITY, COMPACT_FIRST_LSN, COMPACT_SEQUENCE);
    let Some(prefix) = bytes.first_chunk::<{ WAL_BATCH_HEADER }>() else {
        return false;
    };
    let Ok((metadata, total)) = wal_delta::header(prefix, WAL_IDENTITY) else {
        return false;
    };
    if bytes.len() < total {
        return false;
    }
    if selector & 2 != 0 {
        let checksum = crc32c(&bytes[..total - 4]);
        bytes[total - 4..total].copy_from_slice(&checksum.to_le_bytes());
    }
    let Ok(full) = anchors.expand(&bytes[..total], metadata) else {
        return false;
    };
    match decode_batch(&full, metadata.identity) {
        Ok(BatchRead::Complete(batch)) => {
            assert_eq!(
                batch.metadata(),
                metadata,
                "expanded batch changed metadata"
            );
            assert_eq!(
                batch.encoded_len(),
                full.len(),
                "expanded batch has trailing bytes"
            );
        }
        other => panic!("expanded compact record is not a complete batch: {other:?}"),
    }
    true
}

/// v2 anchors holding the base image, as after a first v2 batch at sequence 1.
fn v2_base_anchors() -> wal_v2::Anchors {
    let mut anchors = wal_v2::Anchors::default();
    let base = base_image();
    let mut view = anchors.writer(wal_v2::DEFAULT_ANCHOR_PAGES);
    let mut record = Vec::new();
    wal_v2::encode_staged_into(
        &mut record,
        BatchMetadata {
            transaction_id: 1,
            commit_sequence: 1,
            first_lsn: 2,
            ..COMPACT
        },
        &[PageFrame {
            id: page_id(BASE_PAGE),
            image: &base,
        }],
        &mut view,
    )
    .expect("base v2 batch encodes");
    anchors.commit(view);
    anchors
}

fn run_wal_v2(data: &[u8]) -> bool {
    let mut anchors = v2_base_anchors();
    let selector = byte(data, 0);
    let mut bytes = data.to_vec();
    if selector & 2 != 0 && bytes.len() >= wal_v2::HEADER_SIZE {
        let checksum = crc32c(&bytes[..68]);
        bytes[68..72].copy_from_slice(&checksum.to_le_bytes());
    }
    let _ = wal_v2::validate_prefix(&bytes, WAL_IDENTITY, COMPACT_FIRST_LSN, COMPACT_SEQUENCE);
    let Some(prefix) = bytes.first_chunk::<{ wal_v2::HEADER_SIZE }>() else {
        return false;
    };
    let Ok((metadata, count, total)) = wal_v2::decode_header(prefix, WAL_IDENTITY) else {
        return false;
    };
    if bytes.len() < total {
        return false;
    }
    if selector & 2 != 0 {
        let checksum = crc32c(&bytes[..total - 4]);
        bytes[total - 4..total].copy_from_slice(&checksum.to_le_bytes());
    }
    let Ok(full) = wal_v2::expand(&bytes[..total], metadata, count, &mut anchors) else {
        return false;
    };
    match decode_batch(&full, metadata.identity) {
        Ok(BatchRead::Complete(batch)) => {
            assert_eq!(batch.metadata(), metadata, "v2 expansion changed metadata");
            assert_eq!(
                batch.encoded_len(),
                full.len(),
                "v2 expansion has trailing bytes"
            );
            assert_eq!(
                batch.frames().len(),
                count,
                "v2 expansion changed the frame count"
            );
        }
        other => panic!("expanded v2 record is not a complete batch: {other:?}"),
    }
    true
}

/// Deletes its files when dropped, including on panic.
struct Cleanup(Vec<PathBuf>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

static FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

fn fuzz_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("pincore-fuzz-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp directory is writable");
        dir
    })
}

/// Input bytes are the WAL file. The same bytes, optionally padded to three
/// pages or given a valid binding page, are the recovery journal. Selector bits
/// choose the fix-ups: 2 repairs headers, 4 pads the journal.
fn run_wal_file(data: &[u8]) -> bool {
    let selector = byte(data, 0);
    let case = FILE_COUNTER.fetch_add(1, AtomicOrdering::Relaxed);
    let wal_path = fuzz_dir().join(format!("wal-{case}.pnwl"));
    let journal_path = fuzz_dir().join(format!("journal-{case}.pnwr"));
    let _cleanup = Cleanup(vec![wal_path.clone(), journal_path.clone()]);

    let mut wal = data.to_vec();
    if selector & 2 != 0 && wal.len() >= FILE_HEADER_SIZE {
        let header =
            encode_generation_header(WAL_START, b"PNWL").expect("fixture generation is valid");
        wal[..FILE_HEADER_SIZE].copy_from_slice(&header);
    }
    fs::write(&wal_path, &wal).expect("temp WAL file is writable");
    let wal_accepted = match WalFile::open(&wal_path, WAL_START) {
        Ok(mut file) => {
            let _ = file.visit_batches(WAL_START, |batch| {
                for frame in batch.frames() {
                    std::hint::black_box(frame.image.iter().fold(0u8, |acc, &b| acc ^ b));
                }
                Ok::<(), WalFileError>(())
            });
            true
        }
        Err(_) => false,
    };

    let mut journal = data.to_vec();
    if selector & 4 != 0 && journal.len() < 3 * PAGE_SIZE {
        journal.resize(3 * PAGE_SIZE, 0);
    }
    if selector & 2 != 0 && journal.len() >= PAGE_SIZE {
        let binding =
            encode_generation_header(WAL_START, b"PNWR").expect("fixture generation is valid");
        let image = encode_page(
            PageId::new(1).expect("1 is nonzero"),
            PageGeneration::INITIAL,
            &binding,
        )
        .expect("binding fits a page");
        journal[..PAGE_SIZE].copy_from_slice(&image);
    }
    fs::write(&journal_path, &journal).expect("temp journal file is writable");
    let journal_accepted = match RecoveryJournal::open(&journal_path, WAL_START) {
        Ok(journal) => {
            if let Ok(Some(boundary)) = journal.current() {
                let _ = WalFile::open_with_boundary(&wal_path, WAL_START, boundary);
            }
            true
        }
        Err(_) => false,
    };
    wal_accepted || journal_accepted
}

// ---------------------------------------------------------------------------
// Seeds. Built only through the public or crate encoders.
// ---------------------------------------------------------------------------

fn page_id(value: u64) -> PageId {
    PageId::new(value).expect("seed page ID is nonzero")
}

fn generation(value: u64) -> PageGeneration {
    PageGeneration::new(value).expect("seed generation is nonzero")
}

fn page_seeds() -> Vec<Vec<u8>> {
    vec![
        encode_page(page_id(7), generation(9), b"pin")
            .expect("seed fits")
            .to_vec(),
        encode_page(page_id(1), PageGeneration::INITIAL, b"")
            .expect("seed fits")
            .to_vec(),
        encode_page(page_id(2), generation(3), &[0xab; 4000])
            .expect("seed fits")
            .to_vec(),
        encode_page(page_id(1), generation(2), &[0x5a; MAX_PAYLOAD_SIZE])
            .expect("seed fits")
            .to_vec(),
        encode_free_slot(page_id(4), generation(5))
            .expect("seed fits")
            .to_vec(),
    ]
}

fn slotted_seeds() -> Vec<Vec<u8>> {
    let mut seeds = Vec::new();
    seeds.push(
        SlottedPage::new(8)
            .expect("minimal area")
            .as_bytes()
            .to_vec(),
    );
    let mut small = SlottedPage::new(64).expect("small area");
    for record in [&b"alpha"[..], &b"beta"[..], &b""[..]] {
        small.push(record).expect("seed record fits");
    }
    seeds.push(small.as_bytes().to_vec());

    // Insertions, deletions, and growth leave fragments and out-of-order slots.
    let mut churned = SlottedPage::new(1024).expect("churn area");
    for index in 0..24usize {
        churned
            .push(&vec![u8::try_from(index).unwrap_or(0); index * 5 % 37])
            .expect("seed record fits");
    }
    churned.delete(4).expect("slot exists");
    churned.delete(10).expect("slot exists");
    churned.update(2, &[7; 60]).expect("update fits");
    churned.insert(0, b"front").expect("insert fits");
    seeds.push(churned.as_bytes().to_vec());

    let mut wide = SlottedPage::new(4096).expect("wide area");
    for index in 0..100usize {
        wide.push(&vec![index as u8; (index * 13) % 61])
            .expect("seed record fits");
    }
    seeds.push(wide.as_bytes().to_vec());
    seeds
}

fn btree_node_seeds() -> Vec<Vec<u8>> {
    let mut pager = MemoryPager::new(256).expect("seed pager");
    let tree = BTree::create(&mut pager).expect("seed root");
    let empty_root = pager
        .read(PageRef::from_parts(page_id(1), PageGeneration::INITIAL))
        .expect("root exists")
        .to_vec();
    for index in 0..400u32 {
        let key = format!("key-{index:05}");
        let value = vec![u8::try_from(index % 251).unwrap_or(0); 40];
        tree.insert(&mut pager, key.as_bytes(), &value)
            .expect("seed insert");
    }
    let mut seeds = vec![empty_root];
    for id in 1..=256u64 {
        if let Some(id) = PageId::new(id)
            && let Ok(payload) = pager.read(PageRef::from_parts(id, PageGeneration::INITIAL))
        {
            seeds.push(payload.to_vec());
        }
    }
    seeds
}

/// Joins byte slices into one input.
fn join(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

fn row_seeds() -> Vec<Vec<u8>> {
    let mut seeds = Vec::new();
    for (index, fixture) in row_fixtures().iter().enumerate() {
        let index = u8::try_from(index).unwrap_or(0);
        let values = refs(&fixture.sample);
        let row = fixture.layout.encode(&values).expect("fixture row encodes");
        let legacy = fixture
            .layout
            .encode_legacy(&values)
            .expect("fixture row encodes");
        let key = canonical_key(fixture);
        seeds.push(join(&[&[index, 0], &row]));
        seeds.push(join(&[&[index, 0], &legacy]));
        let key_length = u8::try_from(key.len()).unwrap_or(0);
        seeds.push(join(&[&[index, 1, key_length], &key, &row]));
    }
    seeds
}

fn value_seeds() -> Vec<Vec<u8>> {
    let samples: Vec<Vec<u8>> = vec![
        vec![1],
        vec![0x85],
        (-2i16).to_le_bytes().to_vec(),
        70_000i32.to_le_bytes().to_vec(),
        i64::MIN.to_le_bytes().to_vec(),
        u64::MAX.to_le_bytes().to_vec(),
        1.5f32.to_le_bytes().to_vec(),
        f64::NEG_INFINITY.to_le_bytes().to_vec(),
        "héllo\0wörld".as_bytes().to_vec(),
        vec![0, 1, 2, 255],
    ];
    samples
        .iter()
        .enumerate()
        .map(|(index, bytes)| {
            let index = u8::try_from(index).unwrap_or(0);
            join(&[&[index], bytes])
        })
        .collect()
}

fn primary_key_seeds() -> Vec<Vec<u8>> {
    let definition = composite_definition();
    let layout = RowLayout::new(definition.clone());
    let first = composite_sample();
    let mut second = composite_sample();
    second[3] = Value::Text(String::new());
    second[4] = Value::Blob(vec![0, 0xff]);
    let row = layout.encode(&refs(&first)).expect("sample row encodes");
    let first_key = composite_key(&definition, &first);
    let second_key = composite_key(&definition, &second);
    vec![
        join(&[&[1], first_key.as_bytes()]),
        join(&[&[1], second_key.as_bytes()]),
        join(&[&[0], &row]),
    ]
}

fn catalog_seeds() -> Vec<Vec<u8>> {
    let users = Table {
        id: TableId(2),
        schema: SchemaId(1),
        name: "users".to_owned(),
        indexes: Vec::new(),
        constraints: Default::default(),
        layout: RowLayout::new(definition(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("name", DataType::Text).nullable(),
                Column::new("tier", DataType::Int32).with_default(Value::Int32(3)),
            ],
            vec![0],
        )),
    };
    let versioned = Table {
        id: TableId(5),
        schema: SchemaId(1),
        name: "_events".to_owned(),
        indexes: Vec::new(),
        constraints: Default::default(),
        layout: RowLayout::with_versions(
            definition(
                vec![
                    Column::new("id", DataType::UInt64),
                    Column::new("label", DataType::Text).nullable(),
                    Column::new("extra", DataType::Blob).with_default(Value::Blob(vec![1, 2])),
                ],
                vec![0],
            ),
            vec![2, 3],
        ),
    };
    let mut seeds = vec![
        Table::fuzz_encode(&users).expect("seed table encodes"),
        Table::fuzz_encode(&versioned).expect("seed table encodes"),
    ];
    seeds.push(Table::fuzz_meta(CATALOG_IDENTITY, 5));
    seeds.push(b"users".to_vec());
    seeds.push(9u64.to_le_bytes().to_vec());
    seeds
}

fn wal_batch_seeds() -> Vec<Vec<u8>> {
    let live = encode_page(page_id(2), PageGeneration::INITIAL, b"alpha").expect("seed fits");
    let free = encode_free_slot(page_id(5), generation(4)).expect("seed fits");
    let one = encode_batch(
        BATCH,
        &[PageFrame {
            id: page_id(2),
            image: &live,
        }],
    )
    .expect("seed batch encodes");
    let two = encode_batch(
        BATCH,
        &[
            PageFrame {
                id: page_id(2),
                image: &live,
            },
            PageFrame {
                id: page_id(5),
                image: &free,
            },
        ],
    )
    .expect("seed batch encodes");
    let trailing = join(&[&one, &two]);
    vec![one, two, trailing]
}

fn wal_compact_seeds() -> Vec<Vec<u8>> {
    let anchors = base_anchors();
    let mut seeds = Vec::new();
    for offset in [0usize, 9, 17] {
        let mut payload = BASE_PAYLOAD.to_vec();
        payload[offset] = b'#';
        let revised = encode_page(page_id(BASE_PAGE), PageGeneration::INITIAL, &payload)
            .expect("seed payload fits");
        let frames = [PageFrame {
            id: page_id(BASE_PAGE),
            image: &revised,
        }];
        let full = encode_batch(COMPACT, &frames).expect("seed batch encodes");
        if let Some(record) = anchors.encode(&full, &frames) {
            seeds.push(record);
        }
    }
    seeds
}

fn wal_v2_seeds() -> Vec<Vec<u8>> {
    let mut seeds = Vec::new();
    for offset in [0usize, 9, 17] {
        let anchors = v2_base_anchors();
        let mut payload = BASE_PAYLOAD.to_vec();
        payload[offset] = b'#';
        let revised = encode_page(page_id(BASE_PAGE), PageGeneration::INITIAL, &payload)
            .expect("seed payload fits");
        let other = encode_page(page_id(BASE_PAGE + 1), PageGeneration::INITIAL, &payload)
            .expect("seed payload fits");
        let mut view = anchors.writer(wal_v2::DEFAULT_ANCHOR_PAGES);
        let mut record = Vec::new();
        wal_v2::encode_staged_into(
            &mut record,
            COMPACT,
            &[
                PageFrame {
                    id: page_id(BASE_PAGE),
                    image: &revised,
                },
                PageFrame {
                    id: page_id(BASE_PAGE + 1),
                    image: &other,
                },
            ],
            &mut view,
        )
        .expect("seed v2 batch encodes");
        seeds.push(record);
    }
    seeds
}

const REUSE_SALT: [u8; 16] = *b"wal reuse target";

/// Acknowledged records of a salted generation, which every input follows.
fn reuse_prefix() -> Vec<u8> {
    let image = base_image();
    let frames = [PageFrame {
        id: page_id(BASE_PAGE),
        image: &image,
    }];
    let mut record = encode_batch(BATCH, &frames).expect("prefix encodes");
    Salt::from_bytes(REUSE_SALT)
        .expect("nonzero")
        .seal(&mut record);
    record
}

/// The first byte selects whether the rest is sealed as one record first, so that inputs
/// reach the checks behind the checksums.
fn run_wal_reuse(data: &[u8]) -> bool {
    let salt = Salt::from_bytes(REUSE_SALT).expect("nonzero");
    let (selector, rest) = data.split_first().unwrap_or((&0, &[]));
    let mut rest = rest.to_vec();
    if selector & 1 != 0 {
        salt.try_seal(&mut rest);
    }
    let prefix = reuse_prefix();
    let mut log = prefix.clone();
    log.extend_from_slice(&rest);
    let Ok((end, more, count)) = WalState::scan_salted_records(WAL_START, salt, &log) else {
        return false;
    };
    assert!(
        end >= prefix.len() && count >= 1,
        "an acknowledged record was dropped"
    );
    assert_eq!(
        more,
        end < log.len(),
        "bytes behind the log were not reported"
    );
    // Recovery cuts the file here. The rest of the log must read the same afterwards.
    assert_eq!(
        WalState::scan_salted_records(WAL_START, salt, &log[..end]).expect("accepted prefix"),
        (end, false, count),
    );
    count > 1
}

fn wal_reuse_seeds() -> Vec<Vec<u8>> {
    let mut seeds: Vec<Vec<u8>> = wal_v2_seeds();
    let image = base_image();
    let frames = [PageFrame {
        id: page_id(BASE_PAGE),
        image: &image,
    }];
    let next = BatchMetadata {
        transaction_id: 12,
        commit_sequence: 2,
        first_lsn: 3,
        ..BATCH
    };
    seeds.clear();
    let mut full = vec![1];
    full.extend(encode_batch(next, &frames).expect("seed encodes"));
    seeds.push(full);
    let mut anchors = wal_v2::Anchors::default();
    let mut compact = Vec::new();
    wal_v2::encode_staged_into(&mut compact, next, &frames, &mut anchors.writer(4))
        .expect("seed encodes");
    anchors.reset();
    compact.insert(0, 1);
    seeds.push(compact);
    seeds
}

fn wal_file_seeds() -> Vec<Vec<u8>> {
    let dir = scratch_dir("seed");
    let mut seeds = Vec::new();

    let plain = dir.join("plain.pnwl");
    {
        let mut wal = WalFile::create(&plain, WAL_START).expect("seed WAL creates");
        let first = encode_page(page_id(2), PageGeneration::INITIAL, b"alpha").expect("seed fits");
        let second = encode_page(page_id(3), PageGeneration::INITIAL, b"beta").expect("seed fits");
        wal.append(
            1,
            &[PageFrame {
                id: page_id(2),
                image: &first,
            }],
        )
        .expect("seed append");
        wal.append(
            2,
            &[PageFrame {
                id: page_id(3),
                image: &second,
            }],
        )
        .expect("seed append");
    }
    seeds.push(fs::read(&plain).expect("seed WAL readable"));

    // Delta records are written only after a full anchor for the same page.
    let delta = dir.join("delta.pnwl");
    {
        let mut wal = WalFile::create(&delta, WAL_START).expect("seed WAL creates");
        wal.enable_deltas();
        let base = base_image();
        let mut revised_payload = BASE_PAYLOAD.to_vec();
        revised_payload[5] = b'#';
        let revised = encode_page(
            page_id(BASE_PAGE),
            PageGeneration::INITIAL,
            &revised_payload,
        )
        .expect("seed fits");
        wal.append(
            1,
            &[PageFrame {
                id: page_id(BASE_PAGE),
                image: &base,
            }],
        )
        .expect("seed append");
        wal.append(
            2,
            &[PageFrame {
                id: page_id(BASE_PAGE),
                image: &revised,
            }],
        )
        .expect("seed append");
    }
    seeds.push(fs::read(&delta).expect("seed WAL readable"));

    // A WAL v2 generation: an anchoring image, then a delta against it.
    let v2 = dir.join("v2.pnwl");
    {
        let mut wal = WalFile::create(&v2, WAL_START).expect("seed WAL creates");
        wal.set_format(WalFormat::V2_DEFAULT).expect("v2 format");
        let base = base_image();
        let mut revised_payload = BASE_PAYLOAD.to_vec();
        revised_payload[7] = b'%';
        let revised = encode_page(
            page_id(BASE_PAGE),
            PageGeneration::INITIAL,
            &revised_payload,
        )
        .expect("seed fits");
        for (transaction, image) in [(1, &base), (2, &revised)] {
            wal.append(
                transaction,
                &[PageFrame {
                    id: page_id(BASE_PAGE),
                    image,
                }],
            )
            .expect("seed append");
        }
    }
    seeds.push(fs::read(&v2).expect("seed WAL readable"));

    let journal = dir.join("journal.pnwr");
    {
        let mut recovery = RecoveryJournal::create(&journal, WAL_START).expect("seed journal");
        recovery
            .advance(RecoveryBoundary {
                wal_end: 8324,
                commit_lsn: 2,
                commit_sequence: 1,
            })
            .expect("seed boundary");
        recovery
            .advance(RecoveryBoundary {
                wal_end: 16_600,
                commit_lsn: 3,
                commit_sequence: 2,
            })
            .expect("seed boundary");
    }
    seeds.push(fs::read(&journal).expect("seed journal readable"));

    let _ = fs::remove_dir_all(&dir);
    seeds
}

/// A fresh directory under the temp dir, for seed construction.
fn scratch_dir(kind: &str) -> PathBuf {
    let case = FILE_COUNTER.fetch_add(1, AtomicOrdering::Relaxed);
    let dir = std::env::temp_dir().join(format!("pincore-{kind}-{}-{case}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp directory is writable");
    dir
}
