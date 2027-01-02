// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Process-wide behavior of the result-chunk cache. This binary holds a single test so that the
//! process-wide retained-byte counter is not shared with unrelated tests.

use std::path::PathBuf;
use std::sync::Barrier;

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::exec::{MAX_THREAD_CHUNKS, result_cache_retained_bytes, trim_result_cache};
use pinsql::{Limits, QueryResult, Session};

/// Capacity of one cached chunk: 4,000 cells of 16 bytes.
const CHUNK_BYTES: usize = 4_000 * 16;
const ROWS: i64 = 20_000;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn database(scratch: &Scratch) -> RelationalDatabase {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [7; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    RelationalDatabase::create(
        scratch.0.join("tree.pin"),
        scratch.0.join("pages.pin"),
        8_192,
        start,
        TransactionConfig::default(),
    )
    .unwrap()
}

/// Runs `SELECT id, name FROM t` and checks every row; the result is dropped on return.
fn select_all(session: &mut Session<'_>) {
    let QueryResult::Select { rows, .. } = session.execute("SELECT id, name FROM t", &[]).unwrap()
    else {
        panic!("expected rows");
    };
    assert_eq!(rows.len(), ROWS as usize);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.get(0).unwrap().to_owned(), Value::Int64(i as i64));
        assert_eq!(
            row.get(1).unwrap().to_owned(),
            Value::Text(format!("name-{i}"))
        );
    }
}

fn limits(thread: usize, process: usize) -> Limits {
    Limits {
        result_cache_thread_bytes: thread,
        result_cache_process_bytes: process,
        ..Limits::DEFAULT
    }
}

#[test]
fn result_chunk_cache_is_bounded_reused_and_released() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("pinsql-result-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = Scratch(dir);
    let db = database(&scratch);
    {
        let mut setup = Session::new(&db);
        setup
            .execute("CREATE TABLE t (id BIGINT PRIMARY KEY, name TEXT)", &[])
            .unwrap();
        for start in (0..ROWS).step_by(2_000) {
            let values: Vec<String> = (start..start + 2_000)
                .map(|i| format!("({i}, 'name-{i}')"))
                .collect();
            setup
                .execute(&format!("INSERT INTO t VALUES {}", values.join(", ")), &[])
                .unwrap();
        }
    }
    assert_eq!(result_cache_retained_bytes(), 0);

    std::thread::scope(|scope| {
        // Defaults: one thread keeps at most four chunks, and frees them when it exits.
        scope
            .spawn(|| {
                let mut session = Session::new(&db);
                select_all(&mut session);
                assert_eq!(
                    result_cache_retained_bytes(),
                    MAX_THREAD_CHUNKS * CHUNK_BYTES
                );
                // Reuse returns emptied chunks: results stay correct and the total stays put.
                select_all(&mut session);
                select_all(&mut session);
                assert_eq!(
                    result_cache_retained_bytes(),
                    MAX_THREAD_CHUNKS * CHUNK_BYTES
                );
            })
            .join()
            .unwrap();
    });
    assert_eq!(result_cache_retained_bytes(), 0, "thread exit frees chunks");

    std::thread::scope(|scope| {
        // Disabled by either limit: nothing is retained.
        scope
            .spawn(|| {
                for disabled in [limits(0, 16 << 20), limits(512 << 10, 0)] {
                    select_all(&mut Session::with_limits(&db, disabled));
                    assert_eq!(result_cache_retained_bytes(), 0);
                }
                // The per-thread byte limit counts capacity: two chunks' worth keeps two chunks.
                select_all(&mut Session::with_limits(
                    &db,
                    limits(2 * CHUNK_BYTES, 16 << 20),
                ));
                assert_eq!(result_cache_retained_bytes(), 2 * CHUNK_BYTES);
                // trim frees this thread's chunks immediately.
                trim_result_cache();
                assert_eq!(result_cache_retained_bytes(), 0);
            })
            .join()
            .unwrap();
    });

    // A trim on another thread empties this thread's cache at its next access.
    let pair = Barrier::new(2);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            select_all(&mut Session::new(&db));
            assert_eq!(
                result_cache_retained_bytes(),
                MAX_THREAD_CHUNKS * CHUNK_BYTES
            );
            pair.wait(); // main thread trims
            pair.wait();
            // Not touched yet: still held.
            assert_eq!(
                result_cache_retained_bytes(),
                MAX_THREAD_CHUNKS * CHUNK_BYTES
            );
            // The next access empties the cache first; this result then keeps two chunks.
            select_all(&mut Session::with_limits(
                &db,
                limits(2 * CHUNK_BYTES, 16 << 20),
            ));
            assert_eq!(result_cache_retained_bytes(), 2 * CHUNK_BYTES);
        });
        pair.wait();
        trim_result_cache();
        pair.wait();
        worker.join().unwrap();
    });
    assert_eq!(result_cache_retained_bytes(), 0);

    // The process limit caps the total across threads: 16 threads, room for three chunks.
    let workers = 16;
    let barrier = Barrier::new(workers + 1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    select_all(&mut Session::with_limits(
                        &db,
                        limits(512 << 10, 3 * CHUNK_BYTES),
                    ));
                    assert!(result_cache_retained_bytes() <= 3 * CHUNK_BYTES);
                    barrier.wait(); // every worker has cached
                    barrier.wait(); // main thread checked the total
                })
            })
            .collect();
        barrier.wait();
        assert_eq!(result_cache_retained_bytes(), 3 * CHUNK_BYTES);
        barrier.wait();
        for handle in handles {
            handle.join().unwrap();
        }
    });
    assert_eq!(result_cache_retained_bytes(), 0);
    db.shutdown().unwrap();
}
