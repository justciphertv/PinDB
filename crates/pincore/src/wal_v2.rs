// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! WAL batch revision 2 (rule L): compact full images and physical byte-range deltas whose
//! bases are earlier frames of the same WAL generation.
//!
//! A v2 batch carries the same metadata, LSN accounting and all-or-nothing commit marker as a
//! revision-1 batch. Recovery expands each v2 batch into the exact revision-1 encoding of the
//! same after-images before replay, so redo, boundaries and acknowledged-loss detection are
//! those of revision 1.
//!
//! Every frame states explicitly whether its image is retained as a base ("anchor") for
//! later deltas. The reader keeps exactly the anchors the log declares, so a writer and a
//! reader can never disagree about which bases exist, and the reader bounds its memory with
//! [`MAX_ANCHORS`] regardless of how the writer was configured. A checkpoint record or a new
//! generation drops every anchor. See `docs/WAL_V2.md`.

use std::{collections::HashMap, sync::Arc};

use pindb_types::{Error, PageGeneration, PageId, Result};

use crate::{
    format::{PAGE_SIZE, PageImage, crc32c, decode_slot, trusted_slot_state},
    wal::{BatchMetadata, PageFrame, WalIdentity, encode_batch, validate_metadata},
};

pub(crate) const MAGIC: &[u8; 4] = b"PNWB";
pub(crate) const REVISION: u16 = 2;
pub(crate) const HEADER_SIZE: usize = 72;
const HEADER_CRC_OFFSET: usize = 68;
const COMMIT_MAGIC: &[u8; 4] = b"PNWC";
const COMMIT_SIZE: usize = 8;
const FRAME_HEADER: usize = 12;
const CHECKSUM_OFFSET: usize = 28;

const KIND_FULL: u8 = 1;
const KIND_COMPACT: u8 = 2;
const KIND_DELTA: u8 = 3;
const FLAG_ANCHOR: u8 = 1;

/// The most anchors a reader retains for one generation (64 MiB of images). A log that
/// declares more is rejected as corrupt; writers are clamped to this.
pub const MAX_ANCHORS: usize = 8192;
/// The writer's default anchor budget: 2,048 pages, 16 MiB of retained images.
pub const DEFAULT_ANCHOR_PAGES: usize = 2048;

/// Compact images drop at least this many zero bytes, otherwise the frame is a full image.
const MIN_COMPACT_GAP: usize = 8;
/// Two differing regions closer than this are sent as one run (a run costs 4 bytes).
const RUN_MERGE_GAP: usize = 8;

/// Which WAL record format the writer emits. Readers accept every format.
/// [`TransactionConfig::default`](crate::TransactionConfig) uses [`Self::DEFAULT_NEW`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WalFormat {
    /// Revision-1 batches of full page images.
    V1,
    /// Revision-2 batches: compact images and byte deltas against earlier frames of the same
    /// generation. Builds before WAL v2 reject such a log with `UnsupportedFormat(2)`.
    /// `anchor_pages` bounds the images kept as delta bases (1 through [`MAX_ANCHORS`]).
    V2 { anchor_pages: usize },
}

impl Default for WalFormat {
    fn default() -> Self {
        Self::DEFAULT_NEW
    }
}

impl WalFormat {
    /// WAL v2 with the default anchor budget.
    pub const V2_DEFAULT: Self = Self::V2 {
        anchor_pages: DEFAULT_ANCHOR_PAGES,
    };

    /// The format a default [`TransactionConfig`](crate::TransactionConfig) writes: WAL v2 with
    /// the default anchor budget (ADR 0034), or revision 1 under the qualification-only
    /// `test-legacy-formats` feature.
    pub const DEFAULT_NEW: Self = if cfg!(feature = "test-legacy-formats") {
        Self::V1
    } else {
        Self::V2_DEFAULT
    };

    pub(crate) fn validate(self) -> Result<()> {
        match self {
            Self::V1 => Ok(()),
            Self::V2 { anchor_pages } if (1..=MAX_ANCHORS).contains(&anchor_pages) => Ok(()),
            Self::V2 { .. } => Err(Error::LimitExceeded),
        }
    }

    pub(crate) fn anchor_pages(self) -> Option<usize> {
        match self {
            Self::V1 => None,
            Self::V2 { anchor_pages } => Some(anchor_pages.clamp(1, MAX_ANCHORS)),
        }
    }
}

#[derive(Clone, Debug)]
struct Anchor {
    image: Arc<PageImage>,
    generation: PageGeneration,
    live: bool,
}

/// The anchors of the active generation, shared cheaply with a prepared group.
#[derive(Clone, Debug, Default)]
pub(crate) struct Anchors {
    map: Arc<HashMap<PageId, Anchor>>,
}

impl Anchors {
    pub(crate) fn reset(&mut self) {
        if !self.map.is_empty() {
            self.map = Arc::default();
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.map.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Starts a writer view whose changes reach `self` only through [`Self::commit`].
    pub(crate) fn writer(&self, limit: usize) -> WriterAnchors {
        WriterAnchors {
            base: Arc::clone(&self.map),
            overlay: HashMap::new(),
            added: 0,
            limit: limit.min(MAX_ANCHORS),
        }
    }

    /// Applies a writer view after its bytes are durable.
    pub(crate) fn commit(&mut self, writer: WriterAnchors) {
        let WriterAnchors { base, overlay, .. } = writer;
        drop(base);
        if overlay.is_empty() {
            return;
        }
        let map = Arc::make_mut(&mut self.map);
        map.extend(overlay);
    }
}

/// A prepared group's view: the generation's anchors plus the frames it has encoded.
#[derive(Debug)]
pub(crate) struct WriterAnchors {
    base: Arc<HashMap<PageId, Anchor>>,
    overlay: HashMap<PageId, Anchor>,
    added: usize,
    limit: usize,
}

impl WriterAnchors {
    fn get(&self, id: PageId) -> Option<&Anchor> {
        self.overlay.get(&id).or_else(|| self.base.get(&id))
    }

    fn tracks(&self, id: PageId) -> bool {
        self.overlay.contains_key(&id) || self.base.contains_key(&id)
    }

    /// Whether one more page fits, counting `pending` new anchors of the batch being encoded.
    fn room_with(&self, pending: usize) -> bool {
        self.base.len() + self.added + pending < self.limit
    }
}

/// Appends one v2 batch for staged after-images to `out` and records its anchors in
/// `anchors`. The frames must be images this process staged, in ascending page order.
/// On error nothing is appended and `anchors` is unchanged.
pub(crate) fn encode_staged_into(
    out: &mut Vec<u8>,
    metadata: BatchMetadata,
    frames: &[PageFrame<'_>],
    anchors: &mut WriterAnchors,
) -> Result<()> {
    validate_metadata(metadata, frames.len())?;
    let mut states = Vec::new();
    states
        .try_reserve_exact(frames.len())
        .map_err(|_| Error::LimitExceeded)?;
    let mut previous: Option<PageId> = None;
    for frame in frames {
        if previous.is_some_and(|previous| previous >= frame.id) {
            return Err(Error::Corruption(
                "WAL page IDs must be strictly increasing",
            ));
        }
        states.push(trusted_slot_state(frame.image, frame.id)?);
        previous = Some(frame.id);
    }
    let start = out.len();
    // Deltas are usually far smaller; reserve for compact images and let the vector grow.
    out.try_reserve(HEADER_SIZE + frames.len() * (FRAME_HEADER + PAGE_SIZE / 2) + COMMIT_SIZE)
        .map_err(|_| Error::LimitExceeded)?;
    out.resize(start + HEADER_SIZE, 0);
    let mut updates = Vec::new();
    updates
        .try_reserve_exact(frames.len())
        .map_err(|_| Error::LimitExceeded)?;
    let mut added = 0;
    for (frame, &(generation, live)) in frames.iter().zip(&states) {
        let image = frame.image;
        let frame_start = out.len();
        out.extend_from_slice(&frame.id.get().to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        let body_start = out.len();
        let tracked = anchors.tracks(frame.id);
        let delta = anchors.get(frame.id).is_some_and(|base| {
            base.generation == generation
                && base.live == live
                && encode_delta(out, &base.image, image, PAGE_SIZE)
        });
        let delta_len = out.len() - body_start;
        let gap = if delta && delta_must_win(image, delta_len) {
            (0, 0)
        } else {
            longest_zero_run(image)
        };
        let compact = gap.1 >= MIN_COMPACT_GAP;
        let kind;
        if delta && (!compact || delta_len < 4 + PAGE_SIZE - gap.1) {
            kind = KIND_DELTA;
        } else {
            out.truncate(body_start);
            if compact {
                let (gap_start, gap_length) = gap;
                let heap = PAGE_SIZE - gap_start - gap_length;
                out.extend_from_slice(&(gap_start as u16).to_le_bytes());
                out.extend_from_slice(&(heap as u16).to_le_bytes());
                out.extend_from_slice(&image[..gap_start]);
                out.extend_from_slice(&image[gap_start + gap_length..]);
                kind = KIND_COMPACT;
            } else {
                out.extend_from_slice(image);
                kind = KIND_FULL;
            }
        }
        let anchor = kind == KIND_DELTA || tracked || anchors.room_with(added);
        if anchor && !tracked {
            added += 1;
        }
        let body_length = out.len() - body_start;
        out[frame_start + 8] = kind;
        out[frame_start + 9] = if anchor { FLAG_ANCHOR } else { 0 };
        out[frame_start + 10..frame_start + 12].copy_from_slice(
            &u16::try_from(body_length)
                .expect("frame body fits u16")
                .to_le_bytes(),
        );
        if anchor {
            updates.push((
                frame.id,
                Anchor {
                    image: Arc::new(*image),
                    generation,
                    live,
                },
            ));
        }
    }
    let body_length = out.len() - start - HEADER_SIZE;
    let header = encode_header(metadata, frames.len(), body_length)?;
    out[start..start + HEADER_SIZE].copy_from_slice(&header);
    let marker = commit_marker(&out[start..]);
    out.extend_from_slice(&marker);
    anchors.added += added;
    anchors.overlay.extend(updates);
    Ok(())
}

/// A compact frame beating or tying a delta of length D must remove at
/// least PAGE_SIZE + 4 - D consecutive zeros. For D <= one quarter page,
/// every such gap spans the entire middle half. A nonzero probe there
/// rules it out. Inconclusive probes still take the full scan.
fn delta_must_win(image: &PageImage, len: usize) -> bool {
    let quarter = PAGE_SIZE / 4;
    len <= quarter
        && [quarter, 2 * quarter, 3 * quarter - 8]
            .into_iter()
            .any(|at| image[at..at + 8] != [0; 8])
}

/// The longest run of zero bytes after the page header, as (start, length).
fn longest_zero_run(image: &PageImage) -> (usize, usize) {
    let words = image.as_chunks::<8>().0;
    let (mut best, mut best_length) = (0, 0);
    let mut index = 4; // The 32-byte page header is never zero-filled.
    while index < words.len() {
        if words[index] != [0; 8] {
            index += 1;
            continue;
        }
        let first = index;
        while index < words.len() && words[index] == [0; 8] {
            index += 1;
        }
        let (mut start, mut end) = (first * 8, index * 8);
        while start > 32 && image[start - 1] == 0 {
            start -= 1;
        }
        while end < PAGE_SIZE && image[end] == 0 {
            end += 1;
        }
        if end - start > best_length {
            (best, best_length) = (start, end - start);
        }
    }
    (best, best_length)
}

/// Words compared at once while [`encode_delta`] looks for the next difference.
const SKIP_WORDS: usize = 8;

/// Appends `checksum, checksum, count, runs` turning `base` into `target`, and returns
/// whether that body is smaller than `limit` bytes. On `false` the caller truncates.
fn encode_delta(out: &mut Vec<u8>, base: &PageImage, target: &PageImage, limit: usize) -> bool {
    let body_start = out.len();
    out.extend_from_slice(&base[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4]);
    out.extend_from_slice(&target[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4]);
    out.extend_from_slice(&[0; 2]);
    let (base_words, target_words) = (base.as_chunks::<8>().0, target.as_chunks::<8>().0);
    let mut runs: u16 = 0;
    let mut word = 0;
    let mut pending: Option<(usize, usize)> = None;
    let flush = |out: &mut Vec<u8>, (start, end): (usize, usize)| {
        out.extend_from_slice(&(start as u16).to_le_bytes());
        out.extend_from_slice(&((end - start) as u16).to_le_bytes());
        out.extend_from_slice(&target[start..end]);
    };
    while word < base_words.len() {
        // Most of a changed page is unchanged: skip equal 64-byte blocks in one comparison
        // before looking at single words. The runs found are the same either way.
        if word % SKIP_WORDS == 0
            && let Some(block) = base_words.get(word..word + SKIP_WORDS)
            && block == &target_words[word..word + SKIP_WORDS]
        {
            word += SKIP_WORDS;
            continue;
        }
        if base_words[word] == target_words[word] {
            word += 1;
            continue;
        }
        let first = word;
        while word < base_words.len() && base_words[word] != target_words[word] {
            word += 1;
        }
        let (mut start, mut end) = (first * 8, word * 8);
        while base[start] == target[start] {
            start += 1;
        }
        while base[end - 1] == target[end - 1] {
            end -= 1;
        }
        pending = match pending {
            Some((previous_start, previous_end)) if start - previous_end < RUN_MERGE_GAP => {
                Some((previous_start, end))
            }
            Some(previous) => {
                flush(out, previous);
                runs += 1;
                if out.len() - body_start >= limit {
                    return false;
                }
                Some((start, end))
            }
            None => Some((start, end)),
        };
    }
    let Some(last) = pending else {
        // Identical images still need a record; an empty delta is not allowed.
        return false;
    };
    flush(out, last);
    runs += 1;
    out[body_start + 8..body_start + 10].copy_from_slice(&runs.to_le_bytes());
    out.len() - body_start < limit
}

fn encode_header(
    metadata: BatchMetadata,
    count: usize,
    body_length: usize,
) -> Result<[u8; HEADER_SIZE]> {
    let body_length = u32::try_from(body_length).map_err(|_| Error::LimitExceeded)?;
    let mut header = [0; HEADER_SIZE];
    header[..4].copy_from_slice(MAGIC);
    header[4..6].copy_from_slice(&REVISION.to_le_bytes());
    header[8..24].copy_from_slice(&metadata.identity.database_id);
    header[24..32].copy_from_slice(&metadata.identity.epoch.to_le_bytes());
    header[32..40].copy_from_slice(&metadata.transaction_id.to_le_bytes());
    header[40..48].copy_from_slice(&metadata.commit_sequence.to_le_bytes());
    header[48..56].copy_from_slice(&metadata.first_lsn.to_le_bytes());
    header[56..60].copy_from_slice(&(count as u32).to_le_bytes());
    header[60..64].copy_from_slice(&body_length.to_le_bytes());
    let checksum = crc32c(&header[..HEADER_CRC_OFFSET]);
    header[HEADER_CRC_OFFSET..].copy_from_slice(&checksum.to_le_bytes());
    Ok(header)
}

fn commit_marker(bytes: &[u8]) -> [u8; COMMIT_SIZE] {
    let mut marker = [0; COMMIT_SIZE];
    marker[..4].copy_from_slice(COMMIT_MAGIC);
    marker[4..].copy_from_slice(&crc32c(bytes).to_le_bytes());
    marker
}

/// True when the first bytes of a record are a revision-2 batch header.
pub(crate) fn is_v2(prefix: &[u8]) -> bool {
    prefix.len() >= 6 && &prefix[..4] == MAGIC && prefix[4..6] == REVISION.to_le_bytes()
}

/// Decodes a complete v2 header: (metadata, frame count, total record length).
pub(crate) fn decode_header(
    header: &[u8; HEADER_SIZE],
    expected: WalIdentity,
) -> Result<(BatchMetadata, usize, usize)> {
    if !is_v2(header) {
        return Err(Error::Corruption("invalid WAL v2 batch magic"));
    }
    if crc32c(&header[..HEADER_CRC_OFFSET]).to_le_bytes() != header[HEADER_CRC_OFFSET..] {
        return Err(Error::Corruption("WAL v2 header checksum mismatch"));
    }
    if header[6..8] != [0; 2] || header[64..68] != [0; 4] {
        return Err(Error::Corruption("nonzero WAL v2 header flags"));
    }
    let metadata = BatchMetadata {
        identity: WalIdentity {
            database_id: header[8..24].try_into().expect("fixed field"),
            epoch: u64::from_le_bytes(header[24..32].try_into().expect("fixed field")),
        },
        transaction_id: u64::from_le_bytes(header[32..40].try_into().expect("fixed field")),
        commit_sequence: u64::from_le_bytes(header[40..48].try_into().expect("fixed field")),
        first_lsn: u64::from_le_bytes(header[48..56].try_into().expect("fixed field")),
    };
    if metadata.identity != expected {
        return Err(Error::Corruption("WAL database identity or epoch mismatch"));
    }
    let count = u32::from_le_bytes(header[56..60].try_into().expect("fixed field")) as usize;
    validate_metadata(metadata, count)?;
    let body = u32::from_le_bytes(header[60..64].try_into().expect("fixed field")) as usize;
    if body < count * (FRAME_HEADER + 1) || body > count * (FRAME_HEADER + PAGE_SIZE) {
        return Err(Error::Corruption("invalid WAL v2 body length"));
    }
    Ok((metadata, count, HEADER_SIZE + body + COMMIT_SIZE))
}

/// Checks that a torn v2 header prefix can begin a batch at the expected position. Fields
/// whose bytes are incomplete (transaction id, count, length, checksum) are not judged.
pub(crate) fn validate_prefix(
    prefix: &[u8],
    identity: WalIdentity,
    first_lsn: u64,
    commit_sequence: u64,
) -> Result<()> {
    let metadata = BatchMetadata {
        identity,
        transaction_id: 1,
        commit_sequence,
        first_lsn,
    };
    let expected = encode_header(metadata, 1, FRAME_HEADER + PAGE_SIZE)?;
    let known = prefix.len().min(HEADER_SIZE);
    let fixed = [0..32, 40..56, 64..68];
    for range in fixed {
        let end = range.end.min(known);
        if range.start < end && prefix[range.start..end] != expected[range.start..end] {
            return Err(Error::Corruption("invalid WAL v2 batch header prefix"));
        }
    }
    if known == HEADER_SIZE {
        let header: &[u8; HEADER_SIZE] = prefix[..HEADER_SIZE].try_into().expect("fixed size");
        decode_header(header, identity)?;
    }
    Ok(())
}

/// Reader-side anchors: applies a complete v2 record and returns its revision-1 encoding.
/// The anchors change only when the whole record is valid.
pub(crate) fn expand(
    record: &[u8],
    metadata: BatchMetadata,
    count: usize,
    anchors: &mut Anchors,
) -> Result<Vec<u8>> {
    let (body, marker) = record
        .split_last_chunk::<COMMIT_SIZE>()
        .ok_or(Error::Corruption("truncated WAL v2 batch"))?;
    if commit_marker(body) != *marker {
        return Err(Error::Corruption("WAL v2 commit marker mismatch"));
    }
    let mut cursor = body
        .get(HEADER_SIZE..)
        .ok_or(Error::Corruption("truncated WAL v2 batch"))?;
    let mut images: Vec<(PageId, Box<PageImage>)> = Vec::new();
    images
        .try_reserve_exact(count)
        .map_err(|_| Error::LimitExceeded)?;
    let mut updates: Vec<(PageId, Option<Anchor>)> = Vec::new();
    updates
        .try_reserve_exact(count)
        .map_err(|_| Error::LimitExceeded)?;
    let mut previous: Option<PageId> = None;
    for _ in 0..count {
        let (frame_header, rest) = cursor
            .split_first_chunk::<FRAME_HEADER>()
            .ok_or(Error::Corruption("truncated WAL v2 frame"))?;
        let id = PageId::new(u64::from_le_bytes(frame_header[..8].try_into().unwrap()))
            .ok_or(Error::Corruption("zero WAL page ID"))?;
        if previous.is_some_and(|previous| previous >= id) {
            return Err(Error::Corruption(
                "WAL page IDs must be strictly increasing",
            ));
        }
        previous = Some(id);
        let (kind, flags) = (frame_header[8], frame_header[9]);
        if flags & !FLAG_ANCHOR != 0 {
            return Err(Error::Corruption("unknown WAL v2 frame flags"));
        }
        let length = u16::from_le_bytes([frame_header[10], frame_header[11]]) as usize;
        if length > rest.len() {
            return Err(Error::Corruption("truncated WAL v2 frame body"));
        }
        let (frame_body, rest) = rest.split_at(length);
        cursor = rest;
        let mut image = Box::new([0; PAGE_SIZE]);
        match kind {
            KIND_FULL => {
                if length != PAGE_SIZE {
                    return Err(Error::Corruption("invalid WAL v2 full frame length"));
                }
                image.copy_from_slice(frame_body);
            }
            KIND_COMPACT => expand_compact(frame_body, &mut image)?,
            KIND_DELTA => {
                if flags & FLAG_ANCHOR == 0 {
                    return Err(Error::Corruption("WAL v2 delta frame is not an anchor"));
                }
                let base = anchors
                    .map
                    .get(&id)
                    .ok_or(Error::Corruption("WAL v2 delta without a base image"))?;
                expand_delta(frame_body, &base.image, &mut image)?;
            }
            _ => return Err(Error::Corruption("unknown WAL v2 frame kind")),
        }
        let slot = decode_slot(image.as_slice(), id)?;
        let (generation, live) = (slot.generation, slot.payload.is_some());
        if kind == KIND_DELTA {
            let base = anchors.map.get(&id).expect("checked above");
            if base.generation != generation || base.live != live {
                return Err(Error::Corruption("WAL v2 delta changes page allocation"));
            }
        }
        let anchor = (flags & FLAG_ANCHOR != 0).then(|| Anchor {
            image: Arc::new(*image),
            generation,
            live,
        });
        updates.push((id, anchor));
        images.push((id, image));
    }
    if !cursor.is_empty() {
        return Err(Error::Corruption("WAL v2 body length mismatch"));
    }
    let after = updates.iter().fold(anchors.map.len(), |len, (id, anchor)| {
        match (anchors.map.contains_key(id), anchor.is_some()) {
            (false, true) => len + 1,
            (true, false) => len - 1,
            _ => len,
        }
    });
    if after > MAX_ANCHORS {
        return Err(Error::Corruption(
            "WAL v2 generation declares too many anchors",
        ));
    }
    let frames: Vec<PageFrame<'_>> = images
        .iter()
        .map(|(id, image)| PageFrame { id: *id, image })
        .collect();
    let expanded = encode_batch(metadata, &frames)?;
    let map = Arc::make_mut(&mut anchors.map);
    for (id, anchor) in updates {
        match anchor {
            Some(anchor) => {
                map.insert(id, anchor);
            }
            None => {
                map.remove(&id);
            }
        }
    }
    Ok(expanded)
}

fn expand_compact(body: &[u8], image: &mut PageImage) -> Result<()> {
    let (lengths, bytes) = body
        .split_first_chunk::<4>()
        .ok_or(Error::Corruption("truncated WAL v2 compact frame"))?;
    let head = u16::from_le_bytes([lengths[0], lengths[1]]) as usize;
    let heap = u16::from_le_bytes([lengths[2], lengths[3]]) as usize;
    if head < 32 || head + heap >= PAGE_SIZE || bytes.len() != head + heap {
        return Err(Error::Corruption("invalid WAL v2 compact frame extent"));
    }
    image[..head].copy_from_slice(&bytes[..head]);
    image[head..PAGE_SIZE - heap].fill(0);
    image[PAGE_SIZE - heap..].copy_from_slice(&bytes[head..]);
    Ok(())
}

fn expand_delta(body: &[u8], base: &PageImage, image: &mut PageImage) -> Result<()> {
    let (prefix, mut runs) = body
        .split_first_chunk::<10>()
        .ok_or(Error::Corruption("truncated WAL v2 delta frame"))?;
    if base[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4] != prefix[..4] {
        return Err(Error::Corruption("WAL v2 delta base checksum mismatch"));
    }
    let count = u16::from_le_bytes([prefix[8], prefix[9]]);
    if count == 0 {
        return Err(Error::Corruption("empty WAL v2 delta frame"));
    }
    image.copy_from_slice(base);
    let mut previous_end = 0;
    for _ in 0..count {
        let (run, rest) = runs
            .split_first_chunk::<4>()
            .ok_or(Error::Corruption("truncated WAL v2 delta run"))?;
        let start = u16::from_le_bytes([run[0], run[1]]) as usize;
        let length = u16::from_le_bytes([run[2], run[3]]) as usize;
        let end = start + length;
        if length == 0 || start < previous_end || end > PAGE_SIZE || length > rest.len() {
            return Err(Error::Corruption("invalid WAL v2 delta run extent"));
        }
        image[start..end].copy_from_slice(&rest[..length]);
        runs = &rest[length..];
        previous_end = end;
    }
    if !runs.is_empty() {
        return Err(Error::Corruption("WAL v2 delta frame length mismatch"));
    }
    if image[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4] != prefix[4..8] {
        return Err(Error::Corruption("WAL v2 delta target checksum mismatch"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
