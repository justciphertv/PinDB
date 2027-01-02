// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use crate::relational::{Column, DataType, RelationalDatabase, TableDefinition, Value, ValueRef};
use crate::{file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition};
use std::ops::Bound::Unbounded;

fn files() -> (TempFile, TempFile, WalStart) {
    let main = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    let start = WalStart {
        identity: WalIdentity {
            database_id: [89; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    (main, wal, start)
}

#[test]
fn snapshots_isolate_updates_and_checkpoints() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut seed = db.begin_write().unwrap();
    seed.put(b"a", b"old").unwrap();
    seed.put(b"z", b"last").unwrap();
    let sequence = seed.commit().unwrap().commit_sequence.unwrap();
    let old = db.begin_read().unwrap();
    assert_eq!(old.commit_sequence(), sequence);
    let mut writer = db.begin_write().unwrap();
    writer.put(b"a", b"new").unwrap();
    writer.delete(b"z").unwrap();
    writer.put(b"b", b"insert").unwrap();
    assert_eq!(writer.get(b"a").unwrap().unwrap(), b"new");
    assert_eq!(old.get(b"a").unwrap().unwrap(), b"old");
    std::thread::scope(|scope| {
        scope
            .spawn(move || writer.commit().unwrap())
            .join()
            .unwrap();
    });
    db.checkpoint().unwrap();
    let now = db.begin_read().unwrap();
    assert!(now.get(b"z").unwrap().is_none());
    assert_eq!(now.get(b"b").unwrap().unwrap(), b"insert");
    let mut cursor = old.scan(Unbounded, Unbounded).unwrap();
    assert_eq!(
        cursor.next_entry().unwrap().unwrap(),
        (&b"a"[..], &b"old"[..])
    );
    assert_eq!(
        cursor.next_entry().unwrap().unwrap(),
        (&b"z"[..], &b"last"[..])
    );
    assert!(cursor.next_entry().unwrap().is_none());
}

#[test]
fn first_committer_wins_even_through_aba_but_disjoint_writes_can_skew() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut seed = db.begin_write().unwrap();
    seed.put(b"x", b"1").unwrap();
    seed.put(b"y", b"1").unwrap();
    seed.commit().unwrap();

    let mut stale = db.begin_write().unwrap();
    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    assert_eq!(a.get(b"y").unwrap().unwrap(), b"1");
    assert_eq!(b.get(b"x").unwrap().unwrap(), b"1");
    a.put(b"x", b"0").unwrap();
    b.put(b"y", b"0").unwrap();
    a.commit().unwrap();
    b.commit().unwrap();
    let mut aba = db.begin_write().unwrap();
    aba.put(b"x", b"1").unwrap();
    aba.commit().unwrap();
    stale.put(b"x", b"2").unwrap();
    assert!(matches!(stale.commit(), Err(DatabaseError::Conflict)));

    let latest = db.begin_read().unwrap();
    assert_eq!(latest.get(b"x").unwrap().unwrap(), b"1");
    assert_eq!(latest.get(b"y").unwrap().unwrap(), b"0");
    let mut identical = db.begin_write().unwrap();
    identical.put(b"x", b"1").unwrap();
    assert_eq!(identical.commit().unwrap().commit_sequence, None);
    assert_eq!(
        db.stats().unwrap().commit_sequence,
        latest.commit_sequence()
    );
}

#[test]
fn savepoint_rollback_and_ordered_overlay_keep_private_writes() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut seed = db.begin_write().unwrap();
    for key in [b"", b"a" as &[u8], b"c", b"z"] {
        seed.put(key, key).unwrap();
    }
    seed.commit().unwrap();
    let mut edit = db.begin_write().unwrap();
    edit.delete(b"a").unwrap();
    edit.put(b"b", b"new").unwrap();
    edit.put(b"c", b"changed").unwrap();
    let scope: Result<(), DatabaseError> = edit.with_savepoint(|save| {
        save.delete(b"b")?;
        save.put(b"d", b"transient")?;
        assert!(save.get(b"b")?.is_none());
        Err(DatabaseError::Conflict)
    });
    assert!(scope.is_err());
    let expected = [b"", b"b" as &[u8], b"c", b"z"];
    let range = edit.range(Unbounded, Unbounded, 10).unwrap();
    assert_eq!(
        range.iter().map(|row| row.0.as_slice()).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(range[2].1, b"changed");
    let reader = db.begin_read().unwrap();
    assert_eq!(reader.get(b"c").unwrap().unwrap(), b"c");
    edit.cancel();
    assert_eq!(db.begin_read().unwrap().get(b"a").unwrap().unwrap(), b"a");
}

#[test]
fn old_cursor_remains_structurally_valid_through_contraction_reuse_and_rotation() {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 256 * 1024,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 512, start, config).unwrap();
    fn key(index: u16) -> [u8; 192] {
        let mut key = [0xff; 192];
        key[..2].copy_from_slice(&index.to_be_bytes());
        key
    }
    let value = [23; 1500];
    for batch in 0..8 {
        let mut edit = db.begin_write().unwrap();
        for index in batch * 50..batch * 50 + 50 {
            edit.put(&key(index), &value).unwrap();
        }
        edit.commit().unwrap();
    }
    let original = db.begin_read().unwrap();
    let mut scan = original
        .scan(Unbounded, Unbounded)
        .unwrap()
        .without_sibling_admission();
    assert_eq!(scan.next_entry().unwrap().unwrap().0, key(0));
    for batch in 0..8 {
        let mut edit = db.begin_write().unwrap();
        for index in batch * 50..batch * 50 + 50 {
            edit.delete(&key(index)).unwrap();
        }
        edit.commit().unwrap();
    }
    for batch in 0..8 {
        let mut edit = db.begin_write().unwrap();
        for index in batch * 50..batch * 50 + 50 {
            edit.put(&key(400 + index), b"reuse").unwrap();
        }
        edit.commit().unwrap();
    }
    db.rotate_wal().unwrap();
    for index in 1..400 {
        assert_eq!(
            scan.next_entry().unwrap().unwrap(),
            (key(index).as_slice(), value.as_slice())
        );
    }
    assert!(scan.next_entry().unwrap().is_none());
    assert_eq!(original.get(&key(200)).unwrap().unwrap(), value);
    let now = db.begin_read().unwrap();
    assert!(now.get(&key(200)).unwrap().is_none());
    assert_eq!(now.get(&key(600)).unwrap().unwrap(), b"reuse");
    let held = db.stats().unwrap();
    assert!(held.retained_pages >= 100 && held.historical_page_reads >= 100);
    drop(now);
    drop(original);
    assert!(db.reclaim_versions(16_384).unwrap() > 0);
    assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
}

#[test]
fn bounded_history_rejects_before_wal_and_releases_after_last_old_reader() {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_history_bytes: 2 * (PAGE_CHARGE + KEY_CHARGE + 1),
        max_active_transactions: 2,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 128, start, config).unwrap();
    let reader = db.begin_read().unwrap();
    let write = |value: &[u8]| {
        let mut edit = db.begin_write()?;
        edit.put(b"k", value)?;
        edit.commit()
    };
    let second_reader = db.begin_read().unwrap();
    assert!(matches!(
        db.begin_write(),
        Err(DatabaseError::TransactionLimit)
    ));
    assert!(matches!(db.clone().shutdown(), Err(DatabaseError::InUse)));
    drop(second_reader);
    write(b"1").unwrap();
    write(b"2").unwrap();
    let before = db.stats().unwrap();
    assert_eq!(before.retained_pages, 2);
    assert!(matches!(write(b"3"), Err(DatabaseError::HistoryFull)));
    assert_eq!(db.stats().unwrap().commit_sequence, before.commit_sequence);
    assert!(reader.get(b"k").unwrap().is_none());
    drop(reader);
    assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
    assert_eq!(
        write(b"3").unwrap().commit_sequence,
        Some(before.commit_sequence + 1)
    );
    db.shutdown().unwrap();
    let reopened = Database::open(&main.path, &wal.path, 128, start, config).unwrap();
    assert_eq!(
        reopened.begin_read().unwrap().get(b"k").unwrap().unwrap(),
        b"3"
    );
}

/// History that only an already-closed reader needed is reclaimable. A commit whose
/// reservation fits once that history is gone must not get `HistoryFull`, even when far
/// more than one reclamation budget of entries is queued ahead of it.
#[test]
fn reservation_reclaims_all_eligible_history_before_rejecting() {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_history_bytes: 1200 * PAGE_CHARGE,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 8192, start, config).unwrap();
    let value = |seed: usize| vec![(seed % 251) as u8; 1000];
    let key = |index: usize| format!("k{index:05}").into_bytes();
    for batch in 0..8 {
        let mut edit = db.begin_write().unwrap();
        for index in batch * 500..(batch + 1) * 500 {
            edit.put(&key(index), &value(index)).unwrap();
        }
        edit.commit().unwrap();
    }

    // An old reader retains every before-image until history is full.
    let old = db.begin_read().unwrap();
    let mut commits = 0;
    loop {
        let mut edit = db.begin_write().unwrap();
        edit.put(&key(commits * 37 % 4000), &value(commits + 1))
            .unwrap();
        match edit.commit() {
            Ok(_) => commits += 1,
            Err(DatabaseError::HistoryFull) => break,
            Err(error) => panic!("{error}"),
        }
        assert!(commits < 10_000, "history never filled");
    }
    let retained = db.stats().unwrap().retained_pages;
    assert!(retained > 400, "retained {retained}");

    // A newer reader stays open, so the commit cannot skip retention. Everything the old
    // reader needed becomes reclaimable when it closes.
    let newer = db.begin_read().unwrap();
    drop(old);
    let mut edit = db.begin_write().unwrap();
    for step in 0..300 {
        edit.put(&key(step * 13), &value(step + 7)).unwrap();
    }
    edit.commit().unwrap();
    // The newer snapshot still sees the first loop write; a fresh one sees the big commit.
    assert_eq!(newer.get(&key(0)).unwrap().unwrap(), value(1));
    assert_eq!(
        db.begin_read().unwrap().get(&key(0)).unwrap().unwrap(),
        value(7)
    );
    drop(newer);
    db.shutdown().unwrap();
}

#[test]
fn compact_wal_recovers_torn_root_without_snapshot_history() {
    let (main, wal, start) = files();
    let mut tree = WalTree::create(&main.path, &wal.path, 64, start).unwrap();
    tree.enable_wal_deltas().unwrap();
    // This test repairs the tree from the WAL, so shutdown must not checkpoint it away.
    // `PNWD` deltas are a revision-1 record, so the writer stays on WAL v1.
    let config = TransactionConfig {
        wal_format: crate::wal_v2::WalFormat::V1,
        ..policy(CheckpointPolicy::MANUAL)
    };
    let db = Database::from_tree(tree, config).unwrap();
    let old = db.begin_read().unwrap();
    for byte in [1, 2, 3, 4] {
        let mut edit = db.begin_write().unwrap();
        edit.put(b"x", &[byte; 64]).unwrap();
        edit.commit().unwrap();
    }
    assert!(old.get(b"x").unwrap().is_none());
    let sequence = db.stats().unwrap().commit_sequence;
    drop(old);
    db.shutdown().unwrap();
    assert!(
        std::fs::read(&wal.path)
            .unwrap()
            .windows(4)
            .any(|window| window == b"PNWD")
    );
    // Simulate a torn tree page after dropping every in-memory version.
    // The compact suffix must use its persisted full WAL anchor to recover.
    let mut image = std::fs::read(&main.path).unwrap();
    image[crate::format::PAGE_SIZE + 128] ^= 0x80;
    std::fs::write(&main.path, image).unwrap();
    let reopened = Database::open(
        &main.path,
        &wal.path,
        64,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let reader = reopened.begin_read().unwrap();
    assert_eq!(reader.commit_sequence(), sequence);
    assert_eq!(reader.get(b"x").unwrap().unwrap(), [4; 64]);
    reopened.rotate_wal().unwrap();
}

/// A submitted commit's reply, without the write set it hands back.
struct Submitted(Receiver<CommitReply>);

impl Submitted {
    fn recv_timeout(
        &self,
        timeout: std::time::Duration,
    ) -> Result<Result<CommitReceipt, DatabaseError>, std::sync::mpsc::RecvTimeoutError> {
        self.0.recv_timeout(timeout).map(|(outcome, _)| outcome)
    }
}

fn submit(db: &Database, edit: WriteTransaction) -> Submitted {
    let (reply, result) = sync_channel(1);
    db.send(Command::Write(WriteRequest {
        snapshot: edit.read.pager,
        id: edit.id,
        writes: edit.writes,
        checked: edit.checked,
        ranges: edit.ranges,
        reply,
        submitted: None,
    }))
    .unwrap();
    Submitted(result)
}

fn stop_before_publication(db: &Database) -> (Receiver<()>, SyncSender<()>) {
    let (arrived, wait) = sync_channel(1);
    let (resume, release) = sync_channel(1);
    *db.shared.read.publication_hook.lock().unwrap() = Some(PublicationHook {
        before: Box::new(move || {
            arrived.send(()).unwrap();
            release.recv().unwrap();
            false
        }),
    });
    (wait, resume)
}

#[test]
fn snapshot_during_durable_group_observes_only_whole_publications() {
    use std::time::Duration;
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let (stopped, resume) = stop_before_publication(&db);
    let oldest = db.begin_read().unwrap();
    let mut first = db.begin_write().unwrap();
    first.put(b"first", b"published first").unwrap();
    let first = submit(&db, first);
    stopped.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(db.begin_read().unwrap().get(b"first").unwrap().is_none());

    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    a.put(b"a", b"first in group").unwrap();
    b.put(b"b", b"second in group").unwrap();
    let a = submit(&db, a);
    let b = submit(&db, b);
    let (stopped, next) = stop_before_publication(&db);
    resume.send(()).unwrap();
    let first = first
        .recv_timeout(Duration::from_secs(10))
        .unwrap()
        .unwrap();
    stopped.recv_timeout(Duration::from_secs(10)).unwrap();
    let before_group = db.begin_read().unwrap();
    assert_eq!(
        before_group.commit_sequence(),
        first.commit_sequence.unwrap()
    );
    assert!(before_group.get(b"a").unwrap().is_none());
    assert!(before_group.get(b"b").unwrap().is_none());
    next.send(()).unwrap();
    let a = a.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
    let b = b.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
    assert_eq!(a.commit_sequence.unwrap() + 1, b.commit_sequence.unwrap());
    let now = db.begin_read().unwrap();
    assert_eq!(now.commit_sequence(), b.commit_sequence.unwrap());
    assert_eq!(now.get(b"a").unwrap().unwrap(), b"first in group");
    assert_eq!(now.get(b"b").unwrap().unwrap(), b"second in group");
    assert!(before_group.get(b"a").unwrap().is_none());
    assert!(oldest.get(b"first").unwrap().is_none());
}

#[test]
fn durable_publication_failure_is_unknown_and_recovers_without_versions() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let old = db.begin_read().unwrap();
    assert!(old.get(b"key").unwrap().is_none());
    *db.shared.read.publication_hook.lock().unwrap() = Some(PublicationHook {
        before: Box::new(|| true),
    });
    let mut edit = db.begin_write().unwrap();
    edit.put(b"key", b"durable").unwrap();
    assert!(matches!(
        edit.commit(),
        Err(DatabaseError::OutcomeUnknown(Some(_)))
    ));
    assert!(matches!(db.begin_read(), Err(DatabaseError::Closed)));
    assert!(old.get(b"key").is_err());
    drop(old);
    db.shutdown().unwrap();
    let reopened = Database::open(&main.path, &wal.path, 256, start, config).unwrap();
    assert_eq!(
        reopened.begin_read().unwrap().get(b"key").unwrap().unwrap(),
        b"durable"
    );
}

/// A group whose publication fails after its WAL append must report every member as
/// unknown and never re-run any of them; recovery decides what is durable.
#[test]
fn post_wal_group_failure_reports_every_member_unknown_without_retry() {
    use std::time::Duration;
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let (stopped, resume) = stop_before_publication(&db);
    let mut first = db.begin_write().unwrap();
    first.put(b"first", b"1").unwrap();
    let first = submit(&db, first);
    stopped.recv_timeout(Duration::from_secs(10)).unwrap();

    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    a.put(b"a", b"in group").unwrap();
    b.put(b"b", b"in group").unwrap();
    let a = submit(&db, a);
    let b = submit(&db, b);
    *db.shared.read.publication_hook.lock().unwrap() = Some(PublicationHook {
        before: Box::new(|| true),
    });
    resume.send(()).unwrap();
    first
        .recv_timeout(Duration::from_secs(10))
        .unwrap()
        .unwrap();
    let a = a.recv_timeout(Duration::from_secs(10)).unwrap();
    let b = b.recv_timeout(Duration::from_secs(10)).unwrap();
    for outcome in [&a, &b] {
        assert!(
            matches!(
                outcome,
                Err(DatabaseError::OutcomeUnknown(_) | DatabaseError::Closed)
            ),
            "{outcome:?}"
        );
    }
    assert!(matches!(a, Err(DatabaseError::OutcomeUnknown(_))));
    assert!(matches!(db.begin_read(), Err(DatabaseError::Closed)));
    db.shutdown().unwrap();

    let reopened = Database::open(&main.path, &wal.path, 256, start, config).unwrap();
    let now = reopened.begin_read().unwrap();
    assert_eq!(now.get(b"first").unwrap().unwrap(), b"1");
    // The WAL append completed, so recovery restores the unknown member exactly once.
    assert_eq!(now.get(b"a").unwrap().unwrap(), b"in group");
}

#[test]
fn every_commit_reply_hands_the_write_set_back() {
    use std::time::Duration;
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut edit = db.begin_write().unwrap();
    edit.put(b"key", b"value").unwrap();
    let (outcome, spent) = submit(&db, edit)
        .0
        .recv_timeout(Duration::from_secs(10))
        .unwrap();
    outcome.unwrap();
    let spent = spent.expect("a committed write set comes back");
    assert_eq!(
        spent._writes.get(&b"key"[..]),
        Some(&Some(b"value".to_vec()))
    );
    // A conflicting commit is answered with its write set too.
    let mut first = db.begin_write().unwrap();
    let mut second = db.begin_write().unwrap();
    first.put(b"key", b"one").unwrap();
    second.get(b"key").unwrap();
    second.put(b"key", b"two").unwrap();
    first.commit().unwrap();
    let (outcome, spent) = submit(&db, second)
        .0
        .recv_timeout(Duration::from_secs(10))
        .unwrap();
    assert!(
        matches!(outcome, Err(DatabaseError::Conflict)),
        "{outcome:?}"
    );
    assert!(spent.is_some());
    db.shutdown().unwrap();
}

#[test]
fn oversized_reservation_pauses_only_new_snapshots_without_external_pins() {
    use std::time::Duration;
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_history_bytes: PAGE_CHARGE,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let (stopped, resume) = stop_before_publication(&db);
    let mut edit = db.begin_write().unwrap();
    edit.put(b"key", b"bounded").unwrap();
    let edit = submit(&db, edit);
    stopped.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(db.begin_read(), Err(DatabaseError::SnapshotBusy)));
    assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
    resume.send(()).unwrap();
    edit.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
    assert_eq!(
        db.begin_read().unwrap().get(b"key").unwrap().unwrap(),
        b"bounded"
    );
}

#[test]
fn randomized_snapshots_match_reference_maps_while_writer_changes_keys() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut reference = BTreeMap::<Vec<u8>, Vec<u8>>::new();
    let mut history = VecDeque::new();
    let mut seed = 513u64;
    for turn in 0..96u8 {
        let mut edit = db.begin_write().unwrap();
        for index in 0..5 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = vec![(seed >> 32) as u8 % 32, 0, 255];
            if seed >> 61 == 0 {
                edit.delete(&key).unwrap();
                reference.remove(&key);
            } else {
                let value = vec![turn, index];
                edit.put(&key, &value).unwrap();
                reference.insert(key, value);
            }
        }
        edit.commit().unwrap();
        if turn % 8 == 0 {
            if history.len() == 4 {
                history.pop_front();
            }
            history.push_back((db.begin_read().unwrap(), reference.clone()));
            std::thread::scope(|scope| {
                for (snapshot, reference) in &history {
                    scope.spawn(move || {
                        let mut cursor = snapshot.scan(Unbounded, Unbounded).unwrap();
                        for (key, value) in reference {
                            assert_eq!(
                                cursor.next_entry().unwrap().unwrap(),
                                (key.as_slice(), value.as_slice())
                            );
                        }
                        assert!(cursor.next_entry().unwrap().is_none());
                    });
                }
            });
        }
    }
}

#[test]
fn readers_and_writer_overlap_without_torn_visibility() {
    use std::sync::Barrier;
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Database>();
    send_sync::<ReadTransaction>();

    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut seed = db.begin_write().unwrap();
    for key in [b"a", b"z"] {
        seed.put(key, b"seed").unwrap();
    }
    seed.commit().unwrap();
    let ready = Barrier::new(5);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                ready.wait();
                for _ in 0..256 {
                    let view = db.begin_read().unwrap();
                    let first = view.get(b"a").unwrap();
                    std::thread::yield_now();
                    assert_eq!(first, view.get(b"z").unwrap());
                }
            });
        }
        ready.wait();
        for generation in 0..64u8 {
            let mut edit = db.begin_write().unwrap();
            for key in [b"a", b"z"] {
                edit.put(key, &[generation]).unwrap();
            }
            edit.commit().unwrap();
        }
    });
}

#[test]
fn borrowed_point_can_reenter_writer_without_invalidating_its_bytes() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut seed = db.begin_write().unwrap();
    seed.put(b"k", b"old").unwrap();
    seed.commit().unwrap();
    let old = db.begin_read().unwrap();
    old.with_value(b"k", |bytes| {
        let mut edit = db.begin_write().unwrap();
        edit.put(b"k", b"new").unwrap();
        edit.commit().unwrap();
        assert_eq!(bytes, b"old");
    })
    .unwrap()
    .unwrap();
    assert_eq!(db.begin_read().unwrap().get(b"k").unwrap().unwrap(), b"new");
}

#[test]
fn short_snapshot_registration_and_release_do_not_take_the_history_gate() {
    use std::{thread, time::Duration};

    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let history = db.shared.read.write().unwrap();
    let (done, wait) = sync_channel(1);
    let worker = {
        let db = db.clone();
        thread::spawn(move || {
            let snapshot = db.begin_read().unwrap();
            assert_eq!(snapshot.commit_sequence(), 0);
            drop(snapshot);
            done.send(()).unwrap();
        })
    };

    let finished = wait.recv_timeout(Duration::from_secs(2));
    drop(history);
    worker.join().unwrap();
    assert!(
        finished.is_ok(),
        "snapshot churn waited for the history gate"
    );
}

#[test]
fn concurrent_admission_enforces_the_exact_configured_limit() {
    use std::sync::Barrier;

    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_active_transactions: 35,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let ready = Barrier::new(49);
    let release = Barrier::new(49);
    std::thread::scope(|scope| {
        for _ in 0..48 {
            scope.spawn(|| {
                let admission = db.begin_read();
                ready.wait();
                release.wait();
                assert!(
                    admission.is_ok() || matches!(admission, Err(DatabaseError::TransactionLimit))
                );
            });
        }
        ready.wait();
        let active = db.stats();
        let excess = db.begin_read();
        release.wait();
        assert_eq!(active.unwrap().active_readers, 35);
        assert!(matches!(excess, Err(DatabaseError::TransactionLimit)));
    });
    assert_eq!(db.stats().unwrap().active_readers, 0);
}

#[test]
fn old_snapshot_in_another_shard_blocks_reclamation() {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_active_transactions: 3,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let mut initial = db.begin_write().unwrap();
    initial.put(b"key", b"old").unwrap();
    initial.commit().unwrap();

    // With a capacity of three, each shard holds at most one pin.
    let first = db.begin_read().unwrap();
    let second = db.begin_read().unwrap();
    let mut write = db.begin_write().unwrap();
    write.put(b"key", b"new").unwrap();
    write.commit().unwrap();

    drop(first);
    assert_eq!(db.reclaim_versions(64).unwrap(), 0);
    assert_eq!(second.get(b"key").unwrap().unwrap(), b"old");
    drop(second);
    assert_eq!(db.stats().unwrap().retained_pages, 0);
    assert_eq!(
        db.begin_read().unwrap().get(b"key").unwrap().unwrap(),
        b"new"
    );
}

#[test]
fn commit_profile_is_bounded_and_preserves_durable_and_noop_outcomes() {
    let (main, wal, start) = files();
    let tree = WalTree::create(&main.path, &wal.path, 256, start).unwrap();
    let (send, receive) = sync_channel(1);
    let db = Database::from_tree_profiled(tree, TransactionConfig::default(), send).unwrap();

    let mut first = db.begin_write().unwrap();
    first.put(b"key", b"first").unwrap();
    let id = first.transaction_id();
    assert!(first.commit().unwrap().commit_sequence.is_some());

    // The channel is full while a second write completes.
    let mut second = db.begin_write().unwrap();
    second.put(b"key", b"second").unwrap();
    assert!(second.commit().unwrap().commit_sequence.is_some());
    db.checkpoint().unwrap();
    let sample = receive.try_recv().unwrap();
    assert_eq!(sample.first_transaction_id, id);
    assert_eq!(sample.requests, 1);
    assert!(!sample.retried);
    let phases = sample.persistence;
    let wal_append = phases.wal_append.unwrap();
    assert!(phases.wal_sync.unwrap() <= wal_append);
    let measured = phases.staging
        + wal_append
        + phases.journal.unwrap()
        + phases.publication.unwrap()
        + sample.visibility
        + sample.pin_release;
    assert!(sample.service >= measured);
    assert!(receive.try_recv().is_err());

    let mut noop = db.begin_write().unwrap();
    noop.put(b"key", b"second").unwrap();
    assert!(noop.commit().unwrap().commit_sequence.is_none());
    db.checkpoint().unwrap();
    let phases = receive.try_recv().unwrap().persistence;
    assert!(phases.wal_append.is_none());
    assert!(phases.wal_sync.is_none());
    assert!(phases.journal.is_none());
    assert!(phases.publication.is_none());
}

#[test]
fn coalescing_stops_at_the_first_maintenance_barrier() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let request = || {
        let edit = db.begin_write().unwrap();
        WriteRequest {
            snapshot: edit.read.pager,
            id: edit.id,
            writes: edit.writes,
            checked: edit.checked,
            ranges: edit.ranges,
            reply: sync_channel(1).0,
            submitted: None,
        }
    };
    for window in [Duration::ZERO, Duration::from_micros(200)] {
        let (send, pending) = sync_channel(4);
        let mut group = vec![request()];
        let second = request();
        let second_id = second.id;
        send.send(Command::Write(second)).unwrap();
        send.send(Command::Checkpoint(sync_channel(1).0)).unwrap();
        let later = request();
        let later_id = later.id;
        send.send(Command::Write(later)).unwrap();

        let barrier = drain_group(&pending, &db.shared.read, &mut group, window);
        assert!(matches!(barrier, Some(Command::Checkpoint(_))));
        assert_eq!(group.len(), 2);
        assert_eq!(group[1].id, second_id);
        assert!(matches!(pending.try_recv(), Ok(Command::Write(r)) if r.id == later_id));
    }
}

#[test]
fn coalescing_rejects_windows_above_the_configured_ceiling() {
    let (main, wal, start) = files();
    let tree = WalTree::create(&main.path, &wal.path, 256, start).unwrap();
    let result = Database::from_tree_coalesced(
        tree,
        TransactionConfig::default(),
        Duration::from_micros(251),
        None,
    );
    assert!(matches!(result, Err(DatabaseError::InvalidCommitWindow)));
    let db = Database::open(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    assert_eq!(db.begin_read().unwrap().commit_sequence(), 0);
}

#[test]
fn dependency_checks_preserve_group_order_without_claiming_the_dependency_key() {
    let (tree, wal, start) = files();
    let db = Database::create(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut ddl = db.begin_write().unwrap();
    ddl.put(b"table", b"changed").unwrap();
    let dml = |key: &[u8]| {
        let mut tx = db.begin_write().unwrap();
        tx.apply(
            Writes::from([(key.to_vec(), Some(b"row".to_vec()))]),
            Some(b"table".to_vec()),
        )
        .unwrap();
        tx
    };
    let request = |tx: WriteTransaction| WriteRequest {
        snapshot: tx.read.pager,
        id: tx.id,
        writes: tx.writes,
        checked: tx.checked,
        ranges: tx.ranges,
        reply: sync_channel(1).0,
        submitted: None,
    };
    let ddl = request(ddl);
    let a = request(dml(b"row-a"));
    let b = request(dml(b"row-b"));
    assert_eq!(
        select_requests(&db.shared.read, &[ddl, a, b]).unwrap(),
        vec![0]
    );

    let mut ddl = db.begin_write().unwrap();
    ddl.put(b"table", b"changed").unwrap();
    let a = request(dml(b"row-a"));
    let b = request(dml(b"row-b"));
    assert_eq!(
        select_requests(&db.shared.read, &[a, b, request(ddl)]).unwrap(),
        vec![0, 1, 2]
    );

    let mut tx = db.begin_write().unwrap();
    tx.with_savepoint(|savepoint| {
        savepoint.transaction_mut().apply(
            Writes::from([(b"row".to_vec(), None)]),
            Some(b"table".to_vec()),
        )?;
        Err::<(), _>(DatabaseError::Conflict)
    })
    .unwrap_err();
    assert!(tx.checked.is_empty());
    assert_eq!(tx.bytes, 0);
}

#[test]
fn range_checks_detect_later_commits_inside_the_range_only() {
    let (tree, wal, start) = files();
    let db = Database::create(
        &tree.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let checker = |db: &Database| {
        let mut tx = db.begin_write().unwrap();
        tx.check_range(b"m".to_vec(), b"n".to_vec()).unwrap();
        tx.put(b"z-out", b"1").unwrap();
        tx
    };
    // A commit outside the range does not conflict, at either bound.
    let tx = checker(&db);
    let mut other = db.begin_write().unwrap();
    other.put(b"n", b"edge").unwrap();
    other.put(b"l", b"below").unwrap();
    other.commit().unwrap();
    tx.commit().unwrap();

    // A later commit of a new key inside the range conflicts.
    let tx = checker(&db);
    let mut other = db.begin_write().unwrap();
    other.put(b"m", b"inclusive lower").unwrap();
    other.commit().unwrap();
    assert!(matches!(tx.commit(), Err(DatabaseError::Conflict)));

    // So does a later deletion inside the range.
    let tx = checker(&db);
    let mut other = db.begin_write().unwrap();
    other.delete(b"m").unwrap();
    other.commit().unwrap();
    assert!(matches!(tx.commit(), Err(DatabaseError::Conflict)));

    // Commits that precede the snapshot are visible, not conflicts.
    let mut other = db.begin_write().unwrap();
    other.put(b"m-early", b"x").unwrap();
    other.commit().unwrap();
    checker(&db).commit().unwrap();

    // An earlier request in the same group conflicts with a later range check.
    let writer = {
        let mut tx = db.begin_write().unwrap();
        tx.put(b"m-group", b"x").unwrap();
        tx
    };
    let ranged = checker(&db);
    let request = |tx: WriteTransaction| WriteRequest {
        snapshot: tx.read.pager,
        id: tx.id,
        writes: tx.writes,
        checked: tx.checked,
        ranges: tx.ranges,
        reply: sync_channel(1).0,
        submitted: None,
    };
    assert_eq!(
        select_requests(&db.shared.read, &[request(writer), request(ranged)]).unwrap(),
        vec![0]
    );

    // Savepoint rollback discards the range and its charge.
    let mut tx = db.begin_write().unwrap();
    tx.with_savepoint(|savepoint| {
        savepoint
            .transaction_mut()
            .check_range(b"a".to_vec(), b"b".to_vec())?;
        Err::<(), _>(DatabaseError::Conflict)
    })
    .unwrap_err();
    assert!(tx.ranges.is_empty());
    assert_eq!(tx.bytes, 0);
    // Empty ranges and duplicates are not registered or charged twice.
    tx.check_range(b"b".to_vec(), b"a".to_vec()).unwrap();
    tx.check_range(b"a".to_vec(), b"b".to_vec()).unwrap();
    tx.check_range(b"a".to_vec(), b"b".to_vec()).unwrap();
    assert_eq!((tx.ranges.len(), tx.bytes), (1, 2));
    drop(tx);
    db.shutdown().unwrap();
}

#[test]
fn check_keys_already_in_the_overlay_are_counted_once() {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_write_keys: 2,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 128, start, config).unwrap();

    // "table" is both a written key and the commit-time check: two distinct keys.
    let mut tx = db.begin_write().unwrap();
    tx.put(b"table", b"ddl").unwrap();
    tx.apply(
        Writes::from([(b"row".to_vec(), Some(b"r".to_vec()))]),
        Some(b"table".to_vec()),
    )
    .unwrap();
    tx.put(b"table", b"ddl2").unwrap();
    tx.put(b"row", b"r2").unwrap();
    assert!(matches!(
        tx.put(b"extra", b"x"),
        Err(DatabaseError::WriteLimit)
    ));

    // A check-only key holds a slot, and writing it later does not take another.
    let mut tx = db.begin_write().unwrap();
    tx.apply(
        Writes::from([(b"a".to_vec(), Some(b"1".to_vec()))]),
        Some(b"b".to_vec()),
    )
    .unwrap();
    tx.put(b"b", b"2").unwrap();
    assert!(matches!(tx.put(b"c", b"3"), Err(DatabaseError::WriteLimit)));
    assert!(matches!(
        tx.apply(Writes::from([(b"c".to_vec(), Some(b"3".to_vec()))]), None),
        Err(DatabaseError::WriteLimit)
    ));
}

#[test]
fn check_keys_already_in_the_overlay_are_charged_bytes_once() {
    let (main, wal, start) = files();
    // "table"=ddl (8) + "row"=r (4) is exactly the limit; a second charge for "table" would exceed it.
    let config = TransactionConfig {
        max_write_bytes: 12,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 128, start, config).unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.put(b"table", b"ddl").unwrap();
    tx.apply(
        Writes::from([(b"row".to_vec(), Some(b"r".to_vec()))]),
        Some(b"table".to_vec()),
    )
    .unwrap();
    assert!(matches!(tx.put(b"x", b""), Err(DatabaseError::WriteLimit)));
}

/// Creates a relational database, closes it, and reopens the files through the raw API.
fn raw_handle_on_relational(main: &TempFile, wal: &TempFile, start: WalStart) -> Database {
    let config = TransactionConfig::default();
    RelationalDatabase::create(&main.path, &wal.path, 256, start, config)
        .unwrap()
        .shutdown()
        .unwrap();
    Database::open(&main.path, &wal.path, 256, start, config).unwrap()
}

#[test]
fn reserved_keys_are_rejected_on_every_raw_write_method() {
    let (main, wal, start) = files();
    let db = raw_handle_on_relational(&main, &wal, start);
    // Catalog tags 0..=4 and the row tag 0x20; each key has a non-empty tail.
    for tag in [0_u8, 1, 2, 3, 4, 0x20] {
        let key = [tag, 7, 7, 7];
        let mut tx = db.begin_write().unwrap();
        assert!(matches!(
            tx.put(&key, b"raw"),
            Err(DatabaseError::ReservedKey)
        ));
        assert!(matches!(tx.delete(&key), Err(DatabaseError::ReservedKey)));
        {
            let mut save = tx.savepoint();
            assert!(matches!(
                save.put(&key, b"raw"),
                Err(DatabaseError::ReservedKey)
            ));
            assert!(matches!(save.delete(&key), Err(DatabaseError::ReservedKey)));
        }
        let scoped: Result<(), DatabaseError> = tx.with_savepoint(|save| save.put(&key, b"raw"));
        assert!(matches!(scoped, Err(DatabaseError::ReservedKey)));
        // A refused write is not staged, so the overlay still shows nothing.
        assert!(tx.get(&key).unwrap().is_none(), "tag {tag} was staged");
        tx.rollback();
    }
    db.shutdown().unwrap();
}

#[test]
fn reserved_guard_covers_exactly_the_catalog_and_row_tags() {
    let (main, wal, start) = files();
    let db = raw_handle_on_relational(&main, &wal, start);
    let mut tx = db.begin_write().unwrap();
    // Boundary keys just outside the reserved tags, and the empty key, stay writable.
    let keys: [&[u8]; 6] = [&[], &[7], &[0x1f], &[0x1f, 0], &[0x22], &[0xff]];
    for key in keys {
        tx.put(key, b"ok").unwrap();
    }
    tx.delete(&[0x22]).unwrap();
    for edge in [&[0x04][..], &[0x05], &[0x06], &[0x20], &[0x21, 0]] {
        assert!(matches!(
            tx.put(edge, b"edge"),
            Err(DatabaseError::ReservedKey)
        ));
    }
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn raw_guard_refuses_only_the_metadata_key_on_non_relational_databases() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    // Big-endian integer keys (for example `0u32.to_be_bytes()`) start with 0x00
    // and are ordinary data outside a relational database.
    let mut tx = db.begin_write().unwrap();
    let keys: [&[u8]; 5] = [&[0, 0, 0, 0], &[1], &[4, 9], &[0x20], &[0x21]];
    for key in keys {
        tx.put(key, b"data").unwrap();
    }
    assert!(matches!(
        tx.put(&[0], b"meta"),
        Err(DatabaseError::ReservedKey)
    ));
    assert!(matches!(tx.delete(&[0]), Err(DatabaseError::ReservedKey)));
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn relational_ddl_and_dml_work_through_the_guarded_storage() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let definition = || {
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("name", DataType::Text),
            ],
            vec![0],
        )
        .unwrap()
    };
    let db = RelationalDatabase::create(&main.path, &wal.path, 256, start, config).unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "items", definition()).unwrap();
    {
        let mut items = tx.open_table("public", "items").unwrap();
        items
            .insert(&[ValueRef::Int64(1), ValueRef::Text("one")])
            .unwrap();
        items
            .insert(&[ValueRef::Int64(2), ValueRef::Text("two")])
            .unwrap();
        items
            .update(
                &[ValueRef::Int64(2)],
                &[ValueRef::Int64(2), ValueRef::Text("TWO")],
            )
            .unwrap();
        assert!(items.delete(&[ValueRef::Int64(1)]).unwrap());
    }
    tx.add_column(
        "public",
        "items",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.rename_table("public", "items", "renamed").unwrap();
    tx.commit().unwrap();

    let mut tx = db.begin_write().unwrap();
    let dropped = tx.drop_table("public", "renamed").unwrap();
    assert_eq!(tx.dropped_tables(None, 8).unwrap(), vec![dropped]);
    tx.commit().unwrap();
    // The retired table keeps one row; purging removes it, then the marker.
    let mut tx = db.begin_write().unwrap();
    assert_eq!(tx.purge_dropped(dropped, 1).unwrap(), 1);
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    assert_eq!(tx.purge_dropped(dropped, 8).unwrap(), 0);
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn raw_writes_cannot_forge_a_row_key() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = RelationalDatabase::create(&main.path, &wal.path, 256, start, config).unwrap();
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
        ],
        vec![0],
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "items", definition).unwrap();
    tx.open_table("public", "items")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Text("kept")])
        .unwrap();
    tx.commit().unwrap();
    let row_key = {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "items").unwrap();
        table
            .prepare_key(&[ValueRef::Int64(1)])
            .unwrap()
            .as_bytes()
            .to_vec()
    };
    db.shutdown().unwrap();

    let raw = Database::open(&main.path, &wal.path, 256, start, config).unwrap();
    // Row keys are written with the reserved tag, so the guard must see them as reserved.
    assert!(row_key[0] == 0x20, "row key tag drifted from the guard");
    let mut tx = raw.begin_write().unwrap();
    assert!(matches!(
        tx.put(&row_key, &[3, 1, 0]),
        Err(DatabaseError::ReservedKey)
    ));
    assert!(matches!(
        tx.delete(&row_key),
        Err(DatabaseError::ReservedKey)
    ));
    tx.commit().unwrap();
    raw.shutdown().unwrap();

    let db = RelationalDatabase::open(&main.path, &wal.path, 256, start, config).unwrap();
    let read = db.begin_read().unwrap();
    assert_eq!(
        read.open_table("public", "items")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .unwrap()[1],
        Value::Text("kept".into())
    );
    drop(read);
    db.shutdown().unwrap();
}

/// The whole private overlay, for comparing against the pre-undo-log copy semantics.
type OverlayState = (WriteSet, BTreeSet<Vec<u8>>, Vec<CheckedRange>, usize);

fn overlay_state(tx: &WriteTransaction) -> OverlayState {
    (
        tx.writes.clone(),
        tx.checked.clone(),
        tx.ranges.clone(),
        tx.bytes,
    )
}

/// Random overlay edits inside randomly nested savepoints. After every rollback the overlay must
/// equal a copy taken when the savepoint opened (what savepoints did before the undo log), and
/// after every release it must keep the inner changes.
fn savepoint_walk(tx: &mut WriteTransaction, seed: &mut u64, depth: usize) {
    fn next(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *seed >> 33
    }
    for _ in 0..24 {
        let roll = next(seed);
        let key = vec![b'k', (next(seed) % 24) as u8];
        match roll % 10 {
            0..=3 => tx.put(&key, &[(roll % 251) as u8; 3]).unwrap(),
            4 => tx.delete(&key).unwrap(),
            5 => {
                let mut batch = Writes::new();
                batch.insert(vec![b'k', (next(seed) % 24) as u8], Some(vec![1]));
                batch.insert(vec![b'k', (next(seed) % 24) as u8], None);
                let check = vec![b'c', (next(seed) % 8) as u8];
                tx.apply(batch, Some(check)).unwrap();
            }
            6 => {
                let lower = vec![b'r', (next(seed) % 8) as u8];
                let mut upper = lower.clone();
                upper.push(0xff);
                tx.check_range(lower, upper).unwrap();
            }
            // Check keys that may also be written, so the overlap accounting is exercised.
            7 => tx.check_key(vec![b'k', (next(seed) % 24) as u8]).unwrap(),
            _ if depth < 4 => {
                let before = overlay_state(tx);
                let mut save = tx.savepoint();
                savepoint_walk(save.transaction_mut(), seed, depth + 1);
                let inside = overlay_state(save.transaction_mut());
                if next(seed).is_multiple_of(2) {
                    save.release();
                    assert!(overlay_state(tx) == inside, "release keeps the changes");
                } else {
                    drop(save);
                    assert!(overlay_state(tx) == before, "rollback restores the overlay");
                }
                assert_eq!(tx.key_count(), tx.recount(), "after savepoint close");
                return;
            }
            _ => {}
        }
        assert_eq!(
            tx.key_count(),
            tx.recount(),
            "maintained distinct-key count"
        );
    }
}

#[test]
fn nested_savepoints_restore_exactly_what_an_overlay_copy_would() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    for round in 0..200u64 {
        let mut seed = round * 7 + 1;
        let mut tx = db.begin_write().unwrap();
        tx.put(b"k\x01", b"base").unwrap();
        let before = overlay_state(&tx);
        let mut save = tx.savepoint();
        savepoint_walk(save.transaction_mut(), &mut seed, 1);
        drop(save);
        assert!(overlay_state(&tx) == before, "round {round}");
        assert_eq!(tx.savepoints, 0);
        assert!(tx.undo.is_empty());
        // Released savepoints leave no log behind once the outermost one closes.
        tx.with_savepoint(|save| save.put(b"k\x02", b"kept"))
            .unwrap();
        assert!(tx.undo.is_empty());
        assert_eq!(tx.get(b"k\x02").unwrap().unwrap(), b"kept");
        tx.cancel();
    }
}

/// One step for `single_row_apply_matches_apply`: what to do, a key, a value and a check key.
type RowStep = (u64, Vec<u8>, Vec<u8>, Vec<u8>);

/// How `run_row_steps` stages a row.
#[derive(Clone, Copy)]
enum RowPath {
    /// `apply_row`, or `apply_entries` when the row has an index entry.
    Direct,
    /// `apply`, the reference.
    Map,
}

/// Runs `steps`, rows through the given path, and reports which were refused. With `indexed`,
/// each row brings a second entry, whose key other rows also use.
fn run_row_steps(
    tx: &mut WriteTransaction,
    steps: &[RowStep],
    path: RowPath,
    indexed: bool,
) -> Vec<bool> {
    steps
        .iter()
        .map(|(roll, key, value, check)| {
            let result = match roll {
                0 => tx.set(key, None),
                1 => tx.check_key(key.clone()),
                _ => {
                    let mut entries = vec![(key.clone(), value.clone())];
                    if indexed {
                        entries.insert(0, ([key.as_slice(), b"k"].concat(), Vec::new()));
                    }
                    match path {
                        RowPath::Direct if indexed => tx.apply_entries(entries, check),
                        RowPath::Direct => tx.apply_row(key.clone(), value.clone(), check),
                        RowPath::Map => tx.apply(
                            entries.into_iter().map(|(k, v)| (k, Some(v))).collect(),
                            Some(check.clone()),
                        ),
                    }
                }
            };
            assert!(matches!(result, Ok(()) | Err(DatabaseError::WriteLimit)));
            result.is_err()
        })
        .collect()
}

/// `apply_row` must leave exactly what `apply` leaves for the same row, limits, overlapping
/// check keys, deletes and savepoint rollback included.
#[test]
fn single_row_apply_matches_apply() {
    // Each limit is the binding one in turn.
    compare_row_applies(12, 4096, false);
    compare_row_applies(1000, 400, false);
}

/// The same for `apply_entries`, a row with its index entries.
#[test]
fn indexed_row_apply_matches_apply() {
    compare_row_applies(12, 4096, true);
    compare_row_applies(1000, 400, true);
}

fn compare_row_applies(max_write_keys: usize, max_write_bytes: usize, indexed: bool) {
    let (main, wal, start) = files();
    let config = TransactionConfig {
        max_write_keys,
        max_write_bytes,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
    let (mut refused, mut undone) = (0, 0);
    for round in 0..300u64 {
        let mut seed = round * 11 + 3;
        let mut next = |limit: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % limit
        };
        let mut single = db.begin_write().unwrap();
        let mut batch = db.begin_write().unwrap();
        for _ in 0..16 {
            let steps: Vec<RowStep> = (0..next(5))
                .map(|_| {
                    (
                        next(8),
                        // A long key that is only checked is charged without a value.
                        vec![b'k'; 1 + next(26) as usize],
                        vec![next(250) as u8; next(20) as usize],
                        // Check keys sometimes collide with row keys.
                        vec![if next(2) == 0 { b'k' } else { b'c' }; 1 + next(3) as usize],
                    )
                })
                .collect();
            let before = overlay_state(&single);
            let mode = next(3);
            let mut outcomes = Vec::new();
            for (tx, path) in [(&mut single, RowPath::Direct), (&mut batch, RowPath::Map)] {
                if mode == 0 {
                    outcomes.push(run_row_steps(tx, &steps, path, indexed));
                    continue;
                }
                let mut save = tx.savepoint();
                outcomes.push(run_row_steps(save.transaction_mut(), &steps, path, indexed));
                if mode == 1 {
                    save.release();
                }
            }
            assert_eq!(outcomes[0], outcomes[1], "round {round}");
            refused += outcomes[0].iter().filter(|refused| **refused).count();
            assert!(
                overlay_state(&single) == overlay_state(&batch),
                "round {round}"
            );
            if mode == 2 {
                assert!(overlay_state(&single) == before, "round {round}");
                undone += usize::from(!steps.is_empty());
            }
            assert_eq!(single.key_count(), single.recount());
            assert_eq!(batch.key_count(), batch.recount());
            assert!(single.undo.is_empty() && single.undo_keys.is_empty());
        }
    }
    assert!(refused > 100 && undone > 100, "{refused} {undone}");
}

#[test]
fn savepoint_cost_does_not_grow_with_the_overlay() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    for i in 0..3000u32 {
        tx.put(&i.to_be_bytes(), b"value").unwrap();
    }
    // Opening and rolling back a savepoint touches only its own changes.
    let save = tx.savepoint();
    assert!(save.transaction.undo.is_empty());
    drop(save);
    let mut save = tx.savepoint();
    save.put(&7u32.to_be_bytes(), b"other").unwrap();
    assert_eq!(save.transaction.undo.len(), 1);
    drop(save);
    assert_eq!(tx.get(&7u32.to_be_bytes()).unwrap().unwrap(), b"value");
    assert_eq!(tx.writes.len(), 3000);
}

/// A database whose buffer pool is small enough that snapshot reads miss, with 400 keys of
/// 1500-byte values spread over many leaves.
fn missing_reads_database(main: &TempFile, wal: &TempFile, start: WalStart) -> Database {
    let config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 256 * 1024,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 1024, start, config).unwrap();
    // These tests need reads that miss: commits must not hand their nodes to the read cache.
    db.shared
        .read
        .share_published
        .store(false, Ordering::Relaxed);
    for batch in 0..8u16 {
        let mut edit = db.begin_write().unwrap();
        for index in batch * 50..batch * 50 + 50 {
            edit.put(&miss_key(index), &[1; 1500]).unwrap();
        }
        edit.commit().unwrap();
    }
    db
}

fn miss_key(index: u16) -> [u8; 64] {
    let mut key = [0xee; 64];
    key[..2].copy_from_slice(&index.to_be_bytes());
    key
}

/// Installs a hook that runs `commits` times, once after each of the next unlocked reads.
fn commit_during_reads(
    db: &Database,
    commits: usize,
    mut commit: impl FnMut(&Database) + Send + 'static,
) {
    let handle = db.clone();
    let mut left = commits;
    *db.shared.read.load_hook.lock().unwrap() = Some(Box::new(move || {
        if left > 0 {
            left -= 1;
            commit(&handle);
        }
    }));
}

#[test]
fn unlocked_load_discards_an_image_published_during_the_read() {
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let reader = db.begin_read().unwrap();
    commit_during_reads(&db, 1, |db| {
        let mut edit = db.begin_write().unwrap();
        for index in 0..400 {
            edit.put(&miss_key(index), &[2; 1500]).unwrap();
        }
        edit.commit().unwrap();
    });
    let before = db.stats().unwrap();
    assert_eq!(reader.get(&miss_key(217)).unwrap().unwrap(), [1; 1500]);
    let after = db.stats().unwrap();
    assert!(after.page_load_retries > before.page_load_retries);
    // Every key the old snapshot reads is from its own commit, including pages it loads
    // after the publication; a new snapshot sees only the newer commit.
    for index in 0..400 {
        assert_eq!(reader.get(&miss_key(index)).unwrap().unwrap(), [1; 1500]);
    }
    let now = db.begin_read().unwrap();
    for index in 0..400 {
        assert_eq!(now.get(&miss_key(index)).unwrap().unwrap(), [2; 1500]);
    }
}

#[test]
fn unlocked_load_survives_freed_and_reused_slots_during_the_read() {
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let reader = db.begin_read().unwrap();
    commit_during_reads(&db, 1, |db| {
        // Free every leaf, then reuse the slots for different keys.
        let mut edit = db.begin_write().unwrap();
        for index in 0..400 {
            edit.delete(&miss_key(index)).unwrap();
        }
        edit.commit().unwrap();
        let mut edit = db.begin_write().unwrap();
        for index in 1000..1300 {
            edit.put(&miss_key(index), &[3; 1500]).unwrap();
        }
        edit.commit().unwrap();
    });
    for index in (0..400).rev() {
        assert_eq!(reader.get(&miss_key(index)).unwrap().unwrap(), [1; 1500]);
    }
    assert!(reader.get(&miss_key(1100)).unwrap().is_none());
    let now = db.begin_read().unwrap();
    assert!(now.get(&miss_key(5)).unwrap().is_none());
    assert_eq!(now.get(&miss_key(1100)).unwrap().unwrap(), [3; 1500]);
    assert!(db.stats().unwrap().page_load_retries > 0);
}

#[test]
fn unlocked_load_falls_back_to_a_locked_read_under_continuous_publication() {
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let reader = db.begin_read().unwrap();
    let mut generation = 10u8;
    commit_during_reads(&db, UNLOCKED_ATTEMPTS, move |db| {
        generation += 1;
        let mut edit = db.begin_write().unwrap();
        for index in 0..400 {
            edit.put(&miss_key(index), &[generation; 1500]).unwrap();
        }
        edit.commit().unwrap();
    });
    assert_eq!(reader.get(&miss_key(333)).unwrap().unwrap(), [1; 1500]);
    let stats = db.stats().unwrap();
    assert!(stats.page_load_retries >= UNLOCKED_ATTEMPTS as u64);
    assert!(stats.locked_page_loads >= 1 || stats.historical_page_reads >= 1);
}

#[test]
fn concurrent_missing_readers_see_whole_commits_while_the_writer_publishes() {
    use std::sync::Barrier;
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let ready = Barrier::new(9);
    std::thread::scope(|scope| {
        for reader in 0..8u16 {
            let (db, ready) = (&db, &ready);
            scope.spawn(move || {
                ready.wait();
                for round in 0..24u16 {
                    let view = db.begin_read().unwrap();
                    // Each reader walks the keys in its own order so misses interleave.
                    let first = (reader * 53 + round * 17) % 400;
                    let expected = view.get(&miss_key(first)).unwrap().unwrap()[0];
                    for step in 0..400u16 {
                        let index = (first + step * 7) % 400;
                        let value = view.get(&miss_key(index)).unwrap().unwrap();
                        assert!(value.iter().all(|&byte| byte == expected));
                    }
                }
            });
        }
        ready.wait();
        for generation in 2..40u8 {
            let mut edit = db.begin_write().unwrap();
            for index in 0..400 {
                edit.put(&miss_key(index), &[generation; 1500]).unwrap();
            }
            edit.commit().unwrap();
        }
    });
    let stats = db.stats().unwrap();
    assert!(stats.unlocked_page_loads > 0);
}

fn policy(policy: CheckpointPolicy) -> TransactionConfig {
    TransactionConfig {
        checkpoint: policy,
        ..TransactionConfig::default()
    }
}

fn put(db: &Database, key: &[u8], value: &[u8]) {
    let mut edit = db.begin_write().unwrap();
    edit.put(key, value).unwrap();
    edit.commit().unwrap();
}

/// Stops the worker and releases the files without the shutdown checkpoint, like a process
/// that ends after its last acknowledged commit.
fn crash(db: Database) {
    let mut shared = Arc::try_unwrap(db.shared).ok().expect("sole handle");
    shared.close_commands();
    if let Some(worker) = shared.worker.take() {
        worker.join().unwrap();
    }
}

/// Waits for the worker's checkpoint counters, which it updates after replying to a commit.
fn settled(db: &Database, done: impl Fn(&CheckpointStats) -> bool) -> CheckpointStats {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let stats = db.stats().unwrap().checkpoint;
        if done(&stats) || std::time::Instant::now() > deadline {
            return stats;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn replayed_batches(main: &TempFile, wal: &TempFile, start: WalStart) -> u64 {
    let tree = WalTree::open(&main.path, &wal.path, 4096, start).unwrap();
    tree.open_timings().unwrap().replayed_batches
}

#[test]
fn zero_checkpoint_thresholds_are_rejected() {
    for bad in [
        CheckpointPolicy {
            wal_bytes: Some(0),
            ..CheckpointPolicy::MANUAL
        },
        CheckpointPolicy {
            commits: Some(0),
            ..CheckpointPolicy::MANUAL
        },
    ] {
        let (main, wal, start) = files();
        assert!(matches!(
            Database::create(&main.path, &wal.path, 64, start, policy(bad)),
            Err(DatabaseError::InvalidCheckpointPolicy)
        ));
    }
}

#[test]
fn commit_threshold_rotates_and_keeps_every_commit() {
    let (main, wal, start) = files();
    let config = policy(CheckpointPolicy {
        commits: Some(5),
        ..CheckpointPolicy::MANUAL
    });
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    for i in 0..12u32 {
        put(&db, &i.to_be_bytes(), &[i as u8; 32]);
    }
    let stats = settled(&db, |stats| {
        stats.automatic == 2 && stats.commits_since == 2
    });
    assert_eq!(stats.automatic, 2);
    assert_eq!(stats.failures, 0);
    assert_eq!(stats.commits_since, 2);
    // No shutdown checkpoint: the last two commits exist only in the rotated WAL.
    crash(db);
    assert_eq!(replayed_batches(&main, &wal, start), 2);
    let reopened = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
    let reader = reopened.begin_read().unwrap();
    for i in 0..12u32 {
        assert_eq!(
            reader.get(&i.to_be_bytes()).unwrap().unwrap(),
            [i as u8; 32]
        );
    }
}

#[test]
fn byte_threshold_bounds_wal_growth_under_sustained_writes() {
    let (main, wal, start) = files();
    let limit = 256 * 1024;
    let config = policy(CheckpointPolicy {
        wal_bytes: Some(limit),
        ..CheckpointPolicy::MANUAL
    });
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    let mut largest = 0;
    for i in 0..600u32 {
        put(&db, &(i % 97).to_be_bytes(), &[i as u8; 900]);
        largest = largest.max(db.stats().unwrap().checkpoint.wal_bytes);
    }
    let stats = db.stats().unwrap().checkpoint;
    assert!(stats.automatic >= 2, "{stats:?}");
    // One commit group past the threshold is the most the active generation can hold.
    assert!(
        largest < limit + 64 * 1024,
        "largest WAL {largest} for limit {limit}"
    );
    let on_disk = std::fs::metadata(&wal.path).unwrap().len()
        + std::fs::metadata(wal.path.with_file_name("pages.pin.alternate"))
            .unwrap()
            .len();
    assert!(on_disk < 2 * (limit + 64 * 1024), "{on_disk}");
    db.shutdown().unwrap();
}

#[test]
fn shutdown_checkpoint_leaves_nothing_to_replay() {
    for (on_shutdown, expected) in [(true, 0), (false, 7)] {
        let (main, wal, start) = files();
        let config = policy(CheckpointPolicy {
            on_shutdown,
            ..CheckpointPolicy::MANUAL
        });
        let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
        for i in 0..7u8 {
            put(&db, &[b'k', i], &[i; 16]);
        }
        db.shutdown().unwrap();
        assert_eq!(replayed_batches(&main, &wal, start), expected);
        // Repeated open/write/close cycles never accumulate replay work.
        for cycle in 0..3u8 {
            let db = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
            put(&db, &[b'k', 100 + cycle], b"cycle");
            assert_eq!(
                db.begin_read().unwrap().get(&[b'k', 3]).unwrap().unwrap(),
                [3; 16]
            );
            db.shutdown().unwrap();
        }
        let replayed = replayed_batches(&main, &wal, start);
        assert_eq!(replayed, if on_shutdown { 0 } else { 10 });
    }
}

#[test]
fn automatic_rotation_keeps_long_lived_snapshots_consistent() {
    let (main, wal, start) = files();
    let config = policy(CheckpointPolicy {
        commits: Some(3),
        ..CheckpointPolicy::MANUAL
    });
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    for i in 0..40u8 {
        put(&db, &[b'k', i], b"v0");
    }
    let old = db.begin_read().unwrap();
    std::thread::scope(|scope| {
        for writer in 0..4u8 {
            let db = &db;
            scope.spawn(move || {
                for round in 0..25u8 {
                    let mut edit = db.begin_write().unwrap();
                    edit.put(&[b'k', writer * 10 + round % 10], &[round; 64])
                        .unwrap();
                    let _ = edit.commit();
                }
            });
        }
        // Readers keep scanning the old snapshot while the worker rotates.
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..20 {
                    let mut cursor = old.scan(Unbounded, Unbounded).unwrap();
                    let mut seen = 0;
                    while let Some((_, value)) = cursor.next_entry().unwrap() {
                        assert_eq!(value, b"v0");
                        seen += 1;
                    }
                    assert_eq!(seen, 40);
                }
            });
        }
    });
    let stats = db.stats().unwrap().checkpoint;
    assert!(stats.automatic > 5, "{stats:?}");
    drop(old);
    let latest: Vec<_> = {
        let reader = db.begin_read().unwrap();
        (0..40u8).map(|k| reader.get(&[b'k', k]).unwrap()).collect()
    };
    crash(db);
    let reopened = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
    let reader = reopened.begin_read().unwrap();
    for (k, value) in latest.iter().enumerate() {
        assert_eq!(&reader.get(&[b'k', k as u8]).unwrap(), value);
    }
}

#[test]
fn failed_automatic_checkpoint_closes_without_losing_acknowledged_commits() {
    let (main, wal, start) = files();
    let config = policy(CheckpointPolicy {
        commits: Some(4),
        ..CheckpointPolicy::MANUAL
    });
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    for i in 0..3u8 {
        put(&db, &[b'k', i], b"before");
    }
    db.shared
        .read
        .fail_checkpoint
        .store(true, Ordering::Release);
    // The fourth commit is acknowledged; the checkpoint it triggers then fails.
    put(&db, &[b'k', 3], b"trigger");
    let stats = settled(&db, |stats| stats.failures == 1);
    assert_eq!((stats.automatic, stats.failures), (0, 1));
    assert!(matches!(db.begin_write(), Err(DatabaseError::Closed)));
    // Shutdown skips the final checkpoint of a closed database and still joins.
    db.shutdown().unwrap();
    let reopened = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
    let reader = reopened.begin_read().unwrap();
    for i in 0..3u8 {
        assert_eq!(reader.get(&[b'k', i]).unwrap().unwrap(), b"before");
    }
    assert_eq!(reader.get(&[b'k', 3]).unwrap().unwrap(), b"trigger");
}

#[test]
fn failed_shutdown_checkpoint_is_reported_and_recovers() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    put(&db, b"k", b"durable");
    db.shared
        .read
        .fail_checkpoint
        .store(true, Ordering::Release);
    assert!(matches!(db.shutdown(), Err(DatabaseError::Storage(_))));
    assert_eq!(replayed_batches(&main, &wal, start), 1);
    let reopened = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
    assert_eq!(
        reopened.begin_read().unwrap().get(b"k").unwrap().unwrap(),
        b"durable"
    );
}

/// Reopens the raw tree (running recovery) and checks every expected key and the tree's
/// structure. Returns the replayed batch count, so callers can compare repeated recoveries.
fn recovered(main: &TempFile, wal: &TempFile, start: WalStart, expected: &[(Vec<u8>, Vec<u8>)]) {
    let tree = WalTree::open(&main.path, &wal.path, 4096, start).unwrap();
    tree.validate().unwrap();
    for (key, value) in expected {
        assert_eq!(
            tree.get(key).unwrap().as_deref(),
            Some(value.as_slice()),
            "key {key:?} after recovery"
        );
    }
}

#[test]
fn disk_full_at_each_automatic_rotation_step_keeps_acknowledged_commits() {
    disk_full_at_each_automatic_rotation_step_keeps_acknowledged_commits_case(
        crate::wal_v2::WalFormat::V1,
    );
}

#[test]
fn disk_full_at_each_automatic_rotation_step_keeps_acknowledged_commits_wal_v2() {
    disk_full_at_each_automatic_rotation_step_keeps_acknowledged_commits_case(
        crate::wal_v2::WalFormat::V2_DEFAULT,
    );
}

fn disk_full_at_each_automatic_rotation_step_keeps_acknowledged_commits_case(
    format: crate::wal_v2::WalFormat,
) {
    use crate::wal_tree::CheckpointFault;
    for fault in CheckpointFault::ALL {
        let (main, wal, start) = files();
        let config = policy(CheckpointPolicy {
            commits: Some(8),
            ..CheckpointPolicy::MANUAL
        });
        let mut tree = WalTree::create(&main.path, &wal.path, 4096, start).unwrap();
        tree.fault = Some(fault);
        let db = Database::from_tree(
            tree,
            TransactionConfig {
                wal_format: format,
                ..config
            },
        )
        .unwrap();
        for i in 0..4u8 {
            put(&db, &[b'k', i], b"old");
        }
        let snapshot = db.begin_read().unwrap();
        // The eighth commit is acknowledged; the rotation it triggers then runs out of space.
        for i in 0..4u8 {
            put(&db, &[b'k', i], b"new");
        }
        let stats = settled(&db, |stats| stats.failures == 1);
        assert_eq!((stats.automatic, stats.failures), (0, 1), "{fault:?}");
        assert!(
            matches!(db.begin_write(), Err(DatabaseError::Closed)),
            "{fault:?}"
        );
        // A snapshot taken before the failure never sees later commits: it either reads its own
        // revision or reports that the database must be reopened.
        for i in 0..4u8 {
            if let Ok(value) = snapshot.get(&[b'k', i]) {
                assert_eq!(value.as_deref(), Some(&b"old"[..]), "{fault:?}");
            }
        }
        drop(snapshot);
        db.shutdown().unwrap();

        let expected: Vec<_> = (0..4u8).map(|i| (vec![b'k', i], b"new".to_vec())).collect();
        // Recovery is repeatable: a second recovery finds the same state.
        recovered(&main, &wal, start, &expected);
        recovered(&main, &wal, start, &expected);
        // The database works again: it commits and rotates, and keeps everything after a crash.
        let db = Database::open(
            &main.path,
            &wal.path,
            4096,
            start,
            policy(CheckpointPolicy::MANUAL),
        )
        .unwrap();
        put(&db, b"after", b"reopen");
        assert!(db.rotate_wal().unwrap().is_some(), "{fault:?}");
        put(&db, b"later", b"commit");
        crash(db);
        let mut all = expected.clone();
        all.push((b"after".to_vec(), b"reopen".to_vec()));
        all.push((b"later".to_vec(), b"commit".to_vec()));
        recovered(&main, &wal, start, &all);
    }
}

#[test]
fn repeated_recovery_after_interrupted_automatic_checkpoints() {
    repeated_recovery_after_interrupted_automatic_checkpoints_case(crate::wal_v2::WalFormat::V1);
}

#[test]
fn repeated_recovery_after_interrupted_automatic_checkpoints_wal_v2() {
    repeated_recovery_after_interrupted_automatic_checkpoints_case(
        crate::wal_v2::WalFormat::V2_DEFAULT,
    );
}

fn repeated_recovery_after_interrupted_automatic_checkpoints_case(
    format: crate::wal_v2::WalFormat,
) {
    use crate::wal_tree::CheckpointFault;
    let (main, wal, start) = files();
    let config = policy(CheckpointPolicy {
        commits: Some(3),
        ..CheckpointPolicy::MANUAL
    });
    let mut expected = Vec::new();
    for (cycle, fault) in CheckpointFault::ALL.iter().cycle().take(10).enumerate() {
        let mut tree = if cycle == 0 {
            WalTree::create(&main.path, &wal.path, 4096, start).unwrap()
        } else {
            WalTree::open(&main.path, &wal.path, 4096, start).unwrap()
        };
        tree.fault = Some(*fault);
        let db = Database::from_tree(
            tree,
            TransactionConfig {
                wal_format: format,
                ..config
            },
        )
        .unwrap();
        for j in 0..3u8 {
            // The first write of each later cycle replaces a key the previous cycle wrote.
            let key = if j == 0 && cycle > 0 {
                vec![b'c', cycle as u8 - 1, 2]
            } else {
                vec![b'c', cycle as u8, j]
            };
            let value = vec![cycle as u8; 40 + usize::from(j) * 300];
            put(&db, &key, &value);
            expected.retain(|(k, _): &(Vec<u8>, Vec<u8>)| *k != key);
            expected.push((key, value));
        }
        let stats = settled(&db, |stats| stats.failures == 1);
        assert_eq!(stats.failures, 1, "cycle {cycle} {fault:?}");
        db.shutdown().unwrap();
        recovered(&main, &wal, start, &expected);
    }
}

#[test]
fn disk_full_at_each_shutdown_checkpoint_step_recovers() {
    disk_full_at_each_shutdown_checkpoint_step_recovers_case(crate::wal_v2::WalFormat::V1);
}

#[test]
fn disk_full_at_each_shutdown_checkpoint_step_recovers_wal_v2() {
    disk_full_at_each_shutdown_checkpoint_step_recovers_case(crate::wal_v2::WalFormat::V2_DEFAULT);
}

fn disk_full_at_each_shutdown_checkpoint_step_recovers_case(format: crate::wal_v2::WalFormat) {
    use crate::wal_tree::CheckpointFault;
    for fault in CheckpointFault::ALL {
        let (main, wal, start) = files();
        let config = TransactionConfig::default();
        let mut tree = WalTree::create(&main.path, &wal.path, 4096, start).unwrap();
        tree.fault = Some(fault);
        let db = Database::from_tree(
            tree,
            TransactionConfig {
                wal_format: format,
                ..config
            },
        )
        .unwrap();
        for i in 0..5u8 {
            put(&db, &[b's', i], &[i; 500]);
        }
        assert!(
            matches!(db.shutdown(), Err(DatabaseError::Storage(_))),
            "{fault:?}"
        );
        let expected: Vec<_> = (0..5u8).map(|i| (vec![b's', i], vec![i; 500])).collect();
        recovered(&main, &wal, start, &expected);
        recovered(&main, &wal, start, &expected);
    }
}

#[test]
fn publication_keeps_history_for_snapshots_admitted_during_persistence() {
    use std::time::Duration;
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    for value in [b"one", b"two"] {
        let mut edit = db.begin_write().unwrap();
        edit.put(b"x", value).unwrap();
        edit.commit().unwrap();
        assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
    }
    let (stopped, resume) = stop_before_publication(&db);
    let mut edit = db.begin_write().unwrap();
    edit.put(b"x", b"three").unwrap();
    let result = submit(&db, edit);
    stopped.recv_timeout(Duration::from_secs(10)).unwrap();
    let reader = db.begin_read().unwrap();
    let mut stale = db.begin_write().unwrap();
    resume.send(()).unwrap();
    result
        .recv_timeout(Duration::from_secs(10))
        .unwrap()
        .unwrap();
    assert_eq!(reader.get(b"x").unwrap().unwrap(), b"two");
    assert_eq!(
        db.begin_read().unwrap().get(b"x").unwrap().unwrap(),
        b"three"
    );
    stale.put(b"x", b"four").unwrap();
    assert!(matches!(stale.commit(), Err(DatabaseError::Conflict)));
}

/// Stops the next publication while it holds the history gate and has written no image:
/// before it counts snapshots, or after.
fn stop_in_gate(db: &Database, counted: bool) -> (Receiver<()>, SyncSender<()>) {
    let (arrived, wait) = sync_channel(1);
    let (resume, release) = sync_channel(1);
    *db.shared.read.gated_hook.lock().unwrap() = Some(Box::new(move |settled| {
        if settled == counted {
            arrived.send(()).unwrap();
            release.recv().unwrap();
        }
    }));
    (wait, resume)
}

/// Replaced versions are read only when a snapshot outside the commit can need them, whenever
/// that snapshot arrives.
#[test]
fn replaced_versions_are_read_only_for_snapshots_that_can_see_them() {
    use std::time::Duration;
    const WAIT: Duration = Duration::from_secs(10);
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    let key = |index: usize| format!("k{index:04}").into_bytes();
    let edit = |byte: u8| {
        let mut edit = db.begin_write().unwrap();
        for index in 0..200 {
            edit.put(&key(index), &[byte; 200]).unwrap();
        }
        edit
    };
    let captures = || db.shared.read.captures.load(Ordering::Relaxed);
    let check = |snapshot: &ReadTransaction, byte: u8| {
        for index in 0..200 {
            assert_eq!(snapshot.get(&key(index)).unwrap().unwrap(), [byte; 200]);
        }
    };

    // Nobody else is there: nothing is read or retained.
    edit(1).commit().unwrap();
    edit(2).commit().unwrap();
    assert_eq!(captures(), 0);
    assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);

    // Open before the commit.
    let before = db.begin_read().unwrap();
    edit(3).commit().unwrap();
    assert_eq!(captures(), 1);
    check(&before, 2);
    drop(before);

    // Arrives while the commit is being made durable.
    let (stopped, resume) = stop_before_publication(&db);
    let result = submit(&db, edit(4));
    stopped.recv_timeout(WAIT).unwrap();
    let during = db.begin_read().unwrap();
    resume.send(()).unwrap();
    result.recv_timeout(WAIT).unwrap().unwrap();
    assert_eq!(captures(), 2);
    check(&during, 3);
    drop(during);

    // Arrives after the first count, once the gate is held.
    let (stopped, resume) = stop_in_gate(&db, false);
    let result = submit(&db, edit(5));
    stopped.recv_timeout(WAIT).unwrap();
    let gated = db.begin_read().unwrap();
    let stale = db.begin_write().unwrap();
    resume.send(()).unwrap();
    result.recv_timeout(WAIT).unwrap().unwrap();
    assert_eq!(captures(), 3);
    check(&gated, 4);
    // The conflict keys were retained with the versions.
    let mut stale = stale;
    stale.put(&key(0), b"stale").unwrap();
    assert!(matches!(stale.commit(), Err(DatabaseError::Conflict)));
    drop(gated);

    // Arrives after the boundary moved, before any image is written: it starts at the new
    // boundary, and its reads wait for the images.
    let (stopped, resume) = stop_in_gate(&db, true);
    let result = submit(&db, edit(6));
    stopped.recv_timeout(WAIT).unwrap();
    let after = db.begin_read().unwrap();
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| check(&after, 6));
        std::thread::sleep(Duration::from_millis(20));
        assert!(!reading.is_finished());
        resume.send(()).unwrap();
        reading.join().unwrap();
    });
    let receipt = result.recv_timeout(WAIT).unwrap().unwrap();
    assert_eq!(after.commit_sequence(), receipt.commit_sequence.unwrap());
    assert_eq!(captures(), 3);
}

/// Failing to read a replaced version rejects the commit before the WAL append. After it, the
/// commit is durable: it is reported as unknown, and recovery restores it.
#[test]
fn capture_failures_reject_before_the_append_and_are_unknown_after_it() {
    use std::time::Duration;
    const WAIT: Duration = Duration::from_secs(10);
    let config = TransactionConfig::default();
    for gated in [false, true] {
        let (main, wal, start) = files();
        let db = Database::create(&main.path, &wal.path, 256, start, config).unwrap();
        put(&db, b"x", b"one");
        db.shared.read.fail_capture.store(true, Ordering::Relaxed);

        let reader = db.begin_read().unwrap();
        let mut edit = db.begin_write().unwrap();
        edit.put(b"x", b"rejected").unwrap();
        assert!(matches!(edit.commit(), Err(DatabaseError::Storage(_))));
        assert_eq!(reader.get(b"x").unwrap().unwrap(), b"one");
        drop(reader);
        assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);

        // Without another snapshot nothing is read, so the handle still commits.
        put(&db, b"x", b"two");
        let (stopped, resume) = if gated {
            stop_in_gate(&db, false)
        } else {
            stop_before_publication(&db)
        };
        let mut edit = db.begin_write().unwrap();
        edit.put(b"x", b"three").unwrap();
        let result = submit(&db, edit);
        stopped.recv_timeout(WAIT).unwrap();
        let late = db.begin_read().unwrap();
        resume.send(()).unwrap();
        assert!(matches!(
            result.recv_timeout(WAIT).unwrap(),
            Err(DatabaseError::OutcomeUnknown(Some(_)))
        ));
        assert!(matches!(db.begin_read(), Err(DatabaseError::Closed)));
        assert!(late.get(b"x").is_err());
        drop(late);
        db.shutdown().unwrap();
        let reopened = Database::open(&main.path, &wal.path, 256, start, config).unwrap();
        let now = reopened.begin_read().unwrap();
        assert_eq!(now.get(b"x").unwrap().unwrap(), b"three");
    }
}

/// Snapshots that come and go at any point of a commit see one whole commit, repeatedly.
#[test]
fn intermittent_snapshots_see_whole_commits_while_capture_comes_and_goes() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    let key = |index: usize| format!("k{index:04}").into_bytes();
    let put = |value: u32| {
        let mut edit = db.begin_write().unwrap();
        for index in 0..60 {
            edit.put(&key(index), &value.to_le_bytes().repeat(40))
                .unwrap();
        }
        edit.commit().unwrap();
    };
    put(0);
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for reader in 0..3u64 {
            let (db, done, key) = (&db, &done, &key);
            scope.spawn(move || {
                let (mut turn, mut newest) = (reader, 0);
                while !done.load(Ordering::Acquire) {
                    let snapshot = db.begin_read().unwrap();
                    let seen = snapshot.get(&key(0)).unwrap().unwrap();
                    let value = u32::from_le_bytes(seen[..4].try_into().unwrap());
                    assert!(value >= newest, "a later snapshot went back in time");
                    newest = value;
                    for _ in 0..2 {
                        for index in (0..60).step_by(7) {
                            assert_eq!(snapshot.get(&key(index)).unwrap().unwrap(), seen);
                        }
                    }
                    drop(snapshot);
                    turn = turn.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    std::thread::sleep(std::time::Duration::from_micros((turn >> 40) % 3000));
                }
            });
        }
        for value in 1..=150 {
            put(value);
        }
        done.store(true, Ordering::Release);
    });
    let captures = db.shared.read.captures.load(Ordering::Relaxed);
    assert!(captures <= 151);
    db.reclaim_versions(usize::MAX).unwrap();
    assert_eq!(db.stats().unwrap().accounted_history_bytes, 0);
}

/// Replaced versions are kept undecoded until a snapshot reads them, then share one node.
#[test]
fn retained_versions_decode_on_first_historical_read() {
    let (main, wal, start) = files();
    let config = TransactionConfig::default();
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    let key = |index: usize| format!("k{index:04}").into_bytes();
    let put = |byte: u8| {
        let mut edit = db.begin_write().unwrap();
        for index in 0..400 {
            edit.put(&key(index), &[byte; 200]).unwrap();
        }
        edit.commit().unwrap();
    };
    let decoded = || {
        let state = db.shared.read.read().unwrap();
        let count =
            |node: &&RetainedNode| matches!(&*node.image.lock().unwrap(), RetainedImage::Node(_));
        (
            state.prior.values().filter(count).count(),
            state.prior.len(),
        )
    };
    put(1);
    let first = db.begin_read().unwrap();
    put(2);
    let second = db.begin_read().unwrap();
    put(3);
    let (nodes, retained) = decoded();
    assert_eq!(nodes, 0);
    assert!(retained > 20, "retained {retained}");
    let charged = db.stats().unwrap().accounted_history_bytes;

    assert_eq!(first.get(&key(7)).unwrap().unwrap(), [1; 200]);
    let after_one = decoded().0;
    assert!((1..=4).contains(&after_one), "decoded {after_one}");

    // Concurrent readers of one snapshot, and an older and a newer one, agree on every row.
    std::thread::scope(|scope| {
        for (snapshot, byte) in [(&first, 1), (&first, 1), (&second, 2), (&second, 2)] {
            scope.spawn(move || {
                let mut cursor = snapshot.scan(Unbounded, Unbounded).unwrap();
                let mut rows = 0;
                while let Some((_, value)) = cursor.next_entry().unwrap() {
                    assert_eq!(value, [byte; 200]);
                    rows += 1;
                }
                assert_eq!(rows, 400);
            });
        }
    });
    assert!(decoded().0 > after_one);
    assert_eq!(db.stats().unwrap().accounted_history_bytes, charged);
    assert_eq!(
        db.begin_read().unwrap().get(&key(7)).unwrap().unwrap(),
        [3; 200]
    );
}

/// A malformed retained payload is an error for the snapshot that needs it, every time.
#[test]
fn malformed_retained_payload_is_reported_to_its_reader() {
    let page = PageRef::from_parts(PageId::new(3).unwrap(), PageGeneration::new(1).unwrap());
    let node = RetainedNode::new(page.generation(), vec![0xff; 64].into());
    for _ in 0..2 {
        assert!(matches!(
            node.node(page),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
    }
    let stale = PageRef::from_parts(page.id(), PageGeneration::new(2).unwrap());
    assert!(matches!(
        node.node(stale),
        Err(FilePageError::Storage(Error::StalePage(_)))
    ));
}

#[test]
fn nearby_existence_checks_match_full_lookups() {
    fn next(seed: &mut u64) -> u16 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 48) as u16
    }
    // The small pool evicts, and 400 large values give the tree several leaves.
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let mut edit = db.begin_write().unwrap();
    for index in (0..400).filter(|index| index % 3 == 0) {
        edit.delete(&miss_key(index)).unwrap();
    }
    edit.commit().unwrap();

    let mut seed = 77;
    let (mut reused, mut moved) = (0, 0);
    for round in 0..12u16 {
        let mut tx = db.begin_write().unwrap();
        let mut at = 0;
        for step in 0..400u16 {
            // Runs of nearby keys in both directions, with jumps; past both ends of the tree.
            at = match next(&mut seed) % 16 {
                0 => next(&mut seed) % 420,
                1..=5 => at.saturating_sub(1),
                _ => (at + 1).min(420),
            };
            let key = miss_key(at);
            let before = tx.near.covers(&key);
            let staged = tx.writes.contains_key(key.as_slice());
            let expected = tx.get(&key).unwrap().is_some();
            assert_eq!(tx.contains_near(&key).unwrap(), expected, "key {at}");
            match (staged, before) {
                (true, _) => {}
                (false, true) => reused += 1,
                (false, false) => moved += 1,
            }
            match next(&mut seed) % 8 {
                0 => tx.put(&key, b"staged").unwrap(),
                1 => tx.delete(&key).unwrap(),
                2 => {
                    let mut save = tx.savepoint();
                    save.put(&key, b"undone").unwrap();
                    drop(save);
                    assert_eq!(tx.contains_near(&key).unwrap(), expected);
                }
                _ => {}
            }
            if step % 100 == 50 {
                // Later commits split, shrink and reuse pages under this snapshot.
                let mut other = db.begin_write().unwrap();
                for index in 0..400 {
                    if (index + round + step / 100) % 3 == 0 {
                        other.delete(&miss_key(index)).unwrap();
                    } else {
                        other.put(&miss_key(index), &[round as u8; 1500]).unwrap();
                    }
                }
                other.commit().unwrap();
            }
        }
        tx.rollback();
    }
    assert!(reused > 1000 && moved > 100, "{reused} {moved}");
}

#[test]
fn nearby_existence_checks_stop_after_an_engine_failure() {
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let mut tx = db.begin_write().unwrap();
    assert!(tx.contains_near(&miss_key(7)).unwrap());
    db.shared.read.failed.store(true, Ordering::Release);
    assert!(tx.contains_near(&miss_key(7)).is_err());
}

mod clean_close_open {
    use super::*;
    use crate::clean_close;

    const PAGES: usize = 4096;

    fn key(index: u32) -> Vec<u8> {
        format!("key-{index:06}").into_bytes()
    }

    /// Inserts, then deletes a spread of keys so the tree file has reusable free slots.
    fn churn(db: &Database, seed: u64, rounds: u32) {
        let mut rng = seed | 1;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        for _ in 0..rounds {
            let mut edit = db.begin_write().unwrap();
            for _ in 0..40 {
                let index = (next() % 2000) as u32;
                if next() % 3 == 0 {
                    edit.delete(&key(index)).unwrap();
                } else {
                    edit.put(&key(index), &[(index % 251) as u8; 120]).unwrap();
                }
            }
            edit.commit().unwrap();
        }
        // Thin out most keys so merges leave reusable free slots behind.
        let mut edit = db.begin_write().unwrap();
        for index in (0..2000).filter(|index| !(index + seed as u32).is_multiple_of(5)) {
            edit.delete(&key(index)).unwrap();
        }
        edit.commit().unwrap();
    }

    fn contents(tree: &WalTree) -> Vec<(Vec<u8>, Vec<u8>)> {
        tree.range(Unbounded, Unbounded)
            .unwrap()
            .map(|entry| entry.unwrap())
            .collect()
    }

    /// Opens the tree, waiting for a dropped database's worker to release the files.
    fn open(main: &TempFile, wal: &TempFile, start: WalStart, verify: VerifyOnOpen) -> WalTree {
        for _ in 0..200 {
            match WalTree::open_with(&main.path, &wal.path, PAGES, start, verify) {
                Err(WalTreeError::Page(FilePageError::Busy)) => {
                    std::thread::sleep(std::time::Duration::from_millis(10))
                }
                opened => return opened.unwrap(),
            }
        }
        panic!("files stayed locked");
    }

    fn fast(tree: &WalTree) -> bool {
        tree.open_timings().unwrap().fast_path
    }

    fn create(main: &TempFile, wal: &TempFile, start: WalStart) -> Database {
        Database::create(
            &main.path,
            &wal.path,
            PAGES,
            start,
            TransactionConfig::default(),
        )
        .unwrap()
    }

    fn reopen(main: &TempFile, wal: &TempFile, start: WalStart) -> Database {
        Database::from_tree(
            open(main, wal, start, VerifyOnOpen::AfterUncleanShutdown),
            TransactionConfig::default(),
        )
        .unwrap()
    }

    #[test]
    fn wal_space_reuse_keeps_the_fast_open_across_reuse_rotations() {
        let config = TransactionConfig {
            reuse_wal_space: true,
            ..TransactionConfig::default()
        };
        let (main, wal, start) = files();
        let mut db = Database::create(&main.path, &wal.path, PAGES, start, config).unwrap();
        for cycle in 1..=5_u64 {
            // Two rotations per cycle, so every cycle writes a generation over a retired log
            // that still holds the bytes of a longer one.
            churn(&db, cycle, 30);
            db.rotate_wal().unwrap();
            churn(&db, cycle + 100, 6);
            db.rotate_wal().unwrap();
            churn(&db, cycle + 200, 3);
            db.shutdown().unwrap();

            // Fast open first: a full open would cut the old bytes itself and hide the case.
            let tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
            assert!(fast(&tree), "cycle {cycle} took the full path");
            let found = (tree.allocator_state(), contents(&tree));
            tree.verify().unwrap();
            drop(tree);
            let full = open(&main, &wal, start, VerifyOnOpen::Always);
            assert_eq!((full.allocator_state(), contents(&full)), found);
            db = Database::from_tree(full, config).unwrap();
        }
        db.shutdown().unwrap();
    }

    #[test]
    fn clean_shutdown_restores_the_scanned_allocator_exactly() {
        for seed in 1..=6 {
            let (main, wal, start) = files();
            let db = create(&main, &wal, start);
            churn(&db, seed, 20 + seed as u32 * 7);
            db.shutdown().unwrap();
            assert!(clean_close::path_for(&main.path).exists());

            let full = open(&main, &wal, start, VerifyOnOpen::Always);
            assert!(!fast(&full));
            let expected = (full.allocator_state(), contents(&full));
            assert!(!expected.0.0.is_empty(), "seed {seed} left no free slots");
            drop(full);

            let quick = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
            assert!(fast(&quick), "seed {seed}");
            assert_eq!((quick.allocator_state(), contents(&quick)), expected);
            quick.verify().unwrap();
            drop(quick);

            // A database opened through the fast path keeps working and closes cleanly again.
            let db = reopen(&main, &wal, start);
            db.verify().unwrap();
            churn(&db, seed + 100, 10);
            db.shutdown().unwrap();
            let full = open(&main, &wal, start, VerifyOnOpen::Always);
            let expected = (full.allocator_state(), contents(&full));
            drop(full);
            let quick = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
            assert!(fast(&quick));
            assert_eq!((quick.allocator_state(), contents(&quick)), expected);
        }
    }

    #[test]
    fn the_fast_open_hands_its_checked_root_to_the_shared_pool() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 11, 15);
        db.shutdown().unwrap();
        let expected = {
            let full = open(&main, &wal, start, VerifyOnOpen::Always);
            contents(&full)
        };

        // The clean open decoded the root once; the pool starts with it, and reads agree with a
        // full open.
        let mut tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(fast(&tree));
        assert!(tree.shared_read_parts().unwrap().root.is_some());
        drop(tree);
        // Opening reads the catalog key; with the root already resident, that costs one miss
        // fewer than after a full open, which reads the root again.
        let misses = |db: &Database| db.stats().unwrap().buffer_pool.reads.misses;
        let full = Database::from_tree(
            open(&main, &wal, start, VerifyOnOpen::Always),
            TransactionConfig::default(),
        )
        .unwrap();
        let unseeded = misses(&full);
        full.shutdown().unwrap();
        let db = reopen(&main, &wal, start);
        assert_eq!(misses(&db) + 1, unseeded);
        let read = db.begin_read().unwrap();
        assert!(!expected.is_empty());
        for (key, value) in &expected {
            assert_eq!(read.get(key).unwrap().as_ref(), Some(value));
        }
        drop(read);
        db.shutdown().unwrap();

        // A tree changed before it is shared keeps the pool from using the root it opened with.
        let mut tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(fast(&tree));
        for index in 0..400 {
            tree.insert(u64::from(index) + 1, &key(index), &[7; 120])
                .unwrap();
        }
        tree.checkpoint().unwrap();
        assert!(tree.shared_read_parts().unwrap().root.is_none());
        drop(tree);
        // That tree was dropped without a clean shutdown; close cleanly once more.
        reopen(&main, &wal, start).shutdown().unwrap();

        // A database built from a changed tree reads the change, not the root the open
        // decoded. Enough new keys split pages, so the root itself changes.
        let mut tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(fast(&tree));
        let added = 10_000..13_000;
        for index in added.clone() {
            tree.insert(u64::from(index), &key(index), &[9; 120])
                .unwrap();
        }
        let db = Database::from_tree(tree, TransactionConfig::default()).unwrap();
        let read = db.begin_read().unwrap();
        for index in added {
            assert_eq!(
                read.get(&key(index)).unwrap(),
                Some(vec![9; 120]),
                "key {index}"
            );
        }
        drop(read);
        db.shutdown().unwrap();
    }

    #[test]
    fn a_closed_database_leaves_page_buffers_for_the_next_open_on_its_thread() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        // Enough rows for interior nodes below the root, which the shared pool keeps.
        for batch in 0..20 {
            let mut edit = db.begin_write().unwrap();
            for index in batch * 200..(batch + 1) * 200 {
                edit.put(&key(index), &[3; 900]).unwrap();
            }
            edit.commit().unwrap();
        }
        db.shutdown().unwrap();
        // Run on a fresh thread, so earlier tests' spares on this one don't count.
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let db = reopen(&main, &wal, start);
                    let read = db.begin_read().unwrap();
                    for index in 0..4000 {
                        read.get(&key(index)).unwrap();
                    }
                    drop(read);
                    let before = crate::file_pages::spare_page_count();
                    db.shutdown().unwrap();
                    let kept = crate::file_pages::spare_page_count();
                    assert!(
                        kept > before,
                        "shutdown kept no page buffers: {before} then {kept}"
                    );
                    // The next open's first loads take them instead of new memory.
                    let db = reopen(&main, &wal, start);
                    let read = db.begin_read().unwrap();
                    assert!(read.get(&key(3999)).unwrap().is_some());
                    drop(read);
                    assert!(crate::file_pages::spare_page_count() < kept);
                    db.shutdown().unwrap();
                })
                .join()
                .unwrap();
        });
    }

    #[test]
    fn a_database_that_is_only_read_starts_no_thread_and_still_closes_cleanly() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 7, 12);
        db.shutdown().unwrap();
        let expected = {
            let full = open(&main, &wal, start, VerifyOnOpen::Always);
            (full.allocator_state(), contents(&full))
        };
        for _ in 0..3 {
            let db = reopen(&main, &wal, start);
            let read = db.begin_read().unwrap();
            assert_eq!(
                read.get(&key(5)).unwrap(),
                expected
                    .1
                    .iter()
                    .find(|(k, _)| *k == key(5))
                    .map(|(_, v)| v.clone())
            );
            drop(read);
            assert!(
                db.shared.worker.get().is_none(),
                "a read started the coordinator"
            );
            db.shutdown().unwrap();
            // The shutdown checkpoint ran on the closing thread and wrote the clean-close record.
            assert!(clean_close::path_for(&main.path).exists());
            let quick = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
            assert!(fast(&quick));
            assert_eq!((quick.allocator_state(), contents(&quick)), expected);
        }
        // The first commit starts the coordinator.
        let db = reopen(&main, &wal, start);
        put(&db, b"after", b"reads");
        assert!(db.shared.worker.get().is_some());
        db.shutdown().unwrap();
        let quick = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(fast(&quick));
        assert_eq!(quick.get(b"after").unwrap().as_deref(), Some(&b"reads"[..]));
    }

    #[test]
    fn without_a_clean_shutdown_the_full_checks_run() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 3, 10);
        // Dropping without shutdown writes no record.
        drop(db);
        assert!(!clean_close::path_for(&main.path).exists());
        assert!(!fast(&open(
            &main,
            &wal,
            start,
            VerifyOnOpen::AfterUncleanShutdown
        )));

        // A shutdown that skips its checkpoint writes none either.
        let config = TransactionConfig {
            checkpoint: CheckpointPolicy::MANUAL,
            ..TransactionConfig::default()
        };
        let db =
            Database::from_tree(open(&main, &wal, start, VerifyOnOpen::Always), config).unwrap();
        churn(&db, 4, 5);
        db.shutdown().unwrap();
        assert!(!clean_close::path_for(&main.path).exists());
        assert!(!fast(&open(
            &main,
            &wal,
            start,
            VerifyOnOpen::AfterUncleanShutdown
        )));
    }

    #[test]
    fn a_record_from_before_later_changes_never_matches() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 5, 15);
        db.shutdown().unwrap();
        let record = clean_close::path_for(&main.path);
        let old = std::fs::read(&record).unwrap();

        // Commits after a fast open, then a crash: the stale record must not be used.
        let db = reopen(&main, &wal, start);
        churn(&db, 6, 3);
        drop(db);
        let tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(!fast(&tree));
        let crashed = contents(&tree);
        drop(tree);

        // A build that predates the record commits and closes cleanly without rewriting it.
        let db = reopen(&main, &wal, start);
        churn(&db, 7, 3);
        db.shutdown().unwrap();
        std::fs::write(&record, &old).unwrap();
        let tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(!fast(&tree));
        assert_ne!(contents(&tree), crashed);
        tree.verify().unwrap();
    }

    #[test]
    fn damaged_or_partial_records_fall_back() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 8, 12);
        db.shutdown().unwrap();
        let record = clean_close::path_for(&main.path);
        let good = std::fs::read(&record).unwrap();
        let expected = contents(&open(&main, &wal, start, VerifyOnOpen::Always));

        let mut cases: Vec<Vec<u8>> = vec![Vec::new(), good[..good.len() / 2].to_vec()];
        for index in [0, 4, 30, good.len() - 1] {
            let mut damaged = good.clone();
            damaged[index] ^= 1;
            cases.push(damaged);
        }
        for bytes in cases {
            std::fs::write(&record, &bytes).unwrap();
            let tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
            assert!(!fast(&tree));
            assert_eq!(contents(&tree), expected);
        }

        // A shutdown that stopped before the rename leaves only the temporary file.
        std::fs::remove_file(&record).unwrap();
        let mut temporary = record.clone().into_os_string();
        temporary.push(".tmp");
        std::fs::write(&temporary, &good).unwrap();
        assert!(!fast(&open(
            &main,
            &wal,
            start,
            VerifyOnOpen::AfterUncleanShutdown
        )));
        std::fs::remove_file(&temporary).unwrap();

        // Creating a database at a path removes a record left by an earlier one.
        let (main, wal, start) = files();
        let record = clean_close::path_for(&main.path);
        std::fs::write(&record, &good).unwrap();
        drop(WalTree::create(&main.path, &wal.path, PAGES, start).unwrap());
        assert!(!record.exists());
    }

    #[test]
    fn always_matches_the_full_open_and_a_changed_tree_is_caught() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 9, 12);
        db.shutdown().unwrap();
        assert!(!fast(&open(&main, &wal, start, VerifyOnOpen::Always)));
        let config = TransactionConfig {
            verify_on_open: VerifyOnOpen::Always,
            ..TransactionConfig::default()
        };
        Database::open(&main.path, &wal.path, PAGES, start, config)
            .unwrap()
            .shutdown()
            .unwrap();

        // The record names the tree length; one more slot means it no longer describes the file.
        let length = std::fs::metadata(&main.path).unwrap().len();
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(&main.path)
            .unwrap();
        file.set_len(length + PAGE_SIZE as u64).unwrap();
        drop(file);
        let opened = WalTree::open_with(
            &main.path,
            &wal.path,
            PAGES,
            start,
            VerifyOnOpen::AfterUncleanShutdown,
        );
        assert!(opened.is_err() || !fast(&opened.unwrap()));
    }

    #[test]
    fn verify_finds_damage_that_a_clean_open_skips() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        churn(&db, 10, 20);
        db.shutdown().unwrap();
        let tree = open(&main, &wal, start, VerifyOnOpen::Always);
        let (free, _) = tree.allocator_state();
        drop(tree);
        // Damage the payload of one live leaf while the database is closed: one another leaf
        // links to, so neither the root nor the first leaf, which an open may read.
        let mut bytes = std::fs::read(&main.path).unwrap();
        let next_leaves: Vec<u64> = (3..=(bytes.len() / PAGE_SIZE) as u64)
            .filter(|id| !free.iter().any(|page| page.id().get() == *id))
            .filter_map(|id| {
                let page = &bytes[(id as usize - 1) * PAGE_SIZE..id as usize * PAGE_SIZE];
                let slot = crate::format::decode_slot(page, PageId::new(id).unwrap()).ok()?;
                let payload = slot.payload.filter(|payload| payload.first() == Some(&1))?;
                Some(u64::from_le_bytes(payload[8..16].try_into().unwrap()))
            })
            .filter(|&next| next != 0)
            .collect();
        let live = *next_leaves.first().unwrap();
        let offset = (live as usize - 1) * PAGE_SIZE + PAGE_SIZE / 2;
        bytes[offset] ^= 0xff;
        std::fs::write(&main.path, &bytes).unwrap();

        assert!(
            WalTree::open_with(&main.path, &wal.path, PAGES, start, VerifyOnOpen::Always).is_err()
        );
        let db = reopen(&main, &wal, start);
        assert!(db.verify().is_err());
    }

    /// A record whose live page count is lower than the file's no longer accounts for every
    /// slot, so the open takes the full path and counts the slots itself. Once that low count
    /// was trusted and freeing pages ran it out.
    #[test]
    fn a_live_count_lower_than_the_file_takes_the_full_open() {
        let (main, wal, start) = files();
        let db = create(&main, &wal, start);
        let mut edit = db.begin_write().unwrap();
        for index in 0..2_000 {
            edit.put(&key(index), &[7; 200]).unwrap();
        }
        edit.commit().unwrap();
        db.checkpoint().unwrap();
        db.shutdown().unwrap();
        let path = clean_close::path_for(&main.path);
        let mut record = clean_close::CleanClose::decode(&std::fs::read(&path).unwrap()).unwrap();
        assert!(record.live_pages > 3);
        record.live_pages = 2;
        std::fs::write(&path, record.encode()).unwrap();

        let tree = open(&main, &wal, start, VerifyOnOpen::AfterUncleanShutdown);
        assert!(!fast(&tree));
        let db = Database::from_tree(tree, TransactionConfig::default()).unwrap();
        for chunk in 0..20 {
            let mut edit = db.begin_write().unwrap();
            for index in chunk * 100..(chunk + 1) * 100 {
                edit.delete(&key(index)).unwrap();
            }
            edit.commit().unwrap();
            db.checkpoint().unwrap();
        }
        db.verify().unwrap();
    }
}

#[test]
fn verify_finds_a_leaked_page_that_a_clean_open_trusts() {
    use crate::clean_close;
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        4096,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    for round in 0..30_u32 {
        let mut edit = db.begin_write().unwrap();
        for index in 0..40 {
            edit.put(format!("k{round:03}-{index:03}").as_bytes(), &[7; 150])
                .unwrap();
        }
        edit.commit().unwrap();
    }
    let mut edit = db.begin_write().unwrap();
    for round in 0..30_u32 {
        for index in 0..40 {
            if round % 3 != 0 {
                edit.delete(format!("k{round:03}-{index:03}").as_bytes())
                    .unwrap();
            }
        }
    }
    edit.commit().unwrap();
    db.shutdown().unwrap();
    assert!(clean_close::path_for(&main.path).exists());

    // Turn one free slot into a checksum-valid live page that nothing references.
    let tree =
        WalTree::open_with(&main.path, &wal.path, 4096, start, VerifyOnOpen::Always).unwrap();
    let (free, _) = tree.allocator_state();
    drop(tree);
    let leaked = *free.first().expect("a free slot");
    let image = crate::format::encode_page(leaked.id(), leaked.generation(), b"leaked").unwrap();
    let mut bytes = std::fs::read(&main.path).unwrap();
    let offset = (leaked.id().get() as usize - 1) * PAGE_SIZE;
    bytes[offset..offset + PAGE_SIZE].copy_from_slice(&image);
    std::fs::write(&main.path, &bytes).unwrap();

    assert!(WalTree::open_with(&main.path, &wal.path, 4096, start, VerifyOnOpen::Always).is_err());
    let tree = WalTree::open_with(
        &main.path,
        &wal.path,
        4096,
        start,
        VerifyOnOpen::AfterUncleanShutdown,
    )
    .unwrap();
    assert!(tree.open_timings().unwrap().fast_path);
    assert!(tree.verify().is_err());
}

mod torn_tail_open {
    use super::*;

    const PAGES: usize = 256;

    fn commit(db: &Database, key: &[u8]) {
        commit_value(db, key, 9);
    }

    fn commit_value(db: &Database, key: &[u8], value: u8) {
        let mut edit = db.begin_write().unwrap();
        for index in 0..12_u8 {
            edit.put(&[key, &[index]].concat(), &[value; 500]).unwrap();
        }
        edit.commit().unwrap();
    }

    fn manual() -> TransactionConfig {
        TransactionConfig {
            checkpoint: CheckpointPolicy::MANUAL,
            ..TransactionConfig::default()
        }
    }

    #[test]
    fn plain_open_cuts_off_an_unacknowledged_torn_record() {
        let (main, wal, start) = files();
        let others =
            ["pages.pin.boundary", "pages.pin.alternate"].map(|name| wal.path.with_file_name(name));
        let snapshot = || {
            [&main.path, &wal.path, &others[0], &others[1]].map(|path| std::fs::read(path).unwrap())
        };
        let db = Database::create(&main.path, &wal.path, PAGES, start, manual()).unwrap();
        commit(&db, b"kept");
        db.shutdown().unwrap();
        let before = snapshot();
        let db = Database::open(&main.path, &wal.path, PAGES, start, manual()).unwrap();
        commit(&db, b"lost");
        db.shutdown().unwrap();
        let after = snapshot();
        assert!(after[1].len() > before[1].len() + 1500);

        // A process killed while writing the second group, before its sync: the first part of
        // that record reached the file, and nothing else changed.
        let torn = after[1][..before[1].len() + 1500].to_vec();
        for (path, bytes) in [&main.path, &wal.path, &others[0], &others[1]]
            .into_iter()
            .zip([&before[0], &torn, &before[2], &before[3]])
        {
            std::fs::write(path, bytes).unwrap();
        }

        assert!(matches!(
            Database::open_strict(&main.path, &wal.path, PAGES, start, manual()),
            Err(DatabaseError::Storage(error))
                if matches!(*error, WalTreeError::Wal(WalFileError::IncompleteTail { .. }))
        ));
        assert_eq!(std::fs::read(&wal.path).unwrap(), torn);

        let db = Database::open(&main.path, &wal.path, PAGES, start, manual()).unwrap();
        assert_eq!(
            db.cut_tail(),
            Some(CutTail {
                offset: before[1].len() as u64,
                bytes: 1500,
                torn_record: true,
            })
        );
        let read = db.begin_read().unwrap();
        assert!(read.get(b"kept\x00").unwrap().is_some());
        assert!(read.get(b"lost\x00").unwrap().is_none());
        drop(read);
        // Windows locks an open WAL against reads from other handles, so check its length while
        // it is open and its bytes once it is shut down.
        assert_eq!(
            std::fs::metadata(&wal.path).unwrap().len(),
            before[1].len() as u64
        );
        commit(&db, b"after");
        db.shutdown().unwrap();
        assert!(std::fs::read(&wal.path).unwrap().starts_with(&before[1]));
        let db = Database::open_strict(&main.path, &wal.path, PAGES, start, manual()).unwrap();
        assert_eq!(db.cut_tail(), None);
        let read = db.begin_read().unwrap();
        assert!(
            read.get(b"kept\x00").unwrap().is_some() && read.get(b"after\x00").unwrap().is_some()
        );
    }

    #[test]
    fn plain_open_still_refuses_a_cut_acknowledged_record() {
        let (main, wal, start) = files();
        let db = Database::create(&main.path, &wal.path, PAGES, start, manual()).unwrap();
        commit(&db, b"first");
        let middle = std::fs::metadata(&wal.path).unwrap().len();
        let pages = std::fs::metadata(&main.path).unwrap().len();
        // The same keys and sizes, so the tree file does not grow. Its length then fits the
        // shorter log, and only the journal can tell that a commit is missing.
        commit_value(&db, b"first", 8);
        let end = std::fs::metadata(&wal.path).unwrap().len();
        db.shutdown().unwrap();
        assert_eq!(std::fs::metadata(&main.path).unwrap().len(), pages);
        let complete = std::fs::read(&wal.path).unwrap();
        // The journal recorded the second commit, so cutting it is lost data, not a torn tail.
        let cut = usize::try_from(middle + (end - middle) / 2).unwrap();
        std::fs::write(&wal.path, &complete[..cut]).unwrap();
        assert!(matches!(
            Database::open(&main.path, &wal.path, PAGES, start, manual()),
            Err(DatabaseError::Storage(error)) if matches!(
                *error,
                WalTreeError::Wal(WalFileError::Format(Error::Corruption(
                    "WAL does not contain the recorded recovery boundary"
                )))
            )
        ));
        assert_eq!(std::fs::read(&wal.path).unwrap(), &complete[..cut]);
    }
}

mod reader_cache_reads {
    use super::*;

    const KEYS: u32 = 400;

    fn key(index: u32) -> Vec<u8> {
        format!("row-{index:05}").into_bytes()
    }

    /// Every key holds the same round number, so a snapshot that mixes rounds is torn.
    fn write_round(db: &Database, round: u32) {
        let mut edit = db.begin_write().unwrap();
        for index in 0..KEYS {
            let mut value = round.to_le_bytes().to_vec();
            value.resize(96, index as u8);
            edit.put(&key(index), &value).unwrap();
        }
        edit.commit().unwrap();
    }

    fn round_of(read: &ReadTransaction, index: u32) -> u32 {
        let value = read.get(&key(index)).unwrap().unwrap();
        u32::from_le_bytes(value[..4].try_into().unwrap())
    }

    fn database(pages: usize) -> (TempFile, TempFile, Database) {
        let (main, wal, start) = files();
        let config = TransactionConfig {
            reader_cache_pages: pages,
            ..TransactionConfig::default()
        };
        let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
        (main, wal, db)
    }

    #[test]
    fn an_older_snapshot_never_sees_a_newer_commit_through_the_copies() {
        let (_main, _wal, db) = database(256);
        write_round(&db, 1);
        let old = db.begin_read().unwrap();
        // Fill this thread's copies from the current state.
        for index in 0..KEYS {
            assert_eq!(round_of(&old, index), 1);
        }
        write_round(&db, 2);
        // Same thread, same old snapshot: it must keep seeing round 1.
        for index in 0..KEYS {
            assert_eq!(round_of(&old, index), 1, "key {index}");
        }
        let new = db.begin_read().unwrap();
        for index in 0..KEYS {
            assert_eq!(round_of(&new, index), 2, "key {index}");
        }
        // And again from copies taken for the new state.
        for index in 0..KEYS {
            assert_eq!(round_of(&db.begin_read().unwrap(), index), 2);
        }
        drop((old, new));
        db.shutdown().unwrap();
    }

    #[test]
    fn concurrent_readers_never_see_a_torn_snapshot() {
        for pages in [0, 4, 256] {
            let (_main, _wal, db) = database(pages);
            write_round(&db, 0);
            let done = std::sync::atomic::AtomicBool::new(false);
            std::thread::scope(|scope| {
                for reader in 0..3_u32 {
                    let (db, done) = (&db, &done);
                    scope.spawn(move || {
                        let mut last = 0;
                        while !done.load(Ordering::Acquire) {
                            let read = db.begin_read().unwrap();
                            let first = round_of(&read, reader * 7 % KEYS);
                            assert!(first >= last, "rounds went backwards");
                            for index in (0..KEYS).step_by(13) {
                                assert_eq!(
                                    round_of(&read, index),
                                    first,
                                    "torn snapshot, cache {pages}"
                                );
                            }
                            last = first;
                        }
                    });
                }
                for round in 1..=40 {
                    write_round(&db, round);
                }
                done.store(true, Ordering::Release);
            });
            let read = db.begin_read().unwrap();
            assert!((0..KEYS).all(|index| round_of(&read, index) == 40));
            drop(read);
            db.shutdown().unwrap();
        }
    }

    #[test]
    fn copies_are_per_database() {
        let (_a_main, _a_wal, a) = database(256);
        let (_b_main, _b_wal, b) = database(256);
        write_round(&a, 5);
        write_round(&b, 9);
        for _ in 0..3 {
            assert_eq!(round_of(&a.begin_read().unwrap(), 3), 5);
            assert_eq!(round_of(&b.begin_read().unwrap(), 3), 9);
        }
        a.shutdown().unwrap();
        assert_eq!(round_of(&b.begin_read().unwrap(), 3), 9);
        b.shutdown().unwrap();
    }
}

#[test]
fn point_reads_through_visited_leaves_match_plain_reads() {
    fn next(seed: &mut u64) -> u16 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 48) as u16
    }
    // The small pool evicts, and 400 large values give the tree well over 64 leaves' worth of
    // keys at 1,500 bytes each, so the visited set fills and starts over.
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let mut edit = db.begin_write().unwrap();
    for index in (0..400).filter(|index| index % 3 == 0) {
        edit.delete(&miss_key(index)).unwrap();
    }
    edit.commit().unwrap();

    let mut seed = 91;
    for round in 0..6u16 {
        let tx = db.begin_read().unwrap();
        let mut near = LeafSet::default();
        for step in 0..1_000u16 {
            // Random keys, including keys past both ends and deleted keys.
            let at = next(&mut seed) % 420;
            let key = miss_key(at);
            let plain = tx.with_value(&key, <[u8]>::to_vec).unwrap();
            let through = tx.with_value_near(&mut near, &key, <[u8]>::to_vec).unwrap();
            assert_eq!(through, plain, "round {round} key {at}");
            if step % 250 == 125 {
                // Later commits split, shrink and reuse pages under this snapshot.
                let mut other = db.begin_write().unwrap();
                for index in 0..400 {
                    if (index + round + step / 250) % 3 == 0 {
                        other.delete(&miss_key(index)).unwrap();
                    } else {
                        other.put(&miss_key(index), &[round as u8; 1500]).unwrap();
                    }
                }
                other.commit().unwrap();
            }
        }
    }
}

#[test]
fn point_reads_through_visited_leaves_stop_after_an_engine_failure() {
    let (main, wal, start) = files();
    let db = missing_reads_database(&main, &wal, start);
    let tx = db.begin_read().unwrap();
    let mut near = LeafSet::default();
    assert!(
        tx.with_value_near(&mut near, &miss_key(7), |_| ())
            .unwrap()
            .is_some()
    );
    db.shared.read.failed.store(true, Ordering::Release);
    assert!(tx.with_value_near(&mut near, &miss_key(7), |_| ()).is_err());
}

/// ADR 0026: reads skip the key-order and layout checks by default; writes, `verify` and
/// `check_pages_on_read` still refuse a checksum-valid leaf whose keys are out of order.
#[test]
fn a_misordered_page_is_refused_by_writes_verify_and_full_read_checks() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        4096,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let key = |index: u32| format!("key-{index:05}").into_bytes();
    let mut edit = db.begin_write().unwrap();
    for index in 0..2000_u32 {
        edit.put(&key(index), &[(index % 251) as u8; 40]).unwrap();
    }
    edit.commit().unwrap();
    let root = db.shared.read.btree.root();
    db.shutdown().unwrap();

    // Find a leaf other than the root, swap its first two directory slots and reseal the page,
    // so only its key order is wrong.
    let mut bytes = std::fs::read(&main.path).unwrap();
    let (offset, page, first_key): (usize, PageRef, Vec<u8>) = (0..bytes.len() / PAGE_SIZE)
        .find_map(|slot| {
            let id = PageId::new(slot as u64 + 1)?;
            let offset = slot * PAGE_SIZE;
            let decoded =
                crate::format::decode_slot(&bytes[offset..offset + PAGE_SIZE], id).ok()?;
            let payload = decoded.payload?;
            let leaf = id != root.id() && payload.first() == Some(&1);
            let node = Node::decode(payload).ok().filter(|_| leaf)?;
            let first = node.key_for_tests(0);
            Some((offset, PageRef::from_parts(id, decoded.generation), first))
        })
        .expect("a non-root leaf");
    let mut payload = crate::format::decode_page(
        &bytes[offset..offset + PAGE_SIZE],
        page.id(),
        page.generation(),
    )
    .unwrap()
    .payload
    .to_vec();
    // Layout 0 slots are 4 bytes after the area header; a compact leaf's are 2 bytes after
    // its prefix.
    let area = crate::btree::NODE_HEADER_SIZE_FOR_TESTS;
    let (directory, width) = if payload[area + 4] == 1 {
        (
            area + crate::slotted::HEADER_SIZE + usize::from(payload[area + 5]),
            2,
        )
    } else {
        (area + crate::slotted::HEADER_SIZE, 4)
    };
    let (first, second) = payload[directory..directory + 2 * width].split_at_mut(width);
    first.swap_with_slice(second);
    let image = crate::format::encode_page(page.id(), page.generation(), &payload).unwrap();
    bytes[offset..offset + PAGE_SIZE].copy_from_slice(&image);
    std::fs::write(&main.path, &bytes).unwrap();

    let open = |config: TransactionConfig| {
        let tree = WalTree::open_with(
            &main.path,
            &wal.path,
            4096,
            start,
            VerifyOnOpen::AfterUncleanShutdown,
        )
        .unwrap();
        assert!(tree.open_timings().unwrap().fast_path);
        Database::from_tree(tree, config).unwrap()
    };

    // A default read stays inside the page and returns without an error.
    let db = open(TransactionConfig::default());
    let read = db.begin_read().unwrap();
    assert!(read.get(&first_key).is_ok());
    drop(read);
    // A write that touches the leaf decodes it with every check and refuses it.
    let mut edit = db.begin_write().unwrap();
    edit.put(&first_key, b"changed").unwrap();
    assert!(edit.commit().is_err());
    // Joins the commit thread, so the files are released before the next open.
    let _ = db.shutdown();

    let db = open(TransactionConfig::default());
    assert!(db.verify().is_err());
    let _ = db.shutdown();

    let db = open(TransactionConfig {
        check_pages_on_read: true,
        ..TransactionConfig::default()
    });
    let read = db.begin_read().unwrap();
    assert!(read.get(&first_key).is_err());
}

#[test]
fn an_oversized_reader_cache_is_refused_by_create_and_open() {
    let (main, wal, start) = files();
    let huge = TransactionConfig {
        reader_cache_pages: usize::MAX,
        ..TransactionConfig::default()
    };
    assert!(matches!(
        Database::create(&main.path, &wal.path, 128, start, huge),
        Err(DatabaseError::TransactionLimit)
    ));
    let largest = TransactionConfig {
        reader_cache_pages: MAX_READER_CACHE_PAGES,
        ..TransactionConfig::default()
    };
    let db = Database::create(&main.path, &wal.path, 128, start, largest).unwrap();
    let mut edit = db.begin_write().unwrap();
    edit.put(b"k", b"v").unwrap();
    edit.commit().unwrap();
    assert_eq!(db.begin_read().unwrap().get(b"k").unwrap().unwrap(), b"v");
    db.shutdown().unwrap();
    assert!(matches!(
        Database::open(&main.path, &wal.path, 128, start, huge),
        Err(DatabaseError::TransactionLimit)
    ));
}

fn one_flush(commits: u32, delay: std::time::Duration) -> TransactionConfig {
    TransactionConfig {
        checkpoint: CheckpointPolicy::MANUAL,
        one_flush_commit: Some(AnchorLag { commits, delay }),
        ..TransactionConfig::default()
    }
}

#[test]
fn zero_one_flush_lag_is_rejected() {
    let (main, wal, start) = files();
    assert!(matches!(
        Database::create(
            &main.path,
            &wal.path,
            64,
            start,
            one_flush(0, std::time::Duration::ZERO)
        ),
        Err(DatabaseError::InvalidAnchorLag)
    ));
}

#[test]
fn one_flush_commit_records_the_boundary_after_its_delay() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        one_flush(1000, std::time::Duration::from_millis(2)),
    )
    .unwrap();
    for key in 0..3_u8 {
        let mut writer = db.begin_write().unwrap();
        writer.put(&[b'k', key], b"value").unwrap();
        writer.commit().unwrap();
    }
    // The worker records the boundary once no command arrives for the delay.
    let stats = settled(&db, |stats| stats.delayed_anchors >= 1);
    assert!(stats.delayed_anchors >= 1, "{stats:?}");
    assert_eq!(stats.failures, 0);
    crash(db);
    let tree = WalTree::open(&main.path, &wal.path, 64, start).unwrap();
    for key in 0..3_u8 {
        assert_eq!(
            tree.get(&[b'k', key]).unwrap().as_deref(),
            Some(b"value".as_slice())
        );
    }
}

#[test]
fn one_flush_commits_survive_a_stop_without_shutdown() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        one_flush(1000, std::time::Duration::from_secs(3600)),
    )
    .unwrap();
    let mut sequences = Vec::new();
    for key in 0..5_u8 {
        let mut writer = db.begin_write().unwrap();
        writer.put(&[b'k', key], &[key; 100]).unwrap();
        sequences.push(writer.commit().unwrap().commit_sequence.unwrap());
    }
    crash(db);
    let db = Database::open(
        &main.path,
        &wal.path,
        64,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let read = db.begin_read().unwrap();
    assert_eq!(read.commit_sequence(), *sequences.last().unwrap());
    for key in 0..5_u8 {
        assert_eq!(read.get(&[b'k', key]).unwrap().unwrap(), vec![key; 100]);
    }
}

#[test]
fn an_idle_database_commits_on_the_calling_thread() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        policy(CheckpointPolicy::MANUAL),
    )
    .unwrap();
    // The first commit starts the worker and goes through it.
    for i in 0..20u32 {
        put(&db, &i.to_be_bytes(), b"value");
    }
    let stats = db.stats().unwrap();
    assert!(stats.caller_commits >= 18, "{}", stats.caller_commits);
    assert_eq!(stats.commit_sequence, 20);
    // Maintenance still goes through the worker, in order with the commits.
    db.checkpoint().unwrap();
    put(&db, b"after", b"checkpoint");
    db.shutdown().unwrap();
    let reopened = Database::open(
        &main.path,
        &wal.path,
        256,
        start,
        policy(CheckpointPolicy::MANUAL),
    )
    .unwrap();
    let reader = reopened.begin_read().unwrap();
    for i in 0..20u32 {
        assert_eq!(reader.get(&i.to_be_bytes()).unwrap().unwrap(), b"value");
    }
    assert_eq!(reader.get(b"after").unwrap().unwrap(), b"checkpoint");
}

#[test]
fn a_conflict_is_reported_the_same_on_the_calling_thread() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        256,
        start,
        policy(CheckpointPolicy::MANUAL),
    )
    .unwrap();
    put(&db, b"k", b"0");
    let mut first = db.begin_write().unwrap();
    let mut second = db.begin_write().unwrap();
    assert_eq!(first.get(b"k").unwrap().unwrap(), b"0");
    assert_eq!(second.get(b"k").unwrap().unwrap(), b"0");
    first.put(b"k", b"1").unwrap();
    second.put(b"k", b"2").unwrap();
    first.commit().unwrap();
    assert!(matches!(second.commit(), Err(DatabaseError::Conflict)));
    assert!(db.stats().unwrap().caller_commits >= 1);
    assert_eq!(db.begin_read().unwrap().get(b"k").unwrap().unwrap(), b"1");
}

#[test]
fn threshold_checkpoints_run_while_threads_commit_on_their_own() {
    let (main, wal, start) = files();
    let config = policy(CheckpointPolicy {
        commits: Some(50),
        ..CheckpointPolicy::MANUAL
    });
    let db = Database::create(&main.path, &wal.path, 4096, start, config).unwrap();
    std::thread::scope(|scope| {
        for thread in 0..4u32 {
            let db = db.clone();
            scope.spawn(move || {
                for i in 0..150u32 {
                    let key = [thread.to_be_bytes(), i.to_be_bytes()].concat();
                    put(&db, &key, &[thread as u8; 24]);
                }
            });
        }
    });
    let stats = settled(&db, |stats| stats.commits_since < 50);
    assert!(stats.automatic >= 10, "{stats:?}");
    assert!(stats.commits_since < 50, "{stats:?}");
    assert_eq!(stats.failures, 0);
    assert_eq!(db.stats().unwrap().commit_sequence, 600);
    crash(db);
    let reopened = Database::open(&main.path, &wal.path, 4096, start, config).unwrap();
    let reader = reopened.begin_read().unwrap();
    for thread in 0..4u32 {
        for i in 0..150u32 {
            let key = [thread.to_be_bytes(), i.to_be_bytes()].concat();
            assert_eq!(reader.get(&key).unwrap().unwrap(), [thread as u8; 24]);
        }
    }
}

#[test]
fn a_commit_on_the_calling_thread_wakes_the_worker_for_the_delayed_journal_record() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        one_flush(1000, std::time::Duration::from_millis(2)),
    )
    .unwrap();
    put(&db, b"first", b"through the worker");
    let first = settled(&db, |stats| stats.delayed_anchors >= 1);
    assert_eq!(first.delayed_anchors, 1);
    // The worker is parked with nothing waiting; this commit runs here and must wake it.
    put(&db, b"second", b"on this thread");
    assert!(db.stats().unwrap().caller_commits >= 1);
    let stats = settled(&db, |stats| stats.delayed_anchors >= 2);
    assert_eq!(stats.delayed_anchors, 2, "{stats:?}");
}

/// Deleting every key of a tree of several levels in one transaction empties it, in several
/// orders and key sizes. The check before freeing the pages now runs before the last leaf is
/// taken for the edit (finding 15 of a review, not reproduced here).
#[test]
fn deleting_the_last_keys_in_one_transaction_empties_the_tree() {
    let orders: [fn(u32) -> Vec<u32>; 4] = [
        |n| (0..n).collect(),
        |n| (0..n).rev().collect(),
        |n| (0..n).map(|i| (i * 7919) % n).collect(),
        |n| {
            (0..n)
                .filter(|i| i % 2 == 0)
                .chain((0..n).filter(|i| i % 2 == 1))
                .collect()
        },
    ];
    for (rows, width) in [
        (40_u32, 4),
        (300, 4),
        (2_000, 4),
        (40, 700),
        (200, 1_000),
        (60, 1_024),
        (1_500, 1_024),
        (3_000, 200),
    ] {
        let key = |index: u32| {
            let mut key = vec![b'k'; width];
            key[width - 4..].copy_from_slice(&index.to_be_bytes());
            key
        };
        for (shape, order) in orders.iter().enumerate() {
            let (main, wal, start) = files();
            let db = Database::create(
                &main.path,
                &wal.path,
                4_096,
                start,
                TransactionConfig {
                    max_write_bytes: 8 << 20,
                    max_write_keys: 4_096,
                    ..TransactionConfig::default()
                },
            )
            .unwrap();
            for chunk in (0..rows).collect::<Vec<_>>().chunks(200) {
                let mut seed = db.begin_write().unwrap();
                for &index in chunk {
                    seed.put(&key(index), &[3; 300]).unwrap();
                }
                seed.commit().unwrap();
            }
            db.checkpoint().unwrap();
            let mut edit = db.begin_write().unwrap();
            for index in order(rows) {
                edit.delete(&key(index))
                    .unwrap_or_else(|error| panic!("{rows} rows, order {shape}: {error}"));
            }
            edit.commit()
                .unwrap_or_else(|error| panic!("{rows} rows, order {shape}: {error}"));
            assert_eq!(db.begin_read().unwrap().get(&key(0)).unwrap(), None);
            db.verify().unwrap();
        }
    }
}

/// After a failure the worker of a one-flush database no longer wakes for the journal record
/// it can no longer write: it used to wake for it, skip it and wake again, using a whole core.
#[test]
fn a_failed_one_flush_database_does_not_spin() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        one_flush(1000, std::time::Duration::from_millis(50)),
    )
    .unwrap();
    let mut writer = db.begin_write().unwrap();
    writer.put(b"k", b"value").unwrap();
    writer.commit().unwrap();
    // The failure arrives while the commit's journal record waits for its delay.
    db.shared.read.failed.store(true, Ordering::Release);
    let wakes = || db.shared.read.idle_wakes.load(Ordering::Relaxed);
    std::thread::sleep(std::time::Duration::from_millis(100));
    let before = wakes();
    std::thread::sleep(std::time::Duration::from_millis(200));
    let woke = wakes() - before;
    assert!(woke < 10, "the worker woke {woke} times in 200 ms");
    crash(db);
}

/// A delay too long to add to the clock means the journal record waits for its commit count,
/// a checkpoint or the shutdown. Adding it used to panic the commit thread.
#[test]
fn a_one_flush_delay_too_long_for_the_clock_waits_for_the_count() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        one_flush(3, std::time::Duration::MAX),
    )
    .unwrap();
    for key in 0..7_u8 {
        let mut writer = db.begin_write().unwrap();
        writer.put(&[b'k', key], b"value").unwrap();
        writer.commit().unwrap();
    }
    db.shutdown().unwrap();
    let tree = WalTree::open(&main.path, &wal.path, 64, start).unwrap();
    for key in 0..7_u8 {
        assert_eq!(
            tree.get(&[b'k', key]).unwrap().as_deref(),
            Some(b"value".as_slice())
        );
    }
}

/// A page cache budget too small to use is refused before any file is made, so the corrected
/// call can create the database.
#[test]
fn a_cache_budget_too_small_leaves_no_files() {
    let (main, wal, start) = files();
    let small = TransactionConfig {
        buffer_pool: crate::btree::BufferPoolConfig {
            memory_budget_bytes: 1,
            ..crate::btree::BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    assert!(Database::create(&main.path, &wal.path, 64, start, small).is_err());
    assert!(!main.path.exists());
    let db = Database::create(
        &main.path,
        &wal.path,
        64,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    db.shutdown().unwrap();
}

fn shared_staging_hits(db: &Database) -> u64 {
    db.shared
        .coordinator
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .tree
        .staging_shared_hits()
}

fn page_loads(db: &Database) -> u64 {
    let stats = db.stats().unwrap();
    stats.unlocked_page_loads + stats.locked_page_loads
}

fn shared_key(index: u16) -> [u8; 32] {
    let mut key = [0xab; 32];
    key[..2].copy_from_slice(&index.to_be_bytes());
    key
}

#[test]
fn published_nodes_are_shared_with_readers_and_the_next_writer() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        1024,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut edit = db.begin_write().unwrap();
    for index in 0..300 {
        edit.put(&shared_key(index), &[1; 200]).unwrap();
    }
    edit.commit().unwrap();

    // Reads of the pages the commit wrote use the nodes it shared: at most one page (the
    // one a split moved out of the stage early) is loaded.
    let loads = page_loads(&db);
    let view = db.begin_read().unwrap();
    for index in 0..300 {
        assert_eq!(view.get(&shared_key(index)).unwrap().unwrap(), [1; 200]);
    }
    assert!(
        page_loads(&db) - loads <= 1,
        "{} loads",
        page_loads(&db) - loads
    );
    drop(view);

    // A writer whose own small cache misses takes those committed nodes instead of reading
    // storage, and the values it writes are the ones read back.
    let hits = shared_staging_hits(&db);
    let mut edit = db.begin_write().unwrap();
    for index in (0..300).step_by(7) {
        edit.put(&shared_key(index), &[2; 200]).unwrap();
    }
    edit.commit().unwrap();
    assert!(shared_staging_hits(&db) > hits);
    let view = db.begin_read().unwrap();
    for index in 0..300 {
        let expected = if index % 7 == 0 { 2 } else { 1 };
        assert_eq!(
            view.get(&shared_key(index)).unwrap().unwrap(),
            [expected; 200]
        );
    }
    drop(view);
    db.shutdown().unwrap();
}

#[test]
fn writes_after_lightly_checked_reads_stay_correct() {
    let (main, wal, start) = files();
    let db = Database::create(
        &main.path,
        &wal.path,
        1024,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let mut edit = db.begin_write().unwrap();
    for index in 0..300 {
        edit.put(&shared_key(index), &[1; 200]).unwrap();
    }
    edit.commit().unwrap();
    db.shutdown().unwrap();

    // After a reopen the read cache holds leaves that reads decoded with the lighter checks
    // of ADR 0026. A writer must not take them (write_back's unit test checks the refusal);
    // it reads and checks those pages itself, and the result reads back whole.
    let db = Database::open(
        &main.path,
        &wal.path,
        1024,
        start,
        TransactionConfig::default(),
    )
    .unwrap();
    let view = db.begin_read().unwrap();
    for index in 0..300 {
        view.get(&shared_key(index)).unwrap().unwrap();
    }
    drop(view);
    for round in 0..3u8 {
        let mut edit = db.begin_write().unwrap();
        for index in (u16::from(round)..300).step_by(7) {
            edit.put(&shared_key(index), &[10 + round; 200]).unwrap();
        }
        edit.commit().unwrap();
    }
    let view = db.begin_read().unwrap();
    for index in 0..300u16 {
        let expected = match index % 7 {
            0 => 10,
            1 => 11,
            2 => 12,
            _ => 1,
        };
        assert_eq!(
            view.get(&shared_key(index)).unwrap().unwrap(),
            [expected; 200]
        );
    }
    drop(view);
    db.verify().unwrap();
    db.shutdown().unwrap();
}
