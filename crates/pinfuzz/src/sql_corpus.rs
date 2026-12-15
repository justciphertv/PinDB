// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Seed corpus for the SQL fuzz targets.
//!
//! Pure data with no crate imports, so `crates/pinsql/tests/sql_corruption.rs` includes this file
//! with `#[path]` and mutates the same seeds. The valid seeds cover every supported statement and
//! expression form. The hostile seeds are malformed or hit a limit on purpose.
//!
//! The tables named here (`accounts`, `ledger`, `types_all`, `s.t`) match the fixed catalog in
//! `sql.rs`, so most valid seeds also bind.

/// Valid scripts covering every supported statement and expression form.
pub fn valid() -> Vec<Vec<u8>> {
    VALID.iter().map(|sql| sql.as_bytes().to_vec()).collect()
}

/// Malformed input, invalid UTF-8, unterminated tokens, bad parameters, literal and nesting
/// extremes, and inputs that exceed the fuzz limits.
pub fn hostile() -> Vec<Vec<u8>> {
    let mut seeds: Vec<Vec<u8>> = HOSTILE.iter().map(|sql| sql.to_vec()).collect();
    seeds.push(format!("SELECT {}1{} FROM t", "(".repeat(300), ")".repeat(300)).into_bytes());
    seeds.push(format!("SELECT {}1 FROM t", "1 + ".repeat(500)).into_bytes());
    seeds.push(format!("SELECT id FROM t WHERE {}a", "NOT ".repeat(400)).into_bytes());
    seeds.push(format!("SELECT {}1 FROM t", "-".repeat(400)).into_bytes());
    seeds.push(format!("SELECT '{}' FROM t", "a".repeat(20_000)).into_bytes());
    seeds.push(format!("SELECT X'{}' FROM t", "ab".repeat(10_000)).into_bytes());
    seeds.push(format!("SELECT {}a FROM t", "a, ".repeat(5_000)).into_bytes());
    seeds.push(format!("INSERT INTO t VALUES {}(1)", "(1), ".repeat(5_000)).into_bytes());
    seeds.push(format!("SELECT {}? FROM t", "?, ".repeat(1_100)).into_bytes());
    seeds.push(format!("SELECT {} FROM t", "1 ".repeat(5_000)).into_bytes());
    seeds.push(format!("SELECT {} FROM t", "a".repeat(200)).into_bytes());
    seeds.push(format!("{}SELECT 1 FROM t", ";".repeat(3_000)).into_bytes());
    seeds
}

const VALID: &[&str] = &[
    "CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT, balance BIGINT NOT NULL DEFAULT 0);",
    "CREATE TABLE IF NOT EXISTS public.ledger (day INT NOT NULL, seq BIGINT, memo TEXT, amount BIGINT NOT NULL DEFAULT -1, PRIMARY KEY (day, seq));",
    "CREATE TABLE types_all (k BIGINT PRIMARY KEY, b BOOLEAN NOT NULL DEFAULT TRUE, t TINYINT, s SMALLINT, i INTEGER, u UBIGINT, r REAL, f FLOAT, d DOUBLE PRECISION, x TEXT, v VARCHAR, bl BLOB, bz BYTEA NULL);",
    "CREATE TABLE t1 (a INT PRIMARY KEY, b TEXT NOT NULL); CREATE TABLE t2 (a INT NULL, PRIMARY KEY (a));",
    "DROP TABLE IF EXISTS types_all; DROP TABLE accounts;",
    "INSERT INTO accounts (id, name, balance) VALUES (1, 'ann', 10), (2, 'b''ob', -5), (3, NULL, 0);",
    "INSERT INTO accounts VALUES (4, 'x', 1);",
    "INSERT INTO s.t (a, b) VALUES (1, X'00ff'), (2, x'');",
    "INSERT INTO accounts (id, name, balance) VALUES ($1, $2, $3);",
    "INSERT INTO ledger (day, seq, memo, amount) VALUES (1, 1, 'a', 10), (1, 2, NULL, -10);",
    "SELECT * FROM accounts;",
    "SELECT id, name AS n, balance + 1, balance * 2 - 3 / 2 % 5 FROM accounts WHERE id >= 1 AND id < 10 OR NOT (name IS NULL) LIMIT 10 OFFSET 2;",
    "SELECT name || 'x' AS cat, 1.5, 2e3, .5, 1.5e-3, 3.E+2 FROM accounts WHERE name <> 'a' AND name != 'b' AND balance <= 3 AND balance > -2;",
    "SELECT -id, +id, -(balance), (id) FROM accounts WHERE NOT (balance = 0) AND balance >= 0 AND balance < 5 AND balance = 5 AND id IS NULL;",
    "SELECT accounts.id, accounts.name FROM accounts WHERE accounts.id = $1 AND name = $2;",
    "SELECT id FROM accounts WHERE id = ? LIMIT ? OFFSET ?;",
    "SELECT id FROM accounts WHERE id > ? AND ? <= id AND balance IS NOT NULL;",
    "SELECT \"Quoted\", \"select\" FROM \"accounts\" WHERE \"select\" = 1;",
    "SELECT 9223372036854775807, 18446744073709551615, -9223372036854775808 FROM accounts;",
    "SELECT id FROM accounts WHERE name || 'a' = 'ba' OR name IS NULL AND (id + 1) * 2 <> 4;",
    "SELECT id FROM accounts WHERE ((((id)))) = (1 + (2 * (3 - 4))) % 5;",
    "SELECT day, seq FROM ledger WHERE day = 1 AND seq >= 2 AND seq < 10 AND amount <> 0;",
    "SELECT x, y FROM types_all WHERE k = 1 AND b = TRUE AND b <> FALSE AND t < 1 AND u >= 0 AND r = 1.5 AND d < 2.0 AND x = 'q';",
    "SELECT v FROM types_all WHERE bl = X'ABCD' OR bz IS NULL;",
    "SELECT id FROM accounts WHERE NOT NOT id IS NULL;",
    "SELECT id, name FROM accounts WHERE id = $1 AND balance = $1;",
    "SELECT 1 FROM accounts LIMIT 18446744073709551615;",
    "SELECT 1.5 || 'x' FROM accounts;",
    "SELECT ? FROM accounts;",
    "UPDATE accounts SET balance = balance + 1, name = 'z' WHERE id = 2;",
    "UPDATE accounts SET id = 9 WHERE id IS NOT NULL;",
    "UPDATE accounts SET balance = ? WHERE id = ?;",
    "UPDATE accounts SET balance = 5, name = NULL WHERE id = 1 AND name = 'a' OR id = 2;",
    "DELETE FROM accounts WHERE balance < 0 OR (id = 1 AND name IS NULL);",
    "DELETE FROM accounts;",
    "BEGIN; INSERT INTO accounts (id) VALUES (7); COMMIT;",
    "BEGIN TRANSACTION; ROLLBACK WORK; BEGIN WORK; COMMIT TRANSACTION;",
    "BEGIN; SAVEPOINT s1; RELEASE SAVEPOINT s1; ROLLBACK TO SAVEPOINT s1; ROLLBACK TO s1; RELEASE s1; ROLLBACK;",
    "rollback to savepoint x; COMMIT",
    "-- line comment\n/* block\ncomment */ SELECT id FROM accounts;",
    "SELECT id FROM accounts WHERE id = 1; SELECT id FROM accounts WHERE id = 2;",
];

const HOSTILE: &[&[u8]] = &[
    b"SELECT '",
    b"SELECT X'0",
    b"SELECT X'zz' FROM t",
    b"SELECT /* never closed",
    b"SELECT 12abc FROM t",
    b"SELECT $0 FROM t",
    b"SELECT $99999999999 FROM t",
    b"SELECT $1025 FROM t",
    b"SELECT ?, $1 FROM t",
    b"SELECT 18446744073709551616 FROM t",
    b"SELECT 1e999 FROM t",
    b"SELECT 1.2.3 FROM t",
    b"SELECT \xff\xfe FROM t",
    b"SELECT '\xc3' FROM t",
    b"SELECT \"\" FROM t",
    b"SELECT a FROM t WHERE a = 1 @ 2",
    b"SELECT DISTINCT a FROM t GROUP BY a HAVING a ORDER BY a",
    b"SELECT a FROM t1 JOIN t2 ON a = b",
    b"INSERT INTO t SELECT * FROM u",
    b"ALTER TABLE t ADD COLUMN c INT",
    b"SELECT a FROM t WHERE a BETWEEN 1 AND 2 OR a IN (1, 2) OR a LIKE 'x' OR CAST(a AS TEXT) = 'a' OR count(*) = 1",
    b"SELECT (SELECT 1 FROM t) FROM t",
    b"SELECT a FROM t WHERE a = b = c",
    b"SELECT a FROM t WHERE a IS NULL IS NULL",
    b"SELECT 1 FROM t; ;;; ; SAVEPOINT",
    b"CREATE TABLE t (a INT PRIMARY KEY, b INT PRIMARY KEY)",
    b"CREATE TABLE t (a DECIMAL(10,2) PRIMARY KEY)",
    b"CREATE TABLE t (a VARCHAR(10) PRIMARY KEY, b FLOAT PRIMARY KEY)",
    b"CREATE TABLE t ()",
    b"INSERT INTO t VALUES (1",
    b"UPDATE t SET a = WHERE",
    b"SELECT a FROM",
    b"\x00\x01\x02 SELECT",
    b"SELECT '\x7f' FROM t",
    b"SELECT # FROM t",
    b"SELECT a FROM t WHERE a = 1 AND",
    b"SELECT \xf0\x28\x8c\x28 FROM t",
    b"SELECT 1 FROM t WHERE a = -9223372036854775808 - 1",
];
