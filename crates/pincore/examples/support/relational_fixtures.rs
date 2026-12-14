// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use super::*;
use pincore::relational::{
    Column, DataType, Error as RelationalError, RelationalDatabase, TableDefinition,
    ValueRef::{self, Blob, Boolean, Int16, Int32, Int64, Null, Text},
};

const PAYLOAD: [u8; 512] = [0x5a; 512];

#[derive(Clone, Copy)]
enum Fixture {
    Products,
    Events,
}

impl Fixture {
    fn name(self) -> &'static str {
        match self {
            Self::Products => "products",
            Self::Events => "events",
        }
    }

    fn definition(self) -> pincore::relational::Result<TableDefinition> {
        let id = Column::new("id", DataType::Int64);
        match self {
            Self::Products => TableDefinition::new(
                vec![
                    id,
                    Column::new("name", DataType::Text).nullable(),
                    Column::new("price_cents", DataType::Int64),
                    Column::new("quantity", DataType::Int32),
                    Column::new("active", DataType::Boolean),
                ],
                vec![0],
            ),
            Self::Events => TableDefinition::new(
                vec![
                    id,
                    Column::new("event_type", DataType::Int16),
                    Column::new("created_at_millis", DataType::Int64),
                    Column::new("payload", DataType::Blob),
                ],
                vec![1, 0],
            ),
        }
    }

    fn row(self, id: i64, revision: i32) -> ([ValueRef<'static>; 5], usize) {
        match self {
            Self::Products => {
                let name = match id % 8 {
                    0 => Null,
                    2 => Text("A"),
                    4 => Text("blue enamel pin"),
                    _ => Text("stackable graphite laptop stand"),
                };
                (
                    [Int64(id), name, Int64(2500), Int32(revision), Boolean(true)],
                    5,
                )
            }
            Self::Events => {
                let len = id.wrapping_mul(109).rem_euclid(513) as usize;
                (
                    [
                        Int64(id),
                        Int16((id.div_euclid(2) % 4) as i16),
                        Int64(1_800_000_000_000 + i64::from(revision)),
                        Blob(&PAYLOAD[..len]),
                        Null,
                    ],
                    4,
                )
            }
        }
    }

    fn key(self, id: i64) -> ([ValueRef<'static>; 2], usize) {
        match self {
            Self::Products => ([Int64(id), Null], 1),
            Self::Events => ([Int16((id.div_euclid(2) % 4) as i16), Int64(id)], 2),
        }
    }

    fn projection(self) -> usize {
        match self {
            Self::Products => 1,
            Self::Events => 3,
        }
    }

    fn report(self, config: Config, workload: &str, trial: usize, sample: &Trial) {
        // Value size varies by row. Fixture verification reports the exact total.
        print_trial_with_value_size(self.name(), workload, trial, config.rows, 0, sample, None);
    }
}

pub(super) fn run(config: Config, workload: &Workload) -> std::result::Result<(), Box<dyn Error>> {
    let ids: Vec<_> = workload
        .lookups
        .iter()
        .map(|key| i64::from(u32::from_be_bytes(*key)))
        .collect();
    for fixture in [Fixture::Products, Fixture::Events] {
        let files = ScratchDatabase::new()?;
        let transaction_config = TransactionConfig {
            buffer_pool: config.buffer_pool.unwrap_or_default(),
            ..TransactionConfig::default()
        };
        let db = RelationalDatabase::create(
            &files.tree,
            &files.wal,
            config.rows.div_ceil(10) as usize + 128,
            files.start,
            transaction_config,
        )?;
        let name = fixture.name();
        let creation = time_trial(&[()], |_| {
            let mut tx = db.begin_write()?;
            tx.create_table("public", name, fixture.definition()?)?;
            tx.commit()?;
            Ok::<_, RelationalError>(())
        })?;
        fixture.report(config, "create_table", 1, &creation);

        let batch_size = config.seed_batch_rows.min(1024);
        let starts: Vec<_> = (0..config.rows).step_by(batch_size as usize).collect();
        let mut durations = Vec::with_capacity(starts.len());
        let mut elapsed = 0;
        for (batch, start) in starts.into_iter().enumerate() {
            let rows: Vec<_> = (start..(start + batch_size).min(config.rows))
                .map(|id| fixture.row(i64::from(id) * 2, 1))
                .collect();
            let began = Instant::now();
            let mut tx = db.begin_write()?;
            tx.open_table("public", name)?
                .insert_batch(rows.iter().map(|(row, size)| &row[..*size]))?;
            tx.commit()?;
            let span = began.elapsed().as_nanos();
            durations.push(span);
            elapsed += span;
            if batch % 32 == 31 {
                db.checkpoint()?;
            }
        }
        fixture.report(
            config,
            "seed_batch_commit",
            1,
            &finish_trial(elapsed, durations),
        );
        db.checkpoint()?;
        db.rotate_wal()?;
        {
            let tx = db.begin_read()?;
            let table = tx.open_table("public", name)?;
            let mut cursor = table.scan(Unbounded, Unbounded)?;
            let mut rows = 0;
            let mut value_bytes = 0;
            while let Some(row) = cursor.next_row()? {
                let Int64(id) = row.get(0)? else {
                    return Err(RelationalError::TypeMismatch.into());
                };
                let (fields, count) = fixture.row(id, 1);
                for (index, field) in fields[..count].iter().enumerate() {
                    assert_eq!(*field, row.get(index)?);
                }
                value_bytes += table.definition().layout().encode(&fields[..count])?.len();
                rows += 1;
            }
            assert_eq!(rows, config.rows);
            eprintln!(
                "fixture,{name},{rows},{value_bytes},{}",
                fs::metadata(&files.tree)?.len()
            );
            for trial in 1..=config.trials {
                let sample = time_trial(&ids, |id| {
                    let (key, count) = fixture.key(*id);
                    let found = table.with_row(&key[..count], |row| {
                        row.get(fixture.projection()).map(|value| {
                            black_box(value);
                        })
                    })?;
                    assert_eq!(found.is_some(), id % 2 == 0);
                    Ok::<_, RelationalError>(())
                })?;
                fixture.report(config, "typed_projection", trial, &sample);
                let sample = time_trial(&[()], |_| {
                    let mut cursor = table.scan(Unbounded, Unbounded)?;
                    let mut count = 0;
                    while let Some(row) = cursor.next_row()? {
                        black_box(row.get(fixture.projection())?);
                        count += 1;
                    }
                    assert_eq!(count, config.rows);
                    Ok::<_, RelationalError>(())
                })?;
                fixture.report(config, "full_scan", trial, &sample);
            }
        }
        let changes: Vec<_> = (0..config.updates.min(config.rows as usize))
            .map(|i| (i as i64) * 2)
            .collect();
        let new_keys: Vec<_> = changes
            .iter()
            .map(|id| id + i64::from(config.rows) * 2)
            .collect();
        for trial in 1..=config.trials {
            let tx = db.begin_read()?;
            let sample = time_trial(&changes, |_| {
                black_box(tx.schema("public")?);
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "schema_lookup", trial, &sample);
            drop(tx);
            let mut tx = db.begin_write()?;
            let mut table = tx.open_table("public", name)?;
            let sample = time_trial(&changes, |id| {
                let (row, count) = fixture.row(*id, 1);
                assert!(matches!(
                    table.insert(&row[..count]),
                    Err(RelationalError::DuplicateKey)
                ));
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "duplicate_rejection", trial, &sample);
            tx.rollback();

            let sample = time_trial(&new_keys, |id| {
                let mut tx = db.begin_write()?;
                let (row, count) = fixture.row(*id, 1);
                tx.open_table("public", name)?.insert(&row[..count])?;
                tx.commit()?;
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "durable_insert", trial, &sample);
            let sample = time_trial(&new_keys, |id| {
                let mut tx = db.begin_write()?;
                let (row, count) = fixture.row(*id, 2);
                let (key, key_count) = fixture.key(*id);
                tx.open_table("public", name)?
                    .update(&key[..key_count], &row[..count])?;
                tx.commit()?;
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "durable_update", trial, &sample);
            let sample = time_trial(&new_keys, |id| {
                let mut tx = db.begin_write()?;
                let (key, count) = fixture.key(*id);
                assert!(tx.open_table("public", name)?.delete(&key[..count])?);
                tx.commit()?;
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "durable_delete", trial, &sample);
            let sample = time_trial(&[name, "renamed"], |old| {
                let mut tx = db.begin_write()?;
                tx.rename_table("public", old, if *old == name { "renamed" } else { name })?;
                tx.commit()?;
                Ok::<_, RelationalError>(())
            })?;
            fixture.report(config, "durable_rename", trial, &sample);
        }
        db.shutdown()?;
    }
    Ok(())
}
