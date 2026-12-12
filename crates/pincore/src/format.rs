// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Serialization for the prototype page layout.

use pindb_types::{Error, PageGeneration, PageId, Result};

pub const PAGE_SIZE: usize = 8192;
const HEADER_SIZE: usize = 32;
const CHECKSUM_OFFSET: usize = 28;
pub const MAX_PAYLOAD_SIZE: usize = PAGE_SIZE - HEADER_SIZE;

const MAGIC: &[u8; 4] = b"PINP";
const VERSION: u16 = 1;
const DATA_PAGE: u8 = 1;
const FREE_PAGE: u8 = 2;

pub type PageImage = [u8; PAGE_SIZE];

#[derive(Debug, PartialEq, Eq)]
pub struct DecodedPage<'image> {
    pub payload: &'image [u8],
}

pub(crate) struct DecodedSlot<'image> {
    pub generation: PageGeneration,
    /// A free slot has no payload. An empty live page has an empty slice.
    pub payload: Option<&'image [u8]>,
}

pub fn encode_page(id: PageId, generation: PageGeneration, payload: &[u8]) -> Result<PageImage> {
    encode_slot(id, generation, DATA_PAGE, payload)
}

pub(crate) fn encode_free_slot(id: PageId, generation: PageGeneration) -> Result<PageImage> {
    encode_slot(id, generation, FREE_PAGE, &[])
}

fn encode_slot(
    id: PageId,
    generation: PageGeneration,
    kind: u8,
    payload: &[u8],
) -> Result<PageImage> {
    if payload.len() > MAX_PAYLOAD_SIZE {
        return Err(Error::LimitExceeded);
    }
    let length = u32::try_from(payload.len()).map_err(|_| Error::LimitExceeded)?;
    let mut image = [0; PAGE_SIZE];
    image[..4].copy_from_slice(MAGIC);
    image[4..6].copy_from_slice(&VERSION.to_le_bytes());
    image[6] = kind;
    image[8..16].copy_from_slice(&id.get().to_le_bytes());
    image[16..24].copy_from_slice(&generation.get().to_le_bytes());
    image[24..CHECKSUM_OFFSET].copy_from_slice(&length.to_le_bytes());
    image[HEADER_SIZE..HEADER_SIZE + payload.len()].copy_from_slice(payload);
    let checksum = page_checksum(&image);
    image[CHECKSUM_OFFSET..HEADER_SIZE].copy_from_slice(&checksum.to_le_bytes());
    Ok(image)
}

pub fn decode_page(
    bytes: &[u8],
    expected_id: PageId,
    expected_generation: PageGeneration,
) -> Result<DecodedPage<'_>> {
    let slot = decode_slot(bytes, expected_id)?;
    let payload = slot
        .payload
        .ok_or(Error::Corruption("expected live page"))?;
    if slot.generation != expected_generation {
        return Err(Error::Corruption("unexpected allocation generation"));
    }
    Ok(DecodedPage { payload })
}

pub(crate) fn decode_slot(bytes: &[u8], expected_id: PageId) -> Result<DecodedSlot<'_>> {
    let image = <&PageImage>::try_from(bytes).map_err(|_| Error::Corruption("wrong page size"))?;
    if &image[..4] != MAGIC {
        return Err(Error::Corruption("invalid page magic"));
    }
    let version = u16::from_le_bytes(read_field(image, 4)?);
    if version != VERSION {
        return Err(Error::UnsupportedFormat(version));
    }
    let checksum = u32::from_le_bytes(read_field(image, CHECKSUM_OFFSET)?);
    if page_checksum(image) != checksum {
        return Err(Error::Corruption("page checksum mismatch"));
    }
    if !matches!(image[6], DATA_PAGE | FREE_PAGE) || image[7] != 0 {
        return Err(Error::Corruption("invalid page kind or flags"));
    }
    if u64::from_le_bytes(read_field(image, 8)?) != expected_id.get() {
        return Err(Error::Corruption("unexpected page identifier"));
    }
    let generation = PageGeneration::new(u64::from_le_bytes(read_field(image, 16)?))
        .ok_or(Error::Corruption("zero allocation generation"))?;
    let length = u32::from_le_bytes(read_field(image, 24)?);
    let length =
        usize::try_from(length).map_err(|_| Error::Corruption("invalid payload length"))?;
    if length > MAX_PAYLOAD_SIZE || (image[6] == FREE_PAGE && length != 0) {
        return Err(Error::Corruption("invalid payload length"));
    }
    let (payload, padding) = image[HEADER_SIZE..].split_at(length);
    if padding.iter().any(|&byte| byte != 0) {
        return Err(Error::Corruption("nonzero page padding"));
    }
    Ok(DecodedSlot {
        generation,
        payload: (image[6] == DATA_PAGE).then_some(payload),
    })
}

fn read_field<const WIDTH: usize>(image: &PageImage, offset: usize) -> Result<[u8; WIDTH]> {
    image[offset..]
        .first_chunk::<WIDTH>()
        .copied()
        .ok_or(Error::Corruption("truncated page header"))
}

fn page_checksum(image: &PageImage) -> u32 {
    let crc = update_crc(u32::MAX, &image[..CHECKSUM_OFFSET]);
    !update_crc(crc, &image[HEADER_SIZE..])
}

pub(crate) fn crc32c(bytes: &[u8]) -> u32 {
    !update_crc(u32::MAX, bytes)
}

fn update_crc(mut crc: u32, bytes: &[u8]) -> u32 {
    // Reflected CRC32C (Castagnoli) polynomial.
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82f6_3b78 & mask);
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use pindb_types::PageId;

    #[test]
    fn free_slots_require_empty_payload_and_a_nonzero_generation() {
        let id = PageId::new(1).unwrap();
        let generation = PageGeneration::INITIAL;
        let image = encode_free_slot(id, generation).unwrap();
        let slot = decode_slot(&image, id).unwrap();
        assert_eq!(slot.generation, generation);
        assert_eq!(slot.payload, None);
        assert!(decode_page(&image, id, generation).is_err());

        for offset in [16, 24, HEADER_SIZE] {
            let mut malformed = image;
            malformed[offset] ^= 1;
            let checksum = page_checksum(&malformed);
            malformed[CHECKSUM_OFFSET..HEADER_SIZE].copy_from_slice(&checksum.to_le_bytes());
            assert!(matches!(
                decode_slot(&malformed, id),
                Err(Error::Corruption(_))
            ));
        }
    }

    #[test]
    fn page_round_trips_with_pinned_geometry() {
        let id = PageId::new(7).unwrap();
        let generation = PageGeneration::new(9).unwrap();
        let image = encode_page(id, generation, b"pin").unwrap();
        assert_eq!(image.len(), 8192);
        assert_eq!(
            &image[..28],
            &[
                80, 73, 78, 80, 1, 0, 1, 0, 7, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 3, 0,
                0, 0
            ]
        );
        assert_eq!(&image[28..32], &0xd54f_2540u32.to_le_bytes());
        assert_eq!(&image[32..35], b"pin");
        assert!(image[35..].iter().all(|&byte| byte == 0));

        let page = decode_page(&image, id, generation).unwrap();
        assert_eq!(page.payload, b"pin");
    }

    #[test]
    fn page_handles_empty_and_full_payloads() {
        let id = PageId::new(1).unwrap();
        let generation = PageGeneration::new(1).unwrap();
        let full = [42; MAX_PAYLOAD_SIZE];
        for payload in [&[][..], &full[..]] {
            let image = encode_page(id, generation, payload).unwrap();
            assert_eq!(
                decode_page(&image, id, generation).unwrap().payload,
                payload
            );
        }
        assert_eq!(
            encode_page(id, generation, &[0; MAX_PAYLOAD_SIZE + 1]),
            Err(Error::LimitExceeded)
        );
    }

    #[test]
    fn decoder_rejects_bad_lengths_and_stale_identity() {
        let id = PageId::new(1).unwrap();
        let generation = PageGeneration::new(1).unwrap();
        let image = encode_page(id, generation, b"pin").unwrap();

        for size in 0..PAGE_SIZE {
            assert!(decode_page(&image[..size], id, generation).is_err());
        }
        assert!(decode_page(&[0; PAGE_SIZE + 1], id, generation).is_err());
        assert!(decode_page(&image, PageId::new(2).unwrap(), generation).is_err());
        assert!(decode_page(&image, id, PageGeneration::new(2).unwrap()).is_err());
    }

    #[test]
    fn decoder_rejects_corrupt_header_payload_and_padding() {
        let id = PageId::new(1).unwrap();
        let generation = PageGeneration::new(1).unwrap();
        let image = encode_page(id, generation, b"pin").unwrap();

        for offset in [0, 6, 7, 8, 16, 24, 28, 32, PAGE_SIZE - 1] {
            let mut corrupt = image;
            corrupt[offset] ^= 0x80;
            assert!(
                decode_page(&corrupt, id, generation).is_err(),
                "offset {offset}"
            );
        }

        let mut malformed = image;
        malformed[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        let checksum = page_checksum(&malformed);
        malformed[28..32].copy_from_slice(&checksum.to_le_bytes());
        assert!(matches!(
            decode_page(&malformed, id, generation),
            Err(Error::Corruption(_))
        ));

        let mut newer = image;
        newer[4..6].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(
            decode_page(&newer, id, generation),
            Err(Error::UnsupportedFormat(2))
        );
    }

    #[test]
    fn crc32c_matches_standard_check_value() {
        assert_eq!(!update_crc(u32::MAX, b"123456789"), 0xe306_9283);
    }
}
