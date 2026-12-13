// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Experimental single-page records anchored to a complete after-image in
//! the current replay suffix. Deltas never become anchors.

use std::sync::Arc;

use pindb_types::{Error, PageId, Result};

use crate::{
    format::{PAGE_SIZE, PageImage, crc32c, decode_slot},
    wal::{
        BatchMetadata, HEADER_SIZE, PageFrame, WalIdentity, decode_batch_header, encode_batch,
        validate_batch_header_prefix,
    },
};

pub(crate) const MAGIC: &[u8; 4] = b"PNWD";
const VERSION: [u8; 2] = 2u16.to_le_bytes();
const FULL_VERSION: [u8; 2] = 1u16.to_le_bytes();
const FULL_MAGIC: &[u8; 4] = b"PNWB";
const BODY_PREFIX: usize = 18;
const MIN_BODY: usize = BODY_PREFIX + 4 + 1 + 4;
const MAX_BODY: usize = 1024;
const MAX_PATCHES: u16 = 16;
const ANCHOR_SLOTS: usize = 64;

#[derive(Clone, Default)]
pub(crate) struct Anchors {
    slots: Vec<Option<(PageId, Arc<PageImage>)>>,
}

impl Anchors {
    pub(crate) fn reset(&mut self) {
        self.slots.clear();
    }

    fn index(id: PageId) -> usize {
        (id.get() % ANCHOR_SLOTS as u64) as usize
    }

    fn get(&self, id: PageId) -> Option<&PageImage> {
        let (resident, image) = self.slots.get(Self::index(id))?.as_ref()?;
        (*resident == id).then_some(image.as_ref())
    }

    pub(crate) fn remember<'a>(
        &mut self,
        mut frames: impl ExactSizeIterator<Item = PageFrame<'a>>,
    ) {
        if frames.len() != 1 {
            return;
        }
        let frame = frames.next().expect("one full WAL frame");
        if self.slots.is_empty() {
            self.slots.resize_with(ANCHOR_SLOTS, || None);
        }
        let index = Self::index(frame.id);
        self.slots[index] = Some((frame.id, Arc::new(*frame.image)));
    }

    /// Fall back to a full record when no current live anchor shares the
    /// generation, or when the changed runs exceed the compact limits.
    pub(crate) fn encode(&self, full: &[u8], frames: &[PageFrame<'_>]) -> Option<Vec<u8>> {
        let [frame] = frames else { return None };
        let target = frame.image;
        let base = self.get(frame.id)?;
        if target[6] != 1 || base[6] != 1 || base[16..24] != target[16..24] {
            return None;
        }
        let mut bytes = Vec::with_capacity(HEADER_SIZE + 128);
        bytes.extend_from_slice(&full[..HEADER_SIZE]);
        bytes.extend_from_slice(&frame.id.get().to_le_bytes());
        bytes.extend_from_slice(&base[28..32]);
        bytes.extend_from_slice(&target[28..32]);
        bytes.extend_from_slice(&[0; 2]);
        let mut count = 0;
        let mut cursor = 0;
        while let Some(relative) = base[cursor..]
            .iter()
            .zip(&target[cursor..])
            .position(|(a, b)| a != b)
        {
            let start = cursor + relative;
            let length = base[start..]
                .iter()
                .zip(&target[start..])
                .take_while(|(a, b)| a != b)
                .count();
            count += 1;
            if count > MAX_PATCHES || bytes.len() + 8 + length > HEADER_SIZE + MAX_BODY {
                return None;
            }
            cursor = start + length;
            bytes.extend_from_slice(&(start as u16).to_le_bytes());
            bytes.extend_from_slice(&(length as u16).to_le_bytes());
            bytes.extend_from_slice(&target[start..cursor]);
        }
        if count == 0 {
            return None;
        }
        bytes[HEADER_SIZE + 16..HEADER_SIZE + 18].copy_from_slice(&count.to_le_bytes());
        let length = bytes.len() - HEADER_SIZE + 4;
        bytes[..4].copy_from_slice(MAGIC);
        bytes[4..6].copy_from_slice(&VERSION);
        bytes[56..60].copy_from_slice(&(length as u32).to_le_bytes());
        let header_crc = crc32c(&bytes[..60]);
        bytes[60..64].copy_from_slice(&header_crc.to_le_bytes());
        bytes.extend_from_slice(&crc32c(&bytes).to_le_bytes());
        Some(bytes)
    }

    pub(crate) fn expand(&self, bytes: &[u8], metadata: BatchMetadata) -> Result<Vec<u8>> {
        // The scanner bounds length and reads the entire record first.
        let (record, trailer) = bytes.split_at(bytes.len() - 4);
        if crc32c(record).to_le_bytes() != trailer {
            return Err(Error::Corruption("compact WAL record checksum mismatch"));
        }
        let body = &record[HEADER_SIZE..];
        let id = PageId::new(u64::from_le_bytes(body[..8].try_into().unwrap()))
            .ok_or(Error::Corruption("zero compact WAL page ID"))?;
        let base = self
            .get(id)
            .ok_or(Error::Corruption("missing compact WAL anchor"))?;
        if base[28..32] != body[8..12] {
            return Err(Error::Corruption("compact WAL anchor checksum mismatch"));
        }
        let count = u16::from_le_bytes(body[16..18].try_into().unwrap());
        if !(1..=MAX_PATCHES).contains(&count) {
            return Err(Error::Corruption("invalid compact WAL patch count"));
        }
        let mut target = *base;
        let mut patches = &body[BODY_PREFIX..];
        let mut previous_end = 0;
        for _ in 0..count {
            let ([start_low, start_high, len_low, len_high], rest) = patches
                .split_first_chunk::<4>()
                .ok_or(Error::Corruption("truncated compact WAL patch header"))?;
            let start = u16::from_le_bytes([*start_low, *start_high]) as usize;
            let length = u16::from_le_bytes([*len_low, *len_high]) as usize;
            let end = start + length;
            if length == 0 || start < previous_end || end > PAGE_SIZE || length > rest.len() {
                return Err(Error::Corruption("invalid compact WAL patch extent"));
            }
            target[start..end].copy_from_slice(&rest[..length]);
            patches = &rest[length..];
            previous_end = end;
        }
        if !patches.is_empty() || target[28..32] != body[12..16] {
            return Err(Error::Corruption("invalid compact WAL result"));
        }
        let old = decode_slot(base, id)?;
        let new = decode_slot(&target, id)?;
        if old.generation != new.generation || old.payload.is_none() || new.payload.is_none() {
            return Err(Error::Corruption("compact WAL changes allocation"));
        }
        encode_batch(metadata, &[PageFrame { id, image: &target }])
    }
}

fn body_length(header: &[u8]) -> Result<usize> {
    let length = u32::from_le_bytes(header[56..60].try_into().unwrap()) as usize;
    if !(MIN_BODY..=MAX_BODY).contains(&length) {
        return Err(Error::Corruption("invalid compact WAL body length"));
    }
    Ok(length)
}

pub(crate) fn header(
    prefix: &[u8; HEADER_SIZE],
    identity: WalIdentity,
) -> Result<(BatchMetadata, usize)> {
    if prefix[4..6] != VERSION {
        return Err(Error::UnsupportedFormat(u16::from_le_bytes(
            prefix[4..6].try_into().unwrap(),
        )));
    }
    if prefix[60..64] != crc32c(&prefix[..60]).to_le_bytes() {
        return Err(Error::Corruption("compact WAL header checksum mismatch"));
    }
    let length = body_length(prefix)?;
    let mut full = *prefix;
    full[..4].copy_from_slice(FULL_MAGIC);
    full[4..6].copy_from_slice(&FULL_VERSION);
    full[56..60].copy_from_slice(&1u32.to_le_bytes());
    let checksum = crc32c(&full[..60]);
    full[60..64].copy_from_slice(&checksum.to_le_bytes());
    let (metadata, _) = decode_batch_header(&full, identity)?;
    Ok((metadata, HEADER_SIZE + length))
}

pub(crate) fn validate_prefix(
    prefix: &[u8],
    identity: WalIdentity,
    first_lsn: u64,
    sequence: u64,
) -> Result<()> {
    if prefix.len() < 4 {
        return Ok(());
    }
    let known_version = prefix.len().min(6) - 4;
    if prefix[4..4 + known_version] != VERSION[..known_version] {
        return Err(Error::Corruption("invalid compact WAL version prefix"));
    }
    let mut full = prefix[..prefix.len().min(56)].to_vec();
    full[..4].copy_from_slice(FULL_MAGIC);
    full[4..4 + known_version].copy_from_slice(&FULL_VERSION[..known_version]);
    validate_batch_header_prefix(&full, identity, first_lsn, sequence)?;
    if prefix.len() >= 60 {
        body_length(prefix)?;
        if !crc32c(&prefix[..60])
            .to_le_bytes()
            .starts_with(&prefix[60..])
        {
            return Err(Error::Corruption(
                "invalid compact WAL header checksum prefix",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::encode_page;
    use pindb_types::PageGeneration;

    #[test]
    fn compact_frame_rejects_missing_wrong_and_malformed_anchors() {
        let generation = PageGeneration::INITIAL;
        let id = PageId::new(4).unwrap();
        let base = encode_page(id, generation, b"previous").unwrap();
        let updated = encode_page(id, generation, b"revision").unwrap();
        let metadata = BatchMetadata {
            identity: WalIdentity {
                database_id: [9; 16],
                epoch: 1,
            },
            transaction_id: 2,
            commit_sequence: 2,
            first_lsn: 3,
        };
        let target = [PageFrame {
            id,
            image: &updated,
        }];
        let full = encode_batch(metadata, &target).unwrap();
        let mut anchors = Anchors::default();
        assert!(anchors.encode(&full, &target).is_none());
        anchors.remember([PageFrame { id, image: &base }].into_iter());
        let compact = anchors.encode(&full, &target).unwrap();
        assert_eq!(anchors.expand(&compact, metadata).unwrap(), full);
        assert!(Anchors::default().expand(&compact, metadata).is_err());

        let mut invalid = compact.clone();
        invalid[HEADER_SIZE + BODY_PREFIX..HEADER_SIZE + BODY_PREFIX + 2]
            .copy_from_slice(&u16::MAX.to_le_bytes());
        let end = invalid.len() - 4;
        let crc = crc32c(&invalid[..end]);
        invalid[end..].copy_from_slice(&crc.to_le_bytes());
        assert!(anchors.expand(&invalid, metadata).is_err());

        let other = encode_page(id, generation, b"wrong---").unwrap();
        anchors.remember([PageFrame { id, image: &other }].into_iter());
        assert!(anchors.expand(&compact, metadata).is_err());

        let replaced = encode_page(id, generation.checked_next().unwrap(), b"revision").unwrap();
        let next = [PageFrame {
            id,
            image: &replaced,
        }];
        let full = encode_batch(metadata, &next).unwrap();
        assert!(anchors.encode(&full, &next).is_none());
    }
}
