// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Isolated WAL-representation prototype (Phase 13.6B). Nothing here is used by the engine and
//! nothing is written in a new format: the harness runs real workloads through the production
//! engine with `CheckpointPolicy::MANUAL`, then reads the production full-page WAL back and
//! re-encodes every committed page frame offline in candidate representations:
//!
//! - `full`: today's frame, 8-byte page id plus the 8 KiB image.
//! - `compact`: a full image with the slotted area's free gap (and a free slot's zero payload)
//!   elided. Needs no base page.
//! - `bytes`: changed byte ranges against a base image (gaps under 8 bytes merged), excluding the
//!   checksum field, which replay recomputes and checks.
//! - `slots`: page-local record operations (insert, delete, replace at a slot) plus the node
//!   header, against a base image. Replay re-runs the operations through `SlottedPage` and is
//!   only usable where it reproduces the target bytes exactly; the harness counts how often.
//! - `hybrid`: the smallest usable representation per frame.
//!
//! Every non-full representation is replayed and compared byte for byte with the logged full
//! image (differential replay); a mismatch other than an expected `slots` layout difference is
//! an error.
//!
//! Base rules. `log` (anchored in the log, today's publication path): the first frame of a page
//! after a checkpoint must be a full image (`compact` qualifies), later frames may be deltas
//! against the page's previous frame. `ckpt` (anchored in the checkpointed tree, which needs
//! deferred tree writes and a torn-write-safe checkpoint; see the research note): any frame may
//! be a delta against the page's image at the last checkpoint or its previous frame. A
//! checkpoint is simulated every `PINPROFILE_CKPT_EVERY` commits (comma list, default `1,8,40`).
//!
//! Workloads (`PINPROFILE_WORKLOADS`, comma list): `seq512`, `scat128`, `scat512`, `clus512`,
//! `upd_small`, `upd_large`, `del512`, `entropy512`, `varlen512`, `sql_indexed`, `sql_plain`.
//! `PINPROFILE_ROWS` (default 100000) rows are loaded first; `PINPROFILE_COMMITS` (default 40)
//! measured commits follow. `PINPROFILE_DUMP=<dir>` also writes each workload's compact images to
//! `<dir>/dump-<workload>.bin` (u32 length prefix each) for offline compression tests.

use std::{
    collections::HashMap,
    env, fs,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

use pincore::{
    btree::BufferPoolConfig,
    database::{CheckpointPolicy, Database, TransactionConfig},
    format::{PAGE_SIZE, crc32c},
    relational::{RelationalDatabase, Value},
    slotted::SlottedPage,
    wal::{BatchRead, WalIdentity, decode_batch},
};
use pinsql::Session;

use crate::fixture::{BenchResult, files, max_pages};

const FILE_HEADER: usize = 52;
const BATCH_HEADER: usize = 64;
const MARKER: usize = 8;
const FRAME: usize = 8 + PAGE_SIZE;
/// Page header 32 bytes, node header 24 bytes, then the slotted area.
const NODE_AT: usize = 32;
const AREA_AT: usize = NODE_AT + 24;
const AREA_SIZE: usize = 8136;
const CRC_AT: usize = 28;
const GAP_MERGE: usize = 8;

type Image = Box<[u8; PAGE_SIZE]>;
/// Page images at the last checkpoint, and the measured batches after it.
type History = (HashMap<u64, Image>, Vec<Vec<Frame>>);

fn manual(cache_mib: usize) -> TransactionConfig {
    TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: cache_mib << 20,
            ..BufferPoolConfig::default()
        },
        checkpoint: CheckpointPolicy::MANUAL,
        ..TransactionConfig::default()
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn key(id: u64) -> [u8; 8] {
    id.to_be_bytes()
}

/// Runs `workload` and returns the WAL offset where measured commits start.
fn run_raw(dir: &Path, workload: &str, rows: u64, commits: u64) -> BenchResult<u64> {
    let (tree, wal, start) = files(dir, workload)?;
    let db = Database::create(&tree, &wal, max_pages(rows * 8), start, manual(16))?;
    let mut id = 0;
    while id < rows {
        let mut tx = db.begin_write()?;
        for r in id..(id + 1000).min(rows) {
            tx.put(&key(r * 2), &[7; 80])?;
        }
        tx.commit()?;
        id += 1000;
    }
    let boundary = fs::metadata(&wal)?.len();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut next = rows * 2;
    for c in 0..commits {
        let mut tx = db.begin_write()?;
        match workload {
            "seq512" => {
                for _ in 0..512 {
                    tx.put(&key(next), &[7; 80])?;
                    next += 2;
                }
            }
            "scat128" | "scat512" | "entropy512" | "varlen512" => {
                let n = if workload == "scat128" { 128 } else { 512 };
                for _ in 0..n {
                    let k = rng.below(rows) * 2 + 1;
                    let value: Vec<u8> = match workload {
                        "entropy512" => (0..80).map(|_| rng.next() as u8).collect(),
                        "varlen512" => vec![9; 8 + rng.below(600) as usize],
                        _ => vec![7; 80],
                    };
                    tx.put(&key(k), &value)?;
                }
            }
            "clus512" => {
                for _ in 0..32 {
                    let base = rng.below(rows - 16) * 2 + 1;
                    for i in 0..16 {
                        tx.put(&key(base + i * 2), &[7; 80])?;
                    }
                }
            }
            "upd_small" => {
                for _ in 0..512 {
                    let k = rng.below(rows) * 2;
                    let mut value = [7; 80];
                    value[..8].copy_from_slice(&(c + 1).to_le_bytes());
                    tx.put(&key(k), &value)?;
                }
            }
            "upd_large" => {
                for _ in 0..128 {
                    tx.put(&key(rng.below(rows) * 2), &[3; 1000])?;
                }
            }
            "del512" => {
                for _ in 0..512 {
                    tx.delete(&key(rng.below(rows) * 2))?;
                }
            }
            other => return Err(format!("unknown workload {other}").into()),
        }
        tx.commit()?;
    }
    db.shutdown()?;
    Ok(boundary)
}

fn int(v: u64) -> Value {
    Value::Int64(i64::try_from(v).expect("fits i64"))
}

/// The idxbench insert fixture: `items` has a unique and two secondary indexes, `plain` none.
fn run_sql(dir: &Path, workload: &str, rows: u64, commits: u64) -> BenchResult<u64> {
    let (tree, wal, start) = files(dir, workload)?;
    let db = RelationalDatabase::create(
        &tree,
        &wal,
        usize::try_from(rows + 16_384)?,
        start,
        manual(16),
    )?;
    let table = if workload == "sql_indexed" {
        "items"
    } else {
        "plain"
    };
    let groups = 1000;
    let mut s = Session::new(&db);
    s.execute(
        &format!(
            "CREATE TABLE {table} (id BIGINT PRIMARY KEY, email TEXT NOT NULL, \
             grp BIGINT NOT NULL, score BIGINT NOT NULL, note TEXT NOT NULL)"
        ),
        &[],
    )?;
    if table == "items" {
        s.execute("CREATE UNIQUE INDEX by_email ON items (email)", &[])?;
        s.execute("CREATE INDEX by_grp_score ON items (grp, score)", &[])?;
        s.execute("CREATE INDEX by_score ON items (score)", &[])?;
    }
    let mut insert = s.prepare(&format!("INSERT INTO {table} VALUES ($1, $2, $3, $4, $5)"))?;
    let mut row = |s: &mut Session<'_>, id: u64, score: u64| {
        let params = [
            int(id),
            Value::Text(format!("u{id:08}@x.test")),
            int(id % groups),
            int(score),
            Value::Text("indexed-fixture-row-note".to_owned()),
        ];
        s.execute_prepared(&mut insert, &params).map(|_| ())
    };
    let mut id = 0;
    while id < rows {
        s.execute("BEGIN", &[])?;
        for r in id..(id + 200).min(rows) {
            row(&mut s, r, r * 7919 % rows)?;
        }
        s.execute("COMMIT", &[])?;
        id += 200;
    }
    let boundary = fs::metadata(&wal)?.len();
    let mut next = rows * 2;
    for _ in 0..commits {
        s.execute("BEGIN", &[])?;
        for _ in 0..500 {
            row(&mut s, next, next)?;
            next += 1;
        }
        s.execute("COMMIT", &[])?;
    }
    drop(insert);
    drop(s);
    db.shutdown()?;
    Ok(boundary)
}

/// One logged frame: page id and its full after-image.
struct Frame {
    id: u64,
    image: Image,
}

/// Streams a WAL file. Frames of batches that start before `boundary` (the load phase) are
/// folded into the latest image per page, the checkpoint state the measured commits start from;
/// only the measured batches are kept. Memory is one image per page plus the measured frames.
/// Checkpoint records reset nothing here: the harness never checkpoints, so the file holds the
/// full page history.
fn read_wal(path: &Path, boundary: u64) -> BenchResult<History> {
    use std::io::{BufReader, Read};
    let mut file = BufReader::with_capacity(1 << 20, fs::File::open(path)?);
    let mut header = [0u8; FILE_HEADER];
    file.read_exact(&mut header)?;
    let mut at = FILE_HEADER as u64;
    let (mut latest, mut measured) = (HashMap::new(), Vec::new());
    let mut bytes = Vec::new();
    loop {
        let mut head = [0u8; BATCH_HEADER];
        if file.read_exact(&mut head).is_err() {
            break;
        }
        if &head[..4] == b"PNWK" {
            at += BATCH_HEADER as u64;
            continue;
        }
        if &head[..4] != b"PNWB" {
            return Err(format!("unexpected WAL record at {at}").into());
        }
        let count = u32::from_le_bytes(head[56..60].try_into()?) as usize;
        let len = BATCH_HEADER + count * FRAME + MARKER;
        bytes.clear();
        bytes.extend_from_slice(&head);
        bytes.resize(len, 0);
        if file.read_exact(&mut bytes[BATCH_HEADER..]).is_err() {
            break;
        }
        let identity = WalIdentity {
            database_id: head[8..24].try_into()?,
            epoch: u64::from_le_bytes(head[24..32].try_into()?),
        };
        let BatchRead::Complete(batch) = decode_batch(&bytes, identity)? else {
            break;
        };
        if at < boundary {
            for f in batch.frames() {
                latest.insert(f.id.get(), Box::new(*f.image));
            }
        } else {
            measured.push(
                batch
                    .frames()
                    .map(|f| Frame {
                        id: f.id.get(),
                        image: Box::new(*f.image),
                    })
                    .collect(),
            );
        }
        at += len as u64;
    }
    Ok((latest, measured))
}

fn live(image: &[u8; PAGE_SIZE]) -> bool {
    image[6] == 1
}

fn generation(image: &[u8; PAGE_SIZE]) -> &[u8] {
    &image[16..24]
}

fn area(image: &[u8; PAGE_SIZE]) -> Option<SlottedPage> {
    let length = u32::from_le_bytes(image[24..28].try_into().ok()?) as usize;
    if !live(image) || length != 24 + AREA_SIZE {
        return None;
    }
    SlottedPage::decode(&image[AREA_AT..AREA_AT + AREA_SIZE]).ok()
}

// ---------- compact full image ----------

/// Page header and node header, slotted header and directory, then the heap. A free slot keeps
/// only its 32-byte header. Format: id, u16 head length, u16 heap length, bytes.
fn encode_compact(id: u64, image: &[u8; PAGE_SIZE], out: &mut Vec<u8>) {
    out.extend_from_slice(&id.to_le_bytes());
    let (head, heap) = if !live(image) {
        (32, 0)
    } else if area(image).is_some() {
        let slots = u16::from_le_bytes([image[AREA_AT], image[AREA_AT + 1]]) as usize;
        let heap_start = u16::from_le_bytes([image[AREA_AT + 2], image[AREA_AT + 3]]) as usize;
        (AREA_AT + 8 + 4 * slots, AREA_SIZE - heap_start)
    } else {
        let end = image.iter().rposition(|&b| b != 0).map_or(32, |p| p + 1);
        (end.max(32), 0)
    };
    out.extend_from_slice(&(head as u16).to_le_bytes());
    out.extend_from_slice(&(heap as u16).to_le_bytes());
    out.extend_from_slice(&image[..head]);
    out.extend_from_slice(&image[PAGE_SIZE - heap..]);
}

fn decode_compact(bytes: &[u8]) -> Option<(u64, Image)> {
    let id = u64::from_le_bytes(bytes.get(..8)?.try_into().ok()?);
    let head = u16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?) as usize;
    let heap = u16::from_le_bytes(bytes.get(10..12)?.try_into().ok()?) as usize;
    if head + heap > PAGE_SIZE || bytes.len() != 12 + head + heap {
        return None;
    }
    let mut image: Image = Box::new([0; PAGE_SIZE]);
    image[..head].copy_from_slice(&bytes[12..12 + head]);
    image[PAGE_SIZE - heap..].copy_from_slice(&bytes[12 + head..]);
    verify(&image)?;
    Some((id, image))
}

fn verify(image: &[u8; PAGE_SIZE]) -> Option<()> {
    let mut covered = Vec::with_capacity(PAGE_SIZE - 4);
    covered.extend_from_slice(&image[..CRC_AT]);
    covered.extend_from_slice(&image[CRC_AT + 4..]);
    (crc32c(&covered).to_le_bytes() == image[CRC_AT..CRC_AT + 4]).then_some(())
}

// ---------- byte-range delta ----------

/// id, base checksum, target checksum, u16 run count, runs of (u16 offset, u16 length, bytes).
/// The checksum field is not diffed; replay recomputes the page checksum and compares it with
/// the target checksum, and checks the base checksum before applying anything.
fn encode_bytes(id: u64, base: &[u8; PAGE_SIZE], target: &[u8; PAGE_SIZE], out: &mut Vec<u8>) {
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&base[CRC_AT..CRC_AT + 4]);
    out.extend_from_slice(&target[CRC_AT..CRC_AT + 4]);
    let count_at = out.len();
    out.extend_from_slice(&[0; 2]);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < PAGE_SIZE {
        if (CRC_AT..CRC_AT + 4).contains(&i) || base[i] == target[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i < PAGE_SIZE && !(CRC_AT..CRC_AT + 4).contains(&i) && base[i] != target[i] {
            i += 1;
        }
        match runs.last_mut() {
            Some((s, e)) if start - *e < GAP_MERGE && !(*e..start).contains(&CRC_AT) => {
                let _ = s;
                *e = i;
            }
            _ => runs.push((start, i)),
        }
    }
    for &(s, e) in &runs {
        out.extend_from_slice(&(s as u16).to_le_bytes());
        out.extend_from_slice(&((e - s) as u16).to_le_bytes());
        out.extend_from_slice(&target[s..e]);
    }
    out[count_at..count_at + 2].copy_from_slice(&(runs.len() as u16).to_le_bytes());
}

/// The same encoding as [`encode_bytes`], finding changed runs 8 bytes at a time: equal words
/// are skipped with one comparison, so cost follows the number of changed words, not the page.
fn encode_bytes_fast(id: u64, base: &[u8; PAGE_SIZE], target: &[u8; PAGE_SIZE], out: &mut Vec<u8>) {
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&base[CRC_AT..CRC_AT + 4]);
    out.extend_from_slice(&target[CRC_AT..CRC_AT + 4]);
    let count_at = out.len();
    out.extend_from_slice(&[0; 2]);
    let (bw, tw) = (base.as_chunks::<8>().0, target.as_chunks::<8>().0);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for (w, (x, y)) in bw.iter().zip(tw).enumerate() {
        if x == y {
            continue;
        }
        for b in 0..8 {
            let i = w * 8 + b;
            if (CRC_AT..CRC_AT + 4).contains(&i) || x[b] == y[b] {
                continue;
            }
            open = match open {
                Some((s, e)) if i == e => Some((s, i + 1)),
                Some((s, e)) if i - e < GAP_MERGE && !(e..i).contains(&CRC_AT) => Some((s, i + 1)),
                Some(run) => {
                    runs.push(run);
                    Some((i, i + 1))
                }
                None => Some((i, i + 1)),
            };
        }
    }
    runs.extend(open);
    for &(s, e) in &runs {
        out.extend_from_slice(&(s as u16).to_le_bytes());
        out.extend_from_slice(&((e - s) as u16).to_le_bytes());
        out.extend_from_slice(&target[s..e]);
    }
    out[count_at..count_at + 2].copy_from_slice(&(runs.len() as u16).to_le_bytes());
}

fn apply_bytes(bytes: &[u8], base: &[u8; PAGE_SIZE]) -> Option<Image> {
    if bytes.get(8..12)? != &base[CRC_AT..CRC_AT + 4] {
        return None;
    }
    let mut image: Image = Box::new(*base);
    let target_crc: [u8; 4] = bytes.get(12..16)?.try_into().ok()?;
    let count = u16::from_le_bytes(bytes.get(16..18)?.try_into().ok()?);
    let mut at = 18;
    for _ in 0..count {
        let s = u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize;
        let l = u16::from_le_bytes(bytes.get(at + 2..at + 4)?.try_into().ok()?) as usize;
        let run = bytes.get(at + 4..at + 4 + l)?;
        image.get_mut(s..s + l)?.copy_from_slice(run);
        at += 4 + l;
    }
    if at != bytes.len() {
        return None;
    }
    image[CRC_AT..CRC_AT + 4].copy_from_slice(&target_crc);
    verify(&image)?;
    Some(image)
}

// ---------- slot-level operations ----------

fn record_key(record: &[u8]) -> &[u8] {
    let len = u16::from_le_bytes([record[0], record[1]]) as usize;
    &record[2..(2 + len).min(record.len())]
}

/// id, base checksum, target checksum, 24-byte node header (when changed, flag byte first),
/// then ops: tag (1 delete, 2 insert, 3 replace), u16 slot, and for insert/replace u16 length
/// and the record. Returns None for pages that are not B+ tree nodes.
fn encode_slots(
    id: u64,
    base: &[u8; PAGE_SIZE],
    target: &[u8; PAGE_SIZE],
    out: &mut Vec<u8>,
) -> Option<()> {
    let (b, t) = (area(base)?, area(target)?);
    if generation(base) != generation(target) {
        return None;
    }
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&base[CRC_AT..CRC_AT + 4]);
    out.extend_from_slice(&target[CRC_AT..CRC_AT + 4]);
    if base[NODE_AT..AREA_AT] == target[NODE_AT..AREA_AT] {
        out.push(0);
    } else {
        out.push(1);
        out.extend_from_slice(&target[NODE_AT..AREA_AT]);
    }
    let (br, tr): (Vec<&[u8]>, Vec<&[u8]>) = (b.iter().collect(), t.iter().collect());
    let (mut i, mut j, mut slot) = (0, 0, 0u16);
    while i < br.len() || j < tr.len() {
        let order = match (br.get(i), tr.get(j)) {
            (Some(x), Some(y)) => record_key(x).cmp(record_key(y)),
            (Some(_), None) => std::cmp::Ordering::Less,
            _ => std::cmp::Ordering::Greater,
        };
        match order {
            std::cmp::Ordering::Equal => {
                if br[i] != tr[j] {
                    out.push(3);
                    out.extend_from_slice(&slot.to_le_bytes());
                    out.extend_from_slice(&(tr[j].len() as u16).to_le_bytes());
                    out.extend_from_slice(tr[j]);
                }
                i += 1;
                j += 1;
                slot += 1;
            }
            std::cmp::Ordering::Less => {
                out.push(1);
                out.extend_from_slice(&slot.to_le_bytes());
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                out.push(2);
                out.extend_from_slice(&slot.to_le_bytes());
                out.extend_from_slice(&(tr[j].len() as u16).to_le_bytes());
                out.extend_from_slice(tr[j]);
                j += 1;
                slot += 1;
            }
        }
    }
    Some(())
}

/// Replays slot operations through `SlottedPage`. Returns the page and whether its bytes match
/// the logged checksum (exact physical replay).
fn apply_slots(bytes: &[u8], base: &[u8; PAGE_SIZE]) -> Option<(Image, bool)> {
    let mut page = area(base)?;
    if bytes.get(8..12)? != &base[CRC_AT..CRC_AT + 4] {
        return None;
    }
    let target_crc: [u8; 4] = bytes.get(12..16)?.try_into().ok()?;
    let mut image: Image = Box::new(*base);
    let mut at = 17;
    if *bytes.get(16)? == 1 {
        image[NODE_AT..AREA_AT].copy_from_slice(bytes.get(17..41)?);
        at = 41;
    }
    while at < bytes.len() {
        let tag = bytes[at];
        let slot = u16::from_le_bytes(bytes.get(at + 1..at + 3)?.try_into().ok()?) as usize;
        at += 3;
        if tag == 1 {
            page.delete(slot).ok()?;
            continue;
        }
        let len = u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize;
        let record = bytes.get(at + 2..at + 2 + len)?;
        at += 2 + len;
        match tag {
            2 => page.insert(slot, record).ok()?,
            3 => page.update(slot, record).ok()?,
            _ => return None,
        }
    }
    image[AREA_AT..AREA_AT + AREA_SIZE].copy_from_slice(page.as_bytes());
    let mut covered = Vec::with_capacity(PAGE_SIZE - 4);
    covered.extend_from_slice(&image[..CRC_AT]);
    covered.extend_from_slice(&image[CRC_AT + 4..]);
    let exact = crc32c(&covered).to_le_bytes() == target_crc;
    image[CRC_AT..CRC_AT + 4].copy_from_slice(&target_crc);
    Some((image, exact))
}

/// Logical equality of two node pages: same node header and record list.
fn same_records(a: &[u8; PAGE_SIZE], b: &[u8; PAGE_SIZE]) -> bool {
    match (area(a), area(b)) {
        (Some(x), Some(y)) => a[NODE_AT..AREA_AT] == b[NODE_AT..AREA_AT] && x.iter().eq(y.iter()),
        _ => false,
    }
}

// ---------- analysis ----------

#[derive(Default)]
struct Totals {
    commits: u64,
    frames: u64,
    alloc_frames: u64,
    free_frames: u64,
    full: u64,
    compact: u64,
    bytes_chain: u64,
    slots_chain: u64,
    slots_frames: u64,
    slots_exact: u64,
    slots_logical: u64,
    /// Per base rule and checkpoint interval: (rule, every, hybrid bytes, compact frames used).
    hybrid: Vec<(&'static str, u64, u64, u64)>,
    encode_full: Duration,
    encode_compact: Duration,
    encode_bytes: Duration,
    encode_bytes_fast: Duration,
    encode_slots: Duration,
    replay_compact: Duration,
    replay_bytes: Duration,
    replay_slots: Duration,
}

/// Size of the smallest usable delta of `target` against `base`, or None.
fn best_delta(id: u64, base: &[u8; PAGE_SIZE], target: &[u8; PAGE_SIZE]) -> Option<usize> {
    if !live(base) || !live(target) || generation(base) != generation(target) {
        return None;
    }
    let mut buf = Vec::new();
    encode_bytes(id, base, target, &mut buf);
    let mut best = buf.len();
    buf.clear();
    if encode_slots(id, base, target, &mut buf).is_some()
        && apply_slots(&buf, base).is_some_and(|(_, exact)| exact)
    {
        best = best.min(buf.len());
    }
    Some(best)
}

fn analyse(
    checkpoint: HashMap<u64, Image>,
    measured: &[Vec<Frame>],
    every: &[u64],
    dump: Option<&mut fs::File>,
) -> BenchResult<Totals> {
    let mut t = Totals::default();
    let mut dump = dump;
    let mut buf = Vec::with_capacity(FRAME);
    // Representation sizes and the differential replay check, deltas against the previous frame.
    let mut previous = checkpoint.clone();
    for frames in measured {
        t.commits += 1;
        for f in frames {
            t.frames += 1;
            t.full += FRAME as u64;
            let started = Instant::now();
            buf.clear();
            buf.extend_from_slice(&f.id.to_le_bytes());
            buf.extend_from_slice(&f.image[..]);
            t.encode_full += started.elapsed();

            let started = Instant::now();
            buf.clear();
            encode_compact(f.id, &f.image, &mut buf);
            t.encode_compact += started.elapsed();
            t.compact += buf.len() as u64;
            if let Some(file) = dump.as_deref_mut() {
                file.write_all(&(buf.len() as u32).to_le_bytes())?;
                file.write_all(&buf)?;
            }
            let started = Instant::now();
            let replayed = decode_compact(&buf);
            t.replay_compact += started.elapsed();
            match replayed {
                Some((id, image)) if id == f.id && image[..] == f.image[..] => {}
                _ => return Err(format!("compact replay mismatch, page {}", f.id).into()),
            }

            let base = previous.get(&f.id);
            let fresh = base.is_none_or(|b| !live(b) || generation(b) != generation(&f.image));
            if !live(&f.image) {
                t.free_frames += 1;
            } else if fresh {
                t.alloc_frames += 1;
            }
            if let Some(base) = base.filter(|_| !fresh && live(&f.image)) {
                let started = Instant::now();
                buf.clear();
                encode_bytes(f.id, base, &f.image, &mut buf);
                t.encode_bytes += started.elapsed();
                t.bytes_chain += buf.len() as u64;
                let mut fast = Vec::with_capacity(buf.len());
                let started = Instant::now();
                encode_bytes_fast(f.id, base, &f.image, &mut fast);
                t.encode_bytes_fast += started.elapsed();
                if fast != buf {
                    return Err(format!("word-wise delta differs, page {}", f.id).into());
                }
                let started = Instant::now();
                let replayed = apply_bytes(&buf, base);
                t.replay_bytes += started.elapsed();
                if replayed.is_none_or(|image| image[..] != f.image[..]) {
                    return Err(format!("byte-delta replay mismatch, page {}", f.id).into());
                }

                let started = Instant::now();
                buf.clear();
                let encoded = encode_slots(f.id, base, &f.image, &mut buf).is_some();
                t.encode_slots += started.elapsed();
                if encoded {
                    t.slots_frames += 1;
                    t.slots_chain += buf.len() as u64;
                    let started = Instant::now();
                    let replayed = apply_slots(&buf, base);
                    t.replay_slots += started.elapsed();
                    match replayed {
                        Some((image, true)) => {
                            if image[..] != f.image[..] {
                                return Err(format!(
                                    "slot replay checksum collision, page {}",
                                    f.id
                                )
                                .into());
                            }
                            t.slots_exact += 1;
                            t.slots_logical += 1;
                        }
                        Some((image, false)) if same_records(&image, &f.image) => {
                            t.slots_logical += 1;
                        }
                        _ => {}
                    }
                }
            }
            previous.insert(f.id, f.image.clone());
        }
    }
    // Hybrid sizes under each base rule and checkpoint interval.
    for &k in every {
        for rule in ["log", "ckpt"] {
            let mut anchor = checkpoint.clone(); // page image at the last simulated checkpoint
            let mut prev = checkpoint.clone();
            let mut touched: HashMap<u64, ()> = HashMap::new();
            let (mut total, mut compact_used) = (0u64, 0u64);
            for (n, frames) in measured.iter().enumerate() {
                if (n as u64).is_multiple_of(k) {
                    anchor = prev.clone();
                    touched.clear();
                }
                total += (BATCH_HEADER + MARKER) as u64;
                for f in frames {
                    buf.clear();
                    encode_compact(f.id, &f.image, &mut buf);
                    let compact = buf.len();
                    let first = touched.insert(f.id, ()).is_none();
                    let mut best = compact;
                    let allowed = rule == "ckpt" || !first;
                    if allowed && live(&f.image) {
                        if let Some(d) = prev.get(&f.id).and_then(|b| best_delta(f.id, b, &f.image))
                        {
                            best = best.min(d);
                        }
                        if rule == "ckpt"
                            && let Some(d) = anchor
                                .get(&f.id)
                                .and_then(|b| best_delta(f.id, b, &f.image))
                        {
                            best = best.min(d);
                        }
                    }
                    if best == compact {
                        compact_used += 1;
                    }
                    total += best as u64;
                    prev.insert(f.id, f.image.clone());
                }
            }
            t.hybrid.push((rule, k, total, compact_used));
        }
    }
    Ok(t)
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let rows: u64 = env::var("PINPROFILE_ROWS").map_or(Ok(100_000), |v| v.parse())?;
    let commits: u64 = env::var("PINPROFILE_COMMITS").map_or(Ok(40), |v| v.parse())?;
    let every: Vec<u64> = match env::var("PINPROFILE_CKPT_EVERY") {
        Ok(list) => list.split(',').map(str::parse).collect::<Result<_, _>>()?,
        Err(_) => vec![1, 8, 40],
    };
    let dump = env::var("PINPROFILE_DUMP")
        .ok()
        .map(std::path::PathBuf::from);
    let workloads: Vec<String> = match env::var("PINPROFILE_WORKLOADS") {
        Ok(list) => list.split(',').map(str::to_owned).collect(),
        Err(_) => [
            "seq512",
            "scat128",
            "scat512",
            "clus512",
            "upd_small",
            "upd_large",
            "del512",
            "entropy512",
            "varlen512",
            "sql_indexed",
            "sql_plain",
        ]
        .map(str::to_owned)
        .to_vec(),
    };
    println!(
        "workload,rows,commits,frames_per_commit,alloc_frames,free_frames,full_bytes_per_commit,\
         compact_bytes_per_commit,bytes_delta_per_frame,slots_delta_per_frame,slots_frames,\
         slots_exact,slots_logical,encode_full_ns_per_frame,encode_compact_ns_per_frame,\
         encode_bytes_ns_per_frame,encode_bytes_fast_ns_per_frame,encode_slots_ns_per_frame,replay_compact_ns_per_frame,\
         replay_bytes_ns_per_frame,replay_slots_ns_per_frame,hybrid"
    );
    for workload in &workloads {
        let started = Instant::now();
        let boundary = if workload.starts_with("sql_") {
            run_sql(scratch, workload, rows, commits)?
        } else {
            run_raw(scratch, workload, rows, commits)?
        };
        let (checkpoint, measured) = read_wal(&scratch.join(workload).join("wal"), boundary)?;
        let mut file = match &dump {
            Some(dir) => Some(fs::File::create(dir.join(format!("dump-{workload}.bin")))?),
            None => None,
        };
        let t = analyse(checkpoint, &measured, &every, file.as_mut())?;
        let per = |d: Duration, n: u64| d.as_nanos() as f64 / n.max(1) as f64;
        let delta_frames = t.frames - t.alloc_frames - t.free_frames;
        let hybrid: Vec<String> = t
            .hybrid
            .iter()
            .map(|(rule, k, total, compact)| {
                format!("{rule}@{k}={}/{compact}", total / t.commits.max(1))
            })
            .collect();
        println!(
            "{workload},{rows},{},{:.1},{},{},{},{},{:.0},{:.0},{},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{}",
            t.commits,
            t.frames as f64 / t.commits.max(1) as f64,
            t.alloc_frames,
            t.free_frames,
            (t.full + (BATCH_HEADER + MARKER) as u64 * t.commits) / t.commits.max(1),
            (t.compact + (BATCH_HEADER + MARKER) as u64 * t.commits) / t.commits.max(1),
            t.bytes_chain as f64 / delta_frames.max(1) as f64,
            t.slots_chain as f64 / t.slots_frames.max(1) as f64,
            t.slots_frames,
            t.slots_exact,
            t.slots_logical,
            per(t.encode_full, t.frames),
            per(t.encode_compact, t.frames),
            per(t.encode_bytes, delta_frames),
            per(t.encode_bytes_fast, delta_frames),
            per(t.encode_slots, t.slots_frames),
            per(t.replay_compact, t.frames),
            per(t.replay_bytes, delta_frames),
            per(t.replay_slots, t.slots_frames),
            hybrid.join(" "),
        );
        eprintln!(
            "# {workload} done in {:.1}s",
            started.elapsed().as_secs_f64()
        );
        fs::remove_dir_all(scratch.join(workload))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(records: &[&[u8]], generation_byte: u8) -> Image {
        let mut area = SlottedPage::new(AREA_SIZE).unwrap();
        for r in records {
            area.push(r).unwrap();
        }
        let mut payload = vec![0u8; 24 + AREA_SIZE];
        payload[0] = 1;
        payload[24..].copy_from_slice(area.as_bytes());
        let id = pindb_types::PageId::new(5).unwrap();
        let generation = pindb_types::PageGeneration::new(u64::from(generation_byte)).unwrap();
        Box::new(pincore::format::encode_page(id, generation, &payload).unwrap())
    }

    fn rec(k: u8, v: &[u8]) -> Vec<u8> {
        let mut r = vec![1, 0, k];
        r.extend_from_slice(v);
        r
    }

    #[test]
    fn every_representation_replays_exactly_or_is_rejected() {
        let (a, b, c) = (rec(1, b"one"), rec(3, b"three"), rec(5, b"five"));
        let base = page(&[&a, &b, &c], 1);
        let (b2, d) = (rec(3, b"THREE"), rec(4, b"four"));
        let target = page(&[&a, &b2, &d, &c], 1);
        let mut buf = Vec::new();
        encode_compact(5, &target, &mut buf);
        assert_eq!(decode_compact(&buf).unwrap().1[..], target[..]);
        buf.clear();
        encode_bytes(5, &base, &target, &mut buf);
        assert_eq!(apply_bytes(&buf, &base).unwrap()[..], target[..]);
        let mut fast = Vec::new();
        encode_bytes_fast(5, &base, &target, &mut fast);
        assert_eq!(fast, buf);
        buf.clear();
        encode_slots(5, &base, &target, &mut buf).unwrap();
        let (replayed, _) = apply_slots(&buf, &base).unwrap();
        assert!(same_records(&replayed, &target));
    }

    #[test]
    fn deltas_reject_a_wrong_or_torn_base_and_every_truncation() {
        let (a, b) = (rec(1, b"one"), rec(2, b"two"));
        let base = page(&[&a], 1);
        let target = page(&[&a, &b], 1);
        let mut buf = Vec::new();
        encode_bytes(5, &base, &target, &mut buf);
        let mut torn = base.clone();
        torn[4000] ^= 0xff; // base content changed without its checksum: replay must not pass
        assert!(apply_bytes(&buf, &torn).is_none_or(|image| image[..] != target[..]));
        assert!(apply_bytes(&buf, &target).is_none(), "wrong base checksum");
        for cut in 0..buf.len() {
            assert!(
                apply_bytes(&buf[..cut], &base).is_none(),
                "truncated at {cut}"
            );
        }
        let mut compact = Vec::new();
        encode_compact(5, &target, &mut compact);
        for cut in 0..compact.len() {
            assert!(
                decode_compact(&compact[..cut]).is_none(),
                "compact truncated at {cut}"
            );
        }
        let mut flipped = compact.clone();
        let last = flipped.len() - 1;
        flipped[last] ^= 1;
        assert!(decode_compact(&flipped).is_none(), "corrupt compact image");
    }

    #[test]
    fn deltas_across_a_generation_change_are_refused() {
        let a = rec(1, b"one");
        let base = page(&[&a], 1);
        let reused = page(&[&a], 2);
        assert!(best_delta(5, &base, &reused).is_none());
    }
}
