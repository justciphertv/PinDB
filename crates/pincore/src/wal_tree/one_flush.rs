// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The opt-in one-flush commit (ADR 0028): a commit is acknowledged after its WAL sync, and the
//! recovery journal records the newest boundary only every few commit groups.

use super::*;
use crate::{file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition};
use std::fs;

const START: WalStart = WalStart {
    identity: WalIdentity {
        database_id: [0x1f; 16],
        epoch: 1,
    },
    position: WalPosition {
        first_lsn: 1,
        commit_sequence: 1,
    },
};

const NEVER: Duration = Duration::from_secs(3600);

fn temp_log() -> TempFile {
    let mut file = TempFile::new();
    let journal = journal_path(&file.path);
    file.track_extra(journal);
    file.track_extra(alternate_wal_path(&file.path));
    file
}

fn lag(commits: u32) -> Option<AnchorLag> {
    Some(AnchorLag {
        commits,
        delay: NEVER,
    })
}

fn sequence(boundary: Option<RecoveryBoundary>) -> Option<u64> {
    boundary.map(|boundary| boundary.commit_sequence)
}

/// Commits `count` single-key inserts with the given lag and returns the WAL end after each.
fn commit(tree: &mut WalTree, count: u8) -> Vec<u64> {
    (1..=count)
        .map(|key| {
            tree.insert(u64::from(key), &[key], &[key; 40]).unwrap();
            tree.wal_bytes()
        })
        .collect()
}

fn recorded_on_disk(log: &TempFile) -> Option<u64> {
    let journal = RecoveryJournal::open(journal_path(&log.path), START).unwrap();
    sequence(journal.current().unwrap())
}

#[test]
fn the_boundary_is_recorded_every_lag_groups_and_at_checkpoint() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    tree.set_anchor_lag(lag(4)).unwrap();
    let mut seen = Vec::new();
    for key in 1..=6_u8 {
        tree.insert(u64::from(key), &[key], b"value").unwrap();
        seen.push((
            tree.unanchored_commits(),
            sequence(tree.journal.recorded().unwrap()),
            sequence(tree.journal.current().unwrap()),
        ));
    }
    assert_eq!(
        seen,
        [
            (1, None, Some(1)),
            (2, None, Some(2)),
            (3, None, Some(3)),
            (0, Some(4), Some(4)),
            (1, Some(4), Some(5)),
            (2, Some(4), Some(6)),
        ]
    );
    // A boundary waiting under the lag is never later than its group's WAL bytes.
    assert!(tree.anchor_due().is_some());
    tree.checkpoint().unwrap();
    assert_eq!(tree.unanchored_commits(), 0);
    assert_eq!(sequence(tree.journal.recorded().unwrap()), Some(6));
    assert_eq!(tree.anchor_due(), None);
    drop(tree);
    assert_eq!(recorded_on_disk(&log), Some(6));
}

#[test]
fn acknowledged_commits_after_the_recorded_boundary_survive_a_crash() {
    for commits in [2, 100] {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.set_anchor_lag(lag(commits)).unwrap();
        commit(&mut tree, 5);
        // Dropping the tree without a checkpoint stands in for a process that stops here.
        drop(tree);
        assert_eq!(recorded_on_disk(&log), (commits == 2).then_some(4));

        // Any open, with or without the lag, finds the newer groups in the synced WAL.
        let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
        assert_eq!(tree.anchor_lag(), None);
        assert_eq!(sequence(tree.journal.recorded().unwrap()), Some(5));
        for key in 1..=5_u8 {
            assert_eq!(tree.get(&[key]).unwrap(), Some(vec![key; 40]));
        }
        drop(tree);
        assert_eq!(recorded_on_disk(&log), Some(5));
    }
}

#[test]
fn a_torn_append_after_unrecorded_commits_is_cut_and_they_survive() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    tree.set_anchor_lag(lag(8)).unwrap();
    let ends = commit(&mut tree, 3);
    drop(tree);
    let mut bytes = fs::read(&log.path).unwrap();
    assert_eq!(bytes.len() as u64, ends[2]);
    let complete = bytes.clone();
    // The start of a fourth batch whose append never finished.
    bytes.extend_from_slice(&complete[ends[1] as usize..ends[1] as usize + 40]);
    fs::write(&log.path, &bytes).unwrap();

    assert!(matches!(
        WalTree::open_strict(&main.path, &log.path, 16, START),
        Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
    ));
    let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
    assert!(tree.open_timings().unwrap().cut_tail.is_some());
    for key in 1..=3_u8 {
        assert_eq!(tree.get(&[key]).unwrap(), Some(vec![key; 40]));
    }
    // Windows refuses reads of a range the open tree has locked.
    drop(tree);
    assert_eq!(fs::read(&log.path).unwrap(), complete);
}

/// The window the lag gives up: a device that drops flushed WAL bytes of groups after the
/// recorded boundary goes unnoticed, and a loss reaching below it is still refused.
#[test]
fn lost_wal_bytes_are_detected_only_below_the_recorded_boundary() {
    let setup = || {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.set_anchor_lag(lag(3)).unwrap();
        let ends = commit(&mut tree, 7);
        assert_eq!(sequence(tree.journal.recorded().unwrap()), Some(6));
        drop(tree);
        (main, log, ends)
    };

    // The seventh group's bytes are gone: inside the window, so it opens at the sixth.
    let (main, log, ends) = setup();
    fs::OpenOptions::new()
        .write(true)
        .open(&log.path)
        .unwrap()
        .set_len(ends[5])
        .unwrap();
    let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
    assert_eq!(tree.get(&[6]).unwrap(), Some(vec![6; 40]));
    assert_eq!(tree.get(&[7]).unwrap(), None);
    drop(tree);

    // The sixth group's bytes are gone too: the journal names it, so the open refuses.
    let (main, log, ends) = setup();
    let before = fs::read(&main.path).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&log.path)
        .unwrap()
        .set_len(ends[4])
        .unwrap();
    assert!(matches!(
        WalTree::open(&main.path, &log.path, 16, START),
        Err(WalTreeError::Wal(WalFileError::Format(Error::Corruption(
            "WAL does not contain the recorded recovery boundary"
        ))))
    ));
    assert_eq!(fs::read(&main.path).unwrap(), before);
}

#[test]
fn rotation_records_a_waiting_boundary_before_switching() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    tree.set_anchor_lag(lag(100)).unwrap();
    commit(&mut tree, 3);
    assert_eq!(tree.unanchored_commits(), 3);
    let successor = tree.rotate_wal().unwrap().unwrap();
    assert_eq!(successor.position.commit_sequence, 4);
    assert_eq!(tree.unanchored_commits(), 0);
    tree.insert(4, b"after", b"rotation").unwrap();
    tree.insert(5, b"and", b"again").unwrap();
    assert_eq!(tree.unanchored_commits(), 2);
    drop(tree);

    let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
    assert_eq!(
        tree.journal
            .active_generation()
            .unwrap()
            .start
            .identity
            .epoch,
        2
    );
    for key in 1..=3_u8 {
        assert_eq!(tree.get(&[key]).unwrap(), Some(vec![key; 40]));
    }
    assert_eq!(
        tree.get(b"and").unwrap().as_deref(),
        Some(b"again".as_slice())
    );
}

#[test]
fn snapshot_revisions_move_with_every_lagged_commit() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    tree.set_anchor_lag(lag(100)).unwrap();
    tree.insert(1, b"a", b"1").unwrap();
    let revision = tree.read_snapshot(4).unwrap().revision();
    tree.insert(2, b"b", b"2").unwrap();
    assert_eq!(tree.unanchored_commits(), 2);
    assert!(matches!(
        tree.write_transaction_at::<()>(3, revision, |_| panic!("stale revision accepted")),
        Err(WalTreeError::SnapshotConflict)
    ));
    let current = tree.read_snapshot(4).unwrap().revision();
    assert_eq!(
        tree.write_transaction_at(3, current, |transaction| {
            transaction.insert(b"c", b"3")?;
            Ok(Some(()))
        })
        .unwrap(),
        Some(())
    );
}

#[test]
fn changing_or_ending_the_lag_records_the_waiting_boundary() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    assert!(matches!(
        tree.set_anchor_lag(lag(0)),
        Err(WalTreeError::Page(FilePageError::Storage(
            Error::LimitExceeded
        )))
    ));
    tree.set_anchor_lag(lag(10)).unwrap();
    commit(&mut tree, 2);
    tree.set_anchor_lag(lag(20)).unwrap();
    assert_eq!(tree.unanchored_commits(), 0);
    tree.insert(3, b"x", b"y").unwrap();
    tree.set_anchor_lag(None).unwrap();
    assert_eq!(sequence(tree.journal.recorded().unwrap()), Some(3));
    // Two flushes again: every commit is recorded before it returns.
    tree.insert(4, b"z", b"w").unwrap();
    assert_eq!(tree.unanchored_commits(), 0);
    assert_eq!(sequence(tree.journal.recorded().unwrap()), Some(4));
    // An explicit anchor with nothing waiting does nothing.
    tree.anchor().unwrap();
}

#[test]
fn a_failed_anchor_requires_reopen_and_keeps_the_acknowledged_commits() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
    tree.set_anchor_lag(lag(100)).unwrap();
    commit(&mut tree, 2);
    tree.journal.poison();
    assert!(tree.anchor().is_err());
    assert!(matches!(
        tree.get(&[1]),
        Err(WalTreeError::Page(FilePageError::NeedsReopen))
    ));
    drop(tree);
    let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
    assert_eq!(tree.get(&[2]).unwrap(), Some(vec![2; 40]));
}

/// A process stopping at many bytes of an append in the unrecorded window: the journal and
/// tree are as the previous commit left them and the WAL holds part of the next group.
#[test]
fn every_cut_inside_the_unrecorded_window_recovers_the_acknowledged_prefix() {
    // The files after `count` commits, read once the tree is closed (Windows refuses reads of
    // a range an open tree has locked). Every run writes the same bytes.
    let run = |count: u8| {
        let main = TempFile::new();
        let log = temp_log();
        let mut tree = WalTree::create(&main.path, &log.path, 16, START).unwrap();
        tree.set_anchor_lag(lag(3)).unwrap();
        for key in 1..=count {
            // Unequal sizes put the groups' ends at different offsets within a page.
            tree.insert(u64::from(key), &[key], &vec![key; 30 * usize::from(key)])
                .unwrap();
        }
        assert_eq!(
            sequence(tree.journal.recorded().unwrap()),
            (count >= 3).then_some(3)
        );
        drop(tree);
        (
            fs::read(&main.path).unwrap(),
            fs::read(&log.path).unwrap(),
            fs::read(journal_path(&log.path)).unwrap(),
            fs::read(alternate_wal_path(&log.path)).unwrap(),
        )
    };
    let images: Vec<_> = (0..=5).map(run).collect();
    for pair in images.windows(2) {
        assert!(pair[1].1.starts_with(&pair[0].1));
    }

    let main = TempFile::new();
    let log = temp_log();
    let mut cases = 0;
    for group in 4..=5_usize {
        let (tree_image, before, journal_image, alternate_image) = &images[group - 1];
        let before = before.len();
        let full = &images[group].1;
        // Every byte near the batch's ends, where its header and CRC marker are, and a sample
        // in between, which keeps the case count near a few hundred.
        let cuts = (before + 1..=full.len())
            .filter(|cut| cut - before <= 96 || full.len() - cut <= 96 || cut % 61 == 0);
        for cut in cuts {
            fs::write(&main.path, tree_image).unwrap();
            fs::write(journal_path(&log.path), journal_image).unwrap();
            fs::write(alternate_wal_path(&log.path), alternate_image).unwrap();
            fs::write(&log.path, &full[..cut]).unwrap();
            let complete = cut == full.len();
            if !complete {
                assert!(
                    matches!(
                        WalTree::open_strict(&main.path, &log.path, 16, START),
                        Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
                    ),
                    "group {group} cut {cut}"
                );
            }
            let tree = WalTree::open(&main.path, &log.path, 16, START).unwrap();
            let last = if complete { group } else { group - 1 };
            for key in 1..=5_u8 {
                assert_eq!(
                    tree.get(&[key]).unwrap().is_some(),
                    usize::from(key) <= last,
                    "group {group} cut {cut} key {key}"
                );
            }
            drop(tree);
            cases += 1;
        }
    }
    assert!(cases > 300, "{cases}");
}

/// Finding 43: a group's pages reach the tree file only once the journal names the group. A
/// device that then drops the flushed WAL bytes of the unrecorded groups finds the tree as the
/// recorded boundary left it, so the open lands on a state that existed.
#[test]
#[cfg_attr(
    windows,
    ignore = "reads the tree file while its handle holds it; Windows file locks are mandatory"
)]
fn unrecorded_groups_leave_the_tree_file_untouched() {
    let main = TempFile::new();
    let log = temp_log();
    let mut tree = WalTree::create(&main.path, &log.path, 64, START).unwrap();
    tree.set_anchor_lag(lag(100)).unwrap();
    // Enough keys for several leaves, so later groups change pages that are not the root.
    for key in 1..=40_u8 {
        tree.insert(u64::from(key), &[key], &[key; 200]).unwrap();
    }
    tree.checkpoint().unwrap();
    let checkpointed = fs::read(&main.path).unwrap();
    let end = tree.wal_bytes();
    for key in 41..=60_u8 {
        tree.insert(u64::from(key), &[key], &[key; 200]).unwrap();
    }
    tree.delete(99, &[3]).unwrap();
    // The new groups are readable before any of their pages are written.
    assert_eq!(tree.get(&[60]).unwrap(), Some(vec![60; 200]));
    assert_eq!(tree.get(&[3]).unwrap(), None);
    assert_eq!(tree.unanchored_commits(), 21);
    // Dropping the tree stands in for a process that stops here.
    drop(tree);
    assert!(
        fs::read(&main.path).unwrap() == checkpointed,
        "tree file changed"
    );

    // The device keeps the journal and tree but drops every WAL byte after the checkpoint.
    fs::OpenOptions::new()
        .write(true)
        .open(&log.path)
        .unwrap()
        .set_len(end)
        .unwrap();
    let mut tree = WalTree::open(&main.path, &log.path, 64, START).unwrap();
    for key in 1..=40_u8 {
        assert_eq!(tree.get(&[key]).unwrap(), Some(vec![key; 200]));
    }
    for key in 41..=60_u8 {
        assert_eq!(tree.get(&[key]).unwrap(), None);
    }
    tree.verify().unwrap();
    // Held pages are written once the journal records their boundary.
    tree.set_anchor_lag(lag(4)).unwrap();
    for key in 41..=43_u8 {
        tree.insert(u64::from(key), &[key], b"v").unwrap();
    }
    let before = fs::read(&main.path).unwrap();
    tree.insert(44, &[44], b"v").unwrap();
    assert_eq!(tree.unanchored_commits(), 0);
    assert!(
        fs::read(&main.path).unwrap() != before,
        "held pages not written"
    );
}
