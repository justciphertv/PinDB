// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Serialization for the prototype page layout.

use pindb_types::{Error, PageGeneration, PageId, Result};

pub const PAGE_SIZE: usize = 8192;
pub(crate) const HEADER_SIZE: usize = 32;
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
    let mut image = [0; PAGE_SIZE];
    fill_slot(&mut image, id, generation, kind, payload.len(), |out| {
        out.copy_from_slice(payload)
    })?;
    Ok(image)
}

/// Writes a live page image in place, byte-for-byte equal to
/// `encode_page(id, generation, payload)` when `fill` writes exactly the `length`-byte
/// payload into the slice it is given. Whatever `image` held before is overwritten, padding
/// included, so a staged buffer can be reused without a scratch image.
pub(crate) fn write_page_with(
    image: &mut PageImage,
    id: PageId,
    generation: PageGeneration,
    length: usize,
    fill: impl FnOnce(&mut [u8]),
) -> Result<()> {
    fill_slot(image, id, generation, DATA_PAGE, length, fill)
}

fn fill_slot(
    image: &mut PageImage,
    id: PageId,
    generation: PageGeneration,
    kind: u8,
    length: usize,
    fill: impl FnOnce(&mut [u8]),
) -> Result<()> {
    if length > MAX_PAYLOAD_SIZE {
        return Err(Error::LimitExceeded);
    }
    let encoded_length = u32::try_from(length).map_err(|_| Error::LimitExceeded)?;
    image[..4].copy_from_slice(MAGIC);
    image[4..6].copy_from_slice(&VERSION.to_le_bytes());
    image[6] = kind;
    image[7] = 0;
    image[8..16].copy_from_slice(&id.get().to_le_bytes());
    image[16..24].copy_from_slice(&generation.get().to_le_bytes());
    image[24..CHECKSUM_OFFSET].copy_from_slice(&encoded_length.to_le_bytes());
    let (payload, padding) = image[HEADER_SIZE..].split_at_mut(length);
    fill(payload);
    padding.fill(0);
    let checksum = page_checksum(image);
    image[CHECKSUM_OFFSET..HEADER_SIZE].copy_from_slice(&checksum.to_le_bytes());
    Ok(())
}

/// The allocation state of an image this process encoded itself (a staged image), read from
/// its header alone: its generation, and whether it is live. Staged images never come from
/// storage, so their checksum and layout hold by construction; debug builds still verify
/// them in full.
pub(crate) fn trusted_slot_state(image: &PageImage, id: PageId) -> Result<(PageGeneration, bool)> {
    if u64::from_le_bytes(read_field(image, 8)?) != id.get() {
        return Err(Error::Corruption("unexpected page identifier"));
    }
    debug_assert!(
        decode_slot(image, id).is_ok(),
        "staged image failed validation"
    );
    let generation = PageGeneration::new(u64::from_le_bytes(read_field(image, 16)?))
        .ok_or(Error::Corruption("zero allocation generation"))?;
    Ok((generation, image[6] == DATA_PAGE))
}

/// Whether every byte is zero. A branch-free OR over 16-byte chunks: the padding after a short
/// payload (a journal slot, a free page) is most of an 8 KiB image, and an early-exit byte loop
/// cannot be vectorized.
pub(crate) fn all_zero(bytes: &[u8]) -> bool {
    let (chunks, tail) = bytes.as_chunks::<16>();
    let wide = chunks
        .iter()
        .fold(0u128, |acc, chunk| acc | u128::from_ne_bytes(*chunk));
    wide == 0 && tail.iter().fold(0u8, |acc, &byte| acc | byte) == 0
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
    if !all_zero(padding) {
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

pub(crate) fn page_checksum(image: &PageImage) -> u32 {
    let crc = update_crc(u32::MAX, &image[..CHECKSUM_OFFSET]);
    !update_crc(crc, &image[HEADER_SIZE..])
}

/// Computes the CRC32C used by the page and WAL codecs.
pub fn crc32c(bytes: &[u8]) -> u32 {
    !update_crc(u32::MAX, bytes)
}

/// The CRC32C of a prefix with checksum `crc` followed by `bytes`; the empty prefix has 0.
pub(crate) fn crc32c_extend(crc: u32, bytes: &[u8]) -> u32 {
    !update_crc(!crc, bytes)
}

static CRC_TABLES: [[u32; 256]; 16] = crc_tables();

const fn crc_tables() -> [[u32; 256]; 16] {
    const REFLECTED_CASTAGNOLI: u32 = 0x82f6_3b78;
    let mut tables = [[0; 256]; 16];
    let mut byte = 0;
    while byte < 256 {
        let mut crc = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (REFLECTED_CASTAGNOLI & mask);
            bit += 1;
        }
        tables[0][byte] = crc;
        byte += 1;
    }

    // Each successive table advances the preceding contribution by one
    // zero byte so a block can combine sixteen contributions independently.
    let mut table = 1;
    while table < tables.len() {
        let mut byte = 0;
        while byte < 256 {
            let previous = tables[table - 1][byte];
            tables[table][byte] = (previous >> 8) ^ tables[0][previous as u8 as usize];
            byte += 1;
        }
        table += 1;
    }
    tables
}

#[cfg(all(
    not(feature = "force-portable-crc32c"),
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")
))]
#[allow(unsafe_code)]
mod accelerated;

fn update_crc(crc: u32, bytes: &[u8]) -> u32 {
    #[cfg(all(
        not(feature = "force-portable-crc32c"),
        any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")
    ))]
    if let Some(crc) = accelerated::update(crc, bytes) {
        return crc;
    }
    update_crc_portable(crc, bytes)
}

fn update_crc_portable(mut crc: u32, bytes: &[u8]) -> u32 {
    let (chunks, tail) = bytes.as_chunks::<16>();
    for &block in chunks {
        // The first four bytes absorb the previous accumulator. Earlier
        // bytes in the block pass through more zero-byte steps.
        let mut contribution = 0;
        for (index, byte) in crc.to_le_bytes().into_iter().enumerate() {
            contribution ^= CRC_TABLES[15 - index][usize::from(block[index] ^ byte)];
        }
        for (table, &byte) in CRC_TABLES[..12].iter().rev().zip(&block[4..]) {
            contribution ^= table[usize::from(byte)];
        }
        crc = contribution;
    }
    for &byte in tail {
        crc = (crc >> 8) ^ CRC_TABLES[0][usize::from(crc as u8 ^ byte)];
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use pindb_types::PageId;

    #[test]
    fn in_place_write_matches_encode_over_any_previous_contents() {
        let id = PageId::new(9).unwrap();
        let generation = PageGeneration::new(3).unwrap();
        let payload: Vec<u8> = (0..MAX_PAYLOAD_SIZE).map(|i| (i * 31 + 7) as u8).collect();
        for length in [0, 1, 31, 32, 4096, MAX_PAYLOAD_SIZE - 1, MAX_PAYLOAD_SIZE] {
            let expected = encode_page(id, generation, &payload[..length]).unwrap();
            // A previous image of a different kind, generation and length, and a buffer of
            // arbitrary bytes, are both fully overwritten.
            let free = encode_free_slot(id, PageGeneration::new(8).unwrap()).unwrap();
            let longer = encode_page(id, PageGeneration::new(2).unwrap(), &payload).unwrap();
            for mut image in [free, longer, [0xa5; PAGE_SIZE]] {
                write_page_with(&mut image, id, generation, length, |out| {
                    out.copy_from_slice(&payload[..length])
                })
                .unwrap();
                assert_eq!(image, expected);
                assert_eq!(trusted_slot_state(&image, id).unwrap(), (generation, true));
            }
        }
        let mut image = [0; PAGE_SIZE];
        assert!(matches!(
            write_page_with(&mut image, id, generation, MAX_PAYLOAD_SIZE + 1, |_| {}),
            Err(Error::LimitExceeded)
        ));
        let free = encode_free_slot(id, generation).unwrap();
        assert_eq!(trusted_slot_state(&free, id).unwrap(), (generation, false));
    }

    #[test]
    fn runtime_crc_matches_portable_for_unaligned_incremental_input() {
        let bytes: Vec<_> = (0..8196).map(|i| ((i * 73) ^ (i >> 4)) as u8).collect();
        for offset in 0..8 {
            for length in (0..129).chain([257, 511, 1024, 4093, 8188]) {
                let data = &bytes[offset..offset + length];
                for split in [0, length / 3, length] {
                    let (prefix, suffix) = data.split_at(split);
                    assert_eq!(
                        update_crc(update_crc(0x89ab_cdef, prefix), suffix),
                        update_crc_portable(0x89ab_cdef, data),
                    );
                }
            }
        }
    }

    #[test]
    fn crc32c_matches_bitwise_reference_across_chunks_and_split_updates() {
        fn reference(mut crc: u32, bytes: &[u8]) -> u32 {
            for byte in bytes {
                crc ^= u32::from(*byte);
                for _ in 0..8 {
                    crc = if crc & 1 == 0 {
                        crc >> 1
                    } else {
                        (crc >> 1) ^ 0x82f6_3b78
                    };
                }
            }
            crc
        }

        let mut state = 0x5e38_cbf1_u32;
        let data: [u8; PAGE_SIZE + 8] = std::array::from_fn(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        });
        for length in [
            0,
            1,
            7,
            8,
            9,
            15,
            16,
            17,
            28,
            31,
            32,
            33,
            64,
            1535,
            1536,
            1537,
            3072,
            4100,
            PAGE_SIZE - 32,
            PAGE_SIZE,
        ] {
            for offset in 0..8 {
                let input = &data[offset..offset + length];
                for initial in [0, u32::MAX, 0x1234_5678] {
                    let expected = reference(initial, input);
                    assert_eq!(update_crc(initial, input), expected);
                    for split in [0, 1, 7, 8, length / 2, length] {
                        let (start, end) = input.split_at(split.min(length));
                        assert_eq!(update_crc(update_crc(initial, start), end), expected);
                    }
                }
            }
        }
    }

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
