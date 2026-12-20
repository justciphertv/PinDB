// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! EXPERIMENTAL single-flush commit record ("PSFW" revision 1) and its recovery scan.
//!
//! This is a research prototype used only by `pinprofile commitproto`. The engine never calls
//! it and it is not a persistent-format proposal until the owner approves one. Spec:
//! `docs/research/SINGLE_FLUSH_COMMIT.md`.
//!
//! A log file is one 512-byte header sector followed by sector-aligned, self-contained commit
//! records. A record is `header(64) | payload | trailer(16) | zero padding to 512`.

use pincore::format::crc32c;

pub const SECTOR: usize = 512;
pub const HEADER_REGION: usize = SECTOR;
pub const RECORD_HEADER: usize = 64;
pub const TRAILER: usize = 16;
/// Largest payload a record may declare; bounds allocation before any checksum is known.
pub const MAX_PAYLOAD: usize = 64 << 20;

const FILE_MAGIC: &[u8; 4] = b"PSFW";
const RECORD_MAGIC: &[u8; 4] = b"PSFR";
const TRAILER_MAGIC: &[u8; 4] = b"PSFC";
const ANCHOR_MAGIC: &[u8; 4] = b"PSFA";
const REVISION: u16 = 1;

/// Database identity and generation. The tag is stored in every record so bytes left by
/// another database or an earlier generation never validate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Identity {
    pub database_id: [u8; 16],
    pub epoch: u64,
}

impl Identity {
    pub fn tag(&self) -> u64 {
        let mut a = [0_u8; 24];
        a[..16].copy_from_slice(&self.database_id);
        a[16..].copy_from_slice(&self.epoch.to_le_bytes());
        let mut b = [0_u8; 24];
        b[..8].copy_from_slice(&self.epoch.to_le_bytes());
        b[8..].copy_from_slice(&self.database_id);
        (u64::from(crc32c(&a)) << 32) | u64::from(crc32c(&b))
    }
}

/// Where a generation starts: its first commit sequence and LSN.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Base {
    pub seq: u64,
    pub lsn: u64,
}

pub fn encode_file_header(id: Identity, base: Base) -> Vec<u8> {
    let mut out = vec![0_u8; HEADER_REGION];
    out[..4].copy_from_slice(FILE_MAGIC);
    out[4..6].copy_from_slice(&REVISION.to_le_bytes());
    out[8..24].copy_from_slice(&id.database_id);
    out[24..32].copy_from_slice(&id.epoch.to_le_bytes());
    out[32..40].copy_from_slice(&base.seq.to_le_bytes());
    out[40..48].copy_from_slice(&base.lsn.to_le_bytes());
    let crc = crc32c(&out[..48]);
    out[48..52].copy_from_slice(&crc.to_le_bytes());
    out
}

fn decode_file_header(image: &[u8]) -> Option<(Identity, Base)> {
    let head = image.get(..HEADER_REGION)?;
    if &head[..4] != FILE_MAGIC
        || head[4..6] != REVISION.to_le_bytes()
        || crc32c(&head[..48]).to_le_bytes() != head[48..52]
    {
        return None;
    }
    let mut database_id = [0; 16];
    database_id.copy_from_slice(&head[8..24]);
    Some((
        Identity {
            database_id,
            epoch: u64_at(head, 24),
        },
        Base {
            seq: u64_at(head, 32),
            lsn: u64_at(head, 40),
        },
    ))
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub fn align_up(len: usize) -> usize {
    len.div_ceil(SECTOR) * SECTOR
}

/// What a writer must know to chain the next record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Chain {
    pub next_seq: u64,
    pub next_lsn: u64,
    pub prev_crc: u32,
    /// Highest anchor sequence the writer knows is durable (0 = none).
    pub anchor_seq: u64,
}

impl Chain {
    pub fn start(base: Base) -> Self {
        Self {
            next_seq: base.seq,
            next_lsn: base.lsn,
            prev_crc: 0,
            anchor_seq: 0,
        }
    }
}

/// One transaction: `frames` are opaque `(page id, bytes)` images.
pub struct Frames<'a>(pub &'a [(u64, &'a [u8])]);

/// Encodes one self-contained commit record, sector padded, and advances `chain`.
pub fn encode_record(id: Identity, chain: &mut Chain, frames: &Frames<'_>) -> Vec<u8> {
    let payload_len: usize = frames.0.iter().map(|(_, b)| 12 + b.len()).sum();
    let content = RECORD_HEADER + payload_len + TRAILER;
    let mut out = vec![0_u8; align_up(content)];
    out[..4].copy_from_slice(RECORD_MAGIC);
    out[4..6].copy_from_slice(&REVISION.to_le_bytes());
    out[8..16].copy_from_slice(&chain.next_seq.to_le_bytes());
    out[16..24].copy_from_slice(&chain.next_lsn.to_le_bytes());
    out[24..28].copy_from_slice(&(frames.0.len() as u32).to_le_bytes());
    out[28..32].copy_from_slice(&(payload_len as u32).to_le_bytes());
    out[32..36].copy_from_slice(&chain.prev_crc.to_le_bytes());
    out[40..48].copy_from_slice(&id.tag().to_le_bytes());
    out[48..56].copy_from_slice(&chain.anchor_seq.to_le_bytes());
    let header_crc = crc32c(&out[..60]);
    out[60..64].copy_from_slice(&header_crc.to_le_bytes());
    let mut at = RECORD_HEADER;
    for (page, bytes) in frames.0 {
        out[at..at + 8].copy_from_slice(&page.to_le_bytes());
        out[at + 8..at + 12].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        out[at + 12..at + 12 + bytes.len()].copy_from_slice(bytes);
        at += 12 + bytes.len();
    }
    let body_crc = crc32c(&out[..at]);
    out[at..at + 4].copy_from_slice(TRAILER_MAGIC);
    out[at + 4..at + 8].copy_from_slice(&(content as u32).to_le_bytes());
    out[at + 8..at + 12].copy_from_slice(&body_crc.to_le_bytes());
    out[at + 12..at + 16].copy_from_slice(&(chain.next_seq as u32).to_le_bytes());
    chain.next_seq += 1;
    chain.next_lsn += frames.0.len() as u64;
    chain.prev_crc = body_crc;
    out
}

/// A record that passed every check.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Commit {
    pub seq: u64,
    pub first_lsn: u64,
    pub frames: u32,
    pub offset: usize,
    pub content_len: usize,
    pub body_crc: u32,
    pub anchor_seq: u64,
}

impl Commit {
    pub fn aligned_len(&self) -> usize {
        align_up(self.content_len)
    }
}

#[derive(Debug, Eq, PartialEq)]
enum Decoded {
    Valid(Commit, u32),
    /// Every byte of the header sector is zero.
    Blank,
    /// Not a record of this database and generation (garbage, stale or foreign).
    Foreign,
    /// A header of this generation whose body is incomplete or fails its checksum.
    Torn,
}

fn decode_at(image: &[u8], offset: usize, id: Identity) -> Decoded {
    let Some(head) = image.get(offset..offset + RECORD_HEADER) else {
        return if image[offset.min(image.len())..].iter().all(|&b| b == 0) {
            Decoded::Blank
        } else {
            Decoded::Foreign
        };
    };
    if head.iter().all(|&b| b == 0) {
        return Decoded::Blank;
    }
    if &head[..4] != RECORD_MAGIC
        || head[4..6] != REVISION.to_le_bytes()
        || crc32c(&head[..60]).to_le_bytes() != head[60..64]
        || u64_at(head, 40) != id.tag()
    {
        return Decoded::Foreign;
    }
    let payload_len = u32_at(head, 28) as usize;
    let content = RECORD_HEADER + payload_len + TRAILER;
    if payload_len > MAX_PAYLOAD {
        return Decoded::Torn;
    }
    let Some(body) = image.get(offset..offset + content) else {
        return Decoded::Torn;
    };
    let t = RECORD_HEADER + payload_len;
    let seq = u64_at(head, 8);
    let body_crc = crc32c(&body[..t]);
    if &body[t..t + 4] != TRAILER_MAGIC
        || u32_at(body, t + 4) as usize != content
        || u32_at(body, t + 8) != body_crc
        || u32_at(body, t + 12) != seq as u32
    {
        return Decoded::Torn;
    }
    // Frame structure must tile the payload exactly.
    let frames = u32_at(head, 24);
    let (mut at, mut seen) = (RECORD_HEADER, 0_u32);
    while at < t {
        if at + 12 > t {
            return Decoded::Torn;
        }
        let len = u32_at(body, at + 8) as usize;
        at += 12 + len;
        seen += 1;
    }
    if at != t || seen != frames {
        return Decoded::Torn;
    }
    Decoded::Valid(
        Commit {
            seq,
            first_lsn: u64_at(head, 16),
            frames,
            offset,
            content_len: content,
            body_crc,
            anchor_seq: u64_at(head, 48),
        },
        u32_at(head, 32),
    )
}

/// The independent lost-tail anchor: two alternating checksummed sectors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Anchor {
    /// Every commit up to and including this sequence was durable when the anchor was written.
    pub seq: u64,
    pub body_crc: u32,
    pub counter: u64,
}

pub fn encode_anchor(id: Identity, anchor: Anchor) -> (usize, Vec<u8>) {
    let mut out = vec![0_u8; SECTOR];
    out[..4].copy_from_slice(ANCHOR_MAGIC);
    out[4..6].copy_from_slice(&REVISION.to_le_bytes());
    out[8..16].copy_from_slice(&id.tag().to_le_bytes());
    out[16..24].copy_from_slice(&anchor.seq.to_le_bytes());
    out[24..28].copy_from_slice(&anchor.body_crc.to_le_bytes());
    out[32..40].copy_from_slice(&anchor.counter.to_le_bytes());
    let crc = crc32c(&out[..40]);
    out[40..44].copy_from_slice(&crc.to_le_bytes());
    ((anchor.counter % 2) as usize * SECTOR, out)
}

/// Newest valid slot. A torn or foreign slot is ignored, like the recovery journal.
pub fn read_anchor(file: &[u8], id: Identity) -> Option<Anchor> {
    (0..2)
        .filter_map(|slot| {
            let s = file.get(slot * SECTOR..(slot + 1) * SECTOR)?;
            if &s[..4] != ANCHOR_MAGIC
                || crc32c(&s[..40]).to_le_bytes() != s[40..44]
                || u64_at(s, 8) != id.tag()
            {
                return None;
            }
            let anchor = Anchor {
                seq: u64_at(s, 16),
                body_crc: u32_at(s, 24),
                counter: u64_at(s, 32),
            };
            (anchor.counter % 2 == slot as u64).then_some(anchor)
        })
        .max_by_key(|a| a.counter)
}

#[derive(Debug, Eq, PartialEq)]
pub enum RecoverError {
    /// The file header is missing or invalid.
    NoHeader,
    /// Identity in the file header differs from the expected identity.
    WrongIdentity,
    /// Damage that cannot be an unacknowledged torn tail.
    Corruption(&'static str),
    /// The independent anchor names a commit the log no longer contains.
    LostAckedTail { anchor_seq: u64, last_seq: u64 },
}

#[derive(Debug, Eq, PartialEq)]
pub enum Tail {
    /// The log ends at `valid_end` with only zeros (or nothing) after it.
    Clean,
    /// An incomplete or unrecognizable region follows `valid_end`; provably unacknowledged.
    Torn,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Recovered {
    pub commits: Vec<Commit>,
    /// Offset where the next record would start (sector aligned).
    pub valid_end: usize,
    pub tail: Tail,
    pub chain: Chain,
}

/// Accepts exactly the complete, correctly chained records. `anchor` is the independent
/// lost-tail anchor, if the deployment keeps one.
pub fn recover(
    image: &[u8],
    id: Identity,
    anchor: Option<Anchor>,
) -> Result<Recovered, RecoverError> {
    let (found, base) = decode_file_header(image).ok_or(RecoverError::NoHeader)?;
    if found != id {
        return Err(RecoverError::WrongIdentity);
    }
    let mut chain = Chain::start(base);
    let mut commits: Vec<Commit> = Vec::new();
    let mut offset = HEADER_REGION;
    let mut stop = Decoded::Blank;
    while offset < image.len() {
        match decode_at(image, offset, id) {
            Decoded::Valid(commit, prev_crc)
                if commit.seq == chain.next_seq
                    && commit.first_lsn == chain.next_lsn
                    && prev_crc == chain.prev_crc =>
            {
                chain.next_seq += 1;
                chain.next_lsn += u64::from(commit.frames);
                chain.prev_crc = commit.body_crc;
                chain.anchor_seq = chain.anchor_seq.max(commit.anchor_seq);
                offset += commit.aligned_len();
                commits.push(commit);
            }
            // A genuine record of this generation that does not continue the chain.
            // An older sequence is a stale leftover; anything else is a chain break.
            Decoded::Valid(commit, _) if commit.seq < chain.next_seq => {
                stop = Decoded::Torn;
                break;
            }
            Decoded::Valid(..) => {
                return Err(RecoverError::Corruption(
                    "record does not continue the chain",
                ));
            }
            other => {
                stop = other;
                break;
            }
        }
    }
    let tail = if image[offset.min(image.len())..].iter().all(|&b| b == 0) {
        Tail::Clean
    } else {
        Tail::Torn
    };
    // Anything after the stop point that is a valid record of this generation beyond the last
    // accepted commit means a *middle* record is bad: the tail is not merely unacknowledged.
    let mut probe = (offset + SECTOR).min(image.len());
    if stop == Decoded::Blank {
        probe = offset;
    }
    let last_seq = chain.next_seq - 1;
    let mut at = probe.div_ceil(SECTOR) * SECTOR;
    while at + RECORD_HEADER <= image.len() {
        if at != offset
            && let Decoded::Valid(c, _) = decode_at(image, at, id)
            && c.seq > last_seq
        {
            return Err(RecoverError::Corruption(
                "valid record follows an invalid or missing record",
            ));
        }
        at += SECTOR;
    }
    if let Some(a) = anchor {
        if a.seq > last_seq {
            return Err(RecoverError::LostAckedTail {
                anchor_seq: a.seq,
                last_seq,
            });
        }
        if a.seq >= base.seq {
            let c = &commits[(a.seq - base.seq) as usize];
            if c.body_crc != a.body_crc {
                return Err(RecoverError::Corruption("anchor names a different history"));
            }
        }
        if chain.anchor_seq > a.seq {
            return Err(RecoverError::Corruption(
                "anchor older than the log confirms",
            ));
        }
    }
    Ok(Recovered {
        commits,
        valid_end: offset,
        tail,
        chain,
    })
}

/// Repair for an in-place (preallocated) file: zero everything after `valid_end`.
/// Idempotent, and every prefix of it recovers to the same commits.
pub fn repair_zero(image: &mut [u8], recovered: &Recovered) {
    let from = recovered.valid_end.min(image.len());
    image[from..].fill(0);
}
