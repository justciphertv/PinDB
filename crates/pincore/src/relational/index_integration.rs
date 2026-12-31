// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Secondary indexes through the relational transaction API.

use super::*;
use crate::{
    database::{DatabaseError, TransactionConfig},
    file_pages::tests::TempFile,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use std::ops::Bound::{self, Excluded, Included, Unbounded};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

struct Files {
    tree: TempFile,
    wal: TempFile,
    start: WalStart,
}

fn files() -> Files {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    Files {
        tree,
        wal,
        start: WalStart {
            identity: WalIdentity {
                database_id: [23; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        },
    }
}

fn create(files: &Files, config: TransactionConfig) -> RelationalDatabase {
    RelationalDatabase::create(&files.tree.path, &files.wal.path, 4096, files.start, config)
        .unwrap()
}

fn open(files: &Files) -> RelationalDatabase {
    RelationalDatabase::open(
        &files.tree.path,
        &files.wal.path,
        4096,
        files.start,
        TransactionConfig::default(),
    )
    .unwrap()
}

/// accounts(id BIGINT PRIMARY KEY, email TEXT NULL, status TEXT, balance BIGINT)
fn accounts() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("email", DataType::Text).nullable(),
            Column::new("status", DataType::Text),
            Column::new("balance", DataType::Int64),
        ],
        vec![0],
    )
    .unwrap()
}

fn row(id: i64, email: Option<&str>, status: &str, balance: i64) -> Vec<Value> {
    vec![
        Value::Int64(id),
        email.map_or(Value::Null, |e| Value::Text(e.into())),
        Value::Text(status.into()),
        Value::Int64(balance),
    ]
}

fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

fn setup(db: &RelationalDatabase) {
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "accounts", accounts()).unwrap();
    tx.commit().unwrap();
}

fn insert(db: &RelationalDatabase, values: &[Value]) -> Result<()> {
    let mut tx = db.begin_write()?;
    tx.open_table("public", "accounts")?.insert(&refs(values))?;
    tx.commit()?;
    Ok(())
}

fn index_id(db: &RelationalDatabase, name: &str) -> IndexId {
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    table.definition().index(name).unwrap().id()
}

/// Rows through an index scan, in index order.
fn scan(
    db: &RelationalDatabase,
    name: &str,
    equal: &[Value],
    lower: Bound<Value>,
    upper: Bound<Value>,
) -> Vec<Vec<Value>> {
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    let id = table.definition().index(name).unwrap().id();
    let Some(mut cursor) = table
        .scan_index(
            id,
            &refs(equal),
            lower.as_ref().map(Value::as_ref),
            upper.as_ref().map(Value::as_ref),
        )
        .unwrap()
    else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    while let Some(row) = cursor.next_row(|_, row| row.to_owned()).unwrap() {
        rows.push(row);
    }
    rows
}

fn verify(db: &RelationalDatabase) -> IndexCheck {
    let read = db.begin_read().unwrap();
    let report = read
        .open_table("public", "accounts")
        .unwrap()
        .verify_indexes()
        .unwrap();
    assert!(report.is_consistent(), "{report:?}");
    report
}

#[test]
fn writes_maintain_indexes_and_scans_match_filters() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    for id in 0..40 {
        let status = ["active", "closed", "frozen"][id as usize % 3];
        let email = (id % 7 != 0).then(|| format!("u{id}@x"));
        insert(&db, &row(id, email.as_deref(), status, id * 10 - 100)).unwrap();
    }
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_balance",
        IndexDefinition::new(vec![3]),
    )
    .unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    tx.commit().unwrap();
    assert_eq!(verify(&db).entries, 120);

    // Updates of indexed and non-indexed columns, key moves, deletes and upserts.
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "accounts").unwrap();
    table
        .update(
            &[ValueRef::Int64(1)],
            &refs(&row(1, Some("u1@x"), "closed", 5)),
        )
        .unwrap();
    table
        .update(
            &[ValueRef::Int64(2)],
            &refs(&row(102, Some("moved@x"), "frozen", 20)),
        )
        .unwrap();
    assert!(table.delete(&[ValueRef::Int64(3)]).unwrap());
    table.upsert(&refs(&row(4, None, "active", 7))).unwrap();
    table
        .upsert(&refs(&row(500, Some("new@x"), "active", 0)))
        .unwrap();
    tx.commit().unwrap();
    verify(&db);

    let all: Vec<Vec<Value>> = {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "accounts").unwrap();
        let mut cursor = table.scan(Included(&[]), Included(&[])).unwrap();
        let mut rows = Vec::new();
        while let Some(row) = cursor.next_row().unwrap() {
            rows.push(row.to_owned().unwrap());
        }
        rows
    };
    let text = |s: &str| Value::Text(s.into());
    let mut want: Vec<_> = all
        .iter()
        .filter(|r| r[2] == text("frozen"))
        .cloned()
        .collect();
    let got = scan(&db, "by_status", &[text("frozen")], Unbounded, Unbounded);
    assert_eq!(got, want, "equality scans return rows in primary-key order");

    want = all
        .iter()
        .filter(|r| matches!(r[3], Value::Int64(b) if (0..=100).contains(&b)))
        .cloned()
        .collect();
    want.sort_by_key(|r| match (&r[3], &r[0]) {
        (Value::Int64(b), Value::Int64(id)) => (*b, *id),
        _ => unreachable!(),
    });
    let got = scan(
        &db,
        "by_balance",
        &[],
        Included(Value::Int64(0)),
        Included(Value::Int64(100)),
    );
    assert_eq!(got, want);
    let below = scan(
        &db,
        "by_balance",
        &[],
        Unbounded,
        Excluded(Value::Int64(-80)),
    );
    // Row 1 moved from -90 to 5, so only row 0 (-100) remains below -80.
    assert_eq!(below, vec![row(0, None, "active", -100)]);

    let got = scan(&db, "by_email", &[text("moved@x")], Unbounded, Unbounded);
    assert_eq!(got, vec![row(102, Some("moved@x"), "frozen", 20)]);
    assert!(scan(&db, "by_email", &[Value::Null], Unbounded, Unbounded).is_empty());
    db.shutdown().unwrap();
}

#[test]
fn unique_indexes_reject_duplicates_but_allow_nulls_and_same_row_rewrites() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    tx.commit().unwrap();
    insert(&db, &row(1, Some("a@x"), "active", 0)).unwrap();
    insert(&db, &row(2, None, "active", 0)).unwrap();
    insert(&db, &row(3, None, "active", 0)).unwrap();
    assert!(matches!(
        insert(&db, &row(4, Some("a@x"), "active", 0)),
        Err(Error::UniqueViolation(name)) if name == "by_email"
    ));

    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "accounts").unwrap();
    // Rewriting the same row with the same value, and moving its key, are not violations.
    table
        .update(
            &[ValueRef::Int64(1)],
            &refs(&row(1, Some("a@x"), "closed", 1)),
        )
        .unwrap();
    table
        .update(
            &[ValueRef::Int64(1)],
            &refs(&row(10, Some("a@x"), "closed", 1)),
        )
        .unwrap();
    assert!(matches!(
        table.update(
            &[ValueRef::Int64(2)],
            &refs(&row(2, Some("a@x"), "active", 0))
        ),
        Err(Error::UniqueViolation(_))
    ));
    // A value freed earlier in the same transaction can be reused.
    table.delete(&[ValueRef::Int64(10)]).unwrap();
    table
        .insert(&refs(&row(11, Some("a@x"), "active", 0)))
        .unwrap();
    // A batch is validated as a whole: an internal duplicate stages nothing.
    let batch = [row(20, Some("b@x"), "x", 0), row(21, Some("b@x"), "x", 0)];
    let refs_batch: Vec<Vec<ValueRef<'_>>> = batch.iter().map(|r| refs(r)).collect();
    assert!(matches!(
        table.insert_batch(refs_batch.iter().map(Vec::as_slice)),
        Err(Error::UniqueViolation(_))
    ));
    assert!(table.get(&[ValueRef::Int64(20)]).unwrap().is_none());
    tx.commit().unwrap();
    verify(&db);
    db.shutdown().unwrap();
}

#[test]
fn unique_checks_reusing_searched_leaves_still_see_every_duplicate() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    tx.commit().unwrap();
    // Long padded emails spread the index and the rows over many more leaves than a
    // transaction keeps searched leaves for.
    let email = |n: i64| format!("{n:06}-{}@x", "p".repeat(200));
    for batch in 0..6 {
        let mut tx = db.begin_write().unwrap();
        let mut table = tx.open_table("public", "accounts").unwrap();
        for id in batch * 500..(batch + 1) * 500 {
            table
                .insert(&refs(&row(id * 2, Some(&email(id * 2)), "a", 0)))
                .unwrap();
        }
        drop(table);
        tx.commit().unwrap();
    }

    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "accounts").unwrap();
    for round in 0..3 {
        for id in (0..3_000).step_by(7) {
            let fresh = id * 2 + 1;
            if round == 0 {
                // Between two committed values: no violation.
                table
                    .insert(&refs(&row(10_000 + fresh, Some(&email(fresh)), "b", 0)))
                    .unwrap();
            }
            // A committed value, a value this transaction inserted, both near the leaves the
            // previous checks searched and far from them.
            for taken in [id * 2, fresh, (id * 2 + 3_001) % 6_000 / 2 * 2] {
                assert!(
                    matches!(
                        table.insert(&refs(&row(50_000 + taken, Some(&email(taken)), "c", 0))),
                        Err(Error::UniqueViolation(name)) if name == "by_email"
                    ),
                    "round {round}, value {taken}"
                );
            }
        }
    }
    // A committed value deleted in this transaction can be taken again.
    table.delete(&[ValueRef::Int64(14)]).unwrap();
    table
        .insert(&refs(&row(99_999, Some(&email(14)), "d", 0)))
        .unwrap();
    drop(table);
    tx.commit().unwrap();
    verify(&db);
    db.shutdown().unwrap();
}

#[test]
fn rollback_and_savepoints_discard_index_changes() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    tx.open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(1, None, "kept", 0)))
        .unwrap();
    tx.with_savepoint(|tx| {
        let mut table = tx.open_table("public", "accounts")?;
        table.insert(&refs(&row(2, None, "dropped", 0)))?;
        table.update(&[ValueRef::Int64(1)], &refs(&row(1, None, "changed", 0)))?;
        Err::<(), _>(Error::LimitExceeded)
    })
    .unwrap_err();
    tx.commit().unwrap();
    let text = |s: &str| Value::Text(s.into());
    assert_eq!(
        scan(&db, "by_status", &[text("kept")], Unbounded, Unbounded).len(),
        1
    );
    assert!(scan(&db, "by_status", &[text("dropped")], Unbounded, Unbounded).is_empty());
    assert!(scan(&db, "by_status", &[text("changed")], Unbounded, Unbounded).is_empty());

    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "accounts")
        .unwrap()
        .delete(&[ValueRef::Int64(1)])
        .unwrap();
    tx.rollback();
    assert_eq!(verify(&db).entries, 1);
    db.shutdown().unwrap();
}

#[test]
fn concurrent_inserts_of_one_unique_value_commit_at_most_once() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    tx.commit().unwrap();
    // Both transactions see no holder of the value in their snapshots.
    let mut first = db.begin_write().unwrap();
    let mut second = db.begin_write().unwrap();
    first
        .open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(1, Some("same@x"), "a", 0)))
        .unwrap();
    second
        .open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(2, Some("same@x"), "a", 0)))
        .unwrap();
    first.commit().unwrap();
    assert!(matches!(
        second.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
    // Non-unique entries of different rows never conflict.
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    tx.commit().unwrap();
    let mut a = db.begin_write().unwrap();
    let mut b = db.begin_write().unwrap();
    a.open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(3, None, "dup", 0)))
        .unwrap();
    b.open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(4, None, "dup", 0)))
        .unwrap();
    a.commit().unwrap();
    b.commit().unwrap();
    verify(&db);
    db.shutdown().unwrap();
}

#[test]
fn index_ddl_conflicts_with_stale_writers_and_concurrent_row_changes() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, None, "a", 0)).unwrap();

    // A writer that loaded the descriptor before the index was published cannot commit
    // rows without entries.
    let mut stale = db.begin_write().unwrap();
    stale
        .open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(2, None, "b", 0)))
        .unwrap();
    let mut ddl = db.begin_write().unwrap();
    ddl.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    ddl.commit().unwrap();
    assert!(matches!(
        stale.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));

    // A single-transaction build conflicts with a row committed after its snapshot.
    let mut ddl = db.begin_write().unwrap();
    ddl.create_index(
        "public",
        "accounts",
        "by_balance",
        IndexDefinition::new(vec![3]),
    )
    .unwrap();
    let mut writer = db.begin_write().unwrap();
    writer
        .open_table("public", "accounts")
        .unwrap()
        .update(&[ValueRef::Int64(1)], &refs(&row(1, None, "a", 99)))
        .unwrap();
    writer.commit().unwrap();
    assert!(matches!(
        ddl.commit(),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
    verify(&db);
    db.shutdown().unwrap();
}

#[test]
fn bounded_build_survives_concurrent_writers_and_publishes_a_consistent_index() {
    let files = files();
    let config = TransactionConfig {
        max_write_keys: 64,
        ..TransactionConfig::default()
    };
    let db = create(&files, config);
    setup(&db);
    for chunk in 0..20 {
        let mut tx = db.begin_write().unwrap();
        let mut table = tx.open_table("public", "accounts").unwrap();
        for id in chunk * 25..(chunk + 1) * 25 {
            table
                .insert(&refs(&row(id, Some(&format!("e{id}")), "s", id % 17)))
                .unwrap();
        }
        tx.commit().unwrap();
    }
    // The single-transaction build cannot fit 500 entries in 64 keys.
    let mut tx = db.begin_write().unwrap();
    assert!(matches!(
        tx.create_index(
            "public",
            "accounts",
            "too_big",
            IndexDefinition::new(vec![3])
        ),
        Err(Error::Storage(DatabaseError::WriteLimit) | Error::LimitExceeded)
    ));
    drop(tx);

    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let db = db.clone();
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut n = 0_i64;
            while !stop.load(Ordering::Relaxed) {
                n += 1;
                let id = n * 7 % 600;
                let mut tx = db.begin_write().unwrap();
                let Ok(mut table) = tx.open_table("public", "accounts") else {
                    continue;
                };
                let result = if n % 3 == 0 {
                    table.delete(&[ValueRef::Int64(id)]).map(|_| ())
                } else {
                    table.upsert(&refs(&row(id, Some(&format!("w{n}")), "s", n % 23)))
                };
                if result.is_ok() {
                    let _ = tx.commit();
                }
            }
            n
        })
    };
    db.create_index(
        "public",
        "accounts",
        "by_balance",
        IndexDefinition::new(vec![3]),
    )
    .unwrap();
    db.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    stop.store(true, Ordering::Relaxed);
    assert!(writer.join().unwrap() > 0);
    let report = verify(&db);
    assert_eq!(report.entries, report.rows * 2);
    {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "accounts").unwrap();
        assert!(table.definition().indexes().iter().all(Index::is_ready));
    }
    db.shutdown().unwrap();
}

#[test]
fn failed_bounded_build_removes_the_index_and_duplicates_are_reported() {
    let files = files();
    let config = TransactionConfig {
        max_write_keys: 16,
        ..TransactionConfig::default()
    };
    let db = create(&files, config);
    setup(&db);
    for id in 0..40 {
        insert(&db, &row(id, None, if id == 33 { "dup" } else { "x" }, id)).unwrap();
    }
    insert(&db, &row(40, None, "dup", 0)).unwrap();
    assert!(matches!(
        db.create_index(
            "public",
            "accounts",
            "by_status",
            IndexDefinition::new(vec![2]).unique()
        ),
        Err(Error::UniqueViolation(_))
    ));
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    assert!(table.definition().indexes().is_empty());
    drop(table);
    drop(read);
    let mut tx = db.begin_write().unwrap();
    let dropped = tx.dropped_indexes(None, 8).unwrap();
    assert_eq!(dropped.len(), 1);
    while tx.purge_dropped_index(dropped[0], 8).unwrap() > 0 {}
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn indexes_persist_across_reopen_and_drops_keep_old_snapshots_readable() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    for id in 0..10 {
        insert(&db, &row(id, Some(&format!("e{id}")), "s", id)).unwrap();
    }
    db.create_index(
        "public",
        "accounts",
        "by_email",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    db.checkpoint().unwrap();
    db.rotate_wal().unwrap();
    insert(&db, &row(10, Some("e10"), "s", 10)).unwrap();
    db.shutdown().unwrap();

    let db = open(&files);
    assert_eq!(verify(&db).entries, 11);
    let old = db.begin_read().unwrap();
    let id = index_id(&db, "by_email");
    let mut tx = db.begin_write().unwrap();
    assert_eq!(tx.drop_index("public", "by_email").unwrap(), id);
    assert!(matches!(
        tx.drop_index("public", "by_email"),
        Err(Error::NotFound)
    ));
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    while tx.purge_dropped_index(id, 4).unwrap() > 0 {}
    tx.commit().unwrap();
    // The older snapshot still sees the index and its entries.
    let table = old.open_table("public", "accounts").unwrap();
    let mut cursor = table
        .scan_index(id, &[ValueRef::Text("e3")], Unbounded, Unbounded)
        .unwrap()
        .unwrap();
    let found = cursor.next_row(|_, row| row.to_owned()).unwrap().unwrap();
    assert_eq!(found[0], Value::Int64(3));
    drop(cursor);
    drop(table);
    drop(old);
    let read = db.begin_read().unwrap();
    assert!(
        read.open_table("public", "accounts")
            .unwrap()
            .definition()
            .indexes()
            .is_empty()
    );
    drop(read);
    db.shutdown().unwrap();
}

#[test]
fn drop_table_retires_its_indexes_and_names() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, Some("a"), "s", 1)).unwrap();
    db.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "accounts").unwrap();
    assert!(matches!(
        tx.index_location("public", "by_status"),
        Err(Error::NotFound)
    ));
    assert_eq!(tx.dropped_indexes(None, 8).unwrap().len(), 1);
    // The name is free again.
    tx.create_table("public", "accounts", accounts()).unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn index_definitions_are_validated() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    let mut tx = db.begin_write().unwrap();
    tx.create_index("public", "accounts", "a", IndexDefinition::new(vec![2]))
        .unwrap();
    assert!(matches!(
        tx.create_index("public", "accounts", "a", IndexDefinition::new(vec![3])),
        Err(Error::AlreadyExists)
    ));
    assert!(matches!(
        tx.create_index("public", "accounts", "pin_x", IndexDefinition::new(vec![3])),
        Err(Error::InvalidName)
    ));
    assert!(matches!(
        tx.create_index("public", "accounts", "b", IndexDefinition::new(vec![9])),
        Err(Error::ColumnOutOfRange)
    ));
    for n in 1..MAX_INDEXES {
        tx.create_index(
            "public",
            "accounts",
            &format!("i{n}"),
            IndexDefinition::new(vec![n % 4]),
        )
        .unwrap();
    }
    assert!(matches!(
        tx.create_index("public", "accounts", "over", IndexDefinition::new(vec![0])),
        Err(Error::LimitExceeded)
    ));
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

/// Both key formats in one build: each persists its format across reopen, enforces
/// uniqueness, and answers the same scans with the same rows, so format 1 is covered even
/// where `test-legacy-formats` is off and format 2 where it is on.
#[test]
fn both_key_formats_persist_and_answer_scans_identically() {
    let defaulted = files();
    let db = create(&defaulted, TransactionConfig::default());
    assert_eq!(db.key_format(), KeyFormat::DEFAULT_NEW);
    db.shutdown().unwrap();

    let ids = [
        i64::MIN,
        -129,
        -128,
        -1,
        0,
        1,
        127,
        128,
        255,
        256,
        65_536,
        i64::MAX,
    ];
    let emails = [
        Some(""),
        Some("a"),
        Some("a\0"),
        Some("a\0b"),
        Some("ab"),
        None,
    ];
    let mut answers = Vec::new();
    for format in [KeyFormat::V1, KeyFormat::V2] {
        let files = files();
        let db = RelationalDatabase::create_with_key_format(
            &files.tree.path,
            &files.wal.path,
            4096,
            files.start,
            TransactionConfig::default(),
            format,
        )
        .unwrap();
        assert_eq!(db.key_format(), format);
        setup(&db);
        let mut tx = db.begin_write().unwrap();
        for (name, definition) in [
            ("by_email", IndexDefinition::new(vec![1]).unique()),
            ("by_status", IndexDefinition::new(vec![2])),
            ("by_status_balance", IndexDefinition::new(vec![2, 3])),
        ] {
            tx.create_index("public", "accounts", name, definition)
                .unwrap();
        }
        tx.commit().unwrap();
        for (n, &id) in ids.iter().enumerate() {
            let email = emails[n % emails.len()].map(|e| format!("{e}{}", n / emails.len()));
            let status = ["", "a", "a\0", "b"][n % 4];
            insert(&db, &row(id, email.as_deref(), status, id.wrapping_mul(3))).unwrap();
        }
        assert!(matches!(
            insert(&db, &row(7, Some("a\u{0}b0"), "b", 0)),
            Err(Error::UniqueViolation(name)) if name == "by_email"
        ));
        db.shutdown().unwrap();

        let db = open(&files);
        assert_eq!(db.key_format(), format);
        assert_eq!(verify(&db).entries, 3 * ids.len() as u64);
        let text = |s: &str| Value::Text(s.into());
        let mut answer = Vec::new();
        for status in ["", "a", "a\0", "b", "c"] {
            answer.push(scan(
                &db,
                "by_status",
                &[text(status)],
                Unbounded,
                Unbounded,
            ));
        }
        answer.push(scan(
            &db,
            "by_email",
            &[],
            Included(text("a")),
            Excluded(text("ab")),
        ));
        answer.push(scan(
            &db,
            "by_email",
            &[text("a\0b0")],
            Unbounded,
            Unbounded,
        ));
        answer.push(scan(&db, "by_email", &[], Unbounded, Included(text(""))));
        answer.push(scan(
            &db,
            "by_status_balance",
            &[text("a")],
            Excluded(Value::Int64(-3)),
            Included(Value::Int64(i64::MAX)),
        ));
        answer.push(scan(
            &db,
            "by_status_balance",
            &[],
            Included(text("a")),
            Unbounded,
        ));
        db.shutdown().unwrap();
        answers.push(answer);
    }
    assert!(answers[0].iter().any(|rows| !rows.is_empty()));
    assert_eq!(answers[0], answers[1], "formats disagree");
}

/// A unique lookup by point reads returns exactly the rows a scan with the same values would,
/// in both key formats: text values that are prefixes or extensions of stored ones (format 2
/// leaves the last unique text component unterminated), NULL, missing values, and a
/// two-column unique index.
#[test]
fn unique_point_reads_match_unique_scans() {
    let emails = ["", "a", "a\0", "a\0b", "ab", "b"];
    for format in [KeyFormat::V1, KeyFormat::V2] {
        let files = files();
        let db = RelationalDatabase::create_with_key_format(
            &files.tree.path,
            &files.wal.path,
            4096,
            files.start,
            TransactionConfig::default(),
            format,
        )
        .unwrap();
        setup(&db);
        let mut tx = db.begin_write().unwrap();
        for (name, definition) in [
            ("by_email", IndexDefinition::new(vec![1]).unique()),
            (
                "by_status_balance",
                IndexDefinition::new(vec![2, 3]).unique(),
            ),
        ] {
            tx.create_index("public", "accounts", name, definition)
                .unwrap();
        }
        tx.commit().unwrap();
        for (n, email) in emails.iter().enumerate() {
            let id = i64::try_from(n).unwrap();
            insert(&db, &row(id, Some(email), ["a", "a\0", "b"][n % 3], id * 3)).unwrap();
        }
        insert(&db, &row(100, None, "a", 1)).unwrap();
        insert(&db, &row(101, None, "a", 2)).unwrap();

        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "accounts").unwrap();
        let point = |name: &str, equal: &[Value]| {
            let id = table.definition().index(name).unwrap().id();
            table
                .with_unique_row(id, &refs(equal), |row| row.to_owned())
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>()
        };
        let text = |s: &str| Value::Text(s.into());
        let mut probes: Vec<Vec<Value>> = emails.iter().map(|e| vec![text(e)]).collect();
        probes.extend([vec![text("a\0\0")], vec![text("c")], vec![Value::Null]]);
        let mut found = 0;
        for probe in &probes {
            let rows = point("by_email", probe);
            assert_eq!(
                rows,
                scan(&db, "by_email", probe, Unbounded, Unbounded),
                "{format:?} {probe:?}"
            );
            found += rows.len();
        }
        assert_eq!(found, emails.len());
        for status in ["a", "a\0", "b", "c"] {
            for balance in [0, 1, 3, 6, 9, 12, 15, 16] {
                let probe = [text(status), Value::Int64(balance)];
                assert_eq!(
                    point("by_status_balance", &probe),
                    scan(&db, "by_status_balance", &probe, Unbounded, Unbounded),
                    "{format:?} {probe:?}"
                );
            }
        }
        assert!(point("by_status_balance", &[text("a"), Value::Null]).is_empty());
        assert!(matches!(
            table.with_unique_row(
                table.definition().index("by_email").unwrap().id(),
                &[],
                |row| row.to_owned()
            ),
            Err(Error::FieldCount)
        ));
        drop(table);
        drop(read);
        db.shutdown().unwrap();
    }
}

/// A writer that starts while a schema change is being published, on a thread that opened
/// the table before it, uses the new descriptor. The commit is paused once new snapshots can
/// start at it and before its pages are written.
#[test]
fn writer_starting_during_an_index_publication_sees_the_index() {
    use std::sync::mpsc::{channel, sync_channel};
    use std::time::Duration;
    const WAIT: Duration = Duration::from_secs(10);
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, None, "a", 0)).unwrap();

    // The writer thread validates the descriptor without the index first.
    let (go, wait_go) = channel::<()>();
    let (opened, wait_opened) = channel::<()>();
    let writer = {
        let db = db.clone();
        std::thread::spawn(move || {
            let mut tx = db.begin_write().unwrap();
            tx.open_table("public", "accounts").unwrap();
            drop(tx);
            opened.send(()).unwrap();
            wait_go.recv().unwrap();
            let mut tx = db.begin_write().unwrap();
            let mut table = tx.open_table("public", "accounts").unwrap();
            opened.send(()).unwrap();
            table.insert(&refs(&row(2, None, "b", 0))).unwrap();
            tx.commit().map(|_| ())
        })
    };
    wait_opened.recv_timeout(WAIT).unwrap();

    let (arrived, wait_arrived) = sync_channel(1);
    let (resume, release) = sync_channel::<()>(1);
    db.storage().set_gated_hook(move |settled| {
        if settled {
            arrived.send(()).unwrap();
            release.recv().unwrap();
        }
    });
    let ddl = {
        let db = db.clone();
        std::thread::spawn(move || {
            let mut tx = db.begin_write().unwrap();
            tx.create_index(
                "public",
                "accounts",
                "by_status",
                IndexDefinition::new(vec![2]),
            )
            .unwrap();
            tx.commit().map(|_| ())
        })
    };
    wait_arrived.recv_timeout(WAIT).unwrap();
    go.send(()).unwrap();
    // A writer that has to read the catalog waits for the publication, so it may not get here
    // until the commit resumes.
    let _ = wait_opened.recv_timeout(Duration::from_millis(500));
    resume.send(()).unwrap();
    ddl.join().unwrap().unwrap();
    writer.join().unwrap().unwrap();
    let report = verify(&db);
    assert_eq!(report.rows, 2);
    assert_eq!(report.entries, 2);
    db.shutdown().unwrap();
}

/// Changing a row that a unique index build has not reached does not remove the entry that
/// another row holds for the old value.
#[test]
fn unique_build_keeps_an_entry_another_row_holds() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, Some("same"), "s", 0)).unwrap();
    insert(&db, &row(2, Some("same"), "s", 0)).unwrap();

    // Register the index and fill the entry of row 1 only, as a bounded build does.
    let mut tx = db.begin_write().unwrap();
    let (table_id, id) = tx
        .register_index(
            "public",
            "accounts",
            "by_email",
            IndexDefinition::new(vec![1]).unique(),
            false,
            IndexState::Building,
        )
        .unwrap();
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    let descriptor = catalog::table_by_id(tx.storage(), db.descriptor_cache(), table_id).unwrap();
    let index = descriptor.index_by_id(id).unwrap().clone();
    let (_, next) = tx
        .backfill(&descriptor, &index, None, 1, usize::MAX)
        .unwrap();
    assert!(next.is_some());
    tx.commit().unwrap();

    // Row 2 has no entry yet. Its old value's entry belongs to row 1.
    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "accounts")
        .unwrap()
        .update(&[ValueRef::Int64(2)], &refs(&row(2, Some("other"), "s", 0)))
        .unwrap();
    tx.commit().unwrap();

    // The build goes on from where it stopped, as a bounded build does.
    let mut after = next;
    while let Some(key) = after {
        let mut tx = db.begin_write().unwrap();
        after = tx
            .backfill(&descriptor, &index, Some(key), 1, usize::MAX)
            .unwrap()
            .1;
        tx.commit().unwrap();
    }
    let mut tx = db.begin_write().unwrap();
    tx.finish_index(table_id, id).unwrap();
    tx.commit().unwrap();
    let report = verify(&db);
    assert_eq!((report.rows, report.entries), (2, 2));
    assert!(matches!(
        insert(&db, &row(3, Some("same"), "s", 0)),
        Err(Error::UniqueViolation(_))
    ));
    db.shutdown().unwrap();
}

/// The reverse of the case above: a row the build has not reached leaves the entry for its old
/// value to the row that holds it, then that row lets the entry go and a build step, which still
/// sees the old value, gives the entry to the first row. Committing the change after that must
/// conflict: otherwise the finished index names the row for a value it no longer has.
#[test]
fn unique_build_entry_left_to_another_row_is_read_by_the_change() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, Some("same"), "s", 0)).unwrap();
    insert(&db, &row(2, Some("same"), "s", 0)).unwrap();

    let mut tx = db.begin_write().unwrap();
    let (table_id, id) = tx
        .register_index(
            "public",
            "accounts",
            "by_email",
            IndexDefinition::new(vec![1]).unique(),
            false,
            IndexState::Building,
        )
        .unwrap();
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    let descriptor = catalog::table_by_id(tx.storage(), db.descriptor_cache(), table_id).unwrap();
    let index = descriptor.index_by_id(id).unwrap().clone();
    let (_, next) = tx
        .backfill(&descriptor, &index, None, 1, usize::MAX)
        .unwrap();
    tx.commit().unwrap();
    // The unfinished index has its name, and both kinds of transaction say it is not ready.
    let building = Some(("accounts".to_owned(), IndexState::Building));
    let read = db.begin_read().unwrap();
    assert_eq!(read.index_status("public", "by_email").unwrap(), building);
    drop(read);
    let tx = db.begin_write().unwrap();
    assert_eq!(tx.index_status("public", "by_email").unwrap(), building);
    assert_eq!(tx.index_status("public", "missing").unwrap(), None);
    drop(tx);

    // Row 2 moves away from "same", whose entry is row 1's: nothing is written for it.
    let mut change = db.begin_write().unwrap();
    change
        .open_table("public", "accounts")
        .unwrap()
        .update(&[ValueRef::Int64(2)], &refs(&row(2, Some("other"), "s", 0)))
        .unwrap();
    // Meanwhile row 1 goes, and the build reaches row 2, which it still sees as "same".
    let mut tx = db.begin_write().unwrap();
    assert!(
        tx.open_table("public", "accounts")
            .unwrap()
            .delete(&[ValueRef::Int64(1)])
            .unwrap()
    );
    tx.commit().unwrap();
    let mut after = next;
    while let Some(key) = after {
        let mut tx = db.begin_write().unwrap();
        after = tx
            .backfill(&descriptor, &index, Some(key), 1, usize::MAX)
            .unwrap()
            .1;
        tx.commit().unwrap();
    }
    assert!(
        matches!(
            change.commit(),
            Err(Error::Storage(DatabaseError::Conflict))
        ),
        "the change read the entry the build then gave to row 2"
    );

    // Retried on the current state, the change moves the entry with the row.
    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "accounts")
        .unwrap()
        .update(&[ValueRef::Int64(2)], &refs(&row(2, Some("other"), "s", 0)))
        .unwrap();
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.finish_index(table_id, id).unwrap();
    tx.commit().unwrap();
    let report = verify(&db);
    assert_eq!((report.rows, report.entries), (1, 1));
    assert_eq!(
        db.begin_read()
            .unwrap()
            .index_status("public", "by_email")
            .unwrap(),
        Some(("accounts".to_owned(), IndexState::Ready))
    );
    insert(&db, &row(3, Some("same"), "s", 0)).unwrap();
    db.shutdown().unwrap();
}

/// An index worked out against one table is not built on another that replaced it under the
/// same name: the column numbers would point at different columns.
#[test]
fn create_index_on_refuses_a_table_replaced_since() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, Some("a@x"), "s", 0)).unwrap();
    let id = |db: &RelationalDatabase| {
        let read = db.begin_read().unwrap();
        read.open_table("public", "accounts")
            .unwrap()
            .descriptor()
            .id()
            .get()
    };
    let planned = id(&db);

    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "accounts").unwrap();
    tx.create_table("public", "accounts", accounts()).unwrap();
    tx.commit().unwrap();

    assert!(matches!(
        db.create_index_on(
            "public",
            "accounts",
            planned,
            "by_email",
            IndexDefinition::new(vec![1])
        ),
        Err(Error::Storage(DatabaseError::Conflict))
    ));
    let read = db.begin_read().unwrap();
    assert_eq!(read.index_status("public", "by_email").unwrap(), None);
    drop(read);
    let current = id(&db);
    assert_ne!(current, planned);
    db.create_index_on(
        "public",
        "accounts",
        current,
        "by_email",
        IndexDefinition::new(vec![1]),
    )
    .unwrap();
    assert_eq!(verify(&db).entries, 0);
    db.shutdown().unwrap();
}

/// A failed index build inside a caller's transaction leaves nothing behind, even if the
/// caller commits.
#[test]
fn failed_create_index_in_a_transaction_is_not_kept() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, None, "dup", 0)).unwrap();
    insert(&db, &row(2, None, "dup", 0)).unwrap();

    let mut tx = db.begin_write().unwrap();
    assert!(matches!(
        tx.create_index(
            "public",
            "accounts",
            "by_status",
            IndexDefinition::new(vec![2]).unique()
        ),
        Err(Error::UniqueViolation(_))
    ));
    tx.open_table("public", "accounts")
        .unwrap()
        .insert(&refs(&row(3, None, "c", 0)))
        .unwrap();
    tx.commit().unwrap();

    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    assert!(table.definition().indexes().is_empty());
    assert!(read.index_table("public", "by_status").unwrap().is_none());
    drop(table);
    drop(read);
    // The name is free again.
    let mut tx = db.begin_write().unwrap();
    tx.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2]),
    )
    .unwrap();
    tx.commit().unwrap();
    assert_eq!(verify(&db).entries, 3);
    db.shutdown().unwrap();
}

#[test]
fn bounded_build_steps_stay_within_the_byte_limit() {
    // Each unique entry is a 600-byte key and a 600-byte primary-key value, so 1,024 rows of
    // entries do not fit in the default 1 MiB write set.
    let files = files();
    let db = create(&files, TransactionConfig::default());
    let mut tx = db.begin_write().unwrap();
    let wide = TableDefinition::new(
        vec![
            Column::new("id", DataType::Text),
            Column::new("code", DataType::Text),
        ],
        vec![0],
    )
    .unwrap();
    tx.create_table("public", "wide", wide).unwrap();
    tx.commit().unwrap();
    let rows = 1200;
    let text = |prefix: char, n: usize| format!("{prefix}{n:05}{}", "x".repeat(594));
    for chunk in (0..rows).collect::<Vec<_>>().chunks(200) {
        let mut tx = db.begin_write().unwrap();
        let mut table = tx.open_table("public", "wide").unwrap();
        for &n in chunk {
            let values = [Value::Text(text('k', n)), Value::Text(text('c', n))];
            table.insert(&refs(&values)).unwrap();
        }
        drop(table);
        tx.commit().unwrap();
    }
    db.create_index(
        "public",
        "wide",
        "wide_code",
        IndexDefinition::new(vec![1]).unique(),
    )
    .unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "wide").unwrap();
    let index = table.definition().index("wide_code").unwrap();
    assert_eq!(index.state(), IndexState::Ready);
    let report = table.verify_indexes().unwrap();
    assert!(report.is_consistent(), "{report:?}");
    let id = index.id();
    let mut cursor = table
        .scan_index(id, &[], Bound::Unbounded, Bound::Unbounded)
        .unwrap()
        .unwrap();
    let mut seen = 0;
    while cursor.next_row(|_, _| Ok(())).unwrap().is_some() {
        seen += 1;
    }
    assert_eq!(seen, rows);
}

#[test]
fn index_keys_that_reach_the_size_limit_part_way_are_refused() {
    // Every length of the first column around the key limit, so that some row's entry reaches
    // the limit exactly before the second column is added. Each row is stored or refused with
    // KeyTooLarge; none may panic.
    let files = files();
    let db = create(&files, TransactionConfig::default());
    let mut tx = db.begin_write().unwrap();
    let pair = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("x", DataType::Text).nullable(),
            Column::new("y", DataType::Text).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    tx.create_table("public", "pair", pair).unwrap();
    tx.create_index(
        "public",
        "pair",
        "pair_xy",
        IndexDefinition::new(vec![1, 2]),
    )
    .unwrap();
    tx.commit().unwrap();
    let (mut stored, mut refused) = (0, 0);
    for (id, len) in (980..1040).enumerate() {
        let values = [
            Value::Int64(id as i64),
            Value::Text("x".repeat(len)),
            Value::Text("y".into()),
        ];
        let mut tx = db.begin_write().unwrap();
        match tx
            .open_table("public", "pair")
            .unwrap()
            .insert(&refs(&values))
        {
            Ok(()) => {
                tx.commit().unwrap();
                stored += 1;
            }
            Err(Error::KeyTooLarge) => refused += 1,
            Err(error) => panic!("length {len}: {error:?}"),
        }
    }
    assert!(
        stored > 0 && refused > 0,
        "{stored} stored, {refused} refused"
    );
}

#[test]
fn verification_finds_a_row_stored_under_another_key() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    let mut tx = db.begin_write().unwrap();
    let named = TableDefinition::new(
        vec![
            Column::new("name", DataType::Text),
            Column::new("v", DataType::Int64),
        ],
        vec![0],
    )
    .unwrap();
    tx.create_table("public", "named", named).unwrap();
    tx.open_table("public", "named")
        .unwrap()
        .insert(&[ValueRef::Text("a"), ValueRef::Int64(1)])
        .unwrap();
    tx.commit().unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "named").unwrap();
    let a = table.prepare_key(&[ValueRef::Text("a")]).unwrap();
    let b = table.prepare_key(&[ValueRef::Text("b")]).unwrap();
    drop(table);
    drop(read);
    // Move row "a", whose stored bytes hold its own name, under the key of "b".
    let mut tx = db.begin_write().unwrap();
    let storage = tx.storage_mut_for_test();
    let bytes = storage.get(a.as_bytes()).unwrap().unwrap();
    storage.delete_reserved(a.as_bytes()).unwrap();
    storage.put_reserved(b.as_bytes(), &bytes).unwrap();
    tx.commit().unwrap();
    // An index built afterwards agrees with the key, so only the row itself shows the damage.
    db.create_index("public", "named", "named_v", IndexDefinition::new(vec![1]))
        .unwrap();
    let read = db.begin_read().unwrap();
    let report = read
        .open_table("public", "named")
        .unwrap()
        .verify_indexes()
        .unwrap();
    assert_eq!(report.misplaced, 1, "{report:?}");
    assert!(!report.is_consistent());
}

#[test]
fn analyze_counts_rows_nulls_and_distinct_prefixes() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    db.create_index(
        "public",
        "accounts",
        "by_status",
        IndexDefinition::new(vec![2, 3]),
    )
    .unwrap();
    for batch in 0..10_i64 {
        let mut tx = db.begin_write().unwrap();
        let mut table = tx.open_table("public", "accounts").unwrap();
        for id in batch * 300..(batch + 1) * 300 {
            let email = (id % 3 != 0).then(|| format!("user{id}@example.com"));
            let status = ["new", "open", "closed"][(id % 3) as usize];
            table
                .insert(&refs(&row(id, email.as_deref(), status, id % 10)))
                .unwrap();
        }
        drop(table);
        tx.commit().unwrap();
    }
    // Nothing until ANALYZE runs.
    {
        let read = db.begin_read().unwrap();
        let table = read.open_table("public", "accounts").unwrap();
        assert!(read.statistics(table.definition()).is_none());
    }
    let stats = db.analyze("public", "accounts", &|| false).unwrap();
    assert_eq!(stats.rows(), 3_000);
    let email = stats.column(1).unwrap();
    assert_eq!(email.nulls(), 1_000);
    assert!(
        (1_900..=2_100).contains(&email.distinct()),
        "{}",
        email.distinct()
    );
    let status = stats.column(2).unwrap();
    assert_eq!(status.distinct(), 3);
    let open = status.equal_rows(ValueRef::Text("open"));
    assert!((900.0..=1_100.0).contains(&open), "{open}");
    assert_eq!(stats.primary_key().distinct(1), Some(3_000));
    let index = stats.index(index_id(&db, "by_status")).unwrap();
    assert_eq!(index.distinct(1), Some(3));
    // status and balance: id % 3 and id % 10 give 30 pairs.
    assert_eq!(index.distinct(2), Some(30));
    assert_eq!(index.rows(2), Some(3_000));

    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    assert_eq!(
        read.statistics(table.definition()).as_deref(),
        Some(&*stats)
    );
    // A cancelled pass stops with an error and keeps the earlier statistics.
    drop(table);
    drop(read);
    assert!(matches!(
        db.analyze("public", "accounts", &|| true),
        Err(Error::Cancelled)
    ));
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    assert!(read.statistics(table.definition()).is_some());
    db.forget_statistics(table.definition().id());
    assert!(read.statistics(table.definition()).is_none());
}

#[test]
fn statistics_stop_applying_when_the_columns_change() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, None, "new", 5)).unwrap();
    db.analyze("public", "accounts", &|| false).unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.add_column(
        "public",
        "accounts",
        Column::new("note", DataType::Text).nullable(),
    )
    .unwrap();
    tx.commit().unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "accounts").unwrap();
    assert!(read.statistics(table.definition()).is_none());
}

/// Several indexes built on one table at once: each build's last step and cleanup conflict
/// with the others' schema changes and are retried, so every build finishes and none is left
/// `Building` with its name taken.
#[test]
fn indexes_built_on_one_table_at_once_all_finish() {
    let files = files();
    let db = Arc::new(create(&files, TransactionConfig::default()));
    setup(&db);
    for id in 0..200 {
        insert(&db, &row(id, Some(&format!("{id}@x")), "s", id)).unwrap();
    }
    let mut names = Vec::new();
    for round in 0..6 {
        let handles: Vec<_> = (0..6)
            .map(|thread| {
                let db = Arc::clone(&db);
                std::thread::spawn(move || {
                    let name = format!("by_{round}_{thread}");
                    let column = 1 + thread % 3;
                    db.create_index(
                        "public",
                        "accounts",
                        &name,
                        IndexDefinition::new(vec![column]),
                    )
                    .map(|_| name)
                })
            })
            .collect();
        for handle in handles {
            let name = handle
                .join()
                .unwrap()
                .unwrap_or_else(|error| panic!("{error}"));
            let read = db.begin_read().unwrap();
            let status = read.index_status("public", &name).unwrap();
            assert!(
                matches!(status, Some((_, IndexState::Ready))),
                "{name}: {status:?}"
            );
            drop(read);
            names.push(name);
        }
        verify(&db);
        for name in names.drain(..) {
            let mut tx = db.begin_write().unwrap();
            tx.drop_index("public", &name).unwrap();
            tx.commit().unwrap();
        }
    }
    verify(&db);
}

/// While a unique index is built over two rows that hold one value, its entry names only one
/// of them: the check counts the other as not built yet, not as damage.
#[test]
fn verify_during_a_unique_build_counts_shared_values_as_unbuilt() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    setup(&db);
    insert(&db, &row(1, Some("same"), "s", 0)).unwrap();
    insert(&db, &row(2, Some("same"), "s", 0)).unwrap();
    let mut tx = db.begin_write().unwrap();
    let (table_id, id) = tx
        .register_index(
            "public",
            "accounts",
            "by_email",
            IndexDefinition::new(vec![1]).unique(),
            false,
            IndexState::Building,
        )
        .unwrap();
    tx.commit().unwrap();
    let mut tx = db.begin_write().unwrap();
    let descriptor = catalog::table_by_id(tx.storage(), db.descriptor_cache(), table_id).unwrap();
    let index = descriptor.index_by_id(id).unwrap().clone();
    tx.backfill(&descriptor, &index, None, 1, usize::MAX)
        .unwrap();
    tx.commit().unwrap();
    let report = verify(&db);
    assert_eq!((report.rows, report.unbuilt), (2, 1), "{report:?}");
}

/// ANALYZE takes effect on a table with a NaN default, and a dropped table's statistics are
/// not kept.
#[test]
fn statistics_follow_nan_defaults_and_dropped_tables() {
    let files = files();
    let db = create(&files, TransactionConfig::default());
    let mut tx = db.begin_write().unwrap();
    tx.create_table(
        "public",
        "readings",
        TableDefinition::new(
            vec![
                Column::new("id", DataType::Int64),
                Column::new("value", DataType::Float64).with_default(Value::Float64(f64::NAN)),
            ],
            vec![0],
        )
        .unwrap(),
    )
    .unwrap();
    tx.open_table("public", "readings")
        .unwrap()
        .insert(&[ValueRef::Int64(1), ValueRef::Float64(2.0)])
        .unwrap();
    tx.commit().unwrap();
    db.analyze("public", "readings", &|| false).unwrap();
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "readings").unwrap();
    let id = table.definition().id().get();
    assert!(read.statistics(table.definition()).is_some());
    drop(table);
    drop(read);
    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "readings").unwrap();
    tx.commit().unwrap();
    assert!(!db.descriptor_cache().statistics.holds(id));
}
