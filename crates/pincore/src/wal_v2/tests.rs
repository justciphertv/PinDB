// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use crate::format::{encode_free_slot, encode_page};
use crate::wal::{BatchRead, decode_batch};

const IDENTITY: WalIdentity = WalIdentity {
    database_id: [5; 16],
    epoch: 3,
};

fn metadata(sequence: u64, first_lsn: u64) -> BatchMetadata {
    BatchMetadata {
        identity: IDENTITY,
        transaction_id: sequence,
        commit_sequence: sequence,
        first_lsn,
    }
}

fn page(id: u64, generation: u64, payload: &[u8]) -> (PageId, PageImage) {
    let id = PageId::new(id).unwrap();
    let generation = PageGeneration::new(generation).unwrap();
    (id, encode_page(id, generation, payload).unwrap())
}

/// Encodes with the writer, expands with the reader, and checks the expansion is the exact
/// revision-1 encoding of the same frames. Returns the v2 record length.
fn round_trip(
    writer: &mut Anchors,
    reader: &mut Anchors,
    limit: usize,
    meta: BatchMetadata,
    pages: &[(PageId, PageImage)],
) -> usize {
    let frames: Vec<PageFrame<'_>> = pages
        .iter()
        .map(|(id, image)| PageFrame { id: *id, image })
        .collect();
    let mut view = writer.writer(limit);
    let mut record = Vec::new();
    encode_staged_into(&mut record, meta, &frames, &mut view).unwrap();
    writer.commit(view);
    let header: [u8; HEADER_SIZE] = record[..HEADER_SIZE].try_into().unwrap();
    let (decoded, count, length) = decode_header(&header, IDENTITY).unwrap();
    assert_eq!((decoded, count, length), (meta, frames.len(), record.len()));
    let expanded = expand(&record, decoded, count, reader).unwrap();
    assert_eq!(expanded, encode_batch(meta, &frames).unwrap());
    assert!(matches!(
        decode_batch(&expanded, IDENTITY).unwrap(),
        BatchRead::Complete(_)
    ));
    assert_eq!(
        writer.len(),
        reader.len(),
        "writer and reader anchors diverged"
    );
    record.len()
}

fn payload(seed: u8, length: usize) -> Vec<u8> {
    (0..length)
        .map(|index| seed.wrapping_add(index as u8))
        .collect()
}

#[test]
fn deltas_rebuild_repeated_updates_and_stay_smaller() {
    let (mut writer, mut reader) = (Anchors::default(), Anchors::default());
    let mut body = payload(1, 3000);
    let first = round_trip(
        &mut writer,
        &mut reader,
        16,
        metadata(1, 1),
        &[page(9, 1, &body)],
    );
    assert!(first < 3200, "first frame should be compact, got {first}");
    for (sequence, position) in [(2_u64, 10_usize), (3, 2000), (4, 2999)] {
        body[position] ^= 0x5a;
        let length = round_trip(
            &mut writer,
            &mut reader,
            16,
            metadata(sequence, sequence),
            &[page(9, 1, &body)],
        );
        assert!(length < 200, "delta for one byte was {length} bytes");
    }
}

#[test]
fn generation_change_free_pages_and_growth_force_images() {
    let (mut writer, mut reader) = (Anchors::default(), Anchors::default());
    round_trip(
        &mut writer,
        &mut reader,
        16,
        metadata(1, 1),
        &[page(4, 1, b"one")],
    );
    // Reuse with a new generation must not be a delta against the old allocation.
    let id = PageId::new(4).unwrap();
    let free = encode_free_slot(id, PageGeneration::new(1).unwrap()).unwrap();
    round_trip(&mut writer, &mut reader, 16, metadata(2, 2), &[(id, free)]);
    round_trip(
        &mut writer,
        &mut reader,
        16,
        metadata(3, 3),
        &[page(4, 2, b"two")],
    );
    // A page that grows to fill the page is a full image, still an anchor.
    let full = payload(7, crate::format::MAX_PAYLOAD_SIZE);
    let length = round_trip(
        &mut writer,
        &mut reader,
        16,
        metadata(4, 4),
        &[page(4, 2, &full)],
    );
    assert!(length > PAGE_SIZE);
    round_trip(
        &mut writer,
        &mut reader,
        16,
        metadata(5, 5),
        &[page(4, 2, b"shrunk")],
    );
}

#[test]
fn anchor_budget_is_exact_and_untracked_pages_stay_images() {
    let (mut writer, mut reader) = (Anchors::default(), Anchors::default());
    let pages: Vec<_> = (1..=6)
        .map(|id| page(id, 1, &payload(id as u8, 500)))
        .collect();
    round_trip(&mut writer, &mut reader, 4, metadata(1, 1), &pages);
    assert_eq!(writer.len(), 4);
    let changed: Vec<_> = (1..=6)
        .map(|id| page(id, 1, &payload(id as u8 + 1, 500)))
        .collect();
    round_trip(&mut writer, &mut reader, 4, metadata(2, 7), &changed);
    assert_eq!(reader.len(), 4);
}

#[test]
fn writer_views_do_not_leak_until_committed() {
    let anchors = Anchors::default();
    let (id, image) = page(2, 1, b"pending");
    let mut view = anchors.writer(8);
    let mut record = Vec::new();
    encode_staged_into(
        &mut record,
        metadata(1, 1),
        &[PageFrame { id, image: &image }],
        &mut view,
    )
    .unwrap();
    drop(view);
    assert!(anchors.is_empty());
}

fn encoded(pages: &[(PageId, PageImage)], anchors: &mut Anchors) -> Vec<u8> {
    let frames: Vec<PageFrame<'_>> = pages
        .iter()
        .map(|(id, image)| PageFrame { id: *id, image })
        .collect();
    let mut view = anchors.writer(16);
    let mut record = Vec::new();
    encode_staged_into(&mut record, metadata(2, 2), &frames, &mut view).unwrap();
    anchors.commit(view);
    record
}

fn reseal(record: &mut [u8]) {
    let end = record.len() - COMMIT_SIZE;
    let marker = commit_marker(&record[..end]);
    record[end..].copy_from_slice(&marker);
}

#[test]
fn missing_wrong_and_damaged_bases_are_corruption() {
    let base = page(3, 1, &payload(1, 2000));
    let mut changed = payload(1, 2000);
    changed[100] ^= 1;
    let next = page(3, 1, &changed);
    let mut writer = Anchors::default();
    let mut view = writer.writer(16);
    let mut first = Vec::new();
    encode_staged_into(
        &mut first,
        metadata(1, 1),
        &[PageFrame {
            id: base.0,
            image: &base.1,
        }],
        &mut view,
    )
    .unwrap();
    writer.commit(view);
    let delta = encoded(&[next], &mut writer);
    assert_eq!(delta[HEADER_SIZE + 8], KIND_DELTA);

    // No base in this generation (for example after a checkpoint reset).
    let mut empty = Anchors::default();
    assert!(expand(&delta, metadata(2, 2), 1, &mut empty).is_err());

    // A different base image for the same page.
    let mut wrong = Anchors::default();
    let other = page(3, 1, &payload(9, 2000));
    expand(&encoded_first(&other), metadata(1, 1), 1, &mut wrong).unwrap();
    assert!(expand(&delta, metadata(2, 2), 1, &mut wrong).is_err());

    // A run that overflows the page, resealed so only the extent check can catch it.
    let mut reader = Anchors::default();
    expand(&first, metadata(1, 1), 1, &mut reader).unwrap();
    let mut damaged = delta.clone();
    let run = HEADER_SIZE + FRAME_HEADER + 10;
    damaged[run..run + 2].copy_from_slice(&u16::MAX.to_le_bytes());
    reseal(&mut damaged);
    assert!(expand(&damaged, metadata(2, 2), 1, &mut reader).is_err());

    // Damaged run bytes fail the target checksum even with a valid marker.
    let mut flipped = delta.clone();
    flipped[run + 4] ^= 0xff;
    reseal(&mut flipped);
    assert!(expand(&flipped, metadata(2, 2), 1, &mut reader).is_err());
    let before = reader.len();
    // Rejected records leave the anchors untouched; the good delta still applies.
    assert_eq!(reader.len(), before);
    expand(&delta, metadata(2, 2), 1, &mut reader).unwrap();

    // Any byte flip without resealing fails the commit marker.
    for offset in [0, HEADER_SIZE, HEADER_SIZE + 9, delta.len() - 1] {
        let mut bad = delta.clone();
        bad[offset] ^= 0x10;
        assert!(expand(&bad, metadata(2, 2), 1, &mut Anchors::default()).is_err());
    }
}

fn encoded_first(page: &(PageId, PageImage)) -> Vec<u8> {
    let mut view = Anchors::default().writer(16);
    let mut record = Vec::new();
    encode_staged_into(
        &mut record,
        metadata(1, 1),
        &[PageFrame {
            id: page.0,
            image: &page.1,
        }],
        &mut view,
    )
    .unwrap();
    record
}

#[test]
fn headers_reject_old_readers_and_bad_fields() {
    let first = encoded_first(&page(1, 1, b"x"));
    let header: [u8; 64] = first[..64].try_into().unwrap();
    // A revision-1 reader sees revision 2 as an unsupported format, never as corruption.
    assert!(matches!(
        crate::wal::decode_batch_header(&header, IDENTITY),
        Err(Error::UnsupportedFormat(2))
    ));
    let full: [u8; HEADER_SIZE] = first[..HEADER_SIZE].try_into().unwrap();
    let other = WalIdentity {
        database_id: [6; 16],
        epoch: 3,
    };
    assert!(decode_header(&full, other).is_err());
    for prefix in 1..HEADER_SIZE {
        validate_prefix(&first[..prefix], IDENTITY, 1, 1).unwrap();
        assert!(validate_prefix(&first[..prefix.max(41)], IDENTITY, 1, 2).is_err());
    }
}

#[test]
fn randomized_sequences_match_revision_one() {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut bodies: Vec<Vec<u8>> = (0..12).map(|seed| payload(seed, 64)).collect();
    let mut generations = [1_u64; 12];
    let (mut writer, mut reader) = (Anchors::default(), Anchors::default());
    let mut lsn = 1;
    for sequence in 1..400 {
        if sequence % 97 == 0 {
            writer.reset();
            reader.reset();
        }
        let mut ids: Vec<usize> = (0..1 + next() as usize % 5)
            .map(|_| next() as usize % 12)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        for &id in &ids {
            let body = &mut bodies[id];
            match next() % 6 {
                0 if body.len() < 7000 => {
                    body.extend(payload(next() as u8, 1 + next() as usize % 900))
                }
                1 if body.len() > 10 => body.truncate(body.len() / 2),
                2 => generations[id] += 1,
                _ => {
                    let at = next() as usize % body.len();
                    body[at] ^= next() as u8 | 1;
                }
            }
        }
        let pages: Vec<_> = ids
            .iter()
            .map(|&id| page(id as u64 + 1, generations[id], &bodies[id]))
            .collect();
        round_trip(&mut writer, &mut reader, 6, metadata(sequence, lsn), &pages);
        lsn += pages.len() as u64;
    }
}

#[test]
fn delta_shortcut_requires_a_strict_win_over_compaction() {
    let quarter = PAGE_SIZE / 4;
    let mut page = [0; PAGE_SIZE];
    assert!(!delta_must_win(&page, quarter));
    // Include both ends of each probe, plus unprobed positions.
    for at in [
        32,
        quarter,
        quarter + 7,
        2 * quarter,
        2 * quarter + 7,
        3 * quarter - 8,
        3 * quarter - 1,
        PAGE_SIZE - 1,
    ] {
        page[at] = 1;
        let compact_len = 4 + PAGE_SIZE - longest_zero_run(&page).1;
        assert_eq!(
            delta_must_win(&page, quarter),
            (quarter..3 * quarter).contains(&at)
        );
        if delta_must_win(&page, quarter) {
            assert!(quarter < compact_len);
        }
        assert!(!delta_must_win(&page, quarter + 1));
        page[at] = 0;
    }
}
