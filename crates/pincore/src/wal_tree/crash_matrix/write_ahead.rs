// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Crash cuts of a WAL whose file was extended with zeros ahead of the log (ADR 0032). An
//! interrupted append leaves a prefix of its record over those zeros instead of a short
//! file; every such cut recovers exactly the commits before it.

use super::*;
use crate::wal_v2::WalFormat;

const AHEAD: u64 = 64 * 1024;

fn tree_with_write_ahead(files: &Files, format: WalFormat) -> WalTree {
    let mut tree = files.create();
    tree.set_wal_format(format).unwrap();
    tree.set_write_ahead(AHEAD);
    tree
}

fn commit(tree: &mut WalTree, model: &mut Model, key: u64) {
    let name = format!("key-{key:04}").into_bytes();
    let value = vec![key as u8; 300 + (key as usize * 37) % 900];
    tree.insert(key, &name, &value).unwrap();
    model.insert(name, value);
}

/// Cuts every append of a run inside the zeros written ahead: the record's first `written`
/// bytes reach the file and the rest stay zeros, with the journal and tree as they were
/// before the append. Opening repairs the torn ones back to the commits before them, accepts
/// a whole record, and then keeps working.
#[test]
#[cfg_attr(
    windows,
    ignore = "reads the log while its handle holds it; Windows file locks are mandatory"
)]
fn every_append_torn_inside_written_ahead_zeros_recovers_the_commits_before_it() {
    for format in [WalFormat::V1, WalFormat::V2_DEFAULT] {
        let source = Files::new();
        let target = Files::new();
        let mut tree = tree_with_write_ahead(&source, format);
        let mut model = Model::new();
        let mut cuts = 0;
        for key in 1..=3 {
            commit(&mut tree, &mut model, key);
        }
        for key in 4..=9 {
            let before = source.capture();
            let start = tree.wal_bytes() as usize;
            let previous = model.clone();
            commit(&mut tree, &mut model, key);
            let after = source.capture();
            let end = tree.wal_bytes() as usize;
            assert!(
                after.wal.len() > end,
                "{format:?} key {key}: no zeros ahead"
            );
            if before.wal.len() < end {
                // This append extended the file; the cut that matters is the next one.
                continue;
            }
            for written in [1, 7, 71, 72, 73, 200, 4095, 4096, 4097, (end - start) - 1] {
                let written = written.min(end - start - 1);
                let case = format!("{format:?} key {key} written {written}");
                let mut wal = before.wal.clone();
                wal[start..start + written].copy_from_slice(&after.wal[start..start + written]);
                target.restore(&Images {
                    wal,
                    ..before.clone()
                });
                assert!(
                    matches!(
                        target.open(false),
                        Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
                    ),
                    "{case}: a strict open refuses the torn append"
                );
                let mut repaired =
                    WalTree::open(&target.tree.path, &target.wal.path, CAPACITY, START)
                        .unwrap_or_else(|error| panic!("{case}: {error}"));
                assert_visible(&repaired, &previous, &case);
                let cut = repaired.open_timings().unwrap().cut_tail.unwrap();
                assert!(cut.torn_record, "{case}");
                assert_eq!(cut.offset as usize, start, "{case}");
                // The repaired log takes the same commit again, and it survives a crash.
                repaired.set_write_ahead(AHEAD);
                let mut redone = previous.clone();
                commit(&mut repaired, &mut redone, key);
                drop(repaired);
                assert_repeatable(&target, &redone, &case, false);
                cuts += 1;
            }
            // The whole record over zeros, journal not yet written: kept as a complete batch.
            target.restore(&Images {
                wal: after.wal.clone(),
                ..before.clone()
            });
            let reopened = WalTree::open(&target.tree.path, &target.wal.path, CAPACITY, START)
                .unwrap_or_else(|error| panic!("{format:?} key {key} whole: {error}"));
            assert_visible(&reopened, &model, &format!("{format:?} key {key} whole"));
            assert!(reopened.open_timings().unwrap().cut_tail.is_none());
        }
        assert!(
            cuts >= 30,
            "{format:?}: only {cuts} cuts landed inside zeros"
        );
    }
}

/// A crash leaves the zeros in place: the next open cuts nothing, reads every commit, and
/// appends go on over the zeros. A clean close cuts them, so the clean open after it reads
/// nothing past the log.
#[test]
fn zeros_written_ahead_survive_a_crash_and_a_clean_close_cuts_them() {
    let files = Files::new();
    let mut tree = tree_with_write_ahead(&files, WalFormat::V1);
    let mut model = Model::new();
    for key in 1..=20 {
        commit(&mut tree, &mut model, key);
    }
    let end = tree.wal_bytes();
    drop(tree);
    let length = fs::metadata(&files.wal.path).unwrap().len();
    assert!(length > end);
    let mut tree = files.open(false).unwrap();
    assert_visible(&tree, &model, "after crash");
    assert!(tree.open_timings().unwrap().cut_tail.is_none());
    assert_eq!(fs::metadata(&files.wal.path).unwrap().len(), length);
    tree.set_write_ahead(AHEAD);
    for key in 21..=40 {
        commit(&mut tree, &mut model, key);
    }
    tree.checkpoint().unwrap();
    tree.write_clean_close().unwrap();
    assert_eq!(
        fs::metadata(&files.wal.path).unwrap().len(),
        tree.wal_bytes()
    );
    drop(tree);
    let tree = files.open(false).unwrap();
    assert_visible(&tree, &model, "after clean close");
}
