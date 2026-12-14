// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use pincore::relational::{
    Column, DataType, Error as RelationalError, PrimaryKey, ReadTable, RelationalDatabase,
    TableDefinition,
    ValueRef::{self, Int16, Int64, Text},
};

const OWNER: &str = "account-holder-0";
const ROW_BYTES: usize = 31;

fn definition() -> pincore::relational::Result<TableDefinition> {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("owner", DataType::Text),
            Column::new("balance_cents", DataType::Int64),
            Column::new("status", DataType::Int16),
        ],
        vec![0],
    )
}

fn row(id: i64, balance: i64) -> [ValueRef<'static>; 4] {
    [Int64(id), Text(OWNER), Int64(balance), Int16(1)]
}

fn print(config: Config, name: &str, trial: usize, sample: &Trial) {
    print_trial_with_value_size(
        "relational",
        name,
        trial,
        config.rows,
        ROW_BYTES,
        sample,
        None,
    );
}

pub(super) fn run(
    config: Config,
    queries: &Workload,
    capture: Option<PathBuf>,
    reads_only: bool,
) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let max_pages = config.rows.div_ceil(32) as usize + 128;
    let db_config = TransactionConfig {
        buffer_pool: config.buffer_pool.unwrap_or_default(),
        ..TransactionConfig::default()
    };
    let db = seed_accounts(config, &files, max_pages, db_config)?;
    let start = files.start;
    let ids = account_ids(queries);
    let raw_keys;
    let layout;
    {
        let tx = db.begin_read()?;
        let table = tx.open_table("public", "accounts")?;
        layout = table.definition().layout().clone();
        raw_keys = ids
            .iter()
            .map(|id| table.prepare_key(&[Int64(*id)]))
            .collect::<pincore::relational::Result<Vec<_>>>()?;
        verify_accounts(&table, config.rows)?;
        let table_open = vec![(); config.lookups];
        for trial in 1..=config.trials {
            let sample = time_trial(&raw_keys, |key| {
                let found = table.with_key(key, |row| {
                    row.get(1).map(|value| {
                        black_box(value);
                    })
                })?;
                black_box(found);
                Ok::<_, RelationalError>(())
            })?;
            // Untimed: the prepared keys must resolve to the expected row identities.
            for (key, id) in raw_keys.iter().zip(&ids) {
                let found = table.with_key(key, |row| {
                    Ok((row.get(0)? == Int64(*id)) && (row.get(1)? == Text(OWNER)))
                })?;
                assert_eq!(found, (id % 2 == 0).then_some(true), "prepared key {id}");
            }
            print(config, "prepared_projection", trial, &sample);
            let sample = time_trial(&ids, |id| {
                let found = table.with_row(&[Int64(*id)], |row| {
                    let owner = row.get(1)?;
                    assert_eq!(row.get(0)?, Int64(*id), "row identity");
                    assert_eq!(owner, Text(OWNER), "projected value");
                    black_box(owner);
                    Ok(())
                })?;
                assert_eq!(found.is_some(), id % 2 == 0);
                Ok::<_, RelationalError>(())
            })?;
            print(config, "typed_projection", trial, &sample);
            let sample = time_trial(&ids, |id| {
                let row = table.get(&[Int64(*id)])?;
                match &row {
                    Some(values) => {
                        assert!(id % 2 == 0, "absent id {id} returned a row");
                        assert_eq!(values[0].as_ref(), Int64(*id), "row identity");
                    }
                    None => assert!(id % 2 != 0, "missing id {id}"),
                }
                black_box(row);
                Ok::<_, RelationalError>(())
            })?;
            print(config, "owned_point", trial, &sample);
            let sample = time_trial(&queries.scans, |(low, high)| {
                let (lo, hi) = (
                    i64::from(u32::from_be_bytes(*low)),
                    i64::from(u32::from_be_bytes(*high)),
                );
                let low = [Int64(lo)];
                let high = [Int64(hi)];
                let mut scan = table.scan(Included(&low), Excluded(&high))?;
                let mut count = 0;
                let mut previous = None;
                while let Some(row) = scan.next_row()? {
                    let ValueRef::Int64(id) = row.get(0)? else {
                        panic!("scan returned a non-integer key");
                    };
                    assert!((lo..hi).contains(&id), "scan bound");
                    assert!(previous.is_none_or(|p| p < id), "scan order");
                    previous = Some(id);
                    black_box(row.get(1)?);
                    count += 1;
                }
                assert_eq!(count, config.scan_rows);
                Ok::<_, RelationalError>(())
            })?;
            print(config, "range_projection", trial, &sample);
            let sample = time_trial(&table_open, |_| {
                let opened = tx.open_table("public", "accounts")?;
                assert_eq!(opened.definition().id(), table.definition().id());
                black_box(opened);
                Ok::<_, RelationalError>(())
            })?;
            print(config, "open_table", trial, &sample);
        }
    }

    if !reads_only {
        run_updates(&db, config, &files)?;
    }
    if config.readers > 1 {
        let writers = config.readers.min(config.updates).min(config.rows as usize);
        for trial in 1..=config.trials {
            let (reads, _) = concurrent(&db, config, &ids, 0)?;
            print(config, "concurrent_projection", trial, &reads);
            if !reads_only {
                let (reads, writes) = concurrent(&db, config, &ids, writers)?;
                print(config, "mixed_projection", trial, &reads);
                print(
                    config,
                    "mixed_commit",
                    trial,
                    &writes.expect("writers configured"),
                );
            }
        }
    }
    if capture.is_some() {
        db.checkpoint()?;
    }
    db.shutdown()?;
    if let Some(destination) = capture {
        capture_tree(&files.tree, &destination)?;
    }

    // Alternate order to compare decoding against the same warmed snapshot.
    let raw = Database::open(&files.tree, &files.wal, max_pages, start, db_config)?;
    let pool = raw.stats()?.buffer_pool;
    eprintln!(
        "projection_pool,{:?},{},{}",
        db_config.buffer_pool.policy, pool.capacity_pages, pool.accounted_capacity_bytes
    );
    let tx = raw.begin_read()?;
    for key in &raw_keys {
        tx.with_value(key.as_bytes(), |bytes| {
            black_box(bytes);
        })?;
    }
    for trial in 1..=config.trials {
        let mut variants = [false, true];
        variants.rotate_left(trial % 2);
        for decode in variants {
            let label = if decode {
                "decoded_projection_same_snapshot"
            } else {
                "storage_point_same_fixture"
            };
            let before = raw.stats()?.buffer_pool;
            let sample = time_trial(&raw_keys, |key| {
                if decode {
                    tx.with_value(key.as_bytes(), |bytes| {
                        black_box(layout.decode(key.as_bytes(), bytes)?.get(1)?);
                        Ok::<_, RelationalError>(())
                    })?
                    .transpose()?;
                } else {
                    tx.with_value(key.as_bytes(), |bytes| {
                        black_box(bytes);
                    })?;
                }
                Ok::<_, RelationalError>(())
            })?;
            let after = raw.stats()?.buffer_pool;
            eprintln!(
                "projection_cache,{label},{trial},{},{},{},{}",
                after.reads.hits - before.reads.hits,
                after.reads.misses - before.reads.misses,
                after.leaf_loads - before.leaf_loads,
                after.internal_loads - before.internal_loads
            );
            print(config, label, trial, &sample);
        }
    }
    Ok(())
}

fn account_ids(queries: &Workload) -> Vec<i64> {
    queries
        .lookups
        .iter()
        .map(|key| i64::from(u32::from_be_bytes(*key)))
        .collect()
}

fn seed_accounts(
    config: Config,
    files: &ScratchDatabase,
    max_pages: usize,
    db_config: TransactionConfig,
) -> std::result::Result<RelationalDatabase, Box<dyn Error>> {
    let db =
        RelationalDatabase::create(&files.tree, &files.wal, max_pages, files.start, db_config)?;
    let mut ddl = db.begin_write()?;
    ddl.create_table("public", "accounts", definition()?)?;
    ddl.commit()?;
    let seed_batch = config.seed_batch_rows.min(1024);
    for start in (0..config.rows).step_by(seed_batch as usize) {
        let mut tx = db.begin_write()?;
        let records: Vec<_> = (start..(start + seed_batch).min(config.rows))
            .map(|row_id| row(i64::from(row_id) * 2, 10_000))
            .collect();
        tx.open_table("public", "accounts")?
            .insert_batch(records.iter().map(|row| row.as_slice()))?;
        tx.commit()?;
        if (start / seed_batch) % 32 == 31 {
            db.checkpoint()?;
        }
    }
    let checkpoint = Instant::now();
    db.checkpoint()?;
    db.rotate_wal()?;
    eprintln!(
        "fixture,{},{},{}",
        config.rows,
        fs::metadata(&files.tree)?.len(),
        checkpoint.elapsed().as_nanos()
    );

    Ok(db)
}

fn verify_accounts(table: &ReadTable<'_>, rows: u32) -> pincore::relational::Result<()> {
    let mut verify = table.scan(Unbounded, Unbounded)?;
    for index in 0..rows {
        let row = verify.next_row()?.expect("fixture row");
        assert_eq!(row.get(0)?, Int64(i64::from(index) * 2));
        assert_eq!(row.get(1)?, Text(OWNER));
    }
    assert!(verify.next_row()?.is_none());
    Ok(())
}

pub(super) fn compare_caches(
    config: Config,
    queries: &Workload,
) -> std::result::Result<(), Box<dyn Error>> {
    let files = ScratchDatabase::new()?;
    let max_pages = config.rows.div_ceil(32) as usize + 128;
    let seed = seed_accounts(config, &files, max_pages, TransactionConfig::default())?;
    let keys: Vec<PrimaryKey> = {
        let read = seed.begin_read()?;
        let table = read.open_table("public", "accounts")?;
        verify_accounts(&table, config.rows)?;
        account_ids(queries)
            .into_iter()
            .map(|id| table.prepare_key(&[Int64(id)]))
            .collect::<pincore::relational::Result<_>>()?
    };
    seed.shutdown()?;

    let budget = config.buffer_pool.unwrap_or_default().memory_budget_bytes;
    eprintln!(concat!(
        "placement_sample,policy,trial,position,pass,budget_bytes,slots,accounted_bytes,",
        "hits,misses,leaf_loads,internal_loads,collisions,evictions,pinned_bypasses"
    ));
    let mut expected_found = None;
    for trial in 1..=config.trials {
        let mut policies = [
            (BufferPoolPolicy::Direct, "direct"),
            (BufferPoolPolicy::Associative, "four_way"),
        ];
        policies.rotate_left((trial - 1) % 2);
        for (position, (policy, label)) in policies.into_iter().enumerate() {
            let raw = Database::open(
                &files.tree,
                &files.wal,
                max_pages,
                files.start,
                TransactionConfig {
                    buffer_pool: BufferPoolConfig {
                        memory_budget_bytes: budget,
                        policy,
                    },
                    ..TransactionConfig::default()
                },
            )?;
            let read = raw.begin_read()?;
            for pass in ["first_pass", "replay"] {
                let before = raw.stats()?.buffer_pool;
                let mut found = 0usize;
                let sample = time_trial(&keys, |key| {
                    found += usize::from(
                        read.with_value(key.as_bytes(), |bytes| {
                            black_box(bytes);
                        })?
                        .is_some(),
                    );
                    Ok::<_, DatabaseError>(())
                })?;
                let after = raw.stats()?.buffer_pool;
                // Every policy and pass must observe the same rows.
                if *expected_found.get_or_insert(found) != found {
                    return Err(
                        format!("{label} {pass} found {found} rows in trial {trial}").into(),
                    );
                }
                let order = position + 1;
                eprintln!(
                    "placement_sample,{label},{trial},{order},{pass},{budget},{},{},{},{},{},{},{},{},{}",
                    after.capacity_pages,
                    after.accounted_capacity_bytes,
                    after.reads.hits - before.reads.hits,
                    after.reads.misses - before.reads.misses,
                    after.leaf_loads - before.leaf_loads,
                    after.internal_loads - before.internal_loads,
                    after.collisions - before.collisions,
                    after.evictions - before.evictions,
                    after.pinned_bypasses - before.pinned_bypasses
                );
                print_trial_with_value_size(
                    label,
                    pass,
                    trial,
                    config.rows,
                    ROW_BYTES,
                    &sample,
                    None,
                );
            }
            drop(read);
            raw.shutdown()?;
        }
    }
    Ok(())
}

fn run_updates(
    db: &RelationalDatabase,
    config: Config,
    files: &ScratchDatabase,
) -> std::result::Result<(), Box<dyn Error>> {
    let changes: Vec<_> = (0..config.updates.min(config.rows as usize))
        .map(|i| 2 * i as i64)
        .collect();
    for trial in 1..=config.trials {
        let baseline = fs::metadata(&files.wal)?.len()
            + fs::metadata(files.wal.with_file_name("wal.alternate"))?.len();
        let sample = time_trial(&changes, |id| {
            let mut tx = db.begin_write()?;
            tx.open_table("public", "accounts")?
                .update(&[Int64(*id)], &row(*id, 10_000 + trial as i64))?;
            tx.commit()?;
            Ok::<_, RelationalError>(())
        })?;
        let after = fs::metadata(&files.wal)?.len()
            + fs::metadata(files.wal.with_file_name("wal.alternate"))?.len();
        eprintln!(
            "update_wal,{},{trial},{}",
            changes.len(),
            after.saturating_sub(baseline)
        );
        print(config, "durable_update", trial, &sample);
    }
    Ok(())
}

fn concurrent(
    db: &RelationalDatabase,
    config: Config,
    ids: &[i64],
    writers: usize,
) -> pincore::relational::Result<(Trial, Option<Trial>)> {
    let barrier = Barrier::new(config.readers + writers + 1);
    let origin = std::sync::OnceLock::<Instant>::new();
    thread::scope(|scope| {
        let mut readers = Vec::new();
        for _ in 0..config.readers {
            readers.push(scope.spawn(|| {
                // Every participant reaches the barrier even if setup fails.
                let tx = db.begin_read();
                barrier.wait();
                let tx = tx?;
                let table = tx.open_table("public", "accounts")?;
                let mut sample = time_trial(ids, |id| {
                    black_box(table.with_row(&[Int64(*id)], |row| {
                        row.get(1).map(|value| {
                            black_box(value);
                        })
                    })?);
                    Ok::<_, RelationalError>(())
                })?;
                sample.elapsed_ns = origin.get().unwrap().elapsed().as_nanos();
                Ok(sample)
            }));
        }
        let changes = config.updates.min(config.rows as usize);
        let mut commits = Vec::new();
        for producer in 0..writers {
            let barrier = &barrier;
            let origin = &origin;
            commits.push(scope.spawn(move || {
                barrier.wait();
                let keys: Vec<_> = (producer..changes)
                    .step_by(writers)
                    .map(|i| 2 * i as i64)
                    .collect();
                let mut sample = time_trial(&keys, |id| {
                    let mut tx = db.begin_write()?;
                    let mut table = tx.open_table("public", "accounts")?;
                    let current = table
                        .with_row(&[Int64(*id)], |row| match row.get(2)? {
                            Int64(balance) => Ok(balance),
                            _ => Err(RelationalError::TypeMismatch),
                        })?
                        .ok_or(RelationalError::NotFound)?;
                    table.update(&[Int64(*id)], &row(*id, current + 1))?;
                    tx.commit()?;
                    Ok::<_, RelationalError>(())
                })?;
                sample.elapsed_ns = origin.get().unwrap().elapsed().as_nanos();
                Ok(sample)
            }));
        }
        origin.set(Instant::now()).unwrap();
        barrier.wait();
        let combine = |results: Vec<
            std::thread::ScopedJoinHandle<'_, pincore::relational::Result<Trial>>,
        >| {
            let mut max_elapsed = 0;
            let mut latencies = Vec::new();
            for result in results {
                let sample = result.join().unwrap()?;
                max_elapsed = max_elapsed.max(sample.elapsed_ns);
                latencies.extend(sample.latencies);
            }
            Ok::<_, RelationalError>(finish_trial(max_elapsed, latencies))
        };
        let reads = combine(readers)?;
        let writes = if writers == 0 {
            None
        } else {
            Some(combine(commits)?)
        };
        Ok((reads, writes))
    })
}
