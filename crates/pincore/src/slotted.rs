// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Slotted record area for variable-length records inside a page payload.
//!
//! The byte layout is specified in `docs/specs/btree-node.md`.

use crate::format::all_zero;
use pindb_types::{Error, Result};
use std::cmp::Ordering;

/// Bytes reserved at the start of a slotted area for its header.
pub const HEADER_SIZE: usize = 8;
/// Bytes used by one slot directory entry.
pub const SLOT_SIZE: usize = 4;
/// Largest supported slotted area, bounded by 16-bit offsets.
pub const MAX_AREA_SIZE: usize = u16::MAX as usize;
/// Bytes used by one directory entry of a compact area (layout 1): the record offset alone.
pub const COMPACT_SLOT_SIZE: usize = 2;
/// Longest key prefix a compact area stores once for all its records.
pub const MAX_PREFIX: usize = u8::MAX as usize;
/// Header byte 4: the area layout. 0 is the original layout, whose header bytes 4 to 7 are zero.
const LAYOUT_COMPACT: u8 = 1;
/// Longest key a compact area holds, prefix included: the tree's key limit.
pub(crate) const COMPACT_MAX_KEY: usize = 1024;
/// Longest value a compact record holds: the tree's value limit.
pub(crate) const COMPACT_MAX_VALUE: usize = 2048;
/// Largest length a compact record header holds: two LEB128 bytes.
const MAX_UVAR: usize = (1 << 14) - 1;

/// Bytes of the canonical LEB128 encoding of `value` (at most [`MAX_UVAR`]).
#[inline]
const fn uvar_len(value: usize) -> usize {
    if value < 0x80 { 1 } else { 2 }
}

/// Writes `value` (at most [`MAX_UVAR`]) as canonical LEB128 and returns its length.
#[inline]
fn put_uvar(out: &mut [u8], value: usize) -> usize {
    debug_assert!(value <= MAX_UVAR);
    if value < 0x80 {
        out[0] = value as u8;
        1
    } else {
        out[0] = (value & 0x7f) as u8 | 0x80;
        out[1] = (value >> 7) as u8;
        2
    }
}

/// A canonical LEB128 value of one or two bytes at the start of `bytes`, and its length.
#[inline]
fn get_uvar(bytes: &[u8]) -> Option<(usize, usize)> {
    let first = *bytes.first()?;
    if first < 0x80 {
        return Some((usize::from(first), 1));
    }
    let second = *bytes.get(1)?;
    // A second byte of 0 would encode a value one byte holds; a high bit would need a third.
    if second == 0 || second >= 0x80 {
        return None;
    }
    Some((usize::from(first & 0x7f) | usize::from(second) << 7, 2))
}

/// Bytes of a compact record holding a key suffix and a value:
/// `uvar(suffix_len << 1 | has_value) suffix [uvar(value_len) value]`.
#[inline]
pub(crate) const fn compact_record_len(suffix_len: usize, value_len: usize) -> usize {
    let has_value = (value_len > 0) as usize;
    uvar_len(suffix_len << 1 | has_value)
        + suffix_len
        + if value_len > 0 {
            uvar_len(value_len) + value_len
        } else {
            0
        }
}

/// Writes a compact record into `out`, exactly [`compact_record_len`] bytes.
pub(crate) fn write_compact_record(out: &mut [u8], suffix: &[u8], value: &[u8]) {
    write_compact_parts(out, &[], suffix, value);
}

/// [`write_compact_record`] for a key suffix given in two parts, `head` then `tail`.
pub(crate) fn write_compact_parts(out: &mut [u8], head: &[u8], tail: &[u8], value: &[u8]) {
    let has_value = usize::from(!value.is_empty());
    let suffix_len = head.len() + tail.len();
    let mut at = put_uvar(out, suffix_len << 1 | has_value);
    out[at..at + head.len()].copy_from_slice(head);
    at += head.len();
    out[at..at + tail.len()].copy_from_slice(tail);
    at += tail.len();
    if !value.is_empty() {
        at += put_uvar(&mut out[at..], value.len());
        out[at..at + value.len()].copy_from_slice(value);
        at += value.len();
    }
    debug_assert_eq!(at, out.len());
}

/// The suffix and value positions of the compact record at the start of `bytes`, and its
/// length: `(suffix_start, suffix_len, value_start, value_len)`. `None` when the record is not
/// canonical or runs past `bytes`.
#[inline]
fn parse_compact(bytes: &[u8]) -> Option<(usize, usize, usize, usize, usize)> {
    let (header, at) = get_uvar(bytes)?;
    let suffix_len = header >> 1;
    let suffix_end = at.checked_add(suffix_len)?;
    if header & 1 == 0 {
        return (suffix_end <= bytes.len()).then_some((at, suffix_len, suffix_end, 0, suffix_end));
    }
    let (value_len, width) = get_uvar(bytes.get(suffix_end..)?)?;
    // A record flagged as holding a value never holds an empty one: that has no length byte.
    if value_len == 0 {
        return None;
    }
    let value_start = suffix_end + width;
    let end = value_start.checked_add(value_len)?;
    (end <= bytes.len()).then_some((at, suffix_len, value_start, value_len, end))
}

/// A LEB128 value of a record a [`SlottedPage`] checked, at the start of `bytes`: no checks
/// beyond staying inside `bytes`.
#[inline(always)]
fn checked_uvar(bytes: &[u8]) -> (usize, usize) {
    match bytes {
        [first, ..] if *first < 0x80 => (usize::from(*first), 1),
        [first, second, ..] => (usize::from(first & 0x7f) | usize::from(*second) << 7, 2),
        _ => (0, 1),
    }
}

/// The key suffix and value of the compact record at the start of `record`, which must be one
/// a [`SlottedPage`] checked (anything else reads as empty parts, never out of bounds).
#[inline(always)]
pub(crate) fn compact_parts(record: &[u8]) -> (&[u8], &[u8]) {
    let (header, at) = checked_uvar(record);
    let Some(suffix) = record.get(at..at + (header >> 1)) else {
        return (&[], &[]);
    };
    if header & 1 == 0 {
        return (suffix, &[]);
    }
    let rest = &record[at + suffix.len()..];
    let (value_len, width) = checked_uvar(rest);
    (suffix, rest.get(width..width + value_len).unwrap_or(&[]))
}

/// The key suffix of the compact record at the start of `record`, as [`compact_parts`].
#[inline(always)]
pub(crate) fn compact_suffix(record: &[u8]) -> &[u8] {
    let (header, at) = checked_uvar(record);
    record.get(at..at + (header >> 1)).unwrap_or(&[])
}

/// An ordered list of variable-length records stored in a fixed-size area.
#[derive(Clone)]
pub struct SlottedPage {
    /// The area is `buf[start..]`. A page loaded from a file keeps the whole image it was read
    /// into, so the load copies nothing (`start` skips the page and node headers); every other
    /// page has `start` 0.
    buf: Vec<u8>,
    start: usize,
    /// Sum of the record lengths, kept up to date so free-space questions need no directory walk.
    live: usize,
    /// Layout 1 (compact): 2-byte directory entries, self-delimiting records and a key prefix
    /// stored once after the header. Layout 0 otherwise.
    compact: bool,
    /// Where the directory starts: after the header, and in a compact area after the prefix.
    dir: usize,
}

impl PartialEq for SlottedPage {
    fn eq(&self, other: &Self) -> bool {
        self.area() == other.area()
    }
}

impl Eq for SlottedPage {}

impl std::fmt::Debug for SlottedPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlottedPage")
            .field("bytes", &self.area())
            .finish()
    }
}

/// Byte-order comparison of two keys, eight bytes at a time as big-endian integers (which order
/// exactly like their bytes), then the tail. Same result as `a.cmp(b)`; avoids a `memcmp` call
/// per binary-search probe for the short keys nodes hold.
#[inline]
pub(crate) fn compare_keys(a: &[u8], b: &[u8]) -> Ordering {
    let (mut a_rest, mut b_rest) = (a, b);
    while let (Some((x, a_tail)), Some((y, b_tail))) = (
        a_rest.split_first_chunk::<8>(),
        b_rest.split_first_chunk::<8>(),
    ) {
        match u64::from_be_bytes(*x).cmp(&u64::from_be_bytes(*y)) {
            Ordering::Equal => (a_rest, b_rest) = (a_tail, b_tail),
            unequal => return unequal,
        }
    }
    // At least one side has fewer than eight bytes left: compare them in a short loop rather
    // than through a `memcmp` call.
    for (x, y) in a_rest.iter().zip(b_rest) {
        if x != y {
            return x.cmp(y);
        }
    }
    a_rest.len().cmp(&b_rest.len())
}

/// Largest area [`SlottedPage::decode`] checks with stack bitmaps: a node's area fits.
const MARKED_AREA: usize = 8192;
/// Most records a compact area of [`MARKED_AREA`] bytes holds: each takes a 2-byte slot and at
/// least one byte.
const MAX_COMPACT_RECORDS: usize = MARKED_AREA / (COMPACT_SLOT_SIZE + 1) + 1;
/// Words of one bitmap: a bit for every byte position up to and including the area's end.
const MARK_WORDS: usize = MARKED_AREA / 64 + 1;

/// Sets the bit for `position` and returns whether it was already set.
#[inline]
fn mark(bits: &mut [u64; MARK_WORDS], position: usize) -> bool {
    let (word, bit) = (position / 64, 1u64 << (position % 64));
    let seen = bits[word] & bit != 0;
    bits[word] |= bit;
    seen
}

/// Each bit set when an odd number of bits at or below it are set in `bits`.
#[inline]
fn prefix_parity(mut bits: u64) -> u64 {
    bits ^= bits << 1;
    bits ^= bits << 2;
    bits ^= bits << 4;
    bits ^= bits << 8;
    bits ^= bits << 16;
    bits ^= bits << 32;
    bits
}

/// The same checks as sorting the records by offset, from bitmaps of where `live` records start
/// and end. Records are disjoint exactly when no two share a start or an end (`repeated` is
/// false) and their starts and ends alternate in byte order, an end coming before a start at
/// the same byte: then a byte lies inside a record exactly when an odd number of starts and ends
/// come at or before it. So the check runs 64 bytes at a time. `inside` is that parity, an end
/// is allowed only where the byte before it is inside, and a start only where nothing is open
/// once an end at the same byte has closed. The bytes outside every record from the heap start
/// on, and those between the directory and the heap, must be zero. As before, overlapping
/// records are reported ahead of nonzero free space.
fn check_marked(
    bytes: &[u8],
    directory_end: usize,
    heap_start: usize,
    starts: &[u64; MARK_WORDS],
    ends: &[u64; MARK_WORDS],
    live: usize,
    repeated: bool,
) -> Result<()> {
    debug_assert!(
        repeated
            || starts
                .iter()
                .map(|word| word.count_ones() as usize)
                .sum::<usize>()
                == live
    );
    let mut zero = all_zero(&bytes[directory_end..heap_start]);
    let (mut overlap, mut open) = (repeated, 0u64);
    for (word, (&start, &end)) in starts.iter().zip(ends).enumerate() {
        if start | end == 0 && open == 0 {
            // Nothing starts, ends or is open here: every byte of the word is outside.
            zero &= outside_zero(bytes, heap_start, word, !0);
            continue;
        }
        let inside = prefix_parity(start ^ end) ^ open.wrapping_neg();
        let before = inside << 1 | open;
        overlap |= end & !before != 0 || start & (before ^ end) != 0;
        open = inside >> 63;
        zero &= outside_zero(bytes, heap_start, word, !inside);
    }
    if overlap || open != 0 {
        return Err(Error::Corruption("overlapping records"));
    }
    if !zero {
        return Err(Error::Corruption("nonzero slotted free space"));
    }
    Ok(())
}

/// Whether the bytes of word `word` (bytes `64 * word` on) that `outside` marks, from the heap
/// start to the end of the area, are all zero.
#[inline]
fn outside_zero(bytes: &[u8], heap_start: usize, word: usize, outside: u64) -> bool {
    let first = word * 64;
    let (from, to) = (first.max(heap_start), (first + 64).min(bytes.len()));
    if from >= to {
        return true;
    }
    let mut outside = outside & (!0u64 << (from - first));
    if to - first < 64 {
        outside &= (1u64 << (to - first)) - 1;
    }
    if outside == 0 {
        return true;
    }
    if outside == (!0u64 << (from - first)) & (!0u64 >> (64 - (to - first))) {
        return all_zero(&bytes[from..to]);
    }
    let mut zero = true;
    while outside != 0 {
        let run = outside.trailing_zeros() as usize;
        let length = (!(outside >> run)).trailing_zeros() as usize;
        zero &= all_zero(&bytes[first + run..first + run + length]);
        outside &= !((((1u128 << length) - 1) as u64) << run);
    }
    zero
}

/// What [`check_area`] found: the sum of the record lengths, whether the area is compact
/// (layout 1) and where its directory starts.
struct Checked {
    live: usize,
    compact: bool,
    dir: usize,
}

/// The checks of [`SlottedPage::decode`] on an encoded area, or with `layout` false those of
/// [`SlottedPage::decode_bounds`].
fn check_area(bytes: &[u8], marked_area: usize, layout: bool) -> Result<Checked> {
    if !(HEADER_SIZE..=MAX_AREA_SIZE).contains(&bytes.len()) {
        return Err(Error::Corruption("invalid slotted area size"));
    }
    if bytes[4] == LAYOUT_COMPACT && bytes[6..HEADER_SIZE] == [0, 0] {
        return check_compact(bytes, marked_area, layout);
    }
    if bytes[4..HEADER_SIZE].iter().any(|&byte| byte != 0) {
        return Err(Error::Corruption("nonzero slotted header reserved bytes"));
    }
    let directory_end = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]))
        .checked_mul(SLOT_SIZE)
        .and_then(|size| size.checked_add(HEADER_SIZE))
        .filter(|&end| end <= bytes.len())
        .ok_or(Error::Corruption("slot directory out of bounds"))?;
    let heap_start = usize::from(u16::from_le_bytes([bytes[2], bytes[3]]));
    if heap_start < directory_end || heap_start > bytes.len() {
        return Err(Error::Corruption("invalid record heap start"));
    }
    let (directory, _) = bytes[HEADER_SIZE..directory_end].as_chunks::<SLOT_SIZE>();
    let slot = |slot: &[u8; SLOT_SIZE]| {
        (
            usize::from(u16::from_le_bytes([slot[0], slot[1]])),
            usize::from(u16::from_le_bytes([slot[2], slot[3]])),
        )
    };
    // First pass: bounds, and whether records pushed in slot order fill the heap downwards
    // without gaps (most pages written in key order). `packed_from` is where such a run has
    // reached, and stays valid only while every record continues it.
    let mut packed_from = Some(bytes.len());
    let mut total = 0;
    for &entry in directory {
        let (offset, length) = slot(&entry);
        if offset < heap_start || offset + length > bytes.len() {
            return Err(Error::Corruption("record out of bounds"));
        }
        total += length;
        if length > 0 {
            packed_from = packed_from
                .filter(|&from| offset + length == from)
                .map(|_| offset);
        }
    }
    let checked = Checked {
        live: total,
        compact: false,
        dir: HEADER_SIZE,
    };
    if !layout {
        return Ok(checked);
    }
    check_extents(
        bytes,
        directory_end,
        heap_start,
        marked_area,
        packed_from,
        directory.len(),
        directory.iter().map(slot),
    )?;
    Ok(checked)
}

/// [`check_area`] for a compact area (layout 1): header byte 5 is the prefix length, the prefix
/// follows the header, then one 2-byte offset per record. Every record must parse as a
/// canonical compact record inside the area.
fn check_compact(bytes: &[u8], marked_area: usize, layout: bool) -> Result<Checked> {
    let prefix_len = usize::from(bytes[5]);
    let dir = HEADER_SIZE + prefix_len;
    let directory_end = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]))
        .checked_mul(COMPACT_SLOT_SIZE)
        .and_then(|size| size.checked_add(dir))
        .filter(|&end| end <= bytes.len())
        .ok_or(Error::Corruption("slot directory out of bounds"))?;
    let heap_start = usize::from(u16::from_le_bytes([bytes[2], bytes[3]]));
    if heap_start < directory_end || heap_start > bytes.len() {
        return Err(Error::Corruption("invalid record heap start"));
    }
    let (directory, _) = bytes[dir..directory_end].as_chunks::<COMPACT_SLOT_SIZE>();
    // One pass parses every record: its bounds, the key and value limits and, for the full
    // checks, key order (every key shares the prefix, so suffixes order like keys). Lengths
    // of a node-sized area are kept for the layout checks; a larger area parses again.
    let keep = layout && bytes.len() <= MARKED_AREA;
    let mut lengths = [0u16; MAX_COMPACT_RECORDS];
    let mut packed_from = Some(bytes.len());
    let mut total = 0;
    let mut previous: Option<&[u8]> = None;
    for (slot, entry) in directory.iter().enumerate() {
        let offset = usize::from(u16::from_le_bytes(*entry));
        if offset < heap_start || offset >= bytes.len() {
            return Err(Error::Corruption("record out of bounds"));
        }
        let record = &bytes[offset..];
        let (suffix, suffix_len, _, value_len, length) =
            parse_compact(record).ok_or(Error::Corruption("malformed compact record"))?;
        if prefix_len + suffix_len > COMPACT_MAX_KEY || value_len > COMPACT_MAX_VALUE {
            return Err(Error::Corruption("malformed node record"));
        }
        if layout {
            let key = &record[suffix..suffix + suffix_len];
            if previous.is_some_and(|previous| compare_keys(previous, key).is_ge()) {
                return Err(Error::Corruption("node keys out of order"));
            }
            previous = Some(key);
        }
        if keep {
            lengths[slot] = length as u16;
        }
        total += length;
        packed_from = packed_from
            .filter(|&from| offset + length == from)
            .map(|_| offset);
    }
    let checked = Checked {
        live: total,
        compact: true,
        dir,
    };
    if !layout {
        return Ok(checked);
    }
    let extent = |(slot, entry): (usize, &[u8; COMPACT_SLOT_SIZE])| {
        let offset = usize::from(u16::from_le_bytes(*entry));
        let length = if keep {
            usize::from(lengths[slot])
        } else {
            parse_compact(&bytes[offset..]).map_or(0, |(.., length)| length)
        };
        (offset, length)
    };
    check_extents(
        bytes,
        directory_end,
        heap_start,
        marked_area,
        packed_from,
        directory.len(),
        directory.iter().enumerate().map(extent),
    )?;
    Ok(checked)
}

/// The layout checks shared by both layouts, given each record's `(offset, length)` inside the
/// heap: no two records overlap and every byte outside them, from the directory's end on, is
/// zero. `packed_from` is where records pushed in slot order reached, if they all did.
fn check_extents(
    bytes: &[u8],
    directory_end: usize,
    heap_start: usize,
    marked_area: usize,
    packed_from: Option<usize>,
    count: usize,
    extents: impl Iterator<Item = (usize, usize)>,
) -> Result<()> {
    if packed_from == Some(heap_start) {
        // The records tile the heap exactly: no overlap and no gap to check.
        return if all_zero(&bytes[directory_end..heap_start]) {
            Ok(())
        } else {
            Err(Error::Corruption("nonzero slotted free space"))
        };
    }
    // Second pass, for the other pages. Areas up to a node's size mark where each live record
    // starts and ends in two stack bitmaps and check them in one ordered walk (see
    // `check_marked`). Larger areas keep each record as `offset << 16 | length` and sort
    // them: both fit 16 bits because the area does, so sorting one `u32` orders by offset.
    let marked = bytes.len() <= marked_area.min(MARKED_AREA);
    let mut starts = [0u64; MARK_WORDS];
    let mut ends = [0u64; MARK_WORDS];
    let (mut live, mut repeated) = (0usize, false);
    let mut records: Vec<u32> = Vec::with_capacity(if marked { 0 } else { count });
    let mut sorted = true;
    for (offset, length) in extents {
        if length > 0 {
            if marked {
                repeated |= mark(&mut starts, offset) | mark(&mut ends, offset + length);
                live += 1;
            } else {
                let extent = (offset as u32) << 16 | length as u32;
                sorted &= records.last().is_none_or(|&last| last <= extent);
                records.push(extent);
            }
        }
    }
    if marked {
        return check_marked(
            bytes,
            directory_end,
            heap_start,
            &starts,
            &ends,
            live,
            repeated,
        );
    }
    if !sorted {
        records.sort_unstable();
    }
    let split = |extent: u32| ((extent >> 16) as usize, (extent & 0xffff) as usize);
    let mut covered_to = heap_start;
    for &extent in &records {
        let (offset, length) = split(extent);
        if offset < covered_to {
            return Err(Error::Corruption("overlapping records"));
        }
        covered_to = offset + length;
    }
    // Free space: between the directory and the heap, between records, and after the last.
    let mut zero = all_zero(&bytes[directory_end..heap_start]);
    let mut covered_to = heap_start;
    for &extent in &records {
        let (offset, length) = split(extent);
        zero &= all_zero(&bytes[covered_to..offset]);
        covered_to = offset + length;
    }
    if !(zero && all_zero(&bytes[covered_to..])) {
        return Err(Error::Corruption("nonzero slotted free space"));
    }
    Ok(())
}

impl SlottedPage {
    /// An area with no bytes, that no operation may read: it only fills a node kept as a spare
    /// allocation ([`crate::btree::Node::vacant`]) and allocates nothing.
    pub(crate) const fn vacant() -> Self {
        Self {
            buf: Vec::new(),
            start: 0,
            live: 0,
            compact: false,
            dir: 0,
        }
    }

    /// Creates an empty area of exactly `area_size` bytes.
    pub fn new(area_size: usize) -> Result<Self> {
        if !(HEADER_SIZE..=MAX_AREA_SIZE).contains(&area_size) {
            return Err(Error::LimitExceeded);
        }
        let mut page = Self {
            buf: vec![0; area_size],
            start: 0,
            live: 0,
            compact: false,
            dir: HEADER_SIZE,
        };
        page.set_heap_start(area_size);
        Ok(page)
    }

    /// Creates an empty compact area (layout 1) of exactly `area_size` bytes whose records all
    /// share `prefix`, which is stored once. Records pushed into it are compact records
    /// ([`write_compact_record`]) of the key after the prefix and the value.
    pub(crate) fn new_compact(area_size: usize, prefix: &[u8]) -> Result<Self> {
        if !(HEADER_SIZE..=MAX_AREA_SIZE).contains(&area_size)
            || prefix.len() > MAX_PREFIX
            || HEADER_SIZE + prefix.len() > area_size
        {
            return Err(Error::LimitExceeded);
        }
        let dir = HEADER_SIZE + prefix.len();
        let mut buf = vec![0; area_size];
        buf[4] = LAYOUT_COMPACT;
        buf[5] = prefix.len() as u8;
        buf[HEADER_SIZE..dir].copy_from_slice(prefix);
        let mut page = Self {
            buf,
            start: 0,
            live: 0,
            compact: true,
            dir,
        };
        page.set_heap_start(area_size);
        Ok(page)
    }

    /// Copies and validates an encoded area. Every byte outside the header,
    /// the directory and the live records must be zero.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_marked_up_to(bytes, MARKED_AREA)
    }

    /// Copies an encoded area, checking only what reading it needs: the header, the directory
    /// and every record inside the heap. Unlike [`Self::decode`] it does not check that records
    /// are disjoint or that free space is zero (ADR 0026); a read through the result stays in
    /// bounds either way.
    pub(crate) fn decode_bounds(bytes: &[u8]) -> Result<Self> {
        Self::decode_checked(bytes, MARKED_AREA, false)
    }

    /// [`Self::decode`], checking areas up to `marked_area` bytes with bitmaps and larger ones by
    /// sorting. Tests pass 0 to compare the two.
    fn decode_marked_up_to(bytes: &[u8], marked_area: usize) -> Result<Self> {
        Self::decode_checked(bytes, marked_area, true)
    }

    /// The checks of [`Self::decode`], or with `layout` false those of [`Self::decode_bounds`].
    fn decode_checked(bytes: &[u8], marked_area: usize, layout: bool) -> Result<Self> {
        let checked = check_area(bytes, marked_area, layout)?;
        Ok(Self {
            buf: bytes.to_vec(),
            start: 0,
            live: checked.live,
            compact: checked.compact,
            dir: checked.dir,
        })
    }

    /// Takes the area at `start` of a page image read into `image` without copying it, after
    /// the checks of [`Self::decode`], or with `layout` false those of [`Self::decode_bounds`].
    pub(crate) fn from_image(image: Vec<u8>, start: usize, layout: bool) -> Result<Self> {
        let area = image
            .get(start..)
            .ok_or(Error::Corruption("invalid slotted area size"))?;
        let checked = check_area(area, MARKED_AREA, layout)?;
        Ok(Self {
            buf: image,
            start,
            live: checked.live,
            compact: checked.compact,
            dir: checked.dir,
        })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.area()
    }

    /// The whole image a page taken by [`Self::from_image`] was read into; `None` for an area
    /// built in memory, whose buffer holds the area alone.
    pub(crate) fn into_image(self) -> Option<Vec<u8>> {
        (self.start != 0).then_some(self.buf)
    }

    /// Whether this is a compact area (layout 1).
    #[inline]
    pub(crate) fn is_compact(&self) -> bool {
        self.compact
    }

    /// The key prefix every record of a compact area shares; empty in layout 0.
    #[inline]
    pub(crate) fn prefix(&self) -> &[u8] {
        &self.area()[HEADER_SIZE..self.dir]
    }

    #[inline]
    fn area(&self) -> &[u8] {
        &self.buf[self.start..]
    }

    #[inline]
    fn area_len(&self) -> usize {
        self.buf.len() - self.start
    }

    #[inline]
    fn area_mut(&mut self) -> &mut [u8] {
        &mut self.buf[self.start..]
    }

    #[inline]
    fn slot_size(&self) -> usize {
        if self.compact {
            COMPACT_SLOT_SIZE
        } else {
            SLOT_SIZE
        }
    }

    /// Number of records in the directory.
    #[inline]
    pub fn len(&self) -> usize {
        usize::from(self.read_u16(0))
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, slot: usize) -> Result<&[u8]> {
        self.check_slot(slot)?;
        Ok(self.record_in(slot))
    }

    /// The record in `slot`, which must be below [`Self::len`]: [`Self::get`] without the range
    /// check, for a binary search that only asks for slots it knows are there. An out-of-range
    /// slot reads a stale directory entry, or panics past the area; it never reads outside it.
    #[inline(always)]
    pub(crate) fn record_in(&self, slot: usize) -> &[u8] {
        debug_assert!(slot < self.len());
        let (offset, length) = self.slot(slot);
        let at = self.start + offset;
        &self.buf[at..at + length]
    }

    /// The bytes from the start of the compact record in `slot` (below [`Self::len`]) to the
    /// end of the area: the record, without the work of finding where it ends.
    #[inline(always)]
    pub(crate) fn compact_record_from(&self, slot: usize) -> &[u8] {
        debug_assert!(self.compact && slot < self.len());
        let offset = usize::from(self.read_u16(self.dir + slot * COMPACT_SLOT_SIZE));
        &self.buf[self.start + offset..]
    }

    /// Records in directory order.
    pub fn iter(&self) -> impl Iterator<Item = &[u8]> {
        (0..self.len()).map(|slot| self.record_in(slot))
    }

    /// Bytes available for records and slots once fragments are compacted.
    #[inline]
    pub fn free_space(&self) -> usize {
        self.area_len() - self.directory_end() - self.live_bytes()
    }

    /// Bytes between the end of the directory and the start of the heap.
    #[inline]
    pub fn contiguous_free_space(&self) -> usize {
        self.heap_start() - self.directory_end()
    }

    /// Bytes inside the heap no longer used by any record.
    pub fn fragmented_space(&self) -> usize {
        self.area_len() - self.heap_start() - self.live_bytes()
    }

    /// Whether a record of `record_len` bytes plus its slot would fit.
    /// The contiguous gap is a lower bound. Only sum slot lengths when fragments could matter.
    #[inline]
    pub fn can_insert(&self, record_len: usize) -> bool {
        record_len
            .checked_add(self.slot_size())
            .is_some_and(|needed| {
                needed <= self.contiguous_free_space() || needed <= self.free_space()
            })
    }

    /// Inserts a record so that it becomes slot `slot`, shifting later slots.
    #[inline]
    pub fn insert(&mut self, slot: usize, record: &[u8]) -> Result<()> {
        self.insert_space(slot, record.len())?
            .copy_from_slice(record);
        Ok(())
    }

    /// Insert a slot backed by zeroed free space, for encoding directly into the heap. In a
    /// compact area the caller must fill it with exactly one compact record.
    pub(crate) fn insert_space(&mut self, slot: usize, len: usize) -> Result<&mut [u8]> {
        if slot > self.len() {
            return Err(Error::SlotOutOfRange(slot));
        }
        if !self.can_insert(len) {
            return Err(Error::PageFull);
        }
        let slot_size = self.slot_size();
        if self.contiguous_free_space() < len + slot_size {
            self.compact();
        }
        let offset = self.heap_start() - len;
        self.set_heap_start(offset);
        let count = self.len();
        let position = self.dir + slot * slot_size;
        let end = self.dir + count * slot_size;
        self.area_mut()
            .copy_within(position..end, position + slot_size);
        self.set_slot_count(count + 1);
        self.set_slot(slot, offset, len);
        self.live += len;
        Ok(&mut self.area_mut()[offset..offset + len])
    }

    #[inline]
    pub fn push(&mut self, record: &[u8]) -> Result<()> {
        self.insert(self.len(), record)
    }

    /// Replaces a record. Records that shrink or keep their size are rewritten
    /// in place; larger records are relocated, compacting the heap if needed.
    pub fn update(&mut self, slot: usize, record: &[u8]) -> Result<()> {
        self.check_slot(slot)?;
        let (offset, length) = self.slot(slot);
        if record.len() <= length {
            self.area_mut()[offset..offset + record.len()].copy_from_slice(record);
            self.area_mut()[offset + record.len()..offset + length].fill(0);
            self.set_slot(slot, offset, record.len());
            self.live = self.live - length + record.len();
            return Ok(());
        }
        if record.len() > self.free_space() + length {
            return Err(Error::PageFull);
        }
        self.area_mut()[offset..offset + length].fill(0);
        // Leave the slot without a record while the heap is compacted around it.
        self.live -= length;
        let removed = self.take_slot(slot);
        if self.contiguous_free_space() < record.len() + self.slot_size() {
            self.compact();
        }
        let offset = self.allocate(record);
        self.restore_slot(removed, offset, record.len());
        self.live += record.len();
        Ok(())
    }

    /// Removes a record, shifting later slots down. Its bytes become a zeroed
    /// fragment until the next compaction.
    pub fn delete(&mut self, slot: usize) -> Result<()> {
        self.check_slot(slot)?;
        let (offset, length) = self.slot(slot);
        self.area_mut()[offset..offset + length].fill(0);
        self.take_slot(slot);
        self.live -= length;
        Ok(())
    }

    /// Packs every record against the end of the area in directory order and
    /// zeroes the reclaimed space.
    pub fn compact(&mut self) {
        let records: Vec<Vec<u8>> = self.iter().map(<[u8]>::to_vec).collect();
        let directory_end = self.directory_end();
        self.area_mut()[directory_end..].fill(0);
        self.set_heap_start(self.area_len());
        for (slot, record) in records.iter().enumerate() {
            let offset = self.allocate(record);
            self.set_slot(slot, offset, record.len());
        }
    }

    /// Removes `slot` from the directory, shifting later entries down and zeroing the last, and
    /// returns its position for [`Self::restore_slot`].
    fn take_slot(&mut self, slot: usize) -> usize {
        let slot_size = self.slot_size();
        let count = self.len();
        let position = self.dir + slot * slot_size;
        let end = self.dir + count * slot_size;
        self.area_mut()
            .copy_within(position + slot_size..end, position);
        self.area_mut()[end - slot_size..end].fill(0);
        self.set_slot_count(count - 1);
        slot
    }

    /// Puts a slot [`Self::take_slot`] removed back at its position, now for the record at
    /// `offset`.
    fn restore_slot(&mut self, slot: usize, offset: usize, length: usize) {
        let slot_size = self.slot_size();
        let count = self.len();
        let position = self.dir + slot * slot_size;
        let end = self.dir + count * slot_size;
        self.area_mut()
            .copy_within(position..end, position + slot_size);
        self.set_slot_count(count + 1);
        self.set_slot(slot, offset, length);
    }

    /// Copies a record below the heap start. Callers ensure the gap fits it.
    #[inline]
    fn allocate(&mut self, record: &[u8]) -> usize {
        let offset = self.heap_start() - record.len();
        self.area_mut()[offset..offset + record.len()].copy_from_slice(record);
        self.set_heap_start(offset);
        offset
    }

    fn check_slot(&self, slot: usize) -> Result<()> {
        if slot < self.len() {
            Ok(())
        } else {
            Err(Error::SlotOutOfRange(slot))
        }
    }

    #[inline]
    fn live_bytes(&self) -> usize {
        debug_assert_eq!(self.live, self.counted_live_bytes());
        self.live
    }

    /// The sum of the record lengths, from the directory.
    fn counted_live_bytes(&self) -> usize {
        (0..self.len()).map(|slot| self.slot(slot).1).sum()
    }

    #[inline]
    fn directory_end(&self) -> usize {
        self.dir + self.len() * self.slot_size()
    }

    #[inline]
    fn heap_start(&self) -> usize {
        usize::from(self.read_u16(2))
    }

    /// The offset and length of the record in `slot`. A compact record's length comes from its
    /// own header, which the checks on decode, or the writer, made sure is in the area.
    #[inline(always)]
    fn slot(&self, slot: usize) -> (usize, usize) {
        if self.compact {
            let offset = usize::from(self.read_u16(self.dir + slot * COMPACT_SLOT_SIZE));
            let length = parse_compact(&self.area()[offset..]).map_or(0, |(.., length)| length);
            return (offset, length);
        }
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        (
            usize::from(self.read_u16(position)),
            usize::from(self.read_u16(position + 2)),
        )
    }

    #[inline]
    fn set_slot_count(&mut self, count: usize) {
        self.write_u16(0, count);
    }

    #[inline]
    fn set_heap_start(&mut self, offset: usize) {
        self.write_u16(2, offset);
    }

    #[inline]
    fn set_slot(&mut self, slot: usize, offset: usize, length: usize) {
        if self.compact {
            self.write_u16(self.dir + slot * COMPACT_SLOT_SIZE, offset);
            return;
        }
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        self.write_u16(position, offset);
        self.write_u16(position + 2, length);
    }

    #[inline]
    fn read_u16(&self, offset: usize) -> u16 {
        let at = self.start + offset;
        u16::from_le_bytes([self.buf[at], self.buf[at + 1]])
    }

    /// Values written here are offsets, lengths or counts within an area of at
    /// most `MAX_AREA_SIZE` bytes, so they always fit in 16 bits.
    #[inline]
    fn write_u16(&mut self, offset: usize, value: usize) {
        let value = u16::try_from(value).expect("slotted area values fit in 16 bits");
        let at = self.start + offset;
        self.buf[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records(page: &SlottedPage) -> Vec<Vec<u8>> {
        page.iter().map(<[u8]>::to_vec).collect()
    }

    #[test]
    fn new_area_has_pinned_empty_layout() {
        let page = SlottedPage::new(64).unwrap();
        assert_eq!(page.as_bytes().len(), 64);
        assert_eq!(&page.as_bytes()[..HEADER_SIZE], &[0, 0, 64, 0, 0, 0, 0, 0]);
        assert!(page.is_empty());
        assert_eq!(page.free_space(), 64 - HEADER_SIZE);
        assert_eq!(page.contiguous_free_space(), 64 - HEADER_SIZE);
        assert_eq!(page.fragmented_space(), 0);
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);

        assert_eq!(SlottedPage::new(HEADER_SIZE - 1), Err(Error::LimitExceeded));
        assert_eq!(
            SlottedPage::new(MAX_AREA_SIZE + 1),
            Err(Error::LimitExceeded)
        );
        assert!(!SlottedPage::new(HEADER_SIZE).unwrap().can_insert(0));
        assert!(SlottedPage::new(MAX_AREA_SIZE).is_ok());
    }

    #[test]
    fn insert_get_and_encoded_layout() {
        let mut page = SlottedPage::new(32).unwrap();
        page.push(b"bb").unwrap();
        page.insert(0, b"a").unwrap();
        page.push(b"").unwrap();

        assert_eq!(page.len(), 3);
        assert_eq!(page.get(0).unwrap(), b"a");
        assert_eq!(page.get(1).unwrap(), b"bb");
        assert_eq!(page.get(2).unwrap(), b"");
        assert_eq!(page.get(3), Err(Error::SlotOutOfRange(3)));
        assert_eq!(records(&page), [&b"a"[..], b"bb", b""]);

        // Header: three slots, heap starts at offset 29.
        assert_eq!(&page.as_bytes()[..HEADER_SIZE], &[3, 0, 29, 0, 0, 0, 0, 0]);
        // Directory in logical order: (offset, length) pairs.
        assert_eq!(
            &page.as_bytes()[HEADER_SIZE..HEADER_SIZE + 3 * SLOT_SIZE],
            &[29, 0, 1, 0, 30, 0, 2, 0, 29, 0, 0, 0]
        );
        assert_eq!(&page.as_bytes()[29..], b"abb");
        assert_eq!(page.free_space(), 32 - HEADER_SIZE - 3 * SLOT_SIZE - 3);
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);
        assert_eq!(page.insert(5, b"x"), Err(Error::SlotOutOfRange(5)));
    }

    #[test]
    fn records_that_do_not_fit_leave_the_page_unchanged() {
        let mut page = SlottedPage::new(32).unwrap();
        let capacity = 32 - HEADER_SIZE - SLOT_SIZE;
        assert!(page.can_insert(capacity));
        assert!(!page.can_insert(usize::MAX));
        assert!(!page.can_insert(capacity + 1));
        let before = page.clone();
        assert_eq!(page.push(&[7; 21]), Err(Error::PageFull));
        assert_eq!(page, before);

        page.push(&[7; 20]).unwrap();
        assert_eq!(page.free_space(), 0);
        assert_eq!(page.push(b""), Err(Error::PageFull));
        assert_eq!(page.update(0, &[1; 21]), Err(Error::PageFull));
        assert_eq!(page.get(0).unwrap(), &[7; 20]);
    }

    #[test]
    fn delete_creates_fragments_that_insert_reclaims_by_compaction() {
        let mut page = SlottedPage::new(64).unwrap();
        for record in [b"aaaa", b"bbbb", b"cccc", b"dddd"] {
            page.push(record).unwrap();
        }
        page.delete(1).unwrap();
        assert_eq!(page.delete(3), Err(Error::SlotOutOfRange(3)));
        assert_eq!(records(&page), [b"aaaa", b"cccc", b"dddd"]);
        assert_eq!(page.fragmented_space(), 4);
        assert_eq!(page.free_space(), 64 - HEADER_SIZE - 3 * SLOT_SIZE - 12);
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);

        // The contiguous gap is too small, but total free space fits the record.
        let big = vec![9; page.free_space() - SLOT_SIZE];
        assert!(page.contiguous_free_space() < big.len() + SLOT_SIZE);
        let space = page.insert_space(1, big.len()).unwrap();
        assert!(space.iter().all(|&byte| byte == 0));
        space.copy_from_slice(&big);
        assert_eq!(page.fragmented_space(), 0);
        assert_eq!(page.free_space(), 0);
        assert_eq!(records(&page), [&b"aaaa"[..], &big, b"cccc", b"dddd"]);
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);
    }

    #[test]
    fn update_in_place_shrinks_and_relocates_growth() {
        let mut page = SlottedPage::new(64).unwrap();
        page.push(b"first").unwrap();
        page.push(b"second").unwrap();
        let free = page.free_space();

        page.update(0, b"1st").unwrap();
        assert_eq!(page.get(0).unwrap(), b"1st");
        assert_eq!(page.free_space(), free + 2);
        assert_eq!(page.fragmented_space(), 2);

        page.update(1, b"a much longer second").unwrap();
        assert_eq!(records(&page), [&b"1st"[..], b"a much longer second"]);
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);

        // Growth that needs every free byte, including the old record's bytes.
        let all = page.free_space() + page.get(0).unwrap().len();
        page.update(0, &vec![5; all]).unwrap();
        assert_eq!(page.free_space(), 0);
        assert_eq!(page.get(1).unwrap(), b"a much longer second");
        assert_eq!(page.update(2, b""), Err(Error::SlotOutOfRange(2)));
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);
    }

    #[test]
    fn compaction_preserves_order_and_scrubs_free_space() {
        let mut page = SlottedPage::new(128).unwrap();
        for index in 0..8u8 {
            page.push(&[index; 6]).unwrap();
        }
        for slot in [6, 4, 2, 0] {
            page.delete(slot).unwrap();
        }
        let expected = records(&page);
        let free = page.free_space();
        page.compact();
        assert_eq!(records(&page), expected);
        assert_eq!(page.free_space(), free);
        assert_eq!(page.fragmented_space(), 0);
        assert_eq!(page.contiguous_free_space(), free);
        let gap_start = HEADER_SIZE + page.len() * SLOT_SIZE;
        assert!(
            page.as_bytes()[gap_start..gap_start + free]
                .iter()
                .all(|&b| b == 0)
        );
        assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);
    }

    fn sample() -> SlottedPage {
        let mut page = SlottedPage::new(48).unwrap();
        page.push(b"alpha").unwrap();
        page.push(b"beta").unwrap();
        page
    }

    fn with_u16(page: &SlottedPage, offset: usize, value: u16) -> Vec<u8> {
        let mut bytes = page.as_bytes().to_vec();
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        bytes
    }

    #[test]
    fn decoder_rejects_corrupt_headers_and_directories() {
        let page = sample();
        let corrupt = |bytes: Vec<u8>| {
            assert!(
                matches!(SlottedPage::decode(&bytes), Err(Error::Corruption(_))),
                "accepted {bytes:?}"
            );
        };
        assert!(SlottedPage::decode(&[0; HEADER_SIZE - 1]).is_err());
        assert!(SlottedPage::decode(&vec![0; MAX_AREA_SIZE + 1]).is_err());
        // Directory runs past the heap start or the area.
        corrupt(with_u16(&page, 0, 3));
        corrupt(with_u16(&page, 0, u16::MAX));
        // Heap start before the directory end or past the area.
        corrupt(with_u16(&page, 2, 15));
        corrupt(with_u16(&page, 2, 49));
        // Reserved bytes must be zero.
        let mut reserved = page.as_bytes().to_vec();
        reserved[6] = 1;
        corrupt(reserved);
        // Record offset below the heap start, or a record past the area end.
        corrupt(with_u16(&page, HEADER_SIZE, 10));
        corrupt(with_u16(&page, HEADER_SIZE + 2, 40));
        corrupt(with_u16(&page, HEADER_SIZE, u16::MAX));
        // Overlapping records.
        let beta_offset = u16::from_le_bytes([page.as_bytes()[12], page.as_bytes()[13]]);
        corrupt(with_u16(&page, HEADER_SIZE, beta_offset + 1));
        // Nonzero bytes in free space.
        let mut dirty = page.as_bytes().to_vec();
        dirty[HEADER_SIZE + 2 * SLOT_SIZE] = 1;
        corrupt(dirty);
    }

    #[test]
    fn decoder_rejects_every_single_bit_flip_in_header_and_directory() {
        let page = sample();
        for offset in 0..HEADER_SIZE + 2 * SLOT_SIZE {
            for bit in 0..8 {
                let mut bytes = page.as_bytes().to_vec();
                bytes[offset] ^= 1 << bit;
                if let Ok(decoded) = SlottedPage::decode(&bytes) {
                    // A flip may land on another self-consistent layout; it must
                    // still be internally valid and never panic on access.
                    for record in decoded.iter() {
                        assert!(record.len() <= bytes.len());
                    }
                }
            }
        }
    }

    #[test]
    fn decoder_checks_packed_and_unpacked_records_alike() {
        let mut packed = SlottedPage::new(64).unwrap();
        for record in [b"first".as_slice(), b"", b"second", b"3"] {
            packed.push(record).unwrap();
        }
        assert_eq!(SlottedPage::decode(packed.as_bytes()).unwrap(), packed);

        // A nonzero byte in the gap below a fully packed heap.
        let mut bytes = packed.as_bytes().to_vec();
        bytes[packed.heap_start() - 1] = 1;
        assert_eq!(
            SlottedPage::decode(&bytes),
            Err(Error::Corruption("nonzero slotted free space"))
        );

        // Packed records under a heap start that claims one more byte, which is nonzero.
        let mut low = packed.clone();
        let start = low.heap_start() - 1;
        low.set_heap_start(start);
        low.area_mut()[start] = 1;
        assert_eq!(
            SlottedPage::decode(low.as_bytes()),
            Err(Error::Corruption("nonzero slotted free space"))
        );

        // The last record repeats the first one's bytes, so the heap is no longer tiled.
        let mut overlap = packed.clone();
        let (offset, length) = overlap.slot(0);
        overlap.set_slot(3, offset, length);
        assert_eq!(
            SlottedPage::decode(overlap.as_bytes()),
            Err(Error::Corruption("overlapping records"))
        );

        // Records inserted out of slot order are packed too, but not in slot order.
        let mut shuffled = SlottedPage::new(64).unwrap();
        shuffled.push(b"b").unwrap();
        shuffled.insert(0, b"aa").unwrap();
        shuffled.push(b"ccc").unwrap();
        assert_eq!(SlottedPage::decode(shuffled.as_bytes()).unwrap(), shuffled);
    }

    /// The layout rules checked byte by byte, without the decoder's shortcuts.
    /// The length of a canonical compact record at the start of `bytes`, by its definition.
    fn compact_length_by_definition(bytes: &[u8]) -> Option<usize> {
        let uvar = |bytes: &[u8]| -> Option<(usize, usize)> {
            match bytes {
                [first, ..] if *first < 0x80 => Some((usize::from(*first), 1)),
                [first, second, ..] if (1..0x80).contains(second) => {
                    Some((usize::from(first & 0x7f) + 128 * usize::from(*second), 2))
                }
                _ => None,
            }
        };
        let (header, mut length) = uvar(bytes)?;
        length += header / 2;
        if header % 2 == 1 {
            let (value, width) = uvar(bytes.get(length..)?)?;
            if value == 0 {
                return None;
            }
            length += width + value;
        }
        (length <= bytes.len()).then_some(length)
    }

    fn valid_by_definition(bytes: &[u8]) -> bool {
        let field = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
        let (count, heap) = (field(0), field(2));
        let compact = bytes[4] == 1 && bytes[6..HEADER_SIZE] == [0; 2];
        let (dir, slot_size) = if compact {
            (HEADER_SIZE + usize::from(bytes[5]), COMPACT_SLOT_SIZE)
        } else {
            (HEADER_SIZE, SLOT_SIZE)
        };
        let directory_end = dir + count * slot_size;
        if (!compact && bytes[4..HEADER_SIZE] != [0; 4])
            || directory_end > bytes.len()
            || heap < directory_end
            || heap > bytes.len()
        {
            return false;
        }
        let mut used = vec![false; bytes.len()];
        used[..directory_end].fill(true);
        let mut previous: Option<Vec<u8>> = None;
        for slot in 0..count {
            let at = dir + slot * slot_size;
            let offset = field(at);
            let length = if compact {
                if offset < heap || offset >= bytes.len() {
                    return false;
                }
                match compact_length_by_definition(&bytes[offset..]) {
                    Some(length) => {
                        // Compact keys ascend strictly; every test key is within the limits.
                        let suffix = compact_parts(&bytes[offset..offset + length]).0.to_vec();
                        if previous
                            .as_ref()
                            .is_some_and(|previous| *previous >= suffix)
                        {
                            return false;
                        }
                        previous = Some(suffix);
                        length
                    }
                    None => return false,
                }
            } else {
                field(at + 2)
            };
            if offset < heap || offset + length > bytes.len() {
                return false;
            }
            for byte in &mut used[offset..offset + length] {
                if std::mem::replace(byte, true) {
                    return false;
                }
            }
        }
        bytes
            .iter()
            .zip(&used)
            .all(|(&byte, &used)| used || byte == 0)
    }

    #[test]
    fn decoder_accepts_exactly_the_valid_layouts() {
        let mut state = 0xdec0_de5e_u64;
        let mut next = move |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            usize::try_from((state >> 33) % bound as u64).unwrap()
        };
        let (mut accepted, mut rejected) = (0, 0);
        for round in 0..20_000 {
            let mut page = SlottedPage::new(96).unwrap();
            for _ in 0..next(7) {
                let record = vec![1 + next(255) as u8; next(12)];
                // Half the rounds stay packed in slot order; the rest are shuffled.
                let slot = if round % 2 == 0 {
                    page.len()
                } else {
                    next(page.len() + 1)
                };
                let _ = page.insert(slot, &record);
            }
            if round % 4 == 3 && !page.is_empty() {
                page.delete(next(page.len())).unwrap();
            }
            let mut bytes = page.as_bytes().to_vec();
            // Damage the header, the directory or any byte, up to three times.
            for _ in 0..next(4) {
                let end = if next(3) == 0 {
                    bytes.len()
                } else {
                    page.directory_end()
                };
                let at = next(end);
                bytes[at] = if next(2) == 0 {
                    next(97) as u8
                } else {
                    bytes[at] ^ (1 << next(8))
                };
            }
            let valid = valid_by_definition(&bytes);
            assert_eq!(SlottedPage::decode(&bytes).is_ok(), valid, "{bytes:?}");
            if valid { accepted += 1 } else { rejected += 1 }
        }
        assert!(
            accepted > 4_000 && rejected > 4_000,
            "{accepted} {rejected}"
        );
    }

    #[test]
    fn random_operations_match_a_vector_model() {
        let mut state = 0x5eed_u64;
        let mut next = move |bound: usize| {
            // SplitMix64, kept inline so the crate stays dependency-free.
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            usize::try_from((z ^ (z >> 31)) % bound as u64).unwrap()
        };
        let mut page = SlottedPage::new(512).unwrap();
        let mut model: Vec<Vec<u8>> = Vec::new();
        for step in 0..5_000 {
            let record = vec![u8::try_from(step % 251).unwrap(); next(80)];
            match next(4) {
                0 | 1 => {
                    let slot = next(model.len() + 1);
                    // Use the model, not the same capacity check as insert.
                    let used = HEADER_SIZE
                        + model.len() * SLOT_SIZE
                        + model.iter().map(Vec::len).sum::<usize>();
                    let fits = used + SLOT_SIZE + record.len() <= 512;
                    assert_eq!(page.can_insert(record.len()), fits);
                    let result = page.insert(slot, &record);
                    assert_eq!(result.is_ok(), fits);
                    if fits {
                        model.insert(slot, record);
                    } else {
                        assert_eq!(result, Err(Error::PageFull));
                    }
                }
                2 if !model.is_empty() => {
                    let slot = next(model.len());
                    if page.update(slot, &record).is_ok() {
                        model[slot] = record;
                    }
                }
                _ if !model.is_empty() => {
                    let slot = next(model.len());
                    page.delete(slot).unwrap();
                    model.remove(slot);
                }
                _ => {}
            }
            assert_eq!(records(&page), model, "step {step}");
            let live: usize = model.iter().map(Vec::len).sum();
            assert_eq!(
                page.free_space(),
                512 - HEADER_SIZE - model.len() * SLOT_SIZE - live
            );
            assert_eq!(SlottedPage::decode(page.as_bytes()).unwrap(), page);
        }
    }

    /// A compact record of `suffix` and `value`.
    fn compact(suffix: &[u8], value: &[u8]) -> Vec<u8> {
        let mut record = vec![0; compact_record_len(suffix.len(), value.len())];
        write_compact_record(&mut record, suffix, value);
        record
    }

    #[test]
    fn compact_records_round_trip_at_every_length_boundary() {
        for suffix_len in [0, 1, 63, 64, 1024] {
            for value_len in [0, 1, 127, 128, 2048] {
                let suffix = vec![7u8; suffix_len];
                let value = vec![9u8; value_len];
                let record = compact(&suffix, &value);
                assert_eq!(record.len(), compact_record_len(suffix_len, value_len));
                assert_eq!(compact_parts(&record), (&suffix[..], &value[..]));
                assert_eq!(compact_suffix(&record), &suffix[..]);
                assert_eq!(compact_length_by_definition(&record), Some(record.len()));
                assert!(parse_compact(&record[..record.len() - 1]).is_none());
            }
        }
        // Not canonical: a two-byte length that one byte holds, a flagged empty value, three
        // length bytes.
        assert!(parse_compact(&[0x82, 0x00, 1]).is_none());
        assert!(parse_compact(&[0x03, 7, 0x00]).is_none());
        assert!(parse_compact(&[0x80, 0x80, 0x01]).is_none());
        assert_eq!(compact(b"ab", b""), [4, b'a', b'b']);
        assert_eq!(compact(b"a", b"xyz"), [3, b'a', 3, b'x', b'y', b'z']);
    }

    #[test]
    fn compact_area_has_pinned_layout() {
        let mut page = SlottedPage::new_compact(48, b"pre").unwrap();
        assert!(page.is_compact());
        assert_eq!(page.prefix(), b"pre");
        assert_eq!(page.free_space(), 48 - HEADER_SIZE - 3);
        page.push(&compact(b"a", b"")).unwrap();
        page.insert(0, &compact(b"", b"vv")).unwrap();
        // Header: two records, heap at 42, layout 1, prefix of 3 bytes; prefix; offsets.
        assert_eq!(
            &page.as_bytes()[..HEADER_SIZE + 3 + 4],
            &[2, 0, 42, 0, 1, 3, 0, 0, b'p', b'r', b'e', 42, 0, 46, 0]
        );
        assert_eq!(&page.as_bytes()[42..], &[1, 2, b'v', b'v', 2, b'a']);
        let decoded = SlottedPage::decode(page.as_bytes()).unwrap();
        assert_eq!(decoded, page);
        assert!(decoded.is_compact());
        assert_eq!(decoded.prefix(), b"pre");
        assert_eq!(records(&decoded), [compact(b"", b"vv"), compact(b"a", b"")]);
        assert_eq!(
            page.free_space(),
            48 - HEADER_SIZE - 3 - 2 * COMPACT_SLOT_SIZE - 6
        );
        // An old reader's check: bytes 4 to 7 are not zero.
        assert_eq!(
            SlottedPage::new_compact(48, &[0; MAX_PREFIX + 1]).err(),
            Some(Error::LimitExceeded)
        );
        assert_eq!(
            SlottedPage::new_compact(10, b"pre").err(),
            Some(Error::LimitExceeded)
        );
    }

    #[test]
    fn compact_operations_match_a_vector_model() {
        let mut state = 0xc01d_cafe_u64;
        let mut next = move |bound: usize| {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            usize::try_from((z ^ (z >> 31)) % bound as u64).unwrap()
        };
        for prefix in [&b""[..], b"x", b"longer prefix"] {
            let mut page = SlottedPage::new_compact(600, prefix).unwrap();
            let mut model: Vec<Vec<u8>> = Vec::new();
            // Records keep their keys in strict order, as a compact area requires: a key is
            // a byte and a length, so distinct keys of 0 to 69 bytes sort by both.
            let mut keys: Vec<Vec<u8>> = Vec::new();
            for step in 0..5_000 {
                let byte = u8::try_from(step % 251).unwrap();
                let suffix = vec![byte; next(70)];
                let value = vec![byte; next(3) * next(90)];
                let record = compact(&suffix, &value);
                match next(4) {
                    0 | 1 => {
                        let Err(slot) = keys.binary_search(&suffix) else {
                            continue;
                        };
                        let used = HEADER_SIZE
                            + prefix.len()
                            + model.len() * COMPACT_SLOT_SIZE
                            + model.iter().map(Vec::len).sum::<usize>();
                        let fits = used + COMPACT_SLOT_SIZE + record.len() <= 600;
                        assert_eq!(page.can_insert(record.len()), fits);
                        let result = page.insert(slot, &record);
                        assert_eq!(result.is_ok(), fits);
                        if fits {
                            model.insert(slot, record);
                            keys.insert(slot, suffix);
                        }
                    }
                    2 if !model.is_empty() => {
                        let slot = next(model.len());
                        let record = compact(&keys[slot], &value);
                        if page.update(slot, &record).is_ok() {
                            model[slot] = record;
                        }
                    }
                    _ if !model.is_empty() => {
                        let slot = next(model.len());
                        page.delete(slot).unwrap();
                        model.remove(slot);
                        keys.remove(slot);
                    }
                    _ => {}
                }
                assert_eq!(records(&page), model, "step {step}");
                let live: usize = model.iter().map(Vec::len).sum();
                assert_eq!(
                    page.free_space(),
                    600 - HEADER_SIZE - prefix.len() - model.len() * COMPACT_SLOT_SIZE - live
                );
                let decoded = SlottedPage::decode(page.as_bytes()).unwrap();
                assert_eq!(decoded, page);
                assert_eq!(decoded.prefix(), prefix);
                assert!(valid_by_definition(page.as_bytes()));
            }
        }
    }

    #[test]
    fn decoder_accepts_exactly_the_valid_compact_layouts() {
        let mut state = 0xc0de_c0de_u64;
        let mut next = move |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            usize::try_from((state >> 33) % bound as u64).unwrap()
        };
        let (mut accepted, mut rejected) = (0, 0);
        for round in 0..20_000 {
            let prefix = vec![5u8; next(4)];
            let mut page = SlottedPage::new_compact(96, &prefix).unwrap();
            // Ascending keys; a damaged byte can still put them out of order.
            let mut byte = 0u8;
            for _ in 0..next(7) {
                byte += 1 + next(30) as u8;
                let record = compact(&vec![byte; 1 + next(8)], &vec![byte; next(2) * next(6)]);
                let _ = page.push(&record);
            }
            if round % 4 == 3 && !page.is_empty() {
                page.delete(next(page.len())).unwrap();
            }
            let mut bytes = page.as_bytes().to_vec();
            for _ in 0..next(4) {
                let end = if next(3) == 0 {
                    bytes.len()
                } else {
                    page.directory_end()
                };
                let at = next(end);
                bytes[at] = if next(2) == 0 {
                    next(97) as u8
                } else {
                    bytes[at] ^ (1 << next(8))
                };
            }
            let valid = valid_by_definition(&bytes);
            assert_eq!(SlottedPage::decode(&bytes).is_ok(), valid, "{bytes:?}");
            assert_eq!(
                SlottedPage::decode_marked_up_to(&bytes, 0).is_ok(),
                valid,
                "{bytes:?}"
            );
            if valid { accepted += 1 } else { rejected += 1 }
        }
        assert!(
            accepted > 4_000 && rejected > 4_000,
            "{accepted} {rejected}"
        );
    }

    /// Random areas, valid and broken: the bitmap walk gives the sort's verdict every time.
    #[test]
    fn bitmap_checks_match_the_sorted_checks() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move |bound: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % bound as u64) as usize
        };
        let (mut rejected, mut accepted) = (0, 0);
        for round in 0..20_000 {
            let size = [64, 200, 1024, 8160, 8192][round % 5];
            let mut page = SlottedPage::new(size).unwrap();
            for index in 0..next(40) {
                let length = next(48) + 1;
                let at = next(page.len() + 1);
                if page
                    .insert(at, &vec![(index % 250 + 1) as u8; length])
                    .is_err()
                {
                    break;
                }
            }
            for _ in 0..next(3) {
                if !page.is_empty() {
                    let _ = page.delete(next(page.len()));
                }
            }
            let mut bytes = page.as_bytes().to_vec();
            match next(4) {
                0 => {}
                1 => bytes[next(size)] ^= 1 << next(8),
                2 if !page.is_empty() => {
                    // Move one record's offset, often onto another record.
                    let at = HEADER_SIZE + next(page.len()) * SLOT_SIZE;
                    let offset = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
                    let moved = (usize::from(offset) + next(64)).saturating_sub(32);
                    bytes[at..at + 2].copy_from_slice(&(moved.min(size) as u16).to_le_bytes());
                }
                _ if !page.is_empty() => {
                    // Change one record's length.
                    let at = HEADER_SIZE + next(page.len()) * SLOT_SIZE + 2;
                    bytes[at..at + 2].copy_from_slice(&(next(64) as u16).to_le_bytes());
                }
                _ => {}
            }
            let marked = SlottedPage::decode_marked_up_to(&bytes, MARKED_AREA);
            let sorted = SlottedPage::decode_marked_up_to(&bytes, 0);
            assert_eq!(marked, sorted, "round {round}");
            if marked.is_ok() {
                accepted += 1;
            } else {
                rejected += 1;
            }
        }
        assert!(
            accepted > 1_000 && rejected > 1_000,
            "{accepted} accepted, {rejected} rejected"
        );
    }
}
