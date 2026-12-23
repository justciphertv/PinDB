// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Join, aggregate and top-k read latency (Phase 14D).
//!
//! Builds `customers(id BIGINT PRIMARY KEY, name TEXT NOT NULL)` with `--customers` rows (default
//! 10,000) and `orders(id BIGINT PRIMARY KEY, cid BIGINT NOT NULL, amount BIGINT NOT NULL)` with
//! `--orders` rows (default 200,000) and an index on `orders(cid)`. Order `i` belongs to customer
//! `(i * 7919) % (customers * 9 / 10)`, so the last tenth of the customers have no orders. Every
//! statement is prepared once and run `--ops` times per trial through `visit_prepared_ref`, with
//! start keys from a fixed PRNG; the median of `--trials` trials is reported.
//!
//! Workloads:
//! * `pk_join`: 1,000 orders by id range joined to their customer (index nested loop on the
//!   customers primary key).
//! * `pk_lookups`: the same 1,000 orders read by a prepared range, then one prepared point read
//!   of `customers` per order: what an application does without a join. Phase 14D acceptance:
//!   `pk_join` is no slower than this.
//! * `left_join`: 100 customers by id range with their orders (index nested loop through
//!   `orders(cid)`), customers without orders padded with NULLs.
//! * `group_join`: the same 100 customers joined to their orders, grouped by name with `COUNT(*)`
//!   and `SUM(amount)`.
//! * `group_scan`: `COUNT(*)` and `SUM(amount)` per `cid` over the whole orders table.
//! * `top_k`: the 10 largest amounts in the orders table.
//! * `full_scan`: a filter over the whole orders table that matches no row, for the cost of the
//!   scan beneath `group_scan` and `top_k`.
//!
//! `benchmarks/sqlite-joinbench.c` runs the same fixture and statements on SQLite. Output: `#`
//! header lines, then `workload,ops,rows_per_op,checksum,us_per_op` with the median. Per-trial
//! rows go to stderr. `--only WORKLOAD` runs one workload, for profiling. The work directory must come from `PINBENCH_WORK_DIR`.

use std::{
    env,
    error::Error,
    fs,
    ops::ControlFlow,
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use pincore::{
    btree::BufferPoolConfig,
    database::TransactionConfig,
    relational::{RelationalDatabase, Value, ValueRef},
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};
use pinsql::{PreparedStatement, Session};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Config {
    customers: i64,
    orders: i64,
    trials: usize,
    ops: usize,
    scan_ops: usize,
    only: Option<String>,
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        customers: 10_000,
        orders: 200_000,
        trials: 5,
        ops: 200,
        scan_ops: 10,
        only: None,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--customers" => config.customers = value()?.parse()?,
            "--orders" => config.orders = value()?.parse()?,
            "--trials" => config.trials = value()?.parse()?,
            "--ops" => config.ops = value()?.parse()?,
            "--scan-ops" => config.scan_ops = value()?.parse()?,
            "--only" => config.only = Some(value()?),
            other => {
                return Err(format!(
                    "unknown flag {other}; usage: joinbench [--customers N] [--orders N] \
                     [--trials N] [--ops N] [--scan-ops N] [--only WORKLOAD]"
                )
                .into());
            }
        }
    }
    if config.customers < 1_000 || config.orders < 2_000 {
        return Err("--customers must be at least 1000 and --orders at least 2000".into());
    }
    Ok(config)
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// xorshift64, seeded per workload; the C counterpart uses the same generator.
struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as i64
    }
}

fn fixture(scratch: &Scratch, config: &Config) -> BenchResult<RelationalDatabase> {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [0x6a; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let tx_config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 64 << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let db = RelationalDatabase::create(
        scratch.0.join("tree"),
        scratch.0.join("wal"),
        (config.orders as usize).div_ceil(32) + 1024,
        start,
        tx_config,
    )?;
    let mut s = Session::new(&db);
    s.execute(
        "CREATE TABLE customers (id BIGINT PRIMARY KEY, name TEXT NOT NULL)",
        &[],
    )?;
    s.execute(
        "CREATE TABLE orders (id BIGINT PRIMARY KEY, cid BIGINT NOT NULL, amount BIGINT NOT NULL)",
        &[],
    )?;
    s.execute("CREATE INDEX orders_cid ON orders (cid)", &[])?;
    let owners = config.customers * 9 / 10;
    let mut id = 0;
    while id < config.customers {
        let end = (id + 1_000).min(config.customers);
        let values: Vec<String> = (id..end)
            .map(|row| format!("({row}, 'customer-{row:05}')"))
            .collect();
        s.execute(
            &format!("INSERT INTO customers VALUES {}", values.join(", ")),
            &[],
        )?;
        id = end;
    }
    let mut id = 0;
    while id < config.orders {
        let end = (id + 1_000).min(config.orders);
        let values: Vec<String> = (id..end)
            .map(|row| {
                format!(
                    "({row}, {}, {})",
                    (row * 7919) % owners,
                    (row * 31) % 100_003
                )
            })
            .collect();
        s.execute(
            &format!("INSERT INTO orders VALUES {}", values.join(", ")),
            &[],
        )?;
        id = end;
    }
    drop(s);
    db.checkpoint()?;
    Ok(db)
}

fn int(value: &ValueRef<'_>) -> i64 {
    match value {
        ValueRef::Int64(v) => *v,
        _ => 0,
    }
}

/// Runs a prepared statement and folds its rows into (rows, checksum).
fn visit(
    s: &mut Session<'_>,
    statement: &mut PreparedStatement,
    params: &[Value],
    acc: &mut (u64, i64),
) -> BenchResult<()> {
    s.visit_prepared_ref(statement, params, 4096, |_, row| {
        acc.0 += 1;
        acc.1 = acc.1.wrapping_add(row.iter().map(int).sum::<i64>());
        ControlFlow::Continue(())
    })?;
    Ok(())
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let base = PathBuf::from(
        env::var_os("PINBENCH_WORK_DIR")
            .ok_or("PINBENCH_WORK_DIR is not set; point it at the benchmark volume")?,
    );
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let scratch = Scratch(base.join(format!("joinbench-{}-{nonce}", std::process::id())));
    fs::create_dir(&scratch.0)?;
    let db = fixture(&scratch, &config)?;
    let mut s = Session::new(&db);

    let mut pk_join = s.prepare(
        "SELECT o.id, o.amount, c.id FROM orders o JOIN customers c ON c.id = o.cid \
         WHERE o.id >= ? AND o.id < ?",
    )?;
    let mut order_range =
        s.prepare("SELECT id, amount, cid FROM orders WHERE id >= ? AND id < ?")?;
    let mut customer = s.prepare("SELECT id FROM customers WHERE id = ?")?;
    let mut left_join = s.prepare(
        "SELECT c.id, o.id, o.amount FROM customers c LEFT JOIN orders o ON o.cid = c.id \
         WHERE c.id >= ? AND c.id < ?",
    )?;
    let mut group_join = s.prepare(
        "SELECT c.name, COUNT(*), SUM(o.amount) FROM customers c JOIN orders o ON o.cid = c.id \
         WHERE c.id >= ? AND c.id < ? GROUP BY c.name",
    )?;
    let mut group_scan = s.prepare("SELECT cid, COUNT(*), SUM(amount) FROM orders GROUP BY cid")?;
    let mut top_k = s.prepare("SELECT id, amount FROM orders ORDER BY amount DESC LIMIT 10")?;
    let mut full_scan = s.prepare("SELECT id, amount FROM orders WHERE amount < 0")?;

    println!(
        "# joinbench customers={} orders={} trials={} ops={} scan_ops={}",
        config.customers, config.orders, config.trials, config.ops, config.scan_ops
    );
    println!("workload,ops,rows_per_op,checksum,us_per_op");
    eprintln!("workload,trial,us_per_op");
    let workloads = [
        "pk_join",
        "pk_lookups",
        "left_join",
        "group_join",
        "group_scan",
        "top_k",
        "full_scan",
    ];
    for (seed, workload) in workloads.iter().enumerate() {
        if config.only.as_deref().is_some_and(|only| only != *workload) {
            continue;
        }
        let ops = if matches!(*workload, "group_scan" | "top_k" | "full_scan") {
            config.scan_ops
        } else {
            config.ops
        };
        let mut times = Vec::with_capacity(config.trials);
        let mut result = (0, 0);
        for trial in 0..config.trials {
            // `pk_lookups` reads the same orders as `pk_join`.
            let seed = if *workload == "pk_lookups" { 0 } else { seed };
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ (seed as u64 + 1));
            let mut acc = (0u64, 0i64);
            let mut cids = Vec::with_capacity(1_000);
            let began = Instant::now();
            for _ in 0..ops {
                match *workload {
                    "pk_join" | "pk_lookups" => {
                        let low = rng.below(config.orders - 1_000);
                        let params = [Value::Int64(low), Value::Int64(low + 1_000)];
                        if *workload == "pk_join" {
                            visit(&mut s, &mut pk_join, &params, &mut acc)?;
                            continue;
                        }
                        cids.clear();
                        s.visit_prepared_ref(&mut order_range, &params, 4096, |_, row| {
                            acc.1 = acc.1.wrapping_add(int(&row[0]) + int(&row[1]));
                            cids.push(int(&row[2]));
                            ControlFlow::Continue(())
                        })?;
                        for cid in &cids {
                            visit(&mut s, &mut customer, &[Value::Int64(*cid)], &mut acc)?;
                        }
                    }
                    "left_join" | "group_join" => {
                        let low = rng.below(config.customers - 100);
                        let params = [Value::Int64(low), Value::Int64(low + 100)];
                        let statement = if *workload == "left_join" {
                            &mut left_join
                        } else {
                            &mut group_join
                        };
                        visit(&mut s, statement, &params, &mut acc)?;
                    }
                    "group_scan" => visit(&mut s, &mut group_scan, &[], &mut acc)?,
                    "top_k" => visit(&mut s, &mut top_k, &[], &mut acc)?,
                    _ => visit(&mut s, &mut full_scan, &[], &mut acc)?,
                }
            }
            let us = began.elapsed().as_secs_f64() * 1e6 / ops as f64;
            eprintln!("{workload},{trial},{us:.2}");
            times.push(us);
            result = acc;
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{workload},{ops},{},{},{:.2}",
            result.0 / ops as u64,
            result.1,
            times[times.len() / 2]
        );
    }
    Ok(())
}
