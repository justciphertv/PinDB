// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! WAL v2 crash images: every cut of a v2 batch, torn journals and tree pages, replay from
//! only the generation's own bases, and differential recovery against revision 1.

use super::*;
use crate::{format::crc32c, wal_v2::WalFormat};

const V2: WalFormat = WalFormat::V2 { anchor_pages: 64 };
const PAGES: usize = 96;
const FILE_HEADER: usize = 52;

fn create(files: &Files, format: WalFormat) -> WalTree {
    let mut tree = WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
    tree.set_wal_format(format).unwrap();
    tree
}

fn open(files: &Files, format: WalFormat, repair: bool) -> Result<WalTree, WalTreeError> {
    let mut tree = if repair {
        WalTree::open_repairing_tail(&files.tree.path, &files.wal.path, PAGES, START)?
    } else {
        WalTree::open_strict(&files.tree.path, &files.wal.path, PAGES, START)?
    };
    tree.set_wal_format(format)?;
    Ok(tree)
}

fn repeatable(files: &Files, expected: &Model, case: &str, repair: bool) {
    let tree = open(files, V2, repair).unwrap_or_else(|error| panic!("{case}: {error}"));
    assert_visible(&tree, expected, case);
    drop(tree);
    let tree = open(files, V2, false).unwrap_or_else(|error| panic!("{case} again: {error}"));
    assert_visible(&tree, expected, case);
}

/// One raw WAL record: (magic, revision, offset, length). Checkpoints report revision 0.
fn records(wal: &[u8]) -> Vec<([u8; 4], u16, usize, usize)> {
    let read32 = |at: usize| u32::from_le_bytes(wal[at..at + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    let mut at = FILE_HEADER;
    while at + 64 <= wal.len() {
        let magic: [u8; 4] = wal[at..at + 4].try_into().unwrap();
        let revision = u16::from_le_bytes(wal[at + 4..at + 6].try_into().unwrap());
        let length = match (&magic, revision) {
            (b"PNWK", _) => 64,
            (b"PNWB", 1) => 64 + read32(at + 56) * (8 + PAGE_SIZE) + 8,
            (b"PNWB", 2) => 72 + read32(at + 60) + 8,
            _ => break,
        };
        out.push((
            magic,
            if &magic == b"PNWK" { 0 } else { revision },
            at,
            length,
        ));
        at += length;
    }
    out
}

/// Frame kinds and flags of a v2 record at `at`.
fn frames(wal: &[u8], at: usize) -> Vec<(u8, u8, usize)> {
    let count = u32::from_le_bytes(wal[at + 56..at + 60].try_into().unwrap()) as usize;
    let mut cursor = at + 72;
    (0..count)
        .map(|_| {
            let (kind, flags) = (wal[cursor + 8], wal[cursor + 9]);
            let length = u16::from_le_bytes(wal[cursor + 10..cursor + 12].try_into().unwrap());
            let frame = (kind, flags, cursor);
            cursor += 12 + length as usize;
            frame
        })
        .collect()
}

fn reseal(wal: &mut [u8], at: usize, length: usize) {
    let end = at + length - 8;
    let checksum = crc32c(&wal[at..end]);
    wal[end + 4..end + 8].copy_from_slice(&checksum.to_le_bytes());
}

fn seed(tree: &mut WalTree, model: &mut Model, transaction: &mut u64) {
    for key in 0..40_u8 {
        *transaction += 1;
        tree.insert(*transaction, &[key], &[key; 300]).unwrap();
        model.insert(vec![key], vec![key; 300]);
    }
}

#[test]
fn v2_batch_recovers_at_every_wal_cut_torn_journal_and_torn_tree() {
    let (source, target) = (Files::new(), Files::new());
    let created = {
        drop(create(&source, V2));
        source.capture()
    };
    let mut tree = open(&source, V2, false).unwrap();
    let (mut model, mut transaction) = (Model::new(), 0);
    seed(&mut tree, &mut model, &mut transaction);
    drop(tree);
    let before = source.capture();
    let previous = model.clone();

    let mut tree = open(&source, V2, false).unwrap();
    let grown = [9_u8; 1500];
    let mut mutations = Vec::new();
    for key in 0..8_u8 {
        mutations.push(WalMutation::Insert {
            key: std::slice::from_ref(&KEYS[key as usize]),
            value: &grown,
        });
        model.insert(vec![key], grown.to_vec());
    }
    for key in 30..36_u8 {
        mutations.push(WalMutation::Delete {
            key: std::slice::from_ref(&KEYS[key as usize]),
        });
        model.remove(&vec![key]);
    }
    tree.write_batch(transaction + 1, &mutations).unwrap();
    assert!(
        tree.validate().unwrap().height >= 2,
        "the batch should split leaves"
    );
    drop(tree);
    let after = source.capture();

    let records_after = records(&after.wal);
    let (magic, revision, at, length) = *records_after.last().unwrap();
    assert_eq!(
        (&magic, revision, at + length),
        (b"PNWB", 2, after.wal.len())
    );
    assert!(
        records_after.iter().skip(1).all(|record| record.1 == 2),
        "every batch should be revision 2"
    );
    let seeded = records(&before.wal);
    assert!(
        seeded[1..]
            .iter()
            .any(|&(_, _, at, _)| frames(&before.wal, at).iter().any(|frame| frame.0 == 3)),
        "repeated single-key commits should log deltas"
    );

    // Every byte of the header and first frame headers, every byte around each later frame
    // boundary and the commit marker, and a stride through frame bodies.
    let appended = after.wal.len() - before.wal.len();
    let mut cuts: Vec<usize> = (1..160.min(appended)).collect();
    for (_, _, frame) in frames(&after.wal, at) {
        let relative = frame - before.wal.len();
        cuts.extend(relative.saturating_sub(2)..relative + 14);
    }
    cuts.extend((1..appended).step_by(97));
    cuts.extend(appended - 12..appended);
    cuts.sort_unstable();
    cuts.dedup();
    for cut in cuts.into_iter().filter(|&cut| cut > 0 && cut < appended) {
        target.restore(&Images {
            wal: after.wal[..before.wal.len() + cut].to_vec(),
            ..before.clone()
        });
        repeatable(&target, &previous, &format!("v2 WAL cut {cut}"), true);
    }
    for cut in [0, 48, 96, PAGE_SIZE] {
        target.restore(&Images {
            wal: after.wal.clone(),
            journal: torn_journal(&before.journal, &after.journal, cut),
            ..before.clone()
        });
        repeatable(&target, &model, &format!("v2 torn journal {cut}"), false);
    }
    for cut in [
        1,
        PAGE_SIZE - 1,
        PAGE_SIZE + 31,
        after.tree.len() - PAGE_SIZE - 1,
    ] {
        target.restore(&Images {
            tree: written_prefix(&before.tree, &after.tree, PAGE_SIZE, cut),
            ..after.clone()
        });
        repeatable(&target, &model, &format!("v2 torn tree {cut}"), false);
    }
    // Every tree write since creation lost: the bases must come from the log itself.
    target.restore(&Images {
        tree: created.tree.clone(),
        ..after.clone()
    });
    repeatable(&target, &model, "v2 replay from the empty tree", false);
    assert_eq!(target.capture().tree, after.tree);
}

static KEYS: [u8; 256] = {
    let mut keys = [0; 256];
    let mut index = 0;
    while index < 256 {
        keys[index] = index as u8;
        index += 1;
    }
    keys
};

#[test]
fn v2_recovery_matches_revision_one_byte_for_byte() {
    for seed_value in [1_u64, 7, 23] {
        let mut state = seed_value.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let pair = [(Files::new(), WalFormat::V1), (Files::new(), V2)];
        for (files, format) in &pair {
            drop(create(files, *format));
        }
        let mut checkpointed: Vec<Vec<u8>> =
            pair.iter().map(|(files, _)| files.capture().tree).collect();
        let reopen = || -> Vec<WalTree> {
            pair.iter()
                .map(|(files, format)| open(files, *format, false).unwrap())
                .collect()
        };
        let mut trees = reopen();
        let mut model = Model::new();
        let values: Vec<Vec<u8>> = (0..8)
            .map(|index| vec![index as u8 + 1; [1, 40, 300, 600, 900, 1200, 1500, 2000][index]])
            .collect();
        for transaction in 1..=160_u64 {
            let mut mutations = Vec::new();
            for _ in 0..1 + next() % 5 {
                let key = (next() % 40) as usize;
                if next() % 4 == 0 {
                    mutations.push(WalMutation::Delete {
                        key: std::slice::from_ref(&KEYS[key]),
                    });
                    model.remove(&vec![key as u8]);
                } else {
                    let value = &values[(next() % 8) as usize];
                    mutations.push(WalMutation::Insert {
                        key: std::slice::from_ref(&KEYS[key]),
                        value,
                    });
                    model.insert(vec![key as u8], value.clone());
                }
            }
            for tree in &mut trees {
                tree.write_batch(transaction, &mutations).unwrap();
            }
            let choice = next() % 40;
            if choice < 3 {
                for tree in &mut trees {
                    match choice {
                        0 => drop(tree.checkpoint().unwrap()),
                        1 => drop(tree.rotate_wal().unwrap()),
                        _ => {}
                    }
                }
                // Files are locked while open, so read them between handles.
                trees.clear();
                if choice < 2 {
                    for ((files, _), base) in pair.iter().zip(&mut checkpointed) {
                        *base = files.capture().tree;
                    }
                }
                trees = reopen();
            }
        }
        drop(trees);
        let latest: Vec<Images> = pair.iter().map(|(files, _)| files.capture()).collect();
        assert_eq!(
            latest[0].tree, latest[1].tree,
            "seed {seed_value}: live tree files differ"
        );
        let logged = |images: &Images| images.wal.len() + images.alternate.len();
        assert!(
            logged(&latest[1]) < logged(&latest[0]),
            "seed {seed_value}: v2 should log fewer bytes"
        );
        let mut recovered = Vec::new();
        for (((files, format), images), base) in pair.iter().zip(&latest).zip(&checkpointed) {
            files.restore(&Images {
                tree: base.clone(),
                ..images.clone()
            });
            let tree = open(files, *format, false).unwrap();
            assert_visible(&tree, &model, &format!("seed {seed_value} {format:?}"));
            drop(tree);
            recovered.push(files.capture().tree);
        }
        assert_eq!(
            recovered[0], recovered[1],
            "seed {seed_value}: recovered trees differ"
        );
        assert_eq!(recovered[1], latest[1].tree);
    }
}

#[test]
fn damaged_acknowledged_v2_records_fail_closed() {
    let files = Files::new();
    let mut tree = create(&files, V2);
    let (mut model, mut transaction) = (Model::new(), 0);
    seed(&mut tree, &mut model, &mut transaction);
    drop(tree);
    let committed = files.capture();
    let all = records(&committed.wal);
    let delta = all
        .iter()
        .find(|&&(_, _, at, _)| frames(&committed.wal, at).iter().any(|frame| frame.0 == 3))
        .copied()
        .unwrap();

    let check = |damaged: Images, case: &str| {
        files.restore(&damaged);
        assert!(open(&files, V2, true).is_err(), "{case} was accepted");
        assert!(files.capture() == damaged, "{case}: recovery wrote files");
    };
    // A flipped byte inside a delta run.
    let mut flipped = committed.clone();
    flipped.wal[delta.2 + delta.3 - 20] ^= 1;
    check(flipped, "flipped delta byte");

    // The same damage resealed, so only the base and target checksums can catch it.
    let mut resealed = committed.clone();
    let (_, _, frame_at) = frames(&committed.wal, delta.2)
        .into_iter()
        .find(|frame| frame.0 == 3)
        .unwrap();
    resealed.wal[frame_at + 12 + 10 + 4] ^= 0x40;
    reseal(&mut resealed.wal, delta.2, delta.3);
    check(resealed, "resealed delta with a damaged run");

    // Clearing the anchor flag of every earlier frame of the page leaves the delta baseless.
    let mut baseless = committed.clone();
    let page = &committed.wal[frame_at..frame_at + 8];
    for &(_, revision, at, length) in all.iter().filter(|record| record.2 < delta.2) {
        if revision != 2 {
            continue;
        }
        for (_, _, frame) in frames(&committed.wal, at) {
            if &committed.wal[frame..frame + 8] == page {
                baseless.wal[frame + 9] = 0;
            }
        }
        reseal(&mut baseless.wal, at, length);
    }
    check(baseless, "delta with no base");

    // Unknown frame kinds and flags.
    for (offset, value) in [(8, 9), (9, 0x80)] {
        let mut unknown = committed.clone();
        unknown.wal[frame_at + offset] = value;
        reseal(&mut unknown.wal, delta.2, delta.3);
        check(unknown, "unknown frame kind or flag");
    }
}

#[test]
fn mixed_generations_rotate_back_to_revision_one_for_downgrade() {
    let files = Files::new();
    let mut tree = create(&files, WalFormat::V1);
    let (mut model, mut transaction) = (Model::new(), 0);
    for key in 0..5_u8 {
        transaction += 1;
        tree.insert(transaction, &[key], &[1; 200]).unwrap();
        model.insert(vec![key], vec![1; 200]);
    }
    tree.set_wal_format(V2).unwrap();
    for key in 0..5_u8 {
        transaction += 1;
        tree.insert(transaction, &[key], &[2; 200]).unwrap();
        model.insert(vec![key], vec![2; 200]);
    }
    drop(tree);
    let mixed = files.capture();
    let revisions: Vec<u16> = records(&mixed.wal).iter().map(|record| record.1).collect();
    assert_eq!(revisions, [1, 1, 1, 1, 1, 2, 2, 2, 2, 2]);
    repeatable(&files, &model, "mixed v1 and v2 generation", false);

    // An older reader stops at the first revision-2 batch with an unsupported format.
    let first_v2 = records(&mixed.wal)[5].2;
    let header: [u8; 64] = mixed.wal[first_v2..first_v2 + 64].try_into().unwrap();
    assert!(matches!(
        crate::wal::decode_batch_header(&header, START.identity),
        Err(pindb_types::Error::UnsupportedFormat(2))
    ));

    // Downgrade: write revision 1 again, checkpoint and rotate while quiesced.
    let mut tree = open(&files, WalFormat::V1, false).unwrap();
    tree.rotate_wal().unwrap().unwrap();
    transaction += 1;
    tree.insert(transaction, &[9], b"after").unwrap();
    model.insert(vec![9], b"after".to_vec());
    drop(tree);
    let downgraded = files.capture();
    let active = if records(&downgraded.alternate).is_empty() {
        &downgraded.wal
    } else {
        &downgraded.alternate
    };
    let active_revisions: Vec<u16> = records(active).iter().map(|record| record.1).collect();
    assert_eq!(active_revisions, [1]);
    repeatable(&files, &model, "downgraded generation", false);
}

#[test]
fn v2_survives_interrupted_checkpoint_rotation_and_group_chains() {
    let files = Files::new();
    let mut tree = create(&files, V2);
    tree.insert(1, b"key", &[1; 64]).unwrap();
    tree.insert(2, b"key", &[2; 64]).unwrap();
    drop(tree);
    let committed = files.capture();
    let mut tree = open(&files, V2, false).unwrap();
    tree.checkpoint().unwrap().unwrap();
    drop(tree);
    let complete = files.capture();
    let model = Model::from([(b"key".to_vec(), vec![2; 64])]);
    for cut in [1, 3, 16, 63] {
        let mut torn = complete.clone();
        torn.wal.truncate(committed.wal.len() + cut);
        files.restore(&torn);
        repeatable(&files, &model, "v2 torn checkpoint", true);
    }

    // After the checkpoint the first frame must be an image again (anchors reset).
    files.restore(&complete);
    let mut tree = open(&files, V2, false).unwrap();
    let left = [WalMutation::Insert {
        key: b"key",
        value: &[3; 64],
    }];
    let right = [WalMutation::Insert {
        key: b"key",
        value: &[4; 64],
    }];
    tree.write_group(&[
        WalWriteBatch {
            transaction_id: 3,
            mutations: &left,
        },
        WalWriteBatch {
            transaction_id: 4,
            mutations: &right,
        },
    ])
    .unwrap();
    drop(tree);
    let grouped = files.capture();
    let tail: Vec<_> = records(&grouped.wal)
        .into_iter()
        .filter(|record| record.2 >= complete.wal.len())
        .collect();
    assert_eq!(tail.len(), 2);
    assert_ne!(
        frames(&grouped.wal, tail[0].2)[0].0,
        3,
        "first frame after a checkpoint"
    );
    assert_eq!(
        frames(&grouped.wal, tail[1].2)[0].0,
        3,
        "second group member chains"
    );
    let model = Model::from([(b"key".to_vec(), vec![4; 64])]);
    repeatable(&files, &model, "v2 group chain", false);
    // An unacknowledged group may recover as any complete prefix of its records.
    let first_end = tail[0].2 + tail[0].3 - complete.wal.len();
    for cut in (1..grouped.wal.len() - complete.wal.len()).step_by(5) {
        files.restore(&Images {
            wal: grouped.wal[..complete.wal.len() + cut].to_vec(),
            ..complete.clone()
        });
        let value = if cut >= first_end { 3 } else { 2 };
        repeatable(
            &files,
            &Model::from([(b"key".to_vec(), vec![value; 64])]),
            "v2 group cut",
            true,
        );
    }

    // Rotation keeps the format and starts a fresh anchor set.
    files.restore(&grouped);
    let mut tree = open(&files, V2, false).unwrap();
    tree.rotate_wal().unwrap().unwrap();
    tree.insert(5, b"key", &[5; 64]).unwrap();
    tree.insert(6, b"key", &[6; 64]).unwrap();
    drop(tree);
    let rotated = files.capture();
    let active = records(&rotated.alternate);
    assert_eq!(active.len(), 2);
    assert_ne!(frames(&rotated.alternate, active[0].2)[0].0, 3);
    assert_eq!(frames(&rotated.alternate, active[1].2)[0].0, 3);
    repeatable(
        &files,
        &Model::from([(b"key".to_vec(), vec![6; 64])]),
        "rotated v2",
        false,
    );
}

#[test]
fn relational_databases_configured_for_v2_write_revision_two() {
    use crate::{
        database::{CheckpointPolicy, TransactionConfig},
        relational::{Column, DataType, RelationalDatabase, TableDefinition, ValueRef},
    };
    for (format, expected) in [(WalFormat::V1, 1), (WalFormat::V2_DEFAULT, 2)] {
        let files = Files::new();
        let config = TransactionConfig {
            checkpoint: CheckpointPolicy::MANUAL,
            wal_format: format,
            ..TransactionConfig::default()
        };
        let db =
            RelationalDatabase::create(&files.tree.path, &files.wal.path, CAPACITY, START, config)
                .unwrap();
        let definition =
            TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap();
        let mut change = db.begin_write().unwrap();
        change.create_table("public", "t", definition).unwrap();
        change.commit().unwrap();
        for id in 0..3 {
            let mut change = db.begin_write().unwrap();
            change
                .open_table("public", "t")
                .unwrap()
                .insert(&[ValueRef::Int64(id)])
                .unwrap();
            change.commit().unwrap();
        }
        db.shutdown().unwrap();
        let wal = files.capture().wal;
        let last = records(&wal).last().copied().unwrap();
        assert_eq!(last.1, expected, "{format:?}");
    }
}
