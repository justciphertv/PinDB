// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Builds crash images from real synced runs. Each cut substitutes the bytes
//! that could be visible after an interrupted write, then uses normal reopen.

use std::{collections::BTreeMap, fs, ops::Bound::Unbounded};

use super::*;
use crate::{
    btree::MAX_VALUE_SIZE, file_pages::tests::TempFile, format::PAGE_SIZE, wal::WalIdentity,
    wal_file::WalPosition,
};

const START: WalStart = WalStart {
    identity: WalIdentity {
        database_id: [21; 16],
        epoch: 7,
    },
    position: WalPosition {
        first_lsn: 11,
        commit_sequence: 9,
    },
};
const CAPACITY: usize = 12;

type Model = BTreeMap<Vec<u8>, Vec<u8>>;

mod reuse;
mod v2;
mod write_ahead;

struct Files {
    tree: TempFile,
    wal: TempFile,
}

#[derive(Clone, PartialEq, Eq)]
struct Images {
    tree: Vec<u8>,
    wal: Vec<u8>,
    journal: Vec<u8>,
    alternate: Vec<u8>,
}

impl Files {
    fn new() -> Self {
        let mut wal = TempFile::new();
        wal.track_extra(journal_path(&wal.path));
        wal.track_extra(alternate_wal_path(&wal.path));
        Self {
            tree: TempFile::new(),
            wal,
        }
    }

    fn create(&self) -> WalTree {
        WalTree::create(&self.tree.path, &self.wal.path, CAPACITY, START).unwrap()
    }

    fn open(&self, repair: bool) -> Result<WalTree, WalTreeError> {
        if repair {
            WalTree::open_repairing_tail(&self.tree.path, &self.wal.path, CAPACITY, START)
        } else {
            WalTree::open_strict(&self.tree.path, &self.wal.path, CAPACITY, START)
        }
    }

    fn capture(&self) -> Images {
        Images {
            tree: fs::read(&self.tree.path).unwrap(),
            wal: fs::read(&self.wal.path).unwrap(),
            journal: fs::read(journal_path(&self.wal.path)).unwrap(),
            alternate: fs::read(alternate_wal_path(&self.wal.path)).unwrap(),
        }
    }

    fn restore(&self, images: &Images) {
        fs::write(&self.tree.path, &images.tree).unwrap();
        fs::write(&self.wal.path, &images.wal).unwrap();
        fs::write(journal_path(&self.wal.path), &images.journal).unwrap();
        fs::write(alternate_wal_path(&self.wal.path), &images.alternate).unwrap();
    }
}

fn assert_visible(tree: &WalTree, model: &Model, case: &str) {
    let entries = tree
        .range(Unbounded, Unbounded)
        .unwrap()
        .collect::<Result<Model, _>>()
        .unwrap();
    assert_eq!(entries, *model, "{case}");
    assert_eq!(tree.validate().unwrap().entries, model.len(), "{case}");
}

fn assert_repeatable(files: &Files, expected: &Model, case: &str, repair: bool) {
    let tree = files
        .open(repair)
        .unwrap_or_else(|error| panic!("{case}: {error}"));
    assert_visible(&tree, expected, case);
    drop(tree);
    let tree = files
        .open(false)
        .unwrap_or_else(|error| panic!("{case} on second open: {error}"));
    assert_visible(&tree, expected, case);
}

fn written_prefix(old: &[u8], new: &[u8], offset: usize, count: usize) -> Vec<u8> {
    let end = offset + count;
    let mut observed = old.to_vec();
    observed.resize(observed.len().max(end), 0);
    observed[offset..end].copy_from_slice(&new[offset..end]);
    observed
}

fn torn_journal(old: &[u8], new: &[u8], count: usize) -> Vec<u8> {
    // The writer updates exactly one of the two aligned journal slots.
    let changed: Vec<_> = (1..3)
        .filter(|slot| {
            let offset = slot * PAGE_SIZE;
            old[offset..offset + PAGE_SIZE] != new[offset..offset + PAGE_SIZE]
        })
        .collect();
    assert_eq!(changed.len(), 1);
    written_prefix(old, new, changed[0] * PAGE_SIZE, count)
}

#[test]
fn compact_wal_survives_interrupted_checkpoint_and_rotation() {
    let files = Files::new();
    let mut tree = files.create();
    tree.enable_wal_deltas().unwrap();
    tree.insert(1, b"key", &[1; 64]).unwrap();
    tree.insert(2, b"key", &[2; 64]).unwrap();
    drop(tree);
    let committed = files.capture();

    let mut tree = files.open(false).unwrap();
    tree.checkpoint().unwrap().unwrap();
    drop(tree);
    let complete = files.capture();
    let model = Model::from([(b"key".to_vec(), vec![2; 64])]);
    for cut in [1, 3, 16, 63] {
        let mut torn = complete.clone();
        torn.wal.truncate(committed.wal.len() + cut);
        files.restore(&torn);
        assert_repeatable(&files, &model, "compact WAL with torn checkpoint", true);
    }

    files.restore(&complete);
    let mut tree = files.open(false).unwrap();
    tree.enable_wal_deltas().unwrap();
    tree.rotate_wal().unwrap().unwrap();
    tree.insert(3, b"key", &[3; 64]).unwrap();
    tree.insert(4, b"key", &[4; 64]).unwrap();
    drop(tree);
    let rotated = files.capture();
    assert_eq!(&rotated.alternate[52..56], b"PNWB");
    assert_eq!(&rotated.alternate[52 + 8272..56 + 8272], b"PNWD");
    assert_repeatable(
        &files,
        &Model::from([(b"key".to_vec(), vec![4; 64])]),
        "rotated compact suffix",
        false,
    );
}

#[test]
fn compact_wal_group_keeps_individual_commit_positions() {
    let files = Files::new();
    let mut tree = files.create();
    tree.enable_wal_deltas().unwrap();
    tree.insert(1, b"same", &[1; 64]).unwrap();
    let left = [WalMutation::Insert {
        key: b"same",
        value: &[2; 64],
    }];
    let right = [WalMutation::Insert {
        key: b"same",
        value: &[3; 64],
    }];
    let before = tree.wal.next_position().unwrap();
    tree.write_group(&[
        WalWriteBatch {
            transaction_id: 2,
            mutations: &left,
        },
        WalWriteBatch {
            transaction_id: 3,
            mutations: &right,
        },
    ])
    .unwrap();
    assert_eq!(
        tree.wal.next_position().unwrap().commit_sequence,
        before.commit_sequence + 2
    );
    drop(tree);

    let mut observed = Vec::new();
    let wal = WalFile::lock_existing(&files.wal.path).unwrap();
    WalFile::inspect_locked(wal, START, None, None, TailPolicy::Reject, |record| {
        if let WalRecord::Batch { batch, .. } = record {
            observed.push(batch.metadata().transaction_id);
        }
        Ok::<(), WalFileError>(())
    })
    .unwrap();
    assert_eq!(observed, vec![1, 2, 3]);
    assert_repeatable(
        &files,
        &Model::from([(b"same".to_vec(), vec![3; 64])]),
        "compact group",
        false,
    );
}

#[test]
fn anchored_deltas_recover_torn_tree_and_reset_at_checkpoint() {
    let files = Files::new();
    let mut writer = files.create();
    writer.enable_wal_deltas().unwrap();
    writer.insert(1, b"ledger", &[1; 64]).unwrap();
    writer.checkpoint().unwrap().unwrap();
    writer.insert(2, b"ledger", &[2; 64]).unwrap();
    drop(writer);
    let anchor = files.capture();

    let mut writer = files.open(false).unwrap();
    writer.enable_wal_deltas().unwrap();
    for revision in 3..7u8 {
        writer
            .insert(u64::from(revision), b"ledger", &[revision; 64])
            .unwrap();
    }
    drop(writer);
    let committed = files.capture();
    assert!(committed.wal.len() - anchor.wal.len() < 4 * 1024);
    assert_eq!(
        &committed.wal[anchor.wal.len()..anchor.wal.len() + 4],
        b"PNWD"
    );

    let mut damaged = committed.clone();
    damaged.tree[PAGE_SIZE + 64..PAGE_SIZE * 2].fill(0xa5);
    files.restore(&damaged);
    let model = Model::from([(b"ledger".to_vec(), vec![6; 64])]);
    assert_repeatable(&files, &model, "delta after torn tree", false);

    let mut bad_delta = committed.clone();
    bad_delta.wal[anchor.wal.len() + 70] ^= 1;
    files.restore(&bad_delta);
    assert!(files.open(true).is_err());
    assert!(files.capture() == bad_delta);

    let mut truncated = committed.clone();
    truncated.wal.pop();
    files.restore(&truncated);
    assert!(files.open(true).is_err());
    assert!(files.capture() == truncated);

    files.restore(&committed);
    let mut writer = files.open(false).unwrap();
    writer.enable_wal_deltas().unwrap();
    writer.checkpoint().unwrap().unwrap();
    let before = writer.wal.next_position().unwrap();
    writer.insert(7, b"ledger", &[7; 64]).unwrap();
    assert_eq!(
        writer.wal.next_position().unwrap().commit_sequence,
        before.commit_sequence + 1
    );
    drop(writer);
    let checkpointed = files.capture();
    assert_eq!(&checkpointed.wal[committed.wal.len() + 64..][..4], b"PNWB");
    assert_repeatable(
        &files,
        &Model::from([(b"ledger".to_vec(), vec![7; 64])]),
        "full after checkpoint",
        false,
    );
}

#[test]
fn recovery_replays_all_acknowledged_changes_from_only_the_checkpointed_tree() {
    let value = [8; MAX_VALUE_SIZE];
    for rotate in [false, true] {
        let source = Files::new();
        let restored = Files::new();
        let mut writer = source.create();
        let mut model = Model::new();
        for index in 0..3 {
            writer
                .insert(u64::from(index) + 1, &[index], &value)
                .unwrap();
            model.insert(vec![index], value.to_vec());
        }

        writer.checkpoint().unwrap().unwrap();
        if rotate {
            writer.rotate_wal().unwrap().unwrap();
        }
        drop(writer);
        let checkpointed = source.capture();
        let mut writer = source.open(false).unwrap();

        writer.insert(4, &[3], &value).unwrap();
        assert_eq!(writer.validate().unwrap().height, 2);
        writer.delete(5, &[3]).unwrap();
        assert_eq!(writer.validate().unwrap().height, 1);
        writer.insert(6, &[4], &value).unwrap();
        assert_eq!(writer.validate().unwrap().height, 2);
        writer.insert(7, &[0], b"replacement").unwrap();
        model.insert(vec![4], value.to_vec());
        model.insert(vec![0], b"replacement".to_vec());
        assert_visible(&writer, &model, "live state after acknowledged commits");
        drop(writer);

        let latest = source.capture();
        assert!(latest.tree.len() > checkpointed.tree.len());
        // Keep the synced log and journal and discard every main-file write
        // since the checkpoint, including the extra slots from the split.
        restored.restore(&Images {
            tree: checkpointed.tree,
            ..latest.clone()
        });
        assert_repeatable(
            &restored,
            &model,
            "all post-checkpoint tree writes lost",
            false,
        );
        assert_eq!(restored.capture().tree, latest.tree);
    }
}

#[test]
fn acknowledged_commits_survive_torn_split_reclaim_and_reuse() {
    let source = Files::new();
    let restored = Files::new();
    let mut writer = source.create();
    let value = [7; MAX_VALUE_SIZE];
    let mut model = Model::new();
    for index in 0..3 {
        writer
            .insert(u64::from(index) + 1, &[index], &value)
            .unwrap();
        model.insert(vec![index], value.to_vec());
    }
    drop(writer);

    for (step, insert, name) in [
        (4, true, "split"),
        (5, false, "reclaim"),
        (6, true, "reuse"),
    ] {
        let before = source.capture();
        let acknowledged = model.clone();
        let mut writer = source.open(false).unwrap();
        if insert {
            writer.insert(step, &[3], &value).unwrap();
            model.insert(vec![3], value.to_vec());
        } else {
            writer.delete(step, &[3]).unwrap();
            model.remove([3].as_slice());
        }
        drop(writer);
        let after = source.capture();
        let added = after.wal.len() - before.wal.len();

        for cut in [1, 6, 64, PAGE_SIZE, added - 1] {
            let images = Images {
                wal: after.wal[..before.wal.len() + cut].to_vec(),
                ..before.clone()
            };
            restored.restore(&images);
            assert!(matches!(
                restored.open(false),
                Err(WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
            ));
            assert!(
                restored.capture() == images,
                "{name}, strict open at {cut} changed data"
            );
            assert_repeatable(
                &restored,
                &acknowledged,
                &format!("{name}, torn WAL at {cut}"),
                true,
            );
            assert_eq!(restored.capture().wal, before.wal);
        }

        for cut in [0, 48, 96, PAGE_SIZE] {
            restored.restore(&Images {
                wal: after.wal.clone(),
                journal: torn_journal(&before.journal, &after.journal, cut),
                ..before.clone()
            });
            assert_repeatable(
                &restored,
                &model,
                &format!("{name}, journal write at {cut}"),
                false,
            );
            assert_eq!(restored.capture().tree, after.tree);
        }

        let write_len = after.tree.len() - PAGE_SIZE;
        for cut in [
            1,
            PAGE_SIZE - 1,
            PAGE_SIZE,
            PAGE_SIZE + 31,
            write_len - 1,
            write_len,
        ] {
            // These three mutations write consecutive images beginning at
            // the root. Cut inside an overwrite or inside a newly added slot.
            restored.restore(&Images {
                tree: written_prefix(&before.tree, &after.tree, PAGE_SIZE, cut),
                ..after.clone()
            });
            assert_repeatable(
                &restored,
                &model,
                &format!("{name}, publication at {cut}"),
                false,
            );
            assert_eq!(restored.capture().tree, after.tree);
        }

        let missing_acknowledged = Images {
            wal: before.wal,
            ..after
        };
        restored.restore(&missing_acknowledged);
        assert!(
            restored.open(true).is_err(),
            "{name}, acknowledged WAL rollback was accepted"
        );
        assert!(
            restored.capture() == missing_acknowledged,
            "{name}, failed preflight changed data"
        );
    }
}

#[test]
fn rotation_survives_torn_headers_selectors_and_retirement_in_both_directions() {
    let source = Files::new();
    let restored = Files::new();
    let mut writer = source.create();
    let mut model = Model::new();
    for turn in 0..2 {
        let key = [turn];
        writer.insert(u64::from(turn) + 1, &key, b"value").unwrap();
        model.insert(key.to_vec(), b"value".to_vec());
        writer.checkpoint().unwrap().unwrap();
        drop(writer);
        let before = source.capture();
        writer = source.open(false).unwrap();
        let successor = writer.rotate_wal().unwrap().unwrap();
        drop(writer);
        let after = source.capture();
        let mut prepared = before.clone();
        let next_log = if turn == 0 {
            &after.alternate
        } else {
            &after.wal
        };
        let standby = if turn == 0 {
            &mut prepared.alternate
        } else {
            &mut prepared.wal
        };
        *standby = next_log[..17].to_vec();
        restored.restore(&prepared);
        assert_repeatable(&restored, &model, "torn unselected successor header", false);

        let standby = if turn == 0 {
            &mut prepared.alternate
        } else {
            &mut prepared.wal
        };
        *standby = next_log.clone();
        for cut in [0, 48, 96, PAGE_SIZE] {
            let mut candidate = prepared.clone();
            candidate.journal = torn_journal(&before.journal, &after.journal, cut);
            restored.restore(&candidate);
            assert_repeatable(
                &restored,
                &model,
                &format!("rotation {turn}, selector at {cut}"),
                false,
            );
        }

        prepared.journal.clone_from(&after.journal);
        let retired = if turn == 0 {
            &mut prepared.wal
        } else {
            &mut prepared.alternate
        };
        retired.truncate(13);
        restored.restore(&prepared);
        assert_repeatable(
            &restored,
            &model,
            "partial retirement after activation",
            false,
        );

        let mut recovered = restored.open(false).unwrap();
        assert_eq!(recovered.wal.next_position(), Some(successor.position));
        recovered.insert(10, b"after recovery", b"visible").unwrap();
        drop(recovered);
        let mut resumed = model.clone();
        resumed.insert(b"after recovery".to_vec(), b"visible".to_vec());
        assert_repeatable(
            &restored,
            &resumed,
            "subsequent commit after rotation recovery",
            false,
        );

        let mut missing_active = after.clone();
        let active = if turn == 0 {
            &mut missing_active.alternate
        } else {
            &mut missing_active.wal
        };
        active.truncate(17);
        restored.restore(&missing_active);
        assert!(
            restored.open(true).is_err(),
            "repair accepted a torn active generation header"
        );
        assert!(
            restored.capture() == missing_active,
            "failed activation preflight changed data"
        );
        writer = source.open(false).unwrap();
    }
}

#[test]
fn commit_group_retains_individual_records_and_detects_suffix_loss() {
    use crate::wal::{BatchRead, decode_batch};

    let source = Files::new();
    let restored = Files::new();
    drop(source.create());
    let before = source.capture();
    let mut writer = source.open(false).unwrap();

    let results = writer
        .write_group(&[
            WalWriteBatch {
                transaction_id: 101,
                mutations: &[WalMutation::Insert {
                    key: b"first",
                    value: b"old",
                }],
            },
            WalWriteBatch {
                transaction_id: 102,
                mutations: &[WalMutation::Delete { key: b"absent" }],
            },
            WalWriteBatch {
                transaction_id: 103,
                mutations: &[
                    WalMutation::Insert {
                        key: b"first",
                        value: b"new",
                    },
                    WalMutation::Insert {
                        key: b"second",
                        value: b"added",
                    },
                ],
            },
        ])
        .unwrap();
    assert_eq!(
        results,
        [vec![None], vec![None], vec![Some(b"old".to_vec()), None]]
    );
    assert_eq!(
        writer.journal.current().unwrap().unwrap().commit_sequence,
        START.position.commit_sequence + 1
    );
    drop(writer);

    let durable = source.capture();
    // Both WAL records advance just one of the two journal slots.
    assert_eq!(
        torn_journal(&before.journal, &durable.journal, PAGE_SIZE),
        durable.journal
    );
    let mut offset = before.wal.len();
    for id in [101, 103] {
        let BatchRead::Complete(batch) =
            decode_batch(&durable.wal[offset..], START.identity).unwrap()
        else {
            panic!("missing committed record");
        };
        assert_eq!(batch.metadata().transaction_id, id);
        offset += batch.encoded_len();
    }
    assert_eq!(offset, durable.wal.len());
    let BatchRead::Complete(first) =
        decode_batch(&durable.wal[before.wal.len()..], START.identity).unwrap()
    else {
        panic!("missing first record");
    };
    let prefix_end = before.wal.len() + first.encoded_len();

    // Lose all unpublished main pages after a successful group and redo.
    restored.restore(&Images {
        tree: before.tree.clone(),
        ..durable.clone()
    });
    let complete = Model::from([
        (b"first".to_vec(), b"new".to_vec()),
        (b"second".to_vec(), b"added".to_vec()),
    ]);
    assert_repeatable(&restored, &complete, "acknowledged group", false);

    for tail_end in [prefix_end, prefix_end + 31] {
        let shortened = durable.wal[..tail_end].to_vec();
        let lost = Images {
            wal: shortened.clone(),
            ..durable.clone()
        };
        restored.restore(&lost);
        assert!(
            restored.open(true).is_err(),
            "missing acknowledged group record"
        );
        assert!(restored.capture() == lost);

        // Before the journal sync, a complete prefix may have survived.
        restored.restore(&Images {
            wal: shortened,
            ..before.clone()
        });
        let prefix = Model::from([(b"first".to_vec(), b"old".to_vec())]);
        assert_repeatable(&restored, &prefix, "unacknowledged group prefix", true);
    }
}

#[test]
fn commit_group_discards_all_staged_changes_on_error() {
    let source = Files::new();
    drop(source.create());
    let before = source.capture();
    let mut writer = source.open(false).unwrap();
    let invalid = [0; MAX_VALUE_SIZE + 1];
    assert!(
        writer
            .write_group(&[
                WalWriteBatch {
                    transaction_id: 101,
                    mutations: &[WalMutation::Insert {
                        key: b"first",
                        value: b"valid"
                    }],
                },
                WalWriteBatch {
                    transaction_id: 102,
                    mutations: &[WalMutation::Insert {
                        key: b"second",
                        value: &invalid
                    }],
                },
            ])
            .is_err()
    );
    assert_eq!(writer.get(b"first").unwrap(), None);
    assert_eq!(writer.wal.next_position(), Some(START.position));
    drop(writer);
    assert!(source.capture() == before);
}

#[test]
fn commit_group_enforces_batch_count_and_skips_empty_groups() {
    let source = Files::new();
    drop(source.create());
    let before = source.capture();
    let mut writer = source.open(false).unwrap();
    let no_op = WalWriteBatch {
        transaction_id: 101,
        mutations: &[],
    };
    assert!(matches!(
        writer.write_group(&[no_op; MAX_GROUP_COMMITS + 1]),
        Err(WalTreeError::Page(FilePageError::Storage(
            Error::LimitExceeded
        )))
    ));
    assert_eq!(
        writer.write_group(&[no_op]).unwrap(),
        [WalBatchResults::new()]
    );
    assert!(writer.write_group(&[]).unwrap().is_empty());
    assert_eq!(writer.wal.next_position(), Some(START.position));
    drop(writer);
    assert!(source.capture() == before);
}

#[test]
fn relational_catalog_and_rows_recover_at_wal_and_publication_cuts() {
    relational_catalog_and_rows_recover_at_wal_and_publication_cuts_case(
        crate::wal_v2::WalFormat::V1,
    );
}

#[test]
fn relational_catalog_and_rows_recover_at_wal_and_publication_cuts_wal_v2() {
    relational_catalog_and_rows_recover_at_wal_and_publication_cuts_case(
        crate::wal_v2::WalFormat::V2_DEFAULT,
    );
}

fn relational_catalog_and_rows_recover_at_wal_and_publication_cuts_case(
    format: crate::wal_v2::WalFormat,
) {
    use crate::{
        database::TransactionConfig,
        relational::{
            Column, DataType, Error, RelationalDatabase, TableDefinition, Value, ValueRef,
        },
    };

    let source = Files::new();
    let target = Files::new();
    let empty = Files::new();
    drop(empty.create());
    let empty = empty.capture();
    // The cuts below need the committed batches to stay in the WAL after shutdown.
    let config = TransactionConfig {
        checkpoint: crate::database::CheckpointPolicy::MANUAL,
        wal_format: format,
        ..TransactionConfig::default()
    };
    let db =
        RelationalDatabase::create(&source.tree.path, &source.wal.path, CAPACITY, START, config)
            .unwrap();
    db.shutdown().unwrap();
    let bootstrapped = source.capture();

    let open = |repair| {
        if repair {
            RelationalDatabase::open_repairing_tail(
                &target.tree.path,
                &target.wal.path,
                CAPACITY,
                START,
                config,
            )
        } else {
            RelationalDatabase::open(&target.tree.path, &target.wal.path, CAPACITY, START, config)
        }
    };
    for offset in [1, 64, bootstrapped.wal.len() - empty.wal.len() - 1] {
        target.restore(&Images {
            wal: bootstrapped.wal[..empty.wal.len() + offset].to_vec(),
            ..empty.clone()
        });
        assert!(matches!(open(true), Err(Error::RawDatabase)));
    }
    target.restore(&Images {
        wal: bootstrapped.wal.clone(),
        ..empty
    });
    let recovered = open(false).unwrap();
    assert_eq!(
        recovered
            .begin_read()
            .unwrap()
            .schema("public")
            .unwrap()
            .get(),
        1
    );
    recovered.shutdown().unwrap();

    let db = RelationalDatabase::open(&source.tree.path, &source.wal.path, CAPACITY, START, config)
        .unwrap();
    let def = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("payload", DataType::Blob),
        ],
        vec![0],
    )
    .unwrap();
    let mut initial = db.begin_write().unwrap();
    initial.create_table("public", "old", def.clone()).unwrap();
    initial.commit().unwrap();
    db.shutdown().unwrap();
    let before = source.capture();
    let db = RelationalDatabase::open(&source.tree.path, &source.wal.path, CAPACITY, START, config)
        .unwrap();
    let mut change = db.begin_write().unwrap();
    change.drop_table("public", "old").unwrap();
    for table in ["one", "two"] {
        change.create_table("public", table, def.clone()).unwrap();
        let mut handle = change.open_table("public", table).unwrap();
        for id in 1..=3 {
            handle
                .insert(&[ValueRef::Int64(id), ValueRef::Blob(&[77; 1792])])
                .unwrap();
        }
    }
    change.commit().unwrap();
    db.shutdown().unwrap();
    let after = source.capture();

    let assert_catalog = |db: RelationalDatabase, committed: bool| {
        let read = db.begin_read().unwrap();
        assert_eq!(read.open_table("public", "old").is_ok(), !committed);
        for name in ["one", "two"] {
            let table = read.open_table("public", name);
            if committed {
                let table = table.unwrap();
                let mut cursor = table.scan(Unbounded, Unbounded).unwrap();
                for id in 1..=3 {
                    let row = cursor.next_row().unwrap().unwrap().to_owned().unwrap();
                    assert_eq!(row, [Value::Int64(id), Value::Blob(vec![77; 1792])]);
                }
                assert!(cursor.next_row().unwrap().is_none());
            } else {
                assert!(matches!(table, Err(Error::NotFound)));
            }
        }
        drop(read);
        db.shutdown().unwrap();
    };
    let appended = after.wal.len() - before.wal.len();
    for cut in [1, 64, PAGE_SIZE, appended - 1]
        .into_iter()
        .chain((1..appended).step_by(appended / 24 + 1))
        .filter(|&cut| cut < appended)
    {
        target.restore(&Images {
            wal: after.wal[..before.wal.len() + cut].to_vec(),
            ..before.clone()
        });
        assert_catalog(open(true).unwrap(), false);
    }
    for cut in [0, 48, 96, PAGE_SIZE] {
        target.restore(&Images {
            wal: after.wal.clone(),
            journal: torn_journal(&before.journal, &after.journal, cut),
            ..before.clone()
        });
        assert_catalog(open(false).unwrap(), true);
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
        assert_catalog(open(false).unwrap(), true);
    }
}

#[test]
fn indexes_and_constraints_recover_at_wal_journal_and_tree_cuts() {
    indexes_and_constraints_recover_at_wal_journal_and_tree_cuts_case(crate::wal_v2::WalFormat::V1);
}

#[test]
fn indexes_and_constraints_recover_at_wal_journal_and_tree_cuts_wal_v2() {
    indexes_and_constraints_recover_at_wal_journal_and_tree_cuts_case(
        crate::wal_v2::WalFormat::V2_DEFAULT,
    );
}

fn indexes_and_constraints_recover_at_wal_journal_and_tree_cuts_case(
    format: crate::wal_v2::WalFormat,
) {
    use crate::{
        database::TransactionConfig,
        relational::{
            Column, DataType, Error, ForeignKeyDefinition, IndexDefinition, ReferentialAction,
            RelationalDatabase, TableConstraints, TableDefinition, ValueRef,
        },
    };

    let source = Files::new();
    let target = Files::new();
    // The cuts below need the committed batches to stay in the WAL after shutdown.
    let config = TransactionConfig {
        checkpoint: crate::database::CheckpointPolicy::MANUAL,
        wal_format: format,
        ..TransactionConfig::default()
    };
    let open = |files: &Files, repair: bool| {
        if repair {
            RelationalDatabase::open_repairing_tail(
                &files.tree.path,
                &files.wal.path,
                CAPACITY,
                START,
                config,
            )
        } else {
            RelationalDatabase::open(&files.tree.path, &files.wal.path, CAPACITY, START, config)
        }
        .unwrap()
    };
    let payload = |id: i64| vec![id as u8; 1792];
    let child = |tx: &mut crate::relational::RelationalWrite<'static>, id: i64, parent: i64| {
        let mut table = tx.open_table("public", "child").unwrap();
        let email = format!("c{id}");
        let blob = payload(id);
        table.insert(&[
            ValueRef::Int64(id),
            ValueRef::Int64(parent),
            ValueRef::Text(&email),
            ValueRef::Blob(&blob),
        ])
    };

    // Before: a parent table and a child with a UNIQUE constraint and a foreign key.
    let db =
        RelationalDatabase::create(&source.tree.path, &source.wal.path, CAPACITY, START, config)
            .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table(
        "public",
        "parent",
        TableDefinition::new(vec![Column::new("id", DataType::Int64)], vec![0]).unwrap(),
    )
    .unwrap();
    tx.create_table_with(
        "public",
        "child",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("parent", DataType::Int64),
                Column::new("email", DataType::Text),
                Column::new("payload", DataType::Blob),
            ],
            vec![0],
        )
        .unwrap(),
        TableConstraints::new()
            .unique("child_email", vec![2])
            .foreign_key(ForeignKeyDefinition {
                name: "child_parent".into(),
                columns: vec![1],
                parent_schema: "public".into(),
                parent_table: "parent".into(),
                on_delete: ReferentialAction::NoAction,
                on_update: ReferentialAction::NoAction,
            }),
    )
    .unwrap();
    let mut parent = tx.open_table("public", "parent").unwrap();
    for id in 1..=3 {
        parent.insert(&[ValueRef::Int64(id)]).unwrap();
    }
    drop(parent);
    for id in 1..=3 {
        child(&mut tx, id, id).unwrap();
    }
    tx.commit().unwrap();
    db.shutdown().unwrap();
    let before = source.capture();

    // The change: a new index, inserts that split leaves, a delete and a key-column update.
    let db = open(&source, false);
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "child",
        "by_parent",
        IndexDefinition::new(vec![1]),
    )
    .unwrap();
    for id in 4..=12 {
        child(&mut tx, id, 1 + id % 3).unwrap();
    }
    let mut table = tx.open_table("public", "child").unwrap();
    assert!(table.delete(&[ValueRef::Int64(1)]).unwrap());
    let blob = payload(2);
    table
        .update(
            &[ValueRef::Int64(2)],
            &[
                ValueRef::Int64(2),
                ValueRef::Int64(3),
                ValueRef::Text("moved"),
                ValueRef::Blob(&blob),
            ],
        )
        .unwrap();
    drop(table);
    tx.commit().unwrap();
    db.shutdown().unwrap();
    let after = source.capture();

    let assert_state = |db: RelationalDatabase, committed: bool| {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "child").unwrap();
        let report = table.verify_indexes().unwrap();
        assert!(report.is_consistent(), "committed={committed}: {report:?}");
        let names: Vec<_> = table
            .definition()
            .indexes()
            .iter()
            .map(|index| index.name().to_owned())
            .collect();
        assert_eq!(names.iter().any(|name| name == "by_parent"), committed);
        assert!(names.iter().any(|name| name == "child_email"));
        assert!(names.iter().any(|name| name == "child_parent"));
        assert_eq!(report.rows, if committed { 11 } else { 3 });
        drop(table);
        drop(read);
        // The recovered constraints are still enforced.
        let mut tx = db.begin_write().unwrap();
        assert!(matches!(
            child(&mut tx, 100, 99),
            Err(Error::ForeignKeyViolation(_))
        ));
        let mut table = tx.open_table("public", "child").unwrap();
        let blob = payload(101);
        assert!(matches!(
            table.insert(&[
                ValueRef::Int64(101),
                ValueRef::Int64(1),
                ValueRef::Text("c3"),
                ValueRef::Blob(&blob),
            ]),
            Err(Error::UniqueViolation(_))
        ));
        drop(table);
        let mut parent = tx.open_table("public", "parent").unwrap();
        assert!(matches!(
            parent.delete(&[ValueRef::Int64(3)]),
            Err(Error::ForeignKeyViolation(_))
        ));
        drop(parent);
        tx.rollback();
        db.shutdown().unwrap();
    };

    assert_state(open(&source, false), true);
    let appended = after.wal.len() - before.wal.len();
    for cut in [1, 64, PAGE_SIZE, appended / 2, appended - 1]
        .into_iter()
        .chain((1..appended).step_by(appended / 24 + 1))
        .filter(|&cut| cut < appended)
    {
        target.restore(&Images {
            wal: after.wal[..before.wal.len() + cut].to_vec(),
            ..before.clone()
        });
        assert_state(open(&target, true), false);
    }
    for cut in [0, 48, 96, PAGE_SIZE] {
        target.restore(&Images {
            wal: after.wal.clone(),
            journal: torn_journal(&before.journal, &after.journal, cut),
            ..before.clone()
        });
        assert_state(open(&target, false), true);
    }
    for cut in [
        1,
        PAGE_SIZE - 1,
        PAGE_SIZE + 31,
        after.tree.len() / 2,
        after.tree.len() - PAGE_SIZE - 1,
    ] {
        target.restore(&Images {
            tree: written_prefix(&before.tree, &after.tree, PAGE_SIZE, cut),
            ..after.clone()
        });
        assert_state(open(&target, false), true);
    }
}

#[test]
fn interrupted_relational_bootstrap_completes_at_every_wal_cut() {
    interrupted_relational_bootstrap_completes_at_every_wal_cut_case(crate::wal_v2::WalFormat::V1);
}

#[test]
fn interrupted_relational_bootstrap_completes_at_every_wal_cut_wal_v2() {
    interrupted_relational_bootstrap_completes_at_every_wal_cut_case(
        crate::wal_v2::WalFormat::V2_DEFAULT,
    );
}

fn interrupted_relational_bootstrap_completes_at_every_wal_cut_case(
    format: crate::wal_v2::WalFormat,
) {
    use crate::{
        database::TransactionConfig,
        relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef},
    };

    let source = Files::new();
    let target = Files::new();
    let empty = Files::new();
    drop(empty.create());
    let empty = empty.capture();
    // The cuts below need the committed batches to stay in the WAL after shutdown.
    let config = TransactionConfig {
        checkpoint: crate::database::CheckpointPolicy::MANUAL,
        wal_format: format,
        ..TransactionConfig::default()
    };
    let db =
        RelationalDatabase::create(&source.tree.path, &source.wal.path, CAPACITY, START, config)
            .unwrap();
    db.shutdown().unwrap();
    let bootstrapped = source.capture();
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
        ],
        vec![0],
    )
    .unwrap();

    // Every 257th byte plus the last byte: each cut costs a real fsync'd reopen and commit.
    let bootstrap_len = bootstrapped.wal.len() - empty.wal.len();
    let cuts = (0..bootstrap_len).step_by(257).chain([bootstrap_len - 1]);
    for offset in cuts {
        target.restore(&Images {
            wal: bootstrapped.wal[..empty.wal.len() + offset].to_vec(),
            ..empty.clone()
        });
        let case = format!("bootstrap cut {offset}");
        let db = RelationalDatabase::open_completing_bootstrap(
            &target.tree.path,
            &target.wal.path,
            CAPACITY,
            START,
            config,
        )
        .unwrap_or_else(|error| panic!("{case}: {error:?}"));
        assert_eq!(
            db.begin_read().unwrap().schema("public").unwrap().get(),
            1,
            "{case}"
        );
        let mut change = db.begin_write().unwrap();
        change
            .create_table("public", "items", definition.clone())
            .unwrap();
        change
            .open_table("public", "items")
            .unwrap()
            .insert(&[ValueRef::Int64(1), ValueRef::Text("row")])
            .unwrap();
        change.commit().unwrap();
        db.shutdown().unwrap();

        let db =
            RelationalDatabase::open(&target.tree.path, &target.wal.path, CAPACITY, START, config)
                .unwrap_or_else(|error| panic!("{case} plain reopen: {error:?}"));
        let read = db.begin_read().unwrap();
        let row = read
            .open_table("public", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .unwrap();
        assert_eq!(row[1], Value::Text("row".into()), "{case}");
        drop(read);
        db.shutdown().unwrap();
    }

    // A fully present bootstrap takes the normal open path and writes nothing.
    target.restore(&bootstrapped);
    let db = RelationalDatabase::open_completing_bootstrap(
        &target.tree.path,
        &target.wal.path,
        CAPACITY,
        START,
        config,
    )
    .unwrap();
    db.shutdown().unwrap();
    assert!(target.capture() == bootstrapped);
}

/// Phase 12H: models a journal write that completed into a volatile device cache and was lost,
/// as the USB-bridged hard drive's write-through timings indicate can happen with the
/// `windows-direct-journal` slot. The WAL flush that precedes the journal write is the commit's
/// only cache flush in that mode.
#[test]
fn lost_journal_write_keeps_acknowledged_commit_but_narrows_tail_detection() {
    let source = Files::new();
    let restored = Files::new();
    drop(source.create());
    let mut writer = source.open(false).unwrap();
    let commit = |writer: &mut WalTree, id: u64, key: &'static [u8]| {
        writer
            .write_group(&[WalWriteBatch {
                transaction_id: id,
                mutations: &[WalMutation::Insert { key, value: b"v" }],
            }])
            .unwrap();
    };
    commit(&mut writer, 201, b"a");
    drop(writer);
    let after_a = source.capture();
    let mut writer = source.open(false).unwrap();
    commit(&mut writer, 202, b"b");
    drop(writer);
    let after_b = source.capture();
    let only_a = Model::from([(b"a".to_vec(), b"v".to_vec())]);
    let both = Model::from([
        (b"a".to_vec(), b"v".to_vec()),
        (b"b".to_vec(), b"v".to_vec()),
    ]);

    // The WAL flush persisted B; its journal slot was lost. Recovery secures B (the
    // ambiguous-commit path), so the acknowledged commit survives.
    restored.restore(&Images {
        journal: after_a.journal.clone(),
        ..after_b.clone()
    });
    assert_repeatable(
        &restored,
        &both,
        "journal write lost after WAL flush",
        false,
    );

    // Today's guarantee: the journal names B and the device lost B's WAL bytes. Detected.
    restored.restore(&Images {
        wal: after_a.wal.clone(),
        tree: after_a.tree.clone(),
        ..after_b.clone()
    });
    assert!(
        restored.open(true).is_err(),
        "lost acknowledged tail must be detected"
    );

    // The limitation: if the device also dropped B's WAL bytes despite the flush, nothing
    // durable names B any more. Recovery opens at A without an error: an undetected loss of
    // the newest acknowledged commit, the same class as a single-barrier WAL.
    restored.restore(&after_a);
    assert_repeatable(&restored, &only_a, "WAL and journal both lost", true);
}
