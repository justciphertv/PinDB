// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! What the `pindb` API adds over the engine's SQL session: prepared point reads and inserts
//! inside a transaction, through `pindb::Statement` and through `pinsql::Session`, on two
//! databases with the same rows. Rounds alternate between the two so machine drift hits both.
//!
//! ```sh
//! cargo run --release -p pindb --example api_overhead --locked --offline -- [rounds]
//! ```

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{Limits, QueryResult, Session};

const ROWS: i64 = 100_000;
const READS: i64 = 200_000;
const INSERTS: i64 = 20_000;
const SCHEMA: &str =
    "CREATE TABLE t (id BIGINT PRIMARY KEY, owner TEXT NOT NULL, balance BIGINT NOT NULL)";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(6), |a| a.parse())?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("pindb-overhead-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    // The engine directly, with the configuration pindb's defaults produce.
    let config = TransactionConfig {
        max_write_keys: 65_536,
        max_write_bytes: 8 << 20,
        ..TransactionConfig::default()
    };
    let start = WalStart {
        identity: WalIdentity {
            database_id: *b"pindb-overhead-1",
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let engine =
        RelationalDatabase::create(dir.join("e.pin"), dir.join("e.wal"), 1 << 17, start, config)?;
    let mut session = Session::owning(engine.clone(), Limits::DEFAULT);
    if std::env::var_os("OVERHEAD_CANCEL").is_some() {
        session.set_cancel_token(Some(pinsql::CancelToken::new()));
    }
    session.execute(SCHEMA, &[])?;
    let api = pindb::Database::open(dir.join("a.pindb"))?;
    let conn = api.connect()?;
    conn.execute(SCHEMA, pindb::params![])?;
    load(&mut session, &conn)?;

    let mut read = [Vec::new(), Vec::new()];
    let mut insert = [Vec::new(), Vec::new()];
    let mut next = ROWS;
    for round in 0..rounds {
        for side in [round % 2, 1 - round % 2] {
            if std::env::var("OVERHEAD_ONLY").is_ok_and(|only| only != ["session", "api"][side]) {
                read[side].push(f64::NAN);
                insert[side].push(f64::NAN);
                continue;
            }
            read[side].push(if side == 0 {
                session_reads(&mut session)?
            } else {
                api_reads(&conn)?
            });
            insert[side].push(if side == 0 {
                session_inserts(&mut session, next)?
            } else {
                api_inserts(&conn, next)?
            });
        }
        next += INSERTS;
    }
    report("point read", &read, READS);
    report("insert in a transaction", &insert, INSERTS);
    drop(session);
    engine.shutdown()?;
    drop(conn);
    api.close()?;
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

fn load(
    session: &mut Session<'static>,
    conn: &pindb::Connection,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut stmt = session.prepare("INSERT INTO t VALUES (?, ?, ?)")?;
    let mut api = conn.prepare("INSERT INTO t VALUES (?, ?, ?)")?;
    for chunk in (0..ROWS).collect::<Vec<_>>().chunks(10_000) {
        session.execute("BEGIN", &[])?;
        let tx = conn.transaction()?;
        for &id in chunk {
            let row = [
                Value::Int64(id),
                Value::Text(format!("owner-{}", id % 1000)),
                Value::Int64(id),
            ];
            session.execute_prepared(&mut stmt, &row)?;
            api.execute(&row)?;
        }
        session.execute("COMMIT", &[])?;
        tx.commit()?;
    }
    Ok(())
}

fn key(i: i64) -> i64 {
    (i * 7919) % ROWS
}

fn session_reads(session: &mut Session<'static>) -> Result<f64, Box<dyn std::error::Error>> {
    let mut stmt = session.prepare("SELECT balance FROM t WHERE id = ?")?;
    let began = Instant::now();
    let mut sum = 0i64;
    for i in 0..READS {
        if let QueryResult::Select { rows, .. } =
            session.execute_prepared(&mut stmt, &[Value::Int64(key(i))])?
            && let Some(pincore::relational::ValueRef::Int64(v)) =
                rows.first().and_then(|r| r.get(0))
        {
            sum += v;
        }
    }
    std::hint::black_box(sum);
    Ok(began.elapsed().as_nanos() as f64 / READS as f64)
}

fn api_reads(conn: &pindb::Connection) -> Result<f64, Box<dyn std::error::Error>> {
    let mut stmt = conn.prepare("SELECT balance FROM t WHERE id = ?")?;
    let began = Instant::now();
    let mut sum = 0i64;
    for i in 0..READS {
        let rows = stmt.query(pindb::params![key(i)])?;
        if let Some(row) = rows.get(0) {
            sum += row.get::<i64>(0)?;
        }
    }
    std::hint::black_box(sum);
    Ok(began.elapsed().as_nanos() as f64 / READS as f64)
}

fn session_inserts(
    session: &mut Session<'static>,
    first: i64,
) -> Result<f64, Box<dyn std::error::Error>> {
    let mut stmt = session.prepare("INSERT INTO t VALUES (?, ?, ?)")?;
    let began = Instant::now();
    session.execute("BEGIN", &[])?;
    for id in first..first + INSERTS {
        session.execute_prepared(
            &mut stmt,
            &[
                Value::Int64(id),
                Value::Text("new".into()),
                Value::Int64(id),
            ],
        )?;
    }
    session.execute("COMMIT", &[])?;
    Ok(began.elapsed().as_nanos() as f64 / INSERTS as f64)
}

fn api_inserts(conn: &pindb::Connection, first: i64) -> Result<f64, Box<dyn std::error::Error>> {
    let mut stmt = conn.prepare("INSERT INTO t VALUES (?, ?, ?)")?;
    let began = Instant::now();
    let tx = conn.transaction()?;
    for id in first..first + INSERTS {
        stmt.execute(pindb::params![id, "new", id])?;
    }
    tx.commit()?;
    Ok(began.elapsed().as_nanos() as f64 / INSERTS as f64)
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[sorted.len() / 2]
}

fn report(name: &str, results: &[Vec<f64>; 2], _count: i64) {
    let (session, api) = (median(&results[0]), median(&results[1]));
    println!(
        "{name}: session {session:.0} ns, pindb {api:.0} ns, pindb/session {:.3} (rounds {:?} vs {:?})",
        api / session,
        results[0].iter().map(|v| v.round()).collect::<Vec<_>>(),
        results[1].iter().map(|v| v.round()).collect::<Vec<_>>()
    );
}
