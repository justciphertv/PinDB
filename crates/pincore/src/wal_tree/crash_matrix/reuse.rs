// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Crash images of WAL generations written over an older log. The bytes behind every cut are
//! those the older generation left there. See `docs/research/WAL_SPACE_REUSE.md`.

use super::*;
use crate::{
    file_pages::FilePageStore,
    format::encode_page,
    recovery_boundary::RecoveryJournal,
    wal::{BatchMetadata, PageFrame, encode_batch},
    wal_file::log_header_size,
    wal_salt::Salt,
    wal_v2::WalFormat,
};

const PAGES: usize = 64;
const LIMIT: u64 = 1 << 20;
const HEADER: usize = log_header_size(true);
const FORMATS: [Option<WalFormat>; 3] = [
    Some(WalFormat::V1),
    Some(WalFormat::V2_DEFAULT),
    None, // Revision-1 batches with experimental single-page deltas.
];

/// `PINDB_WAL_REUSE_EXHAUSTIVE=1` tests every byte position and many more random histories.
/// By default they are sampled, because every case flushes several files.
fn sampled(exhaustive: usize, sampled: usize) -> usize {
    if std::env::var_os("PINDB_WAL_REUSE_EXHAUSTIVE").is_some() {
        exhaustive
    } else {
        sampled
    }
}

fn configure(tree: &mut WalTree, format: Option<WalFormat>, reuse: bool) {
    match format {
        Some(format) => tree.set_wal_format(format).unwrap(),
        None => tree.enable_wal_deltas().unwrap(),
    }
    tree.set_wal_space_reuse(reuse.then_some(LIMIT)).unwrap();
}

fn open(files: &Files, repair: bool) -> Result<WalTree, WalTreeError> {
    if repair {
        WalTree::open_repairing_tail(&files.tree.path, &files.wal.path, PAGES, START)
    } else {
        WalTree::open_strict(&files.tree.path, &files.wal.path, PAGES, START)
    }
}

struct Writer {
    tree: WalTree,
    model: Model,
    id: u64,
}

impl Writer {
    fn put(&mut self, key: &[u8], value: &[u8]) {
        self.id += 1;
        self.tree.insert(self.id, key, value).unwrap();
        self.model.insert(key.to_vec(), value.to_vec());
    }

    /// Commits two records with one flush.
    fn put_group(&mut self, first: (&[u8], &[u8]), second: (&[u8], &[u8])) {
        let batch = |(key, value)| [WalMutation::Insert { key, value }];
        let (left, right) = (batch(first), batch(second));
        self.id += 2;
        self.tree
            .write_group(&[
                WalWriteBatch {
                    transaction_id: self.id - 1,
                    mutations: &left,
                },
                WalWriteBatch {
                    transaction_id: self.id,
                    mutations: &right,
                },
            ])
            .unwrap();
        for (key, value) in [first, second] {
            self.model.insert(key.to_vec(), value.to_vec());
        }
    }
}

/// How far a history built by [`history`] runs.
#[derive(Clone, Copy, Eq, PartialEq, PartialOrd)]
enum Until {
    /// The active generation holds one commit.
    First,
    /// A group of two commits follows.
    Group,
    /// A checkpoint record follows.
    Checkpoint,
}

struct History {
    images: Images,
    model: Model,
    /// Offsets of the records in the active log, then its end.
    records: Vec<usize>,
    active: ActiveGeneration,
    alternate: bool,
}

impl History {
    fn log(&self) -> &Vec<u8> {
        log(&self.images, self.alternate)
    }
}

fn log(images: &Images, alternate: bool) -> &Vec<u8> {
    if alternate {
        &images.alternate
    } else {
        &images.wal
    }
}

fn log_mut(images: &mut Images, alternate: bool) -> &mut Vec<u8> {
    if alternate {
        &mut images.alternate
    } else {
        &mut images.wal
    }
}

/// Rotates until the active generation overwrites a longer log. Page images are the same in
/// every run; only the salts differ.
fn history(files: &Files, format: Option<WalFormat>, alternate: bool, until: Until) -> History {
    let mut tree = WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
    configure(&mut tree, format, true);
    let mut writer = Writer {
        tree,
        model: Model::new(),
        id: 0,
    };
    for turn in 0..2 + u8::from(alternate) {
        // One commit per generation, longer than everything the active one will hold.
        let rows: Vec<(Vec<u8>, Vec<u8>)> = (0..120_u8)
            .map(|key| {
                let value = (0..900_u32)
                    .map(|at| (at.wrapping_mul(u32::from(key) * 7 + 31) >> 3) as u8 ^ turn)
                    .collect();
                (vec![key], value)
            })
            .collect();
        let batch: Vec<_> = rows
            .iter()
            .map(|(key, value)| WalMutation::Insert { key, value })
            .collect();
        writer.id += 1;
        writer.tree.write_batch(writer.id, &batch).unwrap();
        writer.model.extend(rows);
        writer.tree.rotate_wal().unwrap().unwrap();
    }
    writer.put(b"first", b"committed");
    if until >= Until::Group {
        writer.put_group((b"left", b"group"), (b"right", b"group"));
    }
    if until >= Until::Checkpoint {
        writer.tree.checkpoint().unwrap().unwrap();
    }
    let active = writer.tree.journal.active_generation().unwrap();
    let end = usize::try_from(writer.tree.wal_bytes()).unwrap();
    let Writer { tree, model, .. } = writer;
    drop(tree);
    let images = files.capture();
    let log = log(&images, alternate);
    assert_eq!(log[4], 2, "the active generation is salted");
    assert!(log.len() > end + PAGE_SIZE, "nothing old behind the log");
    let mut records = vec![HEADER];
    let path = if alternate {
        alternate_wal_path(&files.wal.path)
    } else {
        files.wal.path.clone()
    };
    let file = WalFile::lock_existing(path).unwrap();
    WalFile::inspect_locked(
        file,
        active.start,
        active.salt,
        None,
        TailPolicy::Reject,
        |record| {
            records.push(match record {
                WalRecord::Batch { end, .. } => usize::try_from(end).unwrap(),
                WalRecord::Checkpoint(_) => records.last().unwrap() + 64,
            });
            Ok::<(), WalFileError>(())
        },
    )
    .unwrap();
    assert_eq!(records.last(), Some(&end));
    History {
        images,
        model,
        records,
        active,
        alternate,
    }
}

/// The state just before the flush that wrote `after`'s last commits: the journal slot they
/// updated is torn, and the tree is the one from the shorter run.
fn interrupted(before: &History, after: &History) -> Images {
    let mut images = after.images.clone();
    images.tree.clone_from(&before.images.tree);
    let files = Files::new();
    files.restore(&after.images);
    let newest = {
        let store = FilePageStore::open(journal_path(&files.wal.path)).unwrap();
        (2..=3_u64)
            .filter_map(|slot| {
                let id = PageId::new(slot).unwrap();
                let image = store.read_image(id).unwrap();
                let slot = crate::format::decode_slot(&image, id).ok()?;
                Some((slot.generation, id.get()))
            })
            .max()
            .unwrap()
            .1
    };
    let start = usize::try_from(newest - 1).unwrap() * PAGE_SIZE;
    images.journal[start..start + PAGE_SIZE].fill(0);
    images
}

/// `new` up to `cut`, then what the older log left there.
fn over_stale(new: &[u8], stale: &[u8], cut: usize) -> Vec<u8> {
    let mut image = new[..cut].to_vec();
    image.extend_from_slice(&stale[cut..]);
    image
}

/// The log the active generation overwrote, taken from beyond its end and, below it, from
/// a run that stopped earlier. Any bytes of another history serve as the older log.
fn stale_log(format: Option<WalFormat>, history: &History) -> Vec<u8> {
    let files = Files::new();
    let other = self::history(&files, format, history.alternate, Until::Checkpoint);
    // The other file holds the other generation's log, which has other salts.
    let mut stale = log(&other.images, !history.alternate).clone();
    stale.resize(history.log().len().max(stale.len()), 0xa5);
    stale
}

/// Interrupts the append of a two-commit group at each cut. Recovery must keep exactly the
/// complete records, and strict open must refuse a torn one without changing a file.
fn recover_every_cut(format: Option<WalFormat>, alternate: bool) {
    let source = Files::new();
    let before = history(&source, format, alternate, Until::First);
    let source = Files::new();
    let after = history(&source, format, alternate, Until::Group);
    let stale = stale_log(format, &after);
    let base = interrupted(&before, &after);
    let new = after.log();
    let [_, start, middle, end] = after.records[..] else {
        panic!("one commit and a group of two");
    };
    let header = if format == Some(WalFormat::V2_DEFAULT) {
        72
    } else {
        64
    };
    let mut one = before.model.clone();
    one.insert(b"left".to_vec(), b"group".to_vec());
    let stride = sampled(1, 9);
    let mut cuts: Vec<usize> = (0..=header).step_by(stride).collect();
    cuts.extend((header..middle - start).step_by(sampled(509, 4099)));
    cuts.extend((middle - start - 12..=middle - start).step_by(sampled(1, 4)));
    cuts = cuts.into_iter().map(|cut| start + cut).collect();
    cuts.extend((middle..=middle + header).step_by(stride));
    cuts.extend((end - 12..=end).step_by(sampled(1, 4)));

    let restored = Files::new();
    for cut in cuts {
        let case = format!("{format:?} alternate {alternate} cut {cut}");
        let mut images = base.clone();
        *log_mut(&mut images, alternate) = over_stale(new, &stale, cut);
        let log = log(&images, alternate).clone();
        let whole = |from: usize, to: usize| log[from..to] == new[from..to];
        let (model, last) = if whole(start, end) {
            (&after.model, end)
        } else if whole(start, middle) {
            (&one, middle)
        } else {
            (&before.model, start)
        };
        let torn = last != end && whole(last, last + header);
        restored.restore(&images);
        if torn {
            match open(&restored, false) {
                Err(WalTreeError::Wal(WalFileError::IncompleteTail { offset })) => {
                    assert_eq!(offset, last as u64, "{case}");
                }
                Err(error) => panic!("{case}: {error}"),
                Ok(_) => panic!("{case}: strict open accepted a torn record"),
            }
            assert!(
                restored.capture() == images,
                "{case}: refusal changed files"
            );
        }
        let tree = open(&restored, torn).unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_visible(&tree, model, &case);
        assert_eq!(tree.wal_bytes(), last as u64, "{case}");
        let cut_tail = (log.len() > last).then(|| CutTail {
            offset: last as u64,
            bytes: (log.len() - last) as u64,
            torn_record: torn,
        });
        assert_eq!(tree.open_timings().unwrap().cut_tail, cut_tail, "{case}");
        drop(tree);
        let kept = restored.capture();
        assert_eq!(
            super::reuse::log(&kept, alternate).len(),
            last,
            "{case}: old bytes stay behind the log"
        );
        // Every cut is recovered above; writing on afterwards is sampled.
        if cut % 16 != 0 && cut != end {
            continue;
        }
        let mut tree = open(&restored, false).unwrap();
        assert_visible(&tree, model, &case);
        configure(&mut tree, format, true);
        tree.insert(900, b"later", b"commit").unwrap();
        drop(tree);
        let mut model = model.clone();
        model.insert(b"later".to_vec(), b"commit".to_vec());
        assert_visible(&open(&restored, false).unwrap(), &model, &case);
    }
}

#[test]
fn every_cut_over_an_old_log_recovers_full_images_in_the_primary_file() {
    recover_every_cut(FORMATS[0], false);
}

#[test]
fn every_cut_over_an_old_log_recovers_full_images_in_the_alternate_file() {
    recover_every_cut(FORMATS[0], true);
}

#[test]
fn every_cut_over_an_old_log_recovers_revision_2_in_the_primary_file() {
    recover_every_cut(FORMATS[1], false);
}

#[test]
fn every_cut_over_an_old_log_recovers_revision_2_in_the_alternate_file() {
    recover_every_cut(FORMATS[1], true);
}

#[test]
fn every_cut_over_an_old_log_recovers_compact_deltas_in_the_primary_file() {
    recover_every_cut(FORMATS[2], false);
}

#[test]
fn every_cut_over_an_old_log_recovers_compact_deltas_in_the_alternate_file() {
    recover_every_cut(FORMATS[2], true);
}

#[test]
fn a_torn_group_never_returns_after_a_later_commit_of_the_same_length() {
    for format in FORMATS {
        let source = Files::new();
        let before = history(&source, format, false, Until::First);
        let source = Files::new();
        let after = history(&source, format, false, Until::Group);
        let [_, start, middle, end] = after.records[..] else {
            panic!("one commit and a group of two");
        };
        // The first record of the group is torn in its header or in its marker. The second
        // is whole, so only its position keeps it out of the log.
        for damage in [start + 40, middle - 1] {
            let mut images = interrupted(&before, &after);
            images.wal[damage] ^= 0xff;
            let restored = Files::new();
            restored.restore(&images);
            let mut tree = open(&restored, true).unwrap();
            assert_visible(&tree, &before.model, "torn group");
            configure(&mut tree, format, true);
            // The same mutation makes a record of the same length, with the same positions.
            let id = tree.insert(700, b"left", b"group").unwrap();
            assert!(id.is_none());
            let written = tree.wal_bytes();
            drop(tree);
            let mut model = before.model.clone();
            model.insert(b"left".to_vec(), b"group".to_vec());
            if format != Some(WalFormat::V2_DEFAULT) && format.is_some() {
                assert_eq!(written, middle as u64, "the replacement must line up");
            }
            let tree = open(&restored, false).unwrap();
            assert_visible(&tree, &model, "the unacknowledged half of a group returned");
            drop(tree);

            // Control: without the cut at open, the same bytes do bring it back.
            let mut untrimmed = restored.capture();
            if untrimmed.wal.len() == middle {
                untrimmed.wal.extend_from_slice(&images.wal[middle..end]);
                restored.restore(&untrimmed);
                let tree = open(&restored, false).unwrap();
                assert_eq!(tree.get(b"right").unwrap().as_deref(), Some(&b"group"[..]));
            }
        }
    }
}

#[test]
fn a_record_forged_in_old_bytes_is_not_replayed_without_the_salt() {
    let source = Files::new();
    let state = history(&source, Some(WalFormat::V1), false, Until::First);
    let end = *state.records.last().unwrap();
    // An allocated page that the forged record replaces with bytes of its own choosing.
    let id = PageId::new(ROOT_ID + 1).unwrap();
    let store = FilePageStore::open(&source.tree.path).unwrap();
    let image = store.read_image(id).unwrap();
    let slot = crate::format::decode_slot(&image, id).unwrap();
    let forged = encode_page(id, slot.generation, slot.payload.unwrap()).unwrap();
    drop(store);
    let journal = RecoveryJournal::open(journal_path(&source.wal.path), START).unwrap();
    let last = journal.current().unwrap().unwrap();
    drop(journal);
    let metadata = BatchMetadata {
        identity: state.active.start.identity,
        transaction_id: 5,
        commit_sequence: last.commit_sequence + 1,
        first_lsn: last.commit_lsn + 1,
    };
    let plain = encode_batch(metadata, &[PageFrame { id, image: &forged }]).unwrap();
    let mut guessed = plain.clone();
    Salt::fresh().unwrap().seal(&mut guessed);
    let mut sealed = plain.clone();
    state.active.salt.unwrap().seal(&mut sealed);
    for (record, accepted) in [(&plain, false), (&guessed, false), (&sealed, true)] {
        let mut images = state.images.clone();
        images.wal[end..end + record.len()].copy_from_slice(record);
        let restored = Files::new();
        restored.restore(&images);
        let tree = open(&restored, false).unwrap();
        let expected = if accepted { end + record.len() } else { end };
        // The last case is the control: position and contents are right, only the salt keeps
        // the other two out.
        assert_eq!(tree.wal_bytes(), expected as u64);
        assert_visible(&tree, &state.model, "forged record");
    }
}

#[test]
fn damage_to_any_acknowledged_commit_fails_open_without_changes() {
    for format in FORMATS {
        for alternate in [false, true] {
            let source = Files::new();
            let state = history(&source, format, alternate, Until::Group);
            let restored = Files::new();
            for record in state.records.windows(2) {
                let (start, end) = (record[0], record[1]);
                for at in (start..start + 72)
                    .chain((start + 72..end).step_by(997))
                    .chain(end - 8..end)
                {
                    let mut images = state.images.clone();
                    log_mut(&mut images, alternate)[at] ^= 0x10;
                    restored.restore(&images);
                    for repair in [false, true] {
                        assert!(
                            open(&restored, repair).is_err(),
                            "{format:?} byte {at} repair {repair}"
                        );
                        assert!(restored.capture() == images, "{format:?} byte {at} changed");
                    }
                }
            }
            // The header, including every byte of the salt.
            for at in 0..HEADER {
                let mut images = state.images.clone();
                log_mut(&mut images, alternate)[at] ^= 1;
                restored.restore(&images);
                assert!(open(&restored, true).is_err(), "header byte {at}");
                assert!(restored.capture() == images, "header byte {at} changed");
            }
        }
    }
}

#[test]
fn a_torn_checkpoint_record_over_an_old_log_only_means_more_replay() {
    for format in FORMATS {
        let source = Files::new();
        let state = history(&source, format, false, Until::Checkpoint);
        let stale = stale_log(format, &state);
        let end = *state.records.last().unwrap();
        for cut in (end - 64..=end).step_by(sampled(1, 8)) {
            let mut images = state.images.clone();
            images.wal = over_stale(state.log(), &stale, cut);
            let restored = Files::new();
            restored.restore(&images);
            let tree = open(&restored, false).unwrap();
            assert_visible(&tree, &state.model, &format!("checkpoint cut {cut}"));
            assert_eq!(
                tree.wal.last_checkpoint().is_some(),
                images.wal[..end] == state.log()[..end]
            );
        }
    }
}

#[test]
fn an_interrupted_rotation_over_an_old_log_keeps_the_selected_generation() {
    for alternate in [false, true] {
        let source = Files::new();
        let before = history(&source, Some(WalFormat::V1), alternate, Until::Checkpoint);
        let mut tree = open(&source, false).unwrap();
        configure(&mut tree, Some(WalFormat::V1), true);
        tree.rotate_wal().unwrap().unwrap();
        drop(tree);
        let after = source.capture();
        let restored = Files::new();
        // The successor header lands over the retired log while the journal names the old one.
        for cut in (0..=HEADER).step_by(sampled(1, 17)) {
            let mut images = before.images.clone();
            let old = log(&before.images, !alternate);
            let new = log(&after, !alternate);
            assert!(old.len() > HEADER && new.len() == old.len());
            *log_mut(&mut images, !alternate) = over_stale(new, old, cut);
            restored.restore(&images);
            assert_visible(
                &open(&restored, false).unwrap(),
                &before.model,
                "torn header",
            );
        }
        // Then the journal slot is torn at any point.
        for cut in [0, 1, 48, 96, 128, 140, 150, PAGE_SIZE] {
            let mut images = after.clone();
            images.journal = torn_journal(&before.images.journal, &after.journal, cut);
            restored.restore(&images);
            let mut tree = open(&restored, false).unwrap();
            assert_visible(&tree, &before.model, "torn selector");
            configure(&mut tree, Some(WalFormat::V1), true);
            tree.insert(800, b"next", b"value").unwrap();
            tree.rotate_wal().unwrap().unwrap();
            drop(tree);
            let mut model = before.model.clone();
            model.insert(b"next".to_vec(), b"value".to_vec());
            assert_visible(
                &open(&restored, false).unwrap(),
                &model,
                "after torn selector",
            );
        }
    }
}

#[test]
fn failed_rotation_steps_with_reuse_recover_and_rotate_again() {
    for fault in CheckpointFault::ALL {
        for turns in [0, 2, 3_u8] {
            let files = Files::new();
            let mut tree =
                WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
            configure(&mut tree, Some(WalFormat::V1), true);
            let mut model = Model::new();
            for turn in 0..=turns {
                tree.insert(u64::from(turn) + 1, &[turn], &[turn; 700])
                    .unwrap();
                model.insert(vec![turn], vec![turn; 700]);
                if turn < turns {
                    tree.rotate_wal().unwrap().unwrap();
                }
            }
            tree.fault = Some(fault);
            assert!(tree.rotate_wal().is_err(), "{fault:?}");
            drop(tree);
            let mut tree = open(&files, false).unwrap();
            assert_visible(&tree, &model, &format!("{fault:?} after {turns} rotations"));
            configure(&mut tree, Some(WalFormat::V1), true);
            for turn in 100..103_u8 {
                tree.insert(u64::from(turn), &[turn], b"after").unwrap();
                model.insert(vec![turn], b"after".to_vec());
                tree.rotate_wal().unwrap();
            }
            drop(tree);
            assert_visible(&open(&files, false).unwrap(), &model, "after recovery");
        }
    }
}

#[test]
fn a_rotation_without_random_bytes_changes_neither_the_journal_nor_the_retired_log() {
    let files = Files::new();
    let mut tree = WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
    configure(&mut tree, Some(WalFormat::V1), true);
    let mut model = Model::new();
    for turn in 0..3_u8 {
        tree.insert(u64::from(turn) + 1, &[turn], &[turn; 700])
            .unwrap();
        model.insert(vec![turn], vec![turn; 700]);
        if turn < 2 {
            tree.rotate_wal().unwrap().unwrap();
        }
    }
    drop(tree);
    // Windows locks the logs of an open tree, so every capture is of closed files. Opening
    // once first leaves nothing for the next open to write.
    drop(open(&files, false).unwrap());
    // Two rotations in, the primary file is active and the alternate file is retired.
    let before = files.capture();
    let mut tree = open(&files, false).unwrap();
    configure(&mut tree, Some(WalFormat::V1), true);
    tree.fault = Some(CheckpointFault::Salt);
    assert!(tree.rotate_wal().is_err());
    assert!(tree.fault.is_none(), "the rotation asked for a salt");
    drop(tree);
    let after = files.capture();
    assert!(before.journal == after.journal, "the journal changed");
    assert!(
        !after.alternate.is_empty(),
        "the retired log keeps its bytes"
    );
    assert!(
        before.alternate == after.alternate,
        "the retired log changed"
    );

    // A tree that hit the failure still commits, and rotates once random bytes are back.
    let mut tree = open(&files, false).unwrap();
    configure(&mut tree, Some(WalFormat::V1), true);
    assert_visible(&tree, &model, "reopened after the failure");
    tree.insert(4, b"later", b"commit").unwrap();
    model.insert(b"later".to_vec(), b"commit".to_vec());
    tree.fault = Some(CheckpointFault::Salt);
    assert!(tree.rotate_wal().is_err());
    tree.insert(5, b"last", b"commit").unwrap();
    model.insert(b"last".to_vec(), b"commit".to_vec());
    tree.rotate_wal().unwrap().unwrap();
    assert_visible(&tree, &model, "after a retried rotation");
    drop(tree);
    assert_visible(&open(&files, false).unwrap(), &model, "reopened");
}

/// Lengths a file can have when cutting it from `old` to `new` bytes is interrupted.
fn lengths_between(new: usize, old: usize) -> Vec<usize> {
    assert!(new < old);
    let mut lengths: Vec<usize> = (new..old.min(new + 160)).step_by(sampled(1, 23)).collect();
    lengths.extend((new..old).step_by(sampled(509, 20_011)));
    lengths.push(old);
    lengths
}

/// Recovery cuts old bytes from behind the log. If that cut stops at any length, opening again
/// must find the same commits and finish it.
#[test]
fn an_interrupted_cut_behind_the_log_is_finished_by_the_next_open() {
    for (format, alternate) in FORMATS.into_iter().zip([false, true, false]) {
        let source = Files::new();
        let state = history(&source, format, alternate, Until::Checkpoint);
        let end = *state.records.last().unwrap();
        let restored = Files::new();
        for length in lengths_between(end, state.log().len()) {
            let case = format!("{format:?} alternate {alternate} length {length}");
            let mut images = state.images.clone();
            log_mut(&mut images, alternate).truncate(length);
            restored.restore(&images);
            let tree = open(&restored, false).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert_visible(&tree, &state.model, &case);
            drop(tree);
            assert_eq!(log(&restored.capture(), alternate).len(), end, "{case}");
        }
    }
}

/// The same for the cut that removes a torn record. Until it is complete, strict open may
/// refuse the file, but only as an incomplete tail and without changing it.
#[test]
fn an_interrupted_cut_of_a_torn_record_is_finished_by_the_next_repair() {
    for (format, alternate) in FORMATS.into_iter().zip([true, false, true]) {
        let source = Files::new();
        let before = history(&source, format, alternate, Until::First);
        let source = Files::new();
        let after = history(&source, format, alternate, Until::Group);
        let [_, start, middle, _] = after.records[..] else {
            panic!("one commit and a group of two");
        };
        let mut torn = interrupted(&before, &after);
        let stale = stale_log(format, &after);
        // The last page or more of the record never arrived.
        let cut = start + (middle - start) / 2;
        *log_mut(&mut torn, alternate) = over_stale(after.log(), &stale, cut);
        let full = log(&torn, alternate).len();
        let restored = Files::new();
        let mut refused = 0;
        for length in lengths_between(start, full) {
            let case = format!("{format:?} alternate {alternate} length {length}");
            let mut images = torn.clone();
            log_mut(&mut images, alternate).truncate(length);
            restored.restore(&images);
            match open(&restored, false) {
                Ok(tree) => assert_visible(&tree, &before.model, &case),
                Err(WalTreeError::Wal(WalFileError::IncompleteTail { offset })) => {
                    refused += 1;
                    assert_eq!(offset, start as u64, "{case}");
                    assert!(
                        restored.capture() == images,
                        "{case}: refusal changed files"
                    );
                }
                Err(error) => panic!("{case}: {error}"),
            }
            restored.restore(&images);
            let tree = open(&restored, true).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert_visible(&tree, &before.model, &case);
            drop(tree);
            assert_eq!(log(&restored.capture(), alternate).len(), start, "{case}");
        }
        assert!(refused > 0, "no length left a torn record");
    }
}

/// A retired log is cut to the limit, or to nothing once reuse is off. The journal has already
/// selected the other file, so any length must do, and later generations must be able to use it.
#[test]
fn an_interrupted_cut_of_a_retired_log_does_not_affect_recovery_or_reuse() {
    for (alternate, reuse) in [(false, true), (true, false)] {
        let source = Files::new();
        let state = history(&source, Some(WalFormat::V1), alternate, Until::Checkpoint);
        let retired = log(&state.images, !alternate).len();
        let restored = Files::new();
        for length in lengths_between(0, retired) {
            let case = format!("alternate {alternate} reuse {reuse} length {length}");
            let mut images = state.images.clone();
            log_mut(&mut images, !alternate).truncate(length);
            restored.restore(&images);
            let mut tree = open(&restored, false).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert_visible(&tree, &state.model, &case);
            configure(&mut tree, Some(WalFormat::V1), reuse);
            tree.insert(900, b"later", b"commit").unwrap();
            tree.rotate_wal().unwrap().unwrap();
            tree.insert(901, b"last", b"commit").unwrap();
            drop(tree);
            let mut model = state.model.clone();
            model.insert(b"later".to_vec(), b"commit".to_vec());
            model.insert(b"last".to_vec(), b"commit".to_vec());
            assert_visible(&open(&restored, false).unwrap(), &model, &case);
        }
    }
}

#[test]
fn turning_reuse_off_returns_both_logs_and_the_journal_to_the_old_form() {
    let files = Files::new();
    let state = history(&files, Some(WalFormat::V1), false, Until::Group);
    let mut tree = open(&files, false).unwrap();
    tree.rotate_wal().unwrap().unwrap();
    tree.insert(600, b"plain", b"again").unwrap();
    drop(tree);
    let images = files.capture();
    assert_eq!(images.alternate[4], 1);
    assert!(images.wal.is_empty(), "the retired log is truncated");
    // One commit after the rotation replaces the journal slot that still named a salt.
    let salt = state.active.salt.unwrap();
    assert!(
        !images
            .journal
            .windows(16)
            .any(|bytes| bytes == salt.bytes())
    );
    let mut model = state.model;
    model.insert(b"plain".to_vec(), b"again".to_vec());
    assert_visible(&open(&files, false).unwrap(), &model, "downgraded");
}

#[test]
fn a_retired_log_is_cut_to_the_limit_and_salts_do_not_repeat() {
    let files = Files::new();
    let mut tree = WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
    tree.set_wal_space_reuse(Some(10_000)).unwrap();
    let mut salts = Vec::new();
    for turn in 0..6_u8 {
        for key in 0..4_u8 {
            tree.insert(u64::from(turn * 4 + key) + 1, &[key], &[turn; 500])
                .unwrap();
        }
        tree.rotate_wal().unwrap().unwrap();
        assert_eq!(
            tree.standby.as_ref().unwrap().metadata().unwrap().len(),
            10_000
        );
        let salt = *tree
            .journal
            .active_generation()
            .unwrap()
            .salt
            .unwrap()
            .bytes();
        assert!(!salts.contains(&salt));
        salts.push(salt);
    }
}

#[test]
fn random_histories_with_reuse_match_the_model_across_crashes() {
    for seed in 1..=sampled(200, 2) as u64 {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound
        };
        let files = Files::new();
        let mut tree = WalTree::create(&files.tree.path, &files.wal.path, PAGES, START).unwrap();
        let mut model = Model::new();
        let mut format = FORMATS[(seed % 3) as usize];
        configure(&mut tree, format, true);
        for step in 1..=80_u64 {
            match next(20) {
                0..=13 => {
                    let key = vec![next(40) as u8];
                    let value = vec![next(256) as u8; next(400) as usize + 1];
                    tree.insert(step, &key, &value).unwrap();
                    model.insert(key, value);
                }
                14 => drop(tree.checkpoint().unwrap()),
                15 | 16 => drop(tree.rotate_wal().unwrap()),
                _ => {
                    let end = usize::try_from(tree.wal_bytes()).unwrap();
                    let active = tree.journal.active_generation().unwrap();
                    drop(tree);
                    // Half the time, garbage of any length was being written at the end.
                    if active.salt.is_some() && next(2) == 0 {
                        let alternate =
                            (active.start.identity.epoch - START.identity.epoch) % 2 == 1;
                        let mut images = files.capture();
                        let log = log_mut(&mut images, alternate);
                        let torn = next(3000) as usize;
                        log.resize(log.len().max(end + torn), 0);
                        for byte in &mut log[end..end + torn] {
                            *byte = next(256) as u8;
                        }
                        files.restore(&images);
                    }
                    tree = open(&files, false).unwrap_or_else(|e| panic!("{seed}/{step}: {e}"));
                    assert_visible(&tree, &model, &format!("seed {seed} step {step}"));
                    format = FORMATS[next(3) as usize];
                    configure(&mut tree, format, next(4) != 0);
                }
            }
        }
        assert_visible(&tree, &model, &format!("seed {seed}"));
    }
}
