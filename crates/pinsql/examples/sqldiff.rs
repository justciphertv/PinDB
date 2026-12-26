// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Generates a deterministic SQL workload inside the SQLite-agreed subset, runs it through PinSQL,
//! and writes the script and PinSQL's per-statement results. `benchmarks/sqldiff.py` runs the same
//! script through SQLite and diffs the two result files. See `docs/SQL_DIALECT.md` (SQLite
//! differential scope) for what the generator leaves out and why.
//!
//! Usage: `sqldiff --seed N --count M --out DIR --work DIR [--profile base|indexed|query]
//! [--analyze-every N] [--spill-threshold BYTES]`
//!
//! `--analyze-every N` makes PinSQL alone run `ANALYZE` before every `N`th statement (outside a
//! transaction), so later statements are planned by the cost model. Results must not change.
//! `--spill-threshold BYTES` sets PinSQL's [`Limits::spill_threshold_bytes`], so with a small
//! value every full sort and hash join writes temporary files. Results must not change either.
//!
//! The `query` profile uses the `indexed` schema and gives every SELECT a total `ORDER BY`, so
//! results compare exactly (no `--unordered`), `LIMIT` and `OFFSET` included: plain SELECTs end
//! their keys with the primary key, grouped ones order by every group column, and `DISTINCT`
//! ones by every output column. It also generates aggregates without `GROUP BY` (one row), and
//! `HAVING`, `COUNT(DISTINCT ...)` and `AVG`, whose DOUBLE results print with six decimals, and
//! inner, LEFT and CROSS joins of two and three tables (self-joins, text keys, range
//! conditions), ordered by every table's primary key.
//!
//! The `indexed` profile adds secondary indexes (`CREATE INDEX IF NOT EXISTS`, including a
//! composite one) and UNIQUE and CHECK constraints, so queries run through index access paths and
//! writes through constraint checks. Foreign keys are left out: SQLite's DROP TABLE of a
//! referenced parent differs from PinDB's (see `docs/SQL_DIALECT.md`). Because an index range
//! returns rows in index order, run `sqldiff.py --unordered` on this profile.
//!
//! Output files: `DIR/seed-N.sql` (one statement per line, no trailing `;`) and
//! `DIR/seed-N.pinsql.txt` (one line per statement, tab separated):
//! * `<line> select <rows>` followed by one tab-separated `v1,v2,...` field per row
//! * `<line> count <n>` for INSERT, UPDATE and DELETE
//! * `<line> ddl` and `<line> tx`
//! * `<line> error <class>`, where the class is `constraint`, `no_table` or `other`

use std::{
    error::Error,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use pincore::{
    database::TransactionConfig,
    relational::{RelationalDatabase, Value},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{ErrorKind, QueryResult, Session};

type BenchResult<T> = Result<T, Box<dyn Error>>;

/// Deterministic generator state (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A value in `low..=high`.
    fn range(&mut self, low: i64, high: i64) -> i64 {
        let span = (high - low + 1) as u64;
        low + (self.next_u64() % span) as i64
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next_u64() % 100 < percent
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next_u64() % items.len() as u64) as usize]
    }

    fn word(&mut self) -> String {
        let len = self.range(1, 5) as usize;
        (0..len)
            .map(|_| char::from(b'a' + (self.next_u64() % 26) as u8))
            .collect()
    }
}

/// Column metadata for one generated table.
struct Table {
    name: &'static str,
    /// Integer columns, first is part of the key.
    ints: &'static [&'static str],
    /// Text columns.
    texts: &'static [&'static str],
    /// Primary-key columns, in key order. Never updated.
    key: &'static [&'static str],
    /// Small key range so duplicate keys happen.
    key_range: (i64, i64),
}

const T1: Table = Table {
    name: "t1",
    ints: &["id", "v"],
    texts: &["name"],
    key: &["id"],
    key_range: (-5, 40),
};
const T2: Table = Table {
    name: "t2",
    ints: &["a", "b", "n"],
    texts: &["c"],
    key: &["a", "b"],
    key_range: (0, 6),
};
const T3: Table = Table {
    name: "t3",
    ints: &["k"],
    texts: &["s"],
    key: &["k"],
    key_range: (0, 30),
};
const TABLES: [&Table; 3] = [&T1, &T2, &T3];

/// Set by `--profile indexed` and `--profile query`.
static INDEXED: AtomicBool = AtomicBool::new(false);
/// Set by `--profile query`: SELECTs carry `ORDER BY` (Phase 14).
static QUERY: AtomicBool = AtomicBool::new(false);
/// Set by `--analyze-every N`: PinSQL runs `ANALYZE` (outside any transaction) before every
/// `N`th statement, so the cost-based planner (Phase 14F) plans the rest. The script and SQLite
/// are unchanged; `ANALYZE` changes plans, never results.
static ANALYZE_EVERY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Set by `--spill-threshold BYTES` (Phase 14I).
static SPILL_THRESHOLD: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(usize::MAX);

fn query() -> bool {
    QUERY.load(Ordering::Relaxed)
}

fn indexed() -> bool {
    INDEXED.load(Ordering::Relaxed)
}

/// Secondary indexes of the `indexed` profile, per table.
fn index_sql(table: &Table) -> &'static [&'static str] {
    match table.name {
        "t1" => &[
            "CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)",
            "CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)",
        ],
        "t2" => &["CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)"],
        _ => &["CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)"],
    }
}

fn create_sql(table: &Table) -> String {
    if indexed() {
        return match table.name {
            // v stays above -40 (CHECK); name is UNIQUE (NULLs repeat freely).
            "t1" => "CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), \
                     name TEXT UNIQUE, PRIMARY KEY (id))"
                .to_owned(),
            "t2" => "CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, \
                     PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))"
                .to_owned(),
            _ => "CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))"
                .to_owned(),
        };
    }
    match table.name {
        "t1" => "CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT, name TEXT, PRIMARY KEY (id))"
            .to_owned(),
        "t2" => "CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b))"
            .to_owned(),
        _ => "CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))"
            .to_owned(),
    }
}

/// A non-zero literal divisor. Division by zero is excluded (SQLite returns NULL, PinSQL errors).
fn divisor(rng: &mut Rng) -> i64 {
    *rng.pick(&[2_i64, 3, 7, -3])
}

fn int_literal(rng: &mut Rng) -> String {
    rng.range(-50, 50).to_string()
}

fn text_literal(rng: &mut Rng) -> String {
    format!("'{}'", rng.word())
}

/// An integer expression over `table`'s integer columns. Operands stay small, so results never
/// approach the `BIGINT` range (overflow is excluded: SQLite converts to REAL, PinSQL errors).
fn int_expr(rng: &mut Rng, table: &Table, allow_mul: bool) -> String {
    let column = *rng.pick(table.ints);
    match rng.range(0, 9) {
        0..=3 => column.to_owned(),
        4 => int_literal(rng),
        5 | 6 => format!("{column} + {}", rng.range(1, 9)),
        7 => format!("{column} - {}", rng.range(1, 9)),
        8 => format!("{column} % {}", divisor(rng)),
        _ if allow_mul => format!("{column} * {}", rng.range(2, 3)),
        _ => format!("{column} / {}", divisor(rng)),
    }
}

fn text_expr(rng: &mut Rng, table: &Table) -> String {
    let column = *rng.pick(table.texts);
    match rng.range(0, 3) {
        0 => column.to_owned(),
        1 => text_literal(rng),
        2 => format!("{column} || {}", text_literal(rng)),
        _ => format!("{} || {column}", text_literal(rng)),
    }
}

fn comparison(rng: &mut Rng) -> &'static str {
    rng.pick(&["=", "<>", "<", "<=", ">", ">="])
}

/// A boolean predicate. Only the forms both engines agree on: no bare integers as booleans, no
/// comparisons between integer and text, and no NULL-producing keys.
fn predicate(rng: &mut Rng, table: &Table, depth: u32) -> String {
    if depth == 0 || rng.chance(45) {
        return match rng.range(0, 5) {
            0 | 1 => format!(
                "{} {} {}",
                int_expr(rng, table, true),
                comparison(rng),
                int_literal(rng)
            ),
            2 => {
                let column = *rng.pick(table.ints);
                let other = *rng.pick(table.ints);
                format!("{column} {} {other}", comparison(rng))
            }
            3 => {
                let column = if rng.chance(50) {
                    *rng.pick(table.ints)
                } else {
                    *rng.pick(table.texts)
                };
                if rng.chance(50) {
                    format!("{column} IS NULL")
                } else {
                    format!("{column} IS NOT NULL")
                }
            }
            4 => format!(
                "{} {} {}",
                text_expr(rng, table),
                comparison(rng),
                text_literal(rng)
            ),
            _ => format!(
                "{} {} {}",
                *rng.pick(table.texts),
                comparison(rng),
                *rng.pick(table.texts)
            ),
        };
    }
    match rng.range(0, 2) {
        0 => format!(
            "({}) AND ({})",
            predicate(rng, table, depth - 1),
            predicate(rng, table, depth - 1)
        ),
        1 => format!(
            "({}) OR ({})",
            predicate(rng, table, depth - 1),
            predicate(rng, table, depth - 1)
        ),
        _ => format!("NOT ({})", predicate(rng, table, depth - 1)),
    }
}

fn maybe_where(rng: &mut Rng, table: &Table) -> String {
    if rng.chance(70) {
        format!(" WHERE {}", predicate(rng, table, 2))
    } else {
        String::new()
    }
}

fn nullable_int(rng: &mut Rng) -> String {
    if rng.chance(15) {
        "NULL".to_owned()
    } else {
        int_literal(rng)
    }
}

fn nullable_text(rng: &mut Rng) -> String {
    if rng.chance(15) {
        "NULL".to_owned()
    } else {
        text_literal(rng)
    }
}

fn key_value(rng: &mut Rng, table: &Table) -> i64 {
    rng.range(table.key_range.0, table.key_range.1)
}

fn insert(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    let rows = rng.range(1, 3);
    // One column list per statement, so every row in the VALUES list has the same shape.
    // For t3 the text column is either written (possibly NULL, which violates NOT NULL) or left
    // out so its DEFAULT applies.
    let with_text = rng.chance(70);
    let mut values = Vec::new();
    for _ in 0..rows {
        let row = match table.name {
            "t1" => format!(
                "({}, {}, {})",
                key_value(rng, table),
                nullable_int(rng),
                nullable_text(rng)
            ),
            "t2" => format!(
                "({}, {}, {}, {})",
                key_value(rng, table),
                key_value(rng, table),
                nullable_int(rng),
                nullable_text(rng)
            ),
            _ if !with_text => format!("({})", key_value(rng, table)),
            _ if rng.chance(10) => format!("({}, NULL)", key_value(rng, table)),
            _ => format!("({}, {})", key_value(rng, table), text_literal(rng)),
        };
        values.push(row);
    }
    let columns = match table.name {
        "t1" => "id, v, name",
        "t2" => "a, b, n, c",
        _ if with_text => "k, s",
        _ => "k",
    };
    format!(
        "INSERT INTO {} ({columns}) VALUES {}",
        table.name,
        values.join(", ")
    )
}

fn update(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    // Each target column is assigned at most once. PinSQL rejects a repeated target
    // (`column is assigned twice`), and SQLite keeps the last value, so the generator avoids it.
    // Key columns are never assigned, which avoids the documented row-at-a-time move rule.
    let mut candidates: Vec<(&str, bool)> = table
        .ints
        .iter()
        .copied()
        .filter(|column| !table.key.contains(column))
        .map(|column| (column, false))
        .chain(table.texts.iter().map(|column| (*column, true)))
        .collect();
    let mut assignments = Vec::new();
    for _ in 0..rng.range(1, 2) {
        if candidates.is_empty() {
            break;
        }
        let index = (rng.next_u64() % candidates.len() as u64) as usize;
        let (column, is_text) = candidates.swap_remove(index);
        if is_text {
            if rng.chance(50) {
                assignments.push(format!("{column} = {column} || {}", text_literal(rng)));
            } else if table.name != "t3" && rng.chance(50) {
                // t3.s is NOT NULL. PinSQL rejects a literal NULL for it at bind time, even when
                // no row matches, while SQLite checks only the rows it updates. Excluded.
                assignments.push(format!("{column} = {}", nullable_text(rng)));
            } else {
                assignments.push(format!("{column} = {}", text_literal(rng)));
            }
        } else {
            let value = match rng.range(0, 3) {
                0 => int_literal(rng),
                1 => format!("{column} + {}", rng.range(1, 9)),
                2 => format!("{column} - {}", rng.range(1, 9)),
                _ => format!("{column} % {}", divisor(rng)),
            };
            assignments.push(format!("{column} = {value}"));
        }
    }
    format!(
        "UPDATE {} SET {}{}",
        table.name,
        assignments.join(", "),
        maybe_where(rng, table)
    )
}

fn delete(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    format!("DELETE FROM {}{}", table.name, maybe_where(rng, table))
}

fn select(rng: &mut Rng) -> String {
    if query() {
        return query_select(rng);
    }
    let table = *rng.pick(&TABLES);
    let items = if rng.chance(30) {
        "*".to_owned()
    } else {
        let count = rng.range(1, 3);
        (0..count)
            .map(|index| match rng.range(0, 3) {
                0 => (*rng.pick(table.ints)).to_owned(),
                1 => (*rng.pick(table.texts)).to_owned(),
                2 => int_expr(rng, table, false),
                _ => format!("{} AS al{index}", int_expr(rng, table, false)),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Without ORDER BY, an index range returns index order, so the indexed profile compares
    // rows as a multiset and generates no LIMIT (which would pick an order-dependent subset).
    let limit = if !indexed() && rng.chance(25) {
        let limit = rng.range(0, 12);
        if rng.chance(50) {
            format!(" LIMIT {limit} OFFSET {}", rng.range(0, 5))
        } else {
            format!(" LIMIT {limit}")
        }
    } else {
        String::new()
    };
    format!(
        "SELECT {items} FROM {}{}{limit}",
        table.name,
        maybe_where(rng, table)
    )
}

/// A `SELECT` with `ORDER BY` (profile `query`). Random keys come first, then every
/// primary-key column, so the order is total and `LIMIT`/`OFFSET` pick the same rows in both
/// engines. Keys are columns, expressions, output column numbers or aliases.
fn query_select(rng: &mut Rng) -> String {
    match rng.range(0, 11) {
        0..=3 => {}
        4 | 5 => return grouped_select(rng),
        6 => return total_select(rng),
        7 => return distinct_select(rng),
        _ => return join_select(rng),
    }
    let table = *rng.pick(&TABLES);
    let count = rng.range(1, 3);
    let items: Vec<String> = (0..count)
        .map(|index| match rng.range(0, 3) {
            0 => (*rng.pick(table.ints)).to_owned(),
            1 => (*rng.pick(table.texts)).to_owned(),
            2 => int_expr(rng, table, false),
            _ => format!("{} AS al{index}", int_expr(rng, table, false)),
        })
        .collect();
    let mut keys = Vec::new();
    for _ in 0..rng.range(1, 2) {
        let key = match rng.range(0, 4) {
            0 => (*rng.pick(table.ints)).to_owned(),
            1 => (*rng.pick(table.texts)).to_owned(),
            2 => int_expr(rng, table, false),
            3 => rng.range(1, items.len() as i64).to_string(),
            _ => match items.iter().position(|item| item.contains(" AS al")) {
                Some(index) => format!("al{index}"),
                None => (*rng.pick(table.ints)).to_owned(),
            },
        };
        keys.push(format!("{key}{}", direction(rng)));
    }
    for column in table.key {
        keys.push(format!(
            "{column}{}",
            if rng.chance(30) { " DESC" } else { "" }
        ));
    }
    let limit = if rng.chance(40) {
        let limit = rng.range(0, 12);
        if rng.chance(50) {
            format!(" LIMIT {limit} OFFSET {}", rng.range(0, 5))
        } else {
            format!(" LIMIT {limit}")
        }
    } else {
        String::new()
    };
    format!(
        "SELECT {} FROM {}{} ORDER BY {}{limit}",
        items.join(", "),
        table.name,
        maybe_where(rng, table),
        keys.join(", ")
    )
}

/// A random aggregate call over `table`. Sums stay small, so they never overflow.
fn aggregate_call(rng: &mut Rng, table: &Table) -> String {
    let int = *rng.pick(table.ints);
    let any = if rng.chance(50) {
        int
    } else {
        *rng.pick(table.texts)
    };
    let distinct = if rng.chance(20) { "DISTINCT " } else { "" };
    match rng.range(0, 6) {
        0 => "COUNT(*)".to_owned(),
        1 => format!("COUNT({distinct}{any})"),
        2 => format!("SUM({distinct}{int})"),
        3 => format!("MIN({any})"),
        4 => format!("MAX({any})"),
        5 => format!("AVG({distinct}{int})"),
        _ => format!("SUM({})", int_expr(rng, table, false)),
    }
}

/// `GROUP BY` one or two columns, optional `HAVING`, ordered by every group column so the order
/// is total.
fn grouped_select(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    let columns: Vec<&str> = table.ints.iter().chain(table.texts).copied().collect();
    let mut groups: Vec<&str> = Vec::new();
    for _ in 0..rng.range(1, 2) {
        let column = *rng.pick(&columns);
        if !groups.contains(&column) {
            groups.push(column);
        }
    }
    let mut items: Vec<String> = groups.iter().map(|column| (*column).to_owned()).collect();
    for _ in 0..rng.range(1, 3) {
        items.push(aggregate_call(rng, table));
    }
    let having = if rng.chance(30) {
        match rng.range(0, 2) {
            0 => format!(" HAVING COUNT(*) > {}", rng.range(0, 3)),
            1 => format!(
                " HAVING SUM({}) > {}",
                rng.pick(table.ints),
                rng.range(-20, 20)
            ),
            _ => format!(" HAVING MIN({}) IS NOT NULL", rng.pick(&columns)),
        }
    } else {
        String::new()
    };
    let order: Vec<String> = groups
        .iter()
        .map(|column| format!("{column}{}", direction(rng)))
        .collect();
    let limit = if rng.chance(30) {
        format!(" LIMIT {}", rng.range(0, 6))
    } else {
        String::new()
    };
    format!(
        "SELECT {} FROM {}{} GROUP BY {}{having} ORDER BY {}{limit}",
        items.join(", "),
        table.name,
        maybe_where(rng, table),
        groups.join(", "),
        order.join(", ")
    )
}

/// Aggregates over the whole (filtered) table: always one row.
fn total_select(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    let items: Vec<String> = (0..rng.range(1, 3))
        .map(|_| aggregate_call(rng, table))
        .collect();
    format!(
        "SELECT {} FROM {}{}",
        items.join(", "),
        table.name,
        maybe_where(rng, table)
    )
}

/// `SELECT DISTINCT`, ordered by every output column.
fn distinct_select(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    let columns: Vec<&str> = table.ints.iter().chain(table.texts).copied().collect();
    let mut items: Vec<String> = Vec::new();
    for _ in 0..rng.range(1, 2) {
        let item = if rng.chance(70) {
            (*rng.pick(&columns)).to_owned()
        } else {
            int_expr(rng, table, false)
        };
        if !items.contains(&item) {
            items.push(item);
        }
    }
    let order: Vec<String> = (1..=items.len())
        .map(|number| format!("{number}{}", direction(rng)))
        .collect();
    let limit = if rng.chance(30) {
        format!(" LIMIT {}", rng.range(0, 6))
    } else {
        String::new()
    };
    format!(
        "SELECT DISTINCT {} FROM {}{} ORDER BY {}{limit}",
        items.join(", "),
        table.name,
        maybe_where(rng, table),
        order.join(", ")
    )
}

/// A join of two or three tables (profile `query`), ordered by every primary-key column of
/// every table so the order is total; a LEFT JOIN's padded rows sort by their NULL keys.
fn join_select(rng: &mut Rng) -> String {
    // FROM clause; primary-key columns of every table, in order; columns to select from; WHERE
    // clauses that name only tables in this FROM clause.
    type Shape = (
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
    );
    const T1_T3: &[&str] = &[
        "",
        " WHERE t1.id > 3",
        " WHERE t3.k <> 5",
        " WHERE t3.s IS NOT NULL",
    ];
    let shapes: &[Shape] = &[
        (
            "t1 JOIN t3 ON t3.k = t1.v",
            &["t1.id", "t3.k"],
            &["t1.id", "t1.v", "t1.name", "t3.k", "t3.s"],
            T1_T3,
        ),
        (
            "t1 LEFT JOIN t3 ON t3.k = t1.v",
            &["t1.id", "t3.k"],
            &["t1.id", "t1.name", "t3.k", "t3.s"],
            T1_T3,
        ),
        (
            "t1 LEFT JOIN t2 ON t2.a = t1.id AND t2.n > 0",
            &["t1.id", "t2.a", "t2.b"],
            &["t1.id", "t1.v", "t2.b", "t2.n", "t2.c"],
            &["", " WHERE t1.id > 3", " WHERE t2.n IS NULL"],
        ),
        (
            "t2 JOIN t1 ON t1.id = t2.b",
            &["t2.a", "t2.b", "t1.id"],
            &["t2.a", "t2.n", "t1.v", "t1.name"],
            &["", " WHERE t1.id > 3", " WHERE t2.n IS NULL"],
        ),
        (
            "t1 x JOIN t1 y ON y.v = x.v",
            &["x.id", "y.id"],
            &["x.id", "y.id", "x.v", "y.name"],
            &["", " WHERE x.v > 0", " WHERE y.name IS NOT NULL"],
        ),
        (
            "t3 JOIN t1 ON t1.name = t3.s",
            &["t3.k", "t1.id"],
            &["t3.k", "t3.s", "t1.id", "t1.v"],
            T1_T3,
        ),
        (
            "t1 JOIN t3 ON t3.k < t1.v AND t3.k > t1.v - 4",
            &["t1.id", "t3.k"],
            &["t1.id", "t1.v", "t3.k"],
            T1_T3,
        ),
        (
            "t1 JOIN t2 ON t2.a = t1.id LEFT JOIN t3 ON t3.k = t2.n",
            &["t1.id", "t2.a", "t2.b", "t3.k"],
            &["t1.id", "t2.b", "t2.n", "t3.k", "t3.s"],
            &[
                "",
                " WHERE t1.id > 3",
                " WHERE t3.k <> 5",
                " WHERE t2.n IS NULL",
            ],
        ),
        (
            "t3 LEFT JOIN t1 ON t1.v = t3.k + 1 LEFT JOIN t2 ON t2.a = t1.id AND t2.b = t3.k",
            &["t3.k", "t1.id", "t2.a", "t2.b"],
            &["t3.k", "t1.id", "t1.v", "t2.c"],
            &[
                "",
                " WHERE t1.id > 3",
                " WHERE t3.k <> 5",
                " WHERE t2.n IS NULL",
            ],
        ),
        (
            "t3 CROSS JOIN t2",
            &["t3.k", "t2.a", "t2.b"],
            &["t3.k", "t2.a", "t2.b", "t2.n"],
            &["", " WHERE t3.k <> 5", " WHERE t2.n IS NULL"],
        ),
    ];
    let (from, keys, columns, filters) = *rng.pick(shapes);
    let filter = *rng.pick(filters);
    if rng.chance(25) {
        // Aggregated: count the right side per left key.
        let group = keys[0];
        let counted = keys[keys.len() - 1];
        return format!(
            "SELECT {group}, COUNT(*), COUNT({counted}) FROM {from}{filter} GROUP BY {group} \
             ORDER BY {group}"
        );
    }
    let mut items: Vec<&str> = Vec::new();
    for _ in 0..rng.range(1, 3) {
        let column = *rng.pick(columns);
        if !items.contains(&column) {
            items.push(column);
        }
    }
    let order: Vec<String> = keys
        .iter()
        .map(|key| format!("{key}{}", if rng.chance(30) { " DESC" } else { "" }))
        .collect();
    let limit = if rng.chance(30) {
        format!(" LIMIT {}", rng.range(0, 8))
    } else {
        String::new()
    };
    format!(
        "SELECT {} FROM {from}{filter} ORDER BY {}{limit}",
        items.join(", "),
        order.join(", ")
    )
}

fn direction(rng: &mut Rng) -> &'static str {
    match rng.range(0, 5) {
        0 => " DESC",
        1 => " ASC",
        2 => " DESC NULLS FIRST",
        3 => " NULLS LAST",
        _ => "",
    }
}

fn ddl(rng: &mut Rng) -> String {
    let table = *rng.pick(&TABLES);
    if indexed() && rng.chance(30) {
        return (*rng.pick(index_sql(table))).to_owned();
    }
    match rng.range(0, 9) {
        0..=5 => create_sql(table),
        6..=8 => format!("DROP TABLE IF EXISTS {}", table.name),
        _ => format!("DROP TABLE {}", table.name),
    }
}

/// One generated statement, chosen by weight.
fn statement(rng: &mut Rng) -> String {
    match rng.range(0, 99) {
        0..=29 => insert(rng),
        30..=59 => select(rng),
        60..=79 => update(rng),
        80..=92 => delete(rng),
        _ => ddl(rng),
    }
}

/// Builds the script. Most statements sit inside `BEGIN ... COMMIT` or `ROLLBACK` blocks so the
/// run does not wait on one durable commit per statement. The rest run in autocommit.
fn script(seed: u64, count: usize) -> Vec<String> {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut lines: Vec<String> = TABLES.iter().map(|table| create_sql(table)).collect();
    if indexed() {
        for table in TABLES {
            lines.extend(index_sql(table).iter().map(|sql| (*sql).to_owned()));
        }
    }
    while lines.len() < count {
        if rng.chance(25) {
            lines.push(statement(&mut rng));
            continue;
        }
        // Recreate a random table often, so most statements find their table.
        if rng.chance(40) {
            let table: &Table = TABLES[(rng.next_u64() % TABLES.len() as u64) as usize];
            lines.push(create_sql(table));
        }
        lines.push("BEGIN".to_owned());
        for _ in 0..rng.range(1, 12) {
            lines.push(statement(&mut rng));
        }
        lines.push(if rng.chance(80) { "COMMIT" } else { "ROLLBACK" }.to_owned());
    }
    lines.truncate(count);
    lines
}

fn render(value: &Value) -> String {
    match value {
        Value::Null => "NULL".to_owned(),
        Value::Int64(number) => number.to_string(),
        Value::Text(text) => text.clone(),
        // AVG is the only float the workload produces.
        Value::Float64(number) => format!("{number:.6}"),
        other => panic!("sqldiff generates only INTEGER and TEXT columns, got {other:?}"),
    }
}

/// The error class both sides must agree on.
fn error_class(error: &pinsql::Error) -> &'static str {
    match error.engine_error() {
        Some(
            pincore::relational::Error::DuplicateKey
            | pincore::relational::Error::UniqueViolation(_)
            | pincore::relational::Error::CheckViolation(_),
        ) => "constraint",
        _ => match error.kind() {
            ErrorKind::UnknownTable => "no_table",
            // NOT NULL violations are raised as `Semantic` errors whose message says so.
            ErrorKind::Semantic if error.message().contains("NOT NULL") => "constraint",
            _ => "other",
        },
    }
}

fn run_pinsql(lines: &[String], work: &Path) -> BenchResult<String> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let directory = work.join(format!("sqldiff-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&directory)?;
    let result = run_in(lines, &directory);
    // The directory was created for this run and is removed at its end.
    let _ = fs::remove_dir_all(&directory);
    result
}

fn run_in(lines: &[String], directory: &Path) -> BenchResult<String> {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [0x6d; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let db = RelationalDatabase::create(
        directory.join("tree"),
        directory.join("wal"),
        4096,
        start,
        TransactionConfig::default(),
    )?;
    let spill = SPILL_THRESHOLD.load(Ordering::Relaxed);
    let mut session = if spill == usize::MAX {
        Session::new(&db)
    } else {
        Session::with_limits(
            &db,
            pinsql::Limits {
                spill_threshold_bytes: spill,
                ..pinsql::Limits::DEFAULT
            },
        )
    };
    let mut out = String::new();
    let every = ANALYZE_EVERY.load(Ordering::Relaxed);
    for (index, line) in lines.iter().enumerate() {
        let number = index + 1;
        if every > 0 && index % every == 0 && !session.in_transaction() {
            session.execute("ANALYZE", &[])?;
        }
        match session.execute(line, &[]) {
            Ok(QueryResult::Select { rows, .. }) => {
                write!(out, "{number}\tselect\t{}", rows.len())?;
                for row in rows {
                    let fields: Vec<String> = row.iter().map(render).collect();
                    write!(out, "\t{}", fields.join(","))?;
                }
                out.push('\n');
            }
            Ok(QueryResult::Affected(count)) => writeln!(out, "{number}\tcount\t{count}")?,
            Ok(QueryResult::Ddl) => writeln!(out, "{number}\tddl")?,
            Ok(QueryResult::Transaction) => writeln!(out, "{number}\ttx")?,
            Ok(other) => return Err(format!("unexpected result {other:?}").into()),
            Err(error) => writeln!(out, "{number}\terror\t{}", error_class(&error))?,
        }
    }
    drop(session);
    db.shutdown()?;
    Ok(out)
}

fn arguments() -> BenchResult<(u64, usize, PathBuf, PathBuf)> {
    let mut seed = None;
    let mut count = None;
    let mut out = None;
    let mut work = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seed" => seed = Some(value.parse()?),
            "--count" => count = Some(value.parse()?),
            "--out" => out = Some(PathBuf::from(value)),
            "--work" => work = Some(PathBuf::from(value)),
            "--analyze-every" => ANALYZE_EVERY.store(value.parse()?, Ordering::Relaxed),
            "--spill-threshold" => SPILL_THRESHOLD.store(value.parse()?, Ordering::Relaxed),
            "--profile" => match value.as_str() {
                "base" => {}
                "indexed" => INDEXED.store(true, Ordering::Relaxed),
                "query" => {
                    INDEXED.store(true, Ordering::Relaxed);
                    QUERY.store(true, Ordering::Relaxed);
                }
                other => return Err(format!("unknown profile {other}").into()),
            },
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    Ok((
        seed.ok_or("--seed is required")?,
        count.ok_or("--count is required")?,
        out.ok_or("--out is required")?,
        work.ok_or("--work is required")?,
    ))
}

fn main() -> BenchResult<()> {
    let (seed, count, out, work) = arguments()?;
    fs::create_dir_all(&out)?;
    fs::create_dir_all(&work)?;
    let lines = script(seed, count);
    let results = run_pinsql(&lines, &work)?;

    let mut sql = lines.join("\n");
    sql.push('\n');
    fs::write(out.join(format!("seed-{seed}.sql")), sql)?;
    fs::write(out.join(format!("seed-{seed}.pinsql.txt")), results)?;
    println!("seed={seed} statements={}", lines.len());
    Ok(())
}
