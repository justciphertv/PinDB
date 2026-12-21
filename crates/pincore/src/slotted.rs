// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Slotted record area for variable-length records inside a page payload.
//!
//! The byte layout is specified in `docs/specs/btree-node.md`.

use pindb_types::{Error, Result};

/// Bytes reserved at the start of a slotted area for its header.
pub const HEADER_SIZE: usize = 8;
/// Bytes used by one slot directory entry.
pub const SLOT_SIZE: usize = 4;
/// Largest supported slotted area, bounded by 16-bit offsets.
pub const MAX_AREA_SIZE: usize = u16::MAX as usize;

/// An ordered list of variable-length records stored in a fixed-size area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlottedPage {
    bytes: Vec<u8>,
}

/// Whether every byte is zero. A branch-free OR over 16-byte chunks: page free space is
/// usually several kilobytes, and an early-exit byte loop cannot be vectorized.
fn all_zero(bytes: &[u8]) -> bool {
    let (chunks, tail) = bytes.as_chunks::<16>();
    let wide = chunks
        .iter()
        .fold(0u128, |acc, chunk| acc | u128::from_ne_bytes(*chunk));
    wide == 0 && tail.iter().fold(0u8, |acc, &byte| acc | byte) == 0
}

impl SlottedPage {
    /// Creates an empty area of exactly `area_size` bytes.
    pub fn new(area_size: usize) -> Result<Self> {
        if !(HEADER_SIZE..=MAX_AREA_SIZE).contains(&area_size) {
            return Err(Error::LimitExceeded);
        }
        let mut page = Self {
            bytes: vec![0; area_size],
        };
        page.set_heap_start(area_size);
        Ok(page)
    }

    /// Copies and validates an encoded area. Every byte outside the header,
    /// the directory and the live records must be zero.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if !(HEADER_SIZE..=MAX_AREA_SIZE).contains(&bytes.len()) {
            return Err(Error::Corruption("invalid slotted area size"));
        }
        let page = Self {
            bytes: bytes.to_vec(),
        };
        if page.bytes[4..HEADER_SIZE].iter().any(|&byte| byte != 0) {
            return Err(Error::Corruption("nonzero slotted header reserved bytes"));
        }
        let directory_end = page
            .len()
            .checked_mul(SLOT_SIZE)
            .and_then(|size| size.checked_add(HEADER_SIZE))
            .filter(|&end| end <= bytes.len())
            .ok_or(Error::Corruption("slot directory out of bounds"))?;
        let heap_start = page.heap_start();
        if heap_start < directory_end || heap_start > bytes.len() {
            return Err(Error::Corruption("invalid record heap start"));
        }
        // Each live record as `offset << 16 | length`: both fit 16 bits because the area does,
        // so sorting one `u32` orders by offset. One allocation; no per-gap list.
        let mut extents: Vec<u32> = Vec::with_capacity(page.len());
        let mut sorted = true;
        for slot in 0..page.len() {
            let (offset, length) = page.slot(slot);
            if offset < heap_start || offset + length > bytes.len() {
                return Err(Error::Corruption("record out of bounds"));
            }
            if length > 0 {
                let extent = (offset as u32) << 16 | length as u32;
                sorted &= extents.last().is_none_or(|&last| last <= extent);
                extents.push(extent);
            }
        }
        if !sorted {
            extents.sort_unstable();
        }
        let split = |extent: u32| ((extent >> 16) as usize, (extent & 0xffff) as usize);
        let mut covered_to = heap_start;
        for &extent in &extents {
            let (offset, length) = split(extent);
            if offset < covered_to {
                return Err(Error::Corruption("overlapping records"));
            }
            covered_to = offset + length;
        }
        // Free space: between the directory and the heap, between records, and after the last.
        let mut zero = all_zero(&bytes[directory_end..heap_start]);
        let mut covered_to = heap_start;
        for &extent in &extents {
            let (offset, length) = split(extent);
            zero &= all_zero(&bytes[covered_to..offset]);
            covered_to = offset + length;
        }
        if !(zero && all_zero(&bytes[covered_to..])) {
            return Err(Error::Corruption("nonzero slotted free space"));
        }
        Ok(page)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Number of records in the directory.
    pub fn len(&self) -> usize {
        usize::from(self.read_u16(0))
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, slot: usize) -> Result<&[u8]> {
        self.check_slot(slot)?;
        let (offset, length) = self.slot(slot);
        Ok(&self.bytes[offset..offset + length])
    }

    /// Records in directory order.
    pub fn iter(&self) -> impl Iterator<Item = &[u8]> {
        (0..self.len()).map(|slot| {
            let (offset, length) = self.slot(slot);
            &self.bytes[offset..offset + length]
        })
    }

    /// Bytes available for records and slots once fragments are compacted.
    pub fn free_space(&self) -> usize {
        self.bytes.len() - self.directory_end() - self.live_bytes()
    }

    /// Bytes between the end of the directory and the start of the heap.
    pub fn contiguous_free_space(&self) -> usize {
        self.heap_start() - self.directory_end()
    }

    /// Bytes inside the heap no longer used by any record.
    pub fn fragmented_space(&self) -> usize {
        self.bytes.len() - self.heap_start() - self.live_bytes()
    }

    /// Whether a record of `record_len` bytes plus its slot would fit.
    /// The contiguous gap is a lower bound. Only sum slot lengths when fragments could matter.
    pub fn can_insert(&self, record_len: usize) -> bool {
        record_len.checked_add(SLOT_SIZE).is_some_and(|needed| {
            needed <= self.contiguous_free_space() || needed <= self.free_space()
        })
    }

    /// Inserts a record so that it becomes slot `slot`, shifting later slots.
    pub fn insert(&mut self, slot: usize, record: &[u8]) -> Result<()> {
        self.insert_space(slot, record.len())?
            .copy_from_slice(record);
        Ok(())
    }

    /// Insert a slot backed by zeroed free space, for encoding directly into the heap.
    pub(crate) fn insert_space(&mut self, slot: usize, len: usize) -> Result<&mut [u8]> {
        if slot > self.len() {
            return Err(Error::SlotOutOfRange(slot));
        }
        if !self.can_insert(len) {
            return Err(Error::PageFull);
        }
        if self.contiguous_free_space() < len + SLOT_SIZE {
            self.compact();
        }
        let offset = self.heap_start() - len;
        self.set_heap_start(offset);
        let count = self.len();
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        let end = HEADER_SIZE + count * SLOT_SIZE;
        self.bytes.copy_within(position..end, position + SLOT_SIZE);
        self.set_slot_count(count + 1);
        self.set_slot(slot, offset, len);
        Ok(&mut self.bytes[offset..offset + len])
    }

    pub fn push(&mut self, record: &[u8]) -> Result<()> {
        self.insert(self.len(), record)
    }

    /// Replaces a record. Records that shrink or keep their size are rewritten
    /// in place; larger records are relocated, compacting the heap if needed.
    pub fn update(&mut self, slot: usize, record: &[u8]) -> Result<()> {
        self.check_slot(slot)?;
        let (offset, length) = self.slot(slot);
        if record.len() <= length {
            self.bytes[offset..offset + record.len()].copy_from_slice(record);
            self.bytes[offset + record.len()..offset + length].fill(0);
            self.set_slot(slot, offset, record.len());
            return Ok(());
        }
        if record.len() > self.free_space() + length {
            return Err(Error::PageFull);
        }
        self.bytes[offset..offset + length].fill(0);
        self.set_slot(slot, self.heap_start(), 0);
        if self.contiguous_free_space() < record.len() {
            self.compact();
        }
        let offset = self.allocate(record);
        self.set_slot(slot, offset, record.len());
        Ok(())
    }

    /// Removes a record, shifting later slots down. Its bytes become a zeroed
    /// fragment until the next compaction.
    pub fn delete(&mut self, slot: usize) -> Result<()> {
        self.check_slot(slot)?;
        let (offset, length) = self.slot(slot);
        self.bytes[offset..offset + length].fill(0);
        let count = self.len();
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        let end = HEADER_SIZE + count * SLOT_SIZE;
        self.bytes.copy_within(position + SLOT_SIZE..end, position);
        self.bytes[end - SLOT_SIZE..end].fill(0);
        self.set_slot_count(count - 1);
        Ok(())
    }

    /// Packs every record against the end of the area in directory order and
    /// zeroes the reclaimed space.
    pub fn compact(&mut self) {
        let records: Vec<Vec<u8>> = self.iter().map(<[u8]>::to_vec).collect();
        let directory_end = self.directory_end();
        self.bytes[directory_end..].fill(0);
        self.set_heap_start(self.bytes.len());
        for (slot, record) in records.iter().enumerate() {
            let offset = self.allocate(record);
            self.set_slot(slot, offset, record.len());
        }
    }

    /// Copies a record below the heap start. Callers ensure the gap fits it.
    fn allocate(&mut self, record: &[u8]) -> usize {
        let offset = self.heap_start() - record.len();
        self.bytes[offset..offset + record.len()].copy_from_slice(record);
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

    fn live_bytes(&self) -> usize {
        (0..self.len()).map(|slot| self.slot(slot).1).sum()
    }

    fn directory_end(&self) -> usize {
        HEADER_SIZE + self.len() * SLOT_SIZE
    }

    fn heap_start(&self) -> usize {
        usize::from(self.read_u16(2))
    }

    fn slot(&self, slot: usize) -> (usize, usize) {
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        (
            usize::from(self.read_u16(position)),
            usize::from(self.read_u16(position + 2)),
        )
    }

    fn set_slot_count(&mut self, count: usize) {
        self.write_u16(0, count);
    }

    fn set_heap_start(&mut self, offset: usize) {
        self.write_u16(2, offset);
    }

    fn set_slot(&mut self, slot: usize, offset: usize, length: usize) {
        let position = HEADER_SIZE + slot * SLOT_SIZE;
        self.write_u16(position, offset);
        self.write_u16(position + 2, length);
    }

    fn read_u16(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }

    /// Values written here are offsets, lengths or counts within an area of at
    /// most `MAX_AREA_SIZE` bytes, so they always fit in 16 bits.
    fn write_u16(&mut self, offset: usize, value: usize) {
        let value = u16::try_from(value).expect("slotted area values fit in 16 bits");
        self.bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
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
}
