// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Prototype leaf page codecs (see `docs/research/RECORD_FRAMING_V2.md` and
//! `docs/research/LEAF_PREFIX_COMPRESSION.md`). Isolated: the engine never calls this.
//!
//! A page is the existing 8 KiB image: 32-byte page header with CRC32C (unchanged), 24-byte node
//! header, then the slotted area. The area header is `count u16 | heap start u16 | layout u8 |
//! group limit u8 | reserved u16 = 0`. Today bytes 4..8 are reserved and must be zero, so a
//! build that does not know the layouts rejects these pages ("nonzero slotted header reserved
//! bytes") instead of misreading them.
//!
//! Layouts (`layout` byte):
//! - 0 `Current`: 4-byte slots (offset, length); record `klen u16 | key | value`. The encoding
//!   the engine writes today, used as the baseline.
//! - 1 `F2`: 2-byte slots (offset only); record `uvar(klen << 1 | has_value) key [uvar(vlen)] value`.
//! - 2 `F2` derived: as 1 but `vlen` is omitted when an [`Oracle`] knows the namespace's value
//!   length (schema-derived length).
//! - 3 `Prefix`: one 2-byte directory entry per *group* of up to `group limit` records. Group
//!   `n u8 | record{n}`; record `uvar(shared) uvar(suffix << 1 | has_value) suffix [uvar(vlen)]
//!   value`. The length follows the key because the oracle needs the key. The first record of a group has `shared = 0` (restart point, a full key).
//! - 4 `Prefix` derived: as 3 with the oracle omitting `vlen`.

use pincore::{format::crc32c, slotted::SlottedPage};

use super::row3::{Res, fail, get_uvar, put_uvar, uvar_len};

pub const PAGE_HEADER: usize = 32;
pub const NODE_HEADER: usize = 24;
pub const AREA_HEADER: usize = 8;
/// Page header plus node header: the area starts here.
pub const AREA_OFFSET: usize = PAGE_HEADER + NODE_HEADER;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Framing {
    Current,
    F2 { derived: bool },
    Prefix { derived: bool, group: u8 },
}

impl Framing {
    pub fn layout_byte(self) -> u8 {
        match self {
            Self::Current => 0,
            Self::F2 { derived: false } => 1,
            Self::F2 { derived: true } => 2,
            Self::Prefix { derived: false, .. } => 3,
            Self::Prefix { derived: true, .. } => 4,
        }
    }
    fn derived(self) -> bool {
        matches!(
            self,
            Self::F2 { derived: true } | Self::Prefix { derived: true, .. }
        )
    }
    /// Bytes of one directory entry.
    pub fn slot_bytes(self) -> usize {
        if self == Self::Current { 4 } else { 2 }
    }
}

/// Knows the value length of records whose namespace has a schema-derived length. `None` means
/// the namespace is unknown and the length is stored.
pub trait Oracle {
    fn value_len(&self, key: &[u8], rest: &[u8]) -> Option<Res<usize>>;
}

/// Usable bytes for the directory and the records of an area.
pub fn capacity(page_size: usize) -> usize {
    page_size - AREA_OFFSET - AREA_HEADER
}

fn lcp(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// Whether a record stores its value length (versus an empty value or an oracle-derived one).
pub fn stores_length(
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    key: &[u8],
    value: &[u8],
) -> bool {
    !value.is_empty()
        && framing != Framing::Current
        && !(framing.derived() && oracle.is_some_and(|o| o.value_len(key, value).is_some()))
}

/// Bytes one record adds to a page, given the previous key of its group (`None` starts a group).
pub fn record_cost(
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    previous: Option<&[u8]>,
    key: &[u8],
    value: &[u8],
) -> usize {
    let has = usize::from(!value.is_empty());
    let explicit = |key: &[u8]| -> bool {
        has == 1
            && !(framing.derived() && oracle.is_some_and(|o| o.value_len(key, value).is_some()))
    };
    match framing {
        Framing::Current => 4 + 2 + key.len() + value.len(),
        Framing::F2 { .. } => {
            let header = uvar_len(((key.len() << 1) | has) as u64);
            let vlen = if explicit(key) {
                uvar_len(value.len() as u64)
            } else {
                0
            };
            2 + header + vlen + key.len() + value.len()
        }
        Framing::Prefix { .. } => {
            let shared = previous.map_or(0, |p| lcp(p, key));
            let suffix = key.len() - shared;
            let header = uvar_len(shared as u64) + uvar_len(((suffix << 1) | has) as u64);
            let vlen = if explicit(key) {
                uvar_len(value.len() as u64)
            } else {
                0
            };
            let group = if previous.is_none() { 2 + 1 } else { 0 };
            group + header + vlen + suffix + value.len()
        }
    }
}

pub fn put_record(
    out: &mut Vec<u8>,
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    previous: Option<&[u8]>,
    key: &[u8],
    value: &[u8],
) {
    let has = u64::from(!value.is_empty());
    let explicit = has == 1
        && !(framing.derived() && oracle.is_some_and(|o| o.value_len(key, value).is_some()));
    match framing {
        Framing::Current => {
            out.extend_from_slice(&(key.len() as u16).to_le_bytes());
            out.extend_from_slice(key);
            out.extend_from_slice(value);
        }
        Framing::F2 { .. } => {
            put_uvar(out, ((key.len() as u64) << 1) | has);
            out.extend_from_slice(key);
            if explicit {
                put_uvar(out, value.len() as u64);
            }
            out.extend_from_slice(value);
        }
        Framing::Prefix { .. } => {
            let shared = previous.map_or(0, |p| lcp(p, key));
            put_uvar(out, shared as u64);
            put_uvar(out, (((key.len() - shared) as u64) << 1) | has);
            out.extend_from_slice(&key[shared..]);
            if explicit {
                put_uvar(out, value.len() as u64);
            }
            out.extend_from_slice(value);
        }
    }
}

/// Encodes the area (header, directory, records packed ascending against the end). Returns an
/// error when the records do not fit.
pub fn encode_area(
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    page_size: usize,
    records: &[(&[u8], &[u8])],
) -> Res<Vec<u8>> {
    if !(AREA_OFFSET + AREA_HEADER + 16..=65_536 + 1024).contains(&page_size) {
        return fail("unsupported page size");
    }
    let area_len = page_size - AREA_OFFSET;
    // Every offset is below the area length, which must fit in 16 bits.
    if area_len > usize::from(u16::MAX) {
        return fail("area exceeds 65535 bytes: 16-bit offsets cannot address it");
    }
    let mut heap = Vec::new();
    let mut dir: Vec<usize> = Vec::new();
    match framing {
        Framing::Current | Framing::F2 { .. } => {
            for (key, value) in records {
                dir.push(heap.len());
                put_record(&mut heap, framing, oracle, None, key, value);
            }
        }
        Framing::Prefix { group, .. } => {
            if group == 0 {
                return fail("group limit must be at least 1");
            }
            let mut chunks = records.chunks(usize::from(group));
            for chunk in &mut chunks {
                dir.push(heap.len());
                heap.push(chunk.len() as u8);
                let mut previous: Option<&[u8]> = None;
                for (key, value) in chunk {
                    put_record(&mut heap, framing, oracle, previous, key, value);
                    previous = Some(key);
                }
            }
        }
    }
    let slot = framing.slot_bytes();
    let directory = AREA_HEADER + dir.len() * slot;
    if directory + heap.len() > area_len {
        return fail("records do not fit");
    }
    let heap_start = area_len - heap.len();
    let mut area = vec![0u8; area_len];
    area[0..2].copy_from_slice(&(dir.len() as u16).to_le_bytes());
    area[2..4].copy_from_slice(&(heap_start as u16).to_le_bytes());
    if framing != Framing::Current {
        area[4] = framing.layout_byte();
        if let Framing::Prefix { group, .. } = framing {
            area[5] = group;
        }
    }
    for (index, &offset) in dir.iter().enumerate() {
        let at = AREA_HEADER + index * slot;
        let absolute = heap_start + offset;
        area[at..at + 2].copy_from_slice(&(absolute as u16).to_le_bytes());
        if framing == Framing::Current {
            let end = dir.get(index + 1).map_or(heap.len(), |&next| next);
            area[at + 2..at + 4].copy_from_slice(&((end - offset) as u16).to_le_bytes());
        }
    }
    area[heap_start..].copy_from_slice(&heap);
    Ok(area)
}

/// Wraps an area in a page image: page header (magic, version 1, data page, id, generation,
/// payload length, CRC32C) and node header (leaf, sibling link).
pub fn image(page_size: usize, page_no: u64, area: &[u8]) -> Vec<u8> {
    let mut image = vec![0u8; page_size];
    image[..4].copy_from_slice(b"PINP");
    image[4..6].copy_from_slice(&1u16.to_le_bytes());
    image[6] = 1;
    image[8..16].copy_from_slice(&(page_no + 1).to_le_bytes());
    image[16..24].copy_from_slice(&1u64.to_le_bytes());
    image[24..28].copy_from_slice(&((NODE_HEADER + area.len()) as u32).to_le_bytes());
    image[PAGE_HEADER] = 1; // leaf
    image[PAGE_HEADER + 8..PAGE_HEADER + 16].copy_from_slice(&(page_no + 2).to_le_bytes());
    image[PAGE_HEADER + 16..PAGE_HEADER + 24].copy_from_slice(&1u64.to_le_bytes());
    image[AREA_OFFSET..AREA_OFFSET + area.len()].copy_from_slice(area);
    let mut covered = image[..28].to_vec();
    covered.extend_from_slice(&image[PAGE_HEADER..]);
    let crc = crc32c(&covered);
    image[28..32].copy_from_slice(&crc.to_le_bytes());
    image
}

/// Checks the page header and CRC; returns the area.
pub fn area_of(image: &[u8]) -> Res<&[u8]> {
    if image.len() < AREA_OFFSET + AREA_HEADER || &image[..4] != b"PINP" {
        return fail("bad page header");
    }
    let mut covered = image[..28].to_vec();
    covered.extend_from_slice(&image[PAGE_HEADER..]);
    if crc32c(&covered).to_le_bytes() != image[28..32] {
        return fail("page checksum mismatch");
    }
    let payload = u32::from_le_bytes(image[24..28].try_into().unwrap()) as usize;
    if payload + PAGE_HEADER != image.len() || image[PAGE_HEADER] != 1 {
        return fail("bad payload length or node kind");
    }
    Ok(&image[AREA_OFFSET..])
}

type Entry = (Vec<u8>, Vec<u8>);
type Owned = Vec<Entry>;

/// Strict decode of an area into its records. Rejects every structural inconsistency: counts,
/// offsets, overlaps, nonzero free space, unordered keys, shared lengths past the previous key.
pub fn decode_area(area: &[u8], oracle: Option<&dyn Oracle>) -> Res<Owned> {
    if area.len() < AREA_HEADER || area.len() > usize::from(u16::MAX) {
        return fail("bad area size");
    }
    let count = usize::from(u16::from_le_bytes([area[0], area[1]]));
    let heap_start = usize::from(u16::from_le_bytes([area[2], area[3]]));
    let layout = area[4];
    if area[6] != 0 || area[7] != 0 {
        return fail("reserved header bytes");
    }
    let framing = match layout {
        0 if area[5] == 0 => Framing::Current,
        1 if area[5] == 0 => Framing::F2 { derived: false },
        2 if area[5] == 0 => Framing::F2 { derived: true },
        3 | 4 if area[5] != 0 => Framing::Prefix {
            derived: layout == 4,
            group: area[5],
        },
        _ => return fail("unknown layout"),
    };
    let slot = framing.slot_bytes();
    let directory_end = AREA_HEADER + count * slot;
    if directory_end > heap_start || heap_start > area.len() {
        return fail("directory or heap out of bounds");
    }
    let mut extents: Vec<(usize, usize)> = Vec::new();
    let mut records: Owned = Vec::new();
    for index in 0..count {
        let at = AREA_HEADER + index * slot;
        let offset = usize::from(u16::from_le_bytes([area[at], area[at + 1]]));
        if offset < heap_start || offset >= area.len() {
            return fail("record offset out of bounds");
        }
        let end = match framing {
            Framing::Current => {
                let length = usize::from(u16::from_le_bytes([area[at + 2], area[at + 3]]));
                let end = offset + length;
                if end > area.len() {
                    return fail("record out of bounds");
                }
                let record = &area[offset..end];
                if record.len() < 2 {
                    return fail("short record");
                }
                let klen = usize::from(u16::from_le_bytes([record[0], record[1]]));
                if 2 + klen > record.len() {
                    return fail("key past record");
                }
                records.push((record[2..2 + klen].to_vec(), record[2 + klen..].to_vec()));
                end
            }
            Framing::F2 { .. } => {
                let (record, end) = read_record(framing, oracle, area, offset, None)?;
                records.push(record);
                end
            }
            Framing::Prefix { group, .. } => {
                let n = usize::from(*area.get(offset).ok_or("group past area")?);
                if n == 0 || n > usize::from(group) {
                    return fail("group size out of range");
                }
                let mut at = offset + 1;
                let mut previous: Option<Vec<u8>> = None;
                for _ in 0..n {
                    let (record, end) =
                        read_record(framing, oracle, area, at, previous.as_deref())?;
                    previous = Some(record.0.clone());
                    records.push(record);
                    at = end;
                }
                at
            }
        };
        extents.push((offset, end));
    }
    extents.sort_unstable();
    let mut covered_to = heap_start;
    let mut zero = area[directory_end..heap_start].iter().all(|&b| b == 0);
    for &(offset, end) in &extents {
        if offset < covered_to {
            return fail("overlapping records");
        }
        zero &= area[covered_to..offset].iter().all(|&b| b == 0);
        covered_to = end;
    }
    zero &= area[covered_to..].iter().all(|&b| b == 0);
    if !zero {
        return fail("nonzero free space");
    }
    if records.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return fail("keys not strictly ascending");
    }
    Ok(records)
}

/// Reads one F2 or prefix record at `at`; returns the record and the end offset.
fn read_record(
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    area: &[u8],
    at: usize,
    previous: Option<&[u8]>,
) -> Res<(Entry, usize)> {
    let mut pos = at;
    let (shared, header) = match framing {
        Framing::Prefix { .. } => {
            let shared = usize::try_from(get_uvar(area, &mut pos)?).map_err(|_| "shared")?;
            (shared, get_uvar(area, &mut pos)?)
        }
        _ => (0, get_uvar(area, &mut pos)?),
    };
    let has = header & 1 == 1;
    let suffix = usize::try_from(header >> 1).map_err(|_| "key length")?;
    let base = previous.unwrap_or(&[]);
    if shared > base.len() {
        return fail("shared prefix past previous key");
    }
    let key_end = pos.checked_add(suffix).ok_or("key length")?;
    let mut key = base[..shared].to_vec();
    key.extend_from_slice(area.get(pos..key_end).ok_or("key past area")?);
    pos = key_end;
    let length = if !has {
        0
    } else {
        let derived = if framing.derived() {
            oracle.and_then(|o| o.value_len(&key, area.get(pos..).unwrap_or(&[])))
        } else {
            None
        };
        let length = match derived {
            Some(length) => length?,
            None => usize::try_from(get_uvar(area, &mut pos)?).map_err(|_| "value length")?,
        };
        if length == 0 {
            return fail("has_value flag with empty value");
        }
        length
    };
    let end = pos.checked_add(length).ok_or("value length")?;
    let value = area.get(pos..end).ok_or("value past area")?.to_vec();
    Ok(((key, value), end))
}

#[inline(always)]
fn uv(area: &[u8], pos: &mut usize) -> Res<u64> {
    match area.get(*pos) {
        Some(&byte) if byte < 0x80 => {
            *pos += 1;
            Ok(u64::from(byte))
        }
        _ => get_uvar(area, pos),
    }
}

/// Value length of a record whose key ends at `pos` (`has` = the has-value flag).
#[inline(always)]
fn value_extent(
    framing: Framing,
    oracle: Option<&dyn Oracle>,
    area: &[u8],
    key: &[u8],
    pos: &mut usize,
    has: bool,
) -> Res<usize> {
    if !has {
        return Ok(0);
    }
    let derived = if framing.derived() {
        oracle.and_then(|o| o.value_len(key, area.get(*pos..).unwrap_or(&[])))
    } else {
        None
    };
    match derived {
        Some(length) => length,
        None => Ok(uv(area, pos)? as usize),
    }
}

/// Looks up `key` in an area without decoding the whole page. Returns the value's byte range
/// within `area` and the number of key comparisons performed. Nothing is allocated.
pub fn search(
    area: &[u8],
    oracle: Option<&dyn Oracle>,
    key: &[u8],
    scratch: &mut Vec<u8>,
) -> Res<(Option<(usize, usize)>, usize)> {
    let count = usize::from(u16::from_le_bytes([area[0], area[1]]));
    let framing = match area[4] {
        0 => Framing::Current,
        1 => Framing::F2 { derived: false },
        2 => Framing::F2 { derived: true },
        3 => Framing::Prefix {
            derived: false,
            group: area[5],
        },
        4 => Framing::Prefix {
            derived: true,
            group: area[5],
        },
        _ => return fail("unknown layout"),
    };
    let slot = framing.slot_bytes();
    let offset_of = |index: usize| {
        let at = AREA_HEADER + index * slot;
        usize::from(u16::from_le_bytes([area[at], area[at + 1]]))
    };
    let mut compares = 0;
    // Binary search over directory entries: records for Current/F2, group heads for Prefix.
    let (mut low, mut high) = (0usize, count);
    let mut group = None;
    while low < high {
        let mid = (low + high) / 2;
        let offset = offset_of(mid);
        compares += 1;
        // (key start, key length, flag) of the record or group head at `offset`.
        let (start, klen, has) = match framing {
            Framing::Current => {
                let klen = usize::from(u16::from_le_bytes([area[offset], area[offset + 1]]));
                (offset + 2, klen, true)
            }
            Framing::F2 { .. } => {
                let mut pos = offset;
                let header = uv(area, &mut pos)?;
                (pos, (header >> 1) as usize, header & 1 == 1)
            }
            Framing::Prefix { .. } => {
                // Group head: n, shared (0), header, full key.
                let mut pos = offset + 1;
                uv(area, &mut pos)?;
                let header = uv(area, &mut pos)?;
                (pos, (header >> 1) as usize, header & 1 == 1)
            }
        };
        let head = area.get(start..start + klen).ok_or("key past area")?;
        match head.cmp(key) {
            std::cmp::Ordering::Equal => {
                if matches!(framing, Framing::Prefix { .. }) {
                    group = Some(mid);
                    break;
                }
                let range = if framing == Framing::Current {
                    let end = offset
                        + usize::from(u16::from_le_bytes([
                            area[AREA_HEADER + mid * 4 + 2],
                            area[AREA_HEADER + mid * 4 + 3],
                        ]));
                    (start + klen, end)
                } else {
                    let mut pos = start + klen;
                    let length = value_extent(framing, oracle, area, head, &mut pos, has)?;
                    (pos, pos + length)
                };
                return Ok((Some(range), compares));
            }
            std::cmp::Ordering::Less => {
                group = Some(mid);
                low = mid + 1;
            }
            std::cmp::Ordering::Greater => high = mid,
        }
    }
    let (Some(group), Framing::Prefix { .. }) = (group, framing) else {
        return Ok((None, compares));
    };
    // Scan the group, rebuilding each key into `scratch` and comparing it with `key`.
    let mut pos = offset_of(group);
    let n = usize::from(area[pos]);
    pos += 1;
    scratch.clear();
    for _ in 0..n {
        let shared = uv(area, &mut pos)? as usize;
        let header = uv(area, &mut pos)?;
        let suffix = (header >> 1) as usize;
        scratch.truncate(shared);
        scratch.extend_from_slice(area.get(pos..pos + suffix).ok_or("key past area")?);
        pos += suffix;
        let length = value_extent(framing, oracle, area, scratch, &mut pos, header & 1 == 1)?;
        compares += 1;
        match scratch.as_slice().cmp(key) {
            std::cmp::Ordering::Equal => return Ok((Some((pos, pos + length)), compares)),
            std::cmp::Ordering::Greater => return Ok((None, compares)),
            std::cmp::Ordering::Less => pos += length,
        }
    }
    Ok((None, compares))
}

/// Visits every record in key order without allocating (the key of a prefix record is rebuilt
/// in `scratch`). Used to cost sequential scans.
pub fn for_each(
    area: &[u8],
    oracle: Option<&dyn Oracle>,
    scratch: &mut Vec<u8>,
    mut visit: impl FnMut(&[u8], &[u8]),
) -> Res<()> {
    let count = usize::from(u16::from_le_bytes([area[0], area[1]]));
    let framing = match area[4] {
        0 => Framing::Current,
        1 => Framing::F2 { derived: false },
        2 => Framing::F2 { derived: true },
        3 => Framing::Prefix {
            derived: false,
            group: area[5],
        },
        4 => Framing::Prefix {
            derived: true,
            group: area[5],
        },
        _ => return fail("unknown layout"),
    };
    let slot = framing.slot_bytes();
    for index in 0..count {
        let at = AREA_HEADER + index * slot;
        let mut pos = usize::from(u16::from_le_bytes([area[at], area[at + 1]]));
        match framing {
            Framing::Current => {
                let end = pos + usize::from(u16::from_le_bytes([area[at + 2], area[at + 3]]));
                let klen = usize::from(u16::from_le_bytes([area[pos], area[pos + 1]]));
                visit(&area[pos + 2..pos + 2 + klen], &area[pos + 2 + klen..end]);
            }
            Framing::F2 { .. } => {
                let header = uv(area, &mut pos)?;
                let klen = (header >> 1) as usize;
                let key = area.get(pos..pos + klen).ok_or("key past area")?;
                pos += klen;
                let length = value_extent(framing, oracle, area, key, &mut pos, header & 1 == 1)?;
                visit(key, area.get(pos..pos + length).ok_or("value past area")?);
            }
            Framing::Prefix { .. } => {
                let n = usize::from(area[pos]);
                pos += 1;
                scratch.clear();
                for _ in 0..n {
                    let shared = uv(area, &mut pos)? as usize;
                    let header = uv(area, &mut pos)?;
                    let suffix = (header >> 1) as usize;
                    scratch.truncate(shared);
                    scratch.extend_from_slice(area.get(pos..pos + suffix).ok_or("key past area")?);
                    pos += suffix;
                    let length =
                        value_extent(framing, oracle, area, scratch, &mut pos, header & 1 == 1)?;
                    visit(
                        scratch,
                        area.get(pos..pos + length).ok_or("value past area")?,
                    );
                    pos += length;
                }
            }
        }
    }
    Ok(())
}

/// Search in the current format through the engine's own slotted page (binary search over
/// slots, as `Node::search` does).
pub fn search_current(page: &SlottedPage, key: &[u8]) -> Option<usize> {
    let (mut low, mut high) = (0, page.len());
    while low < high {
        let mid = (low + high) / 2;
        let record = page.get(mid).ok()?;
        let klen = usize::from(u16::from_le_bytes([record[0], record[1]]));
        match record[2..2 + klen].cmp(key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Shape;
    impl Oracle for Shape {
        // Keys starting with 'r': a one-byte length prefix inside the value.
        fn value_len(&self, key: &[u8], rest: &[u8]) -> Option<Res<usize>> {
            (key.first() == Some(&b'r')).then(|| {
                rest.first()
                    .map(|&n| usize::from(n) + 1)
                    .ok_or_else(|| "short".to_owned())
            })
        }
    }

    fn sample(n: usize) -> Vec<(Vec<u8>, Vec<u8>)> {
        (0..n)
            .map(|i| {
                let mut key = if i % 3 == 0 {
                    b"r".to_vec()
                } else {
                    b"s".to_vec()
                };
                key.extend_from_slice(format!("key-{:06}", i * 7).as_bytes());
                let value = match i % 3 {
                    0 => {
                        let body = vec![i as u8; i % 40];
                        let mut v = vec![body.len() as u8];
                        v.extend(body);
                        v
                    }
                    1 => Vec::new(),
                    _ => vec![9; 1 + i % 5],
                };
                (key, value)
            })
            .collect::<Vec<_>>()
    }

    fn sorted(mut v: Vec<(Vec<u8>, Vec<u8>)>) -> Vec<(Vec<u8>, Vec<u8>)> {
        v.sort();
        v
    }

    const ALL: [Framing; 6] = [
        Framing::Current,
        Framing::F2 { derived: false },
        Framing::F2 { derived: true },
        Framing::Prefix {
            derived: false,
            group: 8,
        },
        Framing::Prefix {
            derived: true,
            group: 16,
        },
        Framing::Prefix {
            derived: true,
            group: 1,
        },
    ];

    #[test]
    fn every_layout_round_trips_byte_for_byte_and_searches() {
        let records = sorted(sample(60));
        let refs: Vec<(&[u8], &[u8])> = records
            .iter()
            .map(|(k, v)| (k.as_slice(), v.as_slice()))
            .collect();
        for framing in ALL {
            let area = encode_area(framing, Some(&Shape), 8192, &refs).unwrap();
            let page = image(8192, 3, &area);
            let area = area_of(&page).unwrap();
            let decoded = decode_area(area, Some(&Shape)).unwrap();
            assert_eq!(decoded, records, "{framing:?}");
            let again = encode_area(framing, Some(&Shape), 8192, &refs).unwrap();
            assert_eq!(again, area);
            let mut scratch = Vec::new();
            for (key, value) in &records {
                let (found, _) = search(area, Some(&Shape), key, &mut scratch).unwrap();
                let found = found.map(|(s, e)| area[s..e].to_vec());
                assert_eq!(found.as_ref(), Some(value), "{framing:?} {key:?}");
            }
            assert!(
                search(area, Some(&Shape), b"absent", &mut scratch)
                    .unwrap()
                    .0
                    .is_none()
            );
            // The cost model must equal the encoded size.
            let mut used = 0;
            let mut previous: Option<&[u8]> = None;
            let mut in_group = 0;
            for (key, value) in &records {
                if let Framing::Prefix { group, .. } = framing {
                    if in_group == usize::from(group) {
                        previous = None;
                        in_group = 0;
                    }
                    in_group += 1;
                }
                used += record_cost(framing, Some(&Shape), previous, key, value);
                previous = Some(key);
            }
            let heap = area.len() - usize::from(u16::from_le_bytes([area[2], area[3]]));
            let dir = usize::from(u16::from_le_bytes([area[0], area[1]])) * framing.slot_bytes();
            assert_eq!(used, heap + dir, "{framing:?}");
        }
    }

    #[test]
    fn corrupt_pages_are_rejected() {
        let records = sorted(sample(40));
        let refs: Vec<(&[u8], &[u8])> = records
            .iter()
            .map(|(k, v)| (k.as_slice(), v.as_slice()))
            .collect();
        for framing in ALL {
            let area = encode_area(framing, Some(&Shape), 8192, &refs).unwrap();
            let page = image(8192, 0, &area);
            let mut bad = page.clone();
            bad[AREA_OFFSET + 100] ^= 1;
            assert!(area_of(&bad).is_err(), "checksum {framing:?}");
            // Structural corruption with a valid checksum: flip bytes in the area itself.
            let mut rejected = 0;
            let mut total = 0;
            for at in (AREA_HEADER..area.len()).step_by(7) {
                let mut damaged = area.clone();
                damaged[at] ^= 0x5a;
                total += 1;
                if decode_area(&damaged, Some(&Shape))
                    .map(|d| d != records)
                    .unwrap_or(true)
                {
                    rejected += 1;
                }
            }
            // A flipped bit may land in a value or key byte and decode to different records,
            // which the checksum (not the structure) catches; it must never decode unchanged.
            assert_eq!(rejected, total, "{framing:?}");
            let mut bad = area.clone();
            bad[4] = 9;
            assert!(decode_area(&bad, None).is_err());
            let mut bad = area.clone();
            bad[7] = 1;
            assert!(decode_area(&bad, None).is_err());
        }
    }

    #[test]
    fn sixteen_bit_offsets_cover_every_supported_page_size() {
        let records: Vec<(Vec<u8>, Vec<u8>)> = (0..4000)
            .map(|i| (format!("k{i:08}").into_bytes(), vec![1u8; 20]))
            .collect();
        for page_size in [4096usize, 8192, 16384, 32768, 65536] {
            let mut fit = 0;
            let refs: Vec<(&[u8], &[u8])> = records
                .iter()
                .map(|(k, v)| (k.as_slice(), v.as_slice()))
                .collect();
            for n in (1..=refs.len()).rev() {
                if let Ok(area) = encode_area(
                    Framing::Prefix {
                        derived: false,
                        group: 16,
                    },
                    None,
                    page_size,
                    &refs[..n],
                ) {
                    assert!(area.len() <= usize::from(u16::MAX));
                    let decoded = decode_area(&area, None).unwrap();
                    assert_eq!(decoded.len(), n);
                    fit = n;
                    break;
                }
            }
            assert!(fit > 0, "{page_size}");
        }
        // 131072-byte pages would need offsets above 65535: refused, not wrapped.
        assert!(encode_area(Framing::F2 { derived: false }, None, 131_072, &[]).is_err());
    }
}
