// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Plain prototype WAL framing for ordered batches of full page images.
//!
//! A valid commit marker binds the batch contents. Determining whether a
//! batch reached durable storage belongs to the log writer and recovery.

use pindb_types::{Error, PageId, Result};

use crate::format::{PAGE_SIZE, PageImage, crc32c, decode_slot, trusted_slot_state};

const BATCH_MAGIC: &[u8; 4] = b"PNWB";
const COMMIT_MAGIC: &[u8; 4] = b"PNWC";
const VERSION: u16 = 1;
pub(crate) const HEADER_SIZE: usize = 64;
const HEADER_CRC_OFFSET: usize = 60;
const FRAME_SIZE: usize = 8 + PAGE_SIZE;
const COMMIT_SIZE: usize = 8;
pub const MAX_BATCH_PAGES: usize = 1024;

/// Identifies the database and WAL generation expected by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalIdentity {
    pub database_id: [u8; 16],
    pub epoch: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchMetadata {
    pub identity: WalIdentity,
    pub transaction_id: u64,
    pub commit_sequence: u64,
    pub first_lsn: u64,
}

/// A full after-image, including the page generation and allocation state.
#[derive(Debug, Clone, Copy)]
pub struct PageFrame<'bytes> {
    pub id: PageId,
    pub image: &'bytes PageImage,
}

#[derive(Debug)]
pub enum BatchRead<'bytes> {
    /// The input ends before a complete batch can be verified.
    Incomplete,
    Complete(DecodedBatch<'bytes>),
}

#[derive(Debug)]
pub struct DecodedBatch<'bytes> {
    metadata: BatchMetadata,
    frames: &'bytes [u8],
}

impl DecodedBatch<'_> {
    pub fn metadata(&self) -> BatchMetadata {
        self.metadata
    }

    /// The marker uses the LSN immediately after the final page frame.
    pub fn commit_lsn(&self) -> u64 {
        self.metadata.first_lsn + (self.frames.len() / FRAME_SIZE) as u64
    }

    pub fn encoded_len(&self) -> usize {
        HEADER_SIZE + self.frames.len() + COMMIT_SIZE
    }

    /// Frames are in page-ID order. A frame's LSN is the first LSN plus its
    /// zero-based index.
    pub fn frames(&self) -> impl ExactSizeIterator<Item = PageFrame<'_>> {
        self.frames
            .as_chunks::<FRAME_SIZE>()
            .0
            .iter()
            .map(|frame| parse_frame(frame).expect("batch frames were validated during decoding"))
    }
}

/// Encodes 1 through MAX_BATCH_PAGES unique after-images in ascending ID order.
pub fn encode_batch(metadata: BatchMetadata, frames: &[PageFrame<'_>]) -> Result<Vec<u8>> {
    if frames.len() > MAX_BATCH_PAGES {
        return Err(Error::LimitExceeded);
    }
    validate_metadata(metadata, frames.len())?;
    let mut previous = None;
    for &frame in frames {
        validate_frame(frame, &mut previous)?;
    }

    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(batch_len(frames.len()))
        .map_err(|_| Error::LimitExceeded)?;
    bytes.extend_from_slice(&encode_batch_header(metadata, frames.len()));
    for frame in frames {
        bytes.extend_from_slice(&frame.id.get().to_le_bytes());
        bytes.extend_from_slice(frame.image);
    }
    bytes.extend_from_slice(&commit_marker(&bytes));
    Ok(bytes)
}

/// Appends exactly the bytes [`encode_batch`] returns to `out`, without an intermediate
/// buffer. The frames must be images this process staged: their layout and checksum hold by
/// construction, so each is checked from its header ([`trusted_slot_state`]) rather than
/// re-checksummed (debug builds still verify them in full). Nothing is appended on error.
pub(crate) fn encode_staged_batch_into(
    out: &mut Vec<u8>,
    metadata: BatchMetadata,
    frames: &[PageFrame<'_>],
) -> Result<()> {
    if frames.len() > MAX_BATCH_PAGES {
        return Err(Error::LimitExceeded);
    }
    validate_metadata(metadata, frames.len())?;
    let mut previous = None;
    for frame in frames {
        validate_frame_order(frame.id, previous)?;
        trusted_slot_state(frame.image, frame.id)?;
        previous = Some(frame.id);
    }
    out.try_reserve(batch_len(frames.len()))
        .map_err(|_| Error::LimitExceeded)?;
    let start = out.len();
    out.extend_from_slice(&encode_batch_header(metadata, frames.len()));
    for frame in frames {
        out.extend_from_slice(&frame.id.get().to_le_bytes());
        out.extend_from_slice(frame.image);
    }
    let marker = commit_marker(&out[start..]);
    out.extend_from_slice(&marker);
    Ok(())
}

fn encode_batch_header(metadata: BatchMetadata, count: usize) -> [u8; HEADER_SIZE] {
    let mut header = [0; HEADER_SIZE];
    header[..4].copy_from_slice(BATCH_MAGIC);
    header[4..6].copy_from_slice(&VERSION.to_le_bytes());
    header[8..24].copy_from_slice(&metadata.identity.database_id);
    header[24..32].copy_from_slice(&metadata.identity.epoch.to_le_bytes());
    header[32..40].copy_from_slice(&metadata.transaction_id.to_le_bytes());
    header[40..48].copy_from_slice(&metadata.commit_sequence.to_le_bytes());
    header[48..56].copy_from_slice(&metadata.first_lsn.to_le_bytes());
    header[56..60].copy_from_slice(&(count as u32).to_le_bytes());
    let checksum = crc32c(&header[..HEADER_CRC_OFFSET]);
    header[HEADER_CRC_OFFSET..].copy_from_slice(&checksum.to_le_bytes());
    header
}

/// Checks that the available bytes can begin a batch at the next position.
/// Unknown transaction-ID and count bytes are completed with the smallest
/// nonzero values consistent with the supplied little-endian prefix.
pub(crate) fn validate_batch_header_prefix(
    prefix: &[u8],
    identity: WalIdentity,
    first_lsn: u64,
    commit_sequence: u64,
) -> Result<()> {
    let known_id = &prefix[32.min(prefix.len())..40.min(prefix.len())];
    let mut transaction_id = [0; 8];
    transaction_id[..known_id.len()].copy_from_slice(known_id);
    if transaction_id == [0; 8] && known_id.len() < transaction_id.len() {
        transaction_id[known_id.len()] = 1;
    }
    let known_count = &prefix[56.min(prefix.len())..60.min(prefix.len())];
    let mut count = [0; 4];
    count[..known_count.len()].copy_from_slice(known_count);
    let count = match u32::from_le_bytes(count) {
        0 if known_count.len() < count.len() => 1_u32 << (known_count.len() * 8),
        count => count,
    } as usize;
    let metadata = BatchMetadata {
        identity,
        transaction_id: u64::from_le_bytes(transaction_id),
        first_lsn,
        commit_sequence,
    };
    validate_metadata(metadata, count)?;
    if !encode_batch_header(metadata, count).starts_with(prefix) {
        return Err(Error::Corruption("invalid WAL batch header prefix"));
    }
    Ok(())
}

/// Validates the first batch in the input. Bytes after its marker belong to
/// the caller. Incompleteness does not authorize discarding a log suffix.
pub fn decode_batch(bytes: &[u8], expected: WalIdentity) -> Result<BatchRead<'_>> {
    if !BATCH_MAGIC.starts_with(&bytes[..bytes.len().min(BATCH_MAGIC.len())]) {
        return Err(Error::Corruption("invalid WAL batch magic"));
    }
    let Some(header) = bytes.first_chunk::<HEADER_SIZE>() else {
        return Ok(BatchRead::Incomplete);
    };
    let (metadata, length) = decode_batch_header(header, expected)?;
    let marker_start = length - COMMIT_SIZE;
    let frames = &bytes[HEADER_SIZE..bytes.len().min(marker_start)];
    let mut previous = None;
    let (complete, partial) = frames.as_chunks::<FRAME_SIZE>();
    for frame in complete {
        validate_frame(parse_frame(frame)?, &mut previous)?;
    }
    if let Some(id) = partial.first_chunk::<8>() {
        validate_frame_order(parse_frame_id(id)?, previous)?;
    }
    if bytes.len() < marker_start {
        return Ok(BatchRead::Incomplete);
    }
    let marker = &bytes[marker_start..bytes.len().min(marker_start + COMMIT_SIZE)];
    if !commit_marker(&bytes[..marker_start]).starts_with(marker) {
        return Err(Error::Corruption("WAL commit marker mismatch"));
    }
    if marker.len() < COMMIT_SIZE {
        return Ok(BatchRead::Incomplete);
    }
    Ok(BatchRead::Complete(DecodedBatch { metadata, frames }))
}

pub(crate) fn decode_batch_header(
    header: &[u8; HEADER_SIZE],
    expected: WalIdentity,
) -> Result<(BatchMetadata, usize)> {
    if &header[..4] != BATCH_MAGIC {
        return Err(Error::Corruption("invalid WAL batch magic"));
    }
    let version = u16::from_le_bytes(field(header, 4));
    if version != VERSION {
        return Err(Error::UnsupportedFormat(version));
    }
    if crc32c(&header[..HEADER_CRC_OFFSET]) != u32::from_le_bytes(field(header, HEADER_CRC_OFFSET))
    {
        return Err(Error::Corruption("WAL header checksum mismatch"));
    }
    if header[6..8] != [0; 2] {
        return Err(Error::Corruption("nonzero WAL header flags"));
    }
    let metadata = BatchMetadata {
        identity: WalIdentity {
            database_id: field(header, 8),
            epoch: u64::from_le_bytes(field(header, 24)),
        },
        transaction_id: u64::from_le_bytes(field(header, 32)),
        commit_sequence: u64::from_le_bytes(field(header, 40)),
        first_lsn: u64::from_le_bytes(field(header, 48)),
    };
    if metadata.identity != expected {
        return Err(Error::Corruption("WAL database identity or epoch mismatch"));
    }
    let count = usize::try_from(u32::from_le_bytes(field(header, 56)))
        .map_err(|_| Error::Corruption("invalid WAL page count"))?;
    validate_metadata(metadata, count)?;
    Ok((metadata, batch_len(count)))
}

pub(crate) fn validate_metadata(metadata: BatchMetadata, count: usize) -> Result<()> {
    if count == 0 || count > MAX_BATCH_PAGES {
        return Err(Error::Corruption("invalid WAL page count"));
    }
    if metadata.identity.database_id == [0; 16]
        || metadata.identity.epoch == 0
        || metadata.transaction_id == 0
        || metadata.commit_sequence == 0
        || metadata.first_lsn == 0
    {
        return Err(Error::Corruption("zero WAL identity or sequence field"));
    }
    if metadata.first_lsn.checked_add(count as u64).is_none() {
        return Err(Error::Corruption("WAL LSN range overflow"));
    }
    Ok(())
}

fn parse_frame(bytes: &[u8]) -> Result<PageFrame<'_>> {
    let (id, image) = bytes
        .split_first_chunk::<8>()
        .ok_or(Error::Corruption("truncated WAL frame"))?;
    let id = parse_frame_id(id)?;
    let image = <&PageImage>::try_from(image)
        .map_err(|_| Error::Corruption("invalid WAL page image length"))?;
    Ok(PageFrame { id, image })
}

fn parse_frame_id(bytes: &[u8; 8]) -> Result<PageId> {
    PageId::new(u64::from_le_bytes(*bytes)).ok_or(Error::Corruption("zero WAL page ID"))
}

fn validate_frame_order(id: PageId, previous: Option<PageId>) -> Result<()> {
    if previous.is_some_and(|previous| previous >= id) {
        return Err(Error::Corruption(
            "WAL page IDs must be strictly increasing",
        ));
    }
    Ok(())
}

/// Validates frames exactly as [`encode_batch`] does, without encoding them.
pub(crate) fn validate_frames(metadata: BatchMetadata, frames: &[PageFrame<'_>]) -> Result<()> {
    if frames.len() > MAX_BATCH_PAGES {
        return Err(Error::LimitExceeded);
    }
    validate_metadata(metadata, frames.len())?;
    let mut previous = None;
    for &frame in frames {
        validate_frame(frame, &mut previous)?;
    }
    Ok(())
}

fn validate_frame(frame: PageFrame<'_>, previous: &mut Option<PageId>) -> Result<()> {
    validate_frame_order(frame.id, *previous)?;
    decode_slot(frame.image, frame.id)?;
    *previous = Some(frame.id);
    Ok(())
}

// The caller has already bounded the count, so both products and offsets fit.
fn batch_len(count: usize) -> usize {
    HEADER_SIZE + count * FRAME_SIZE + COMMIT_SIZE
}

fn commit_marker(bytes: &[u8]) -> [u8; COMMIT_SIZE] {
    let mut marker = [0; COMMIT_SIZE];
    marker[..4].copy_from_slice(COMMIT_MAGIC);
    marker[4..].copy_from_slice(&crc32c(bytes).to_le_bytes());
    marker
}

fn field<const WIDTH: usize>(header: &[u8; HEADER_SIZE], offset: usize) -> [u8; WIDTH] {
    header[offset..offset + WIDTH]
        .try_into()
        .expect("fixed WAL header field")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{encode_free_slot, encode_page};
    use pindb_types::PageGeneration;

    const IDENTITY: WalIdentity = WalIdentity {
        database_id: [7; 16],
        epoch: 3,
    };
    const METADATA: BatchMetadata = BatchMetadata {
        identity: IDENTITY,
        transaction_id: 11,
        commit_sequence: 19,
        first_lsn: 100,
    };

    fn id(value: u64) -> PageId {
        PageId::new(value).unwrap()
    }

    #[test]
    fn staged_encoding_appends_exactly_the_full_record_or_nothing() {
        let live = encode_page(id(2), PageGeneration::INITIAL, b"payload").unwrap();
        let free = encode_free_slot(id(5), PageGeneration::new(4).unwrap()).unwrap();
        let frames = [
            PageFrame {
                id: id(2),
                image: &live,
            },
            PageFrame {
                id: id(5),
                image: &free,
            },
        ];
        let mut out = b"earlier".to_vec();
        encode_staged_batch_into(&mut out, METADATA, &frames).unwrap();
        assert_eq!(&out[..7], b"earlier");
        assert_eq!(out[7..], encode_batch(METADATA, &frames).unwrap()[..]);
        // Out-of-order frames, a frame naming another page, and too many frames append
        // nothing.
        let length = out.len();
        let reversed = [frames[1], frames[0]];
        assert!(encode_staged_batch_into(&mut out, METADATA, &reversed).is_err());
        let misnamed = [PageFrame {
            id: id(3),
            image: &live,
        }];
        assert!(encode_staged_batch_into(&mut out, METADATA, &misnamed).is_err());
        let many = vec![frames[0]; MAX_BATCH_PAGES + 1];
        assert!(matches!(
            encode_staged_batch_into(&mut out, METADATA, &many),
            Err(Error::LimitExceeded)
        ));
        assert_eq!(out.len(), length);
    }

    #[test]
    fn committed_batched_images_round_trip_and_leave_following_bytes() {
        let live = encode_page(id(2), PageGeneration::INITIAL, b"").unwrap();
        let free = encode_free_slot(id(5), PageGeneration::new(4).unwrap()).unwrap();
        let frames = [
            PageFrame {
                id: id(2),
                image: &live,
            },
            PageFrame {
                id: id(5),
                image: &free,
            },
        ];
        let mut bytes = encode_batch(METADATA, &frames).unwrap();
        let length = bytes.len();
        bytes.extend_from_within(..);
        let BatchRead::Complete(batch) = decode_batch(&bytes, IDENTITY).unwrap() else {
            panic!("missing committed batch");
        };
        assert_eq!(batch.metadata(), METADATA);
        assert_eq!(batch.encoded_len(), length);
        assert_eq!(batch.commit_lsn(), 102);
        let actual = batch
            .frames()
            .map(|frame| (frame.id, frame.image.as_slice()))
            .collect::<Vec<_>>();
        assert_eq!(actual, [(id(2), live.as_slice()), (id(5), free.as_slice())]);
        assert!(matches!(
            decode_batch(&bytes[length..], IDENTITY),
            Ok(BatchRead::Complete(_))
        ));
    }

    #[test]
    fn every_proper_prefix_of_a_valid_batch_is_incomplete() {
        let live = encode_page(id(2), PageGeneration::INITIAL, b"data").unwrap();
        let bytes = encode_batch(
            METADATA,
            &[PageFrame {
                id: id(2),
                image: &live,
            }],
        )
        .unwrap();
        for length in 0..bytes.len() {
            assert!(
                matches!(
                    decode_batch(&bytes[..length], IDENTITY),
                    Ok(BatchRead::Incomplete)
                ),
                "valid prefix at length {length}"
            );
        }
        assert!(matches!(
            decode_batch(&bytes, IDENTITY),
            Ok(BatchRead::Complete(_))
        ));
    }

    #[test]
    fn invalid_complete_records_are_corruption() {
        let live = encode_page(id(2), PageGeneration::INITIAL, b"data").unwrap();
        let bytes = encode_batch(
            METADATA,
            &[PageFrame {
                id: id(2),
                image: &live,
            }],
        )
        .unwrap();
        for offset in [
            0,
            15,
            40,
            56,
            HEADER_SIZE,
            HEADER_SIZE + 32,
            bytes.len() - 8,
            bytes.len() - 1,
        ] {
            let mut bad = bytes.clone();
            bad[offset] ^= 1;
            assert!(
                matches!(decode_batch(&bad, IDENTITY), Err(Error::Corruption(_))),
                "offset {offset}"
            );
        }
        assert!(matches!(
            decode_batch(
                &bytes,
                WalIdentity {
                    epoch: 4,
                    ..IDENTITY
                }
            ),
            Err(Error::Corruption(_))
        ));
    }

    #[test]
    fn commit_marker_rejects_a_different_valid_image_for_the_same_slot() {
        let original = encode_page(id(2), PageGeneration::INITIAL, b"original").unwrap();
        let swapped = encode_page(id(2), PageGeneration::INITIAL, b"swapped").unwrap();
        let mut bytes = encode_batch(
            METADATA,
            &[PageFrame {
                id: id(2),
                image: &original,
            }],
        )
        .unwrap();
        let start = HEADER_SIZE + 8;
        bytes[start..start + PAGE_SIZE].copy_from_slice(&swapped);
        assert!(matches!(
            decode_batch(&bytes, IDENTITY),
            Err(Error::Corruption("WAL commit marker mismatch"))
        ));
    }

    #[test]
    fn malformed_complete_headers_and_frames_fail_even_at_the_tail() {
        let live = encode_page(id(2), PageGeneration::INITIAL, b"data").unwrap();
        let bytes = encode_batch(
            METADATA,
            &[PageFrame {
                id: id(2),
                image: &live,
            }],
        )
        .unwrap();
        for count in [0, MAX_BATCH_PAGES as u32 + 1, u32::MAX] {
            let mut header = *bytes.first_chunk::<HEADER_SIZE>().unwrap();
            header[56..60].copy_from_slice(&count.to_le_bytes());
            let crc = crc32c(&header[..HEADER_CRC_OFFSET]);
            header[HEADER_CRC_OFFSET..].copy_from_slice(&crc.to_le_bytes());
            assert!(matches!(
                decode_batch(&header, IDENTITY),
                Err(Error::Corruption("invalid WAL page count"))
            ));
        }
        let mut partial_frame = bytes[..HEADER_SIZE + 8].to_vec();
        partial_frame[HEADER_SIZE..].fill(0);
        assert!(matches!(
            decode_batch(&partial_frame, IDENTITY),
            Err(Error::Corruption("zero WAL page ID"))
        ));
        let mut bad_frame = bytes[..HEADER_SIZE + FRAME_SIZE].to_vec();
        bad_frame[HEADER_SIZE + FRAME_SIZE - 1] ^= 1;
        assert!(matches!(
            decode_batch(&bad_frame, IDENTITY),
            Err(Error::Corruption("page checksum mismatch"))
        ));
    }

    #[test]
    fn encoder_rejects_invalid_order_identity_and_lsn_range() {
        let a = encode_page(id(2), PageGeneration::INITIAL, b"a").unwrap();
        let b = encode_page(id(3), PageGeneration::INITIAL, b"b").unwrap();
        let two = PageFrame {
            id: id(2),
            image: &a,
        };
        let three = PageFrame {
            id: id(3),
            image: &b,
        };
        assert!(encode_batch(METADATA, &[]).is_err());
        assert!(encode_batch(METADATA, &[two, two]).is_err());
        assert!(encode_batch(METADATA, &[three, two]).is_err());
        assert!(
            encode_batch(
                METADATA,
                &[PageFrame {
                    id: id(2),
                    image: &b
                }]
            )
            .is_err()
        );
        assert!(
            encode_batch(
                BatchMetadata {
                    first_lsn: u64::MAX,
                    ..METADATA
                },
                &[two]
            )
            .is_err()
        );
        let invalid = WalIdentity {
            database_id: [0; 16],
            ..IDENTITY
        };
        assert!(
            encode_batch(
                BatchMetadata {
                    identity: invalid,
                    ..METADATA
                },
                &[two]
            )
            .is_err()
        );
    }
}
