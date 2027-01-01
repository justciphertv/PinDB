// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A process killed while it commits through the public API loses no acknowledged row.
//!
//! The test starts itself again as a child that inserts rows one transaction at a time and
//! prints each id once its commit returns. The parent kills the child mid-stream, reopens the
//! database from its path alone, and checks that every printed id is there.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use pindb::{Database, params};

const CHILD: &str = "PINDB_CRASH_CHILD_PATH";

#[test]
fn killed_writers_lose_no_acknowledged_commit() {
    if let Ok(path) = std::env::var(CHILD) {
        return child(&path);
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("pindb-crash-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("crash.pindb");
    let mut acknowledged = Vec::new();
    for cycle in 0..5 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "killed_writers_lose_no_acknowledged_commit",
                "--nocapture",
            ])
            .env(CHILD, &path)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut seen = 0;
        for line in lines.by_ref() {
            if let Some(id) = line.unwrap().strip_prefix("ack ") {
                acknowledged.push(id.parse::<i64>().unwrap());
                seen += 1;
                if seen == 40 + cycle * 15 {
                    break;
                }
            }
        }
        child.kill().unwrap();
        // Acknowledgements already printed before the kill count too.
        for line in lines {
            if let Some(id) = line.unwrap().strip_prefix("ack ") {
                acknowledged.push(id.parse().unwrap());
            }
        }
        child.wait().unwrap();

        let db = Database::open(&path).unwrap();
        let conn = db.connect().unwrap();
        let mut stored = Vec::new();
        conn.prepare("SELECT id FROM crash ORDER BY id")
            .unwrap()
            .for_each(params![], |row| {
                stored.push(row.get::<i64>(0).unwrap());
                std::ops::ControlFlow::Continue(())
            })
            .unwrap();
        for id in &acknowledged {
            assert!(
                stored.binary_search(id).is_ok(),
                "cycle {cycle}: row {id} lost"
            );
        }
        drop(conn);
        db.close().unwrap();
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

fn child(path: &str) {
    let db = Database::open(path).unwrap();
    let conn = db.connect().unwrap();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS crash (id BIGINT PRIMARY KEY, body TEXT NOT NULL)",
    )
    .unwrap();
    let mut next: i64 = conn
        .query_one::<Option<i64>>("SELECT MAX(id) FROM crash", params![])
        .unwrap()
        .map_or(0, |id| id + 1);
    let mut insert = conn.prepare("INSERT INTO crash VALUES (?, ?)").unwrap();
    loop {
        insert.execute(params![next, "x".repeat(200)]).unwrap();
        println!("ack {next}");
        next += 1;
    }
}
