// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Planner benchmark (Phases 14F and 14G): does the cost-based planner pick the plan that measures fastest?
//!
//! Builds `t(id BIGINT PRIMARY KEY, a, b, c, e BIGINT NOT NULL, pad TEXT NOT NULL)` with `--rows`
//! rows (default 200,000): `a` has 1,000 values (index `t_a`), `b` 10 (index `t_b`), `c` is
//! unique (unique index `t_c`), `e` has 100 values and no index, and `pad` is 40 bytes. `u(id
//! BIGINT PRIMARY KEY, tid, w BIGINT NOT NULL)` has a quarter as many rows, `tid` refers to `t`
//! (index `u_tid`) and `w` has 100 values. `v(id BIGINT PRIMARY KEY, label TEXT NOT NULL)` has 100
//! rows. Values come from a fixed mixing function, so they are not correlated with `id`.
//!
//! Modes:
//! * `calibrate`: per-row costs of the basic access paths, for the cost model's constants.
//! * `suite` (default): for every query of the suite, prepares it once without statistics (the
//!   rule planner's plan) and runs `ANALYZE`, then measures every alternative plan the cost
//!   planner considered and reports which it chose, which measured fastest, and the rule plan.
//!
//! * `planning`: microseconds to prepare each suite query without and with statistics.
//! * `explain` (Phase 14H): microseconds per execution of 32-row reads, plain and under
//!   `EXPLAIN ANALYZE`, in alternating rounds, with the median ratio; and the plan run unmeasured
//!   and measured, rows discarded. With `PLANBENCH_AA` set, both of the last two runs are
//!   unmeasured, which shows the method's spread.
//! * `spill` (Phase 14I): a full sort and a hash join, in memory and spilling to temporary files
//!   at a tenth of their size, with what each costs and checks that both give the same rows.
//!
//! Output: `#` header lines, then CSV rows. The work directory must come from
//! `PINBENCH_WORK_DIR`.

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
use pinsql::{Limits, PreparedStatement, QueryResult, Session};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Config {
    rows: i64,
    trials: usize,
    mode: String,
    only: Option<String>,
}

fn parse_args() -> BenchResult<Config> {
    let mut config = Config {
        rows: 200_000,
        trials: 5,
        mode: "suite".to_owned(),
        only: None,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--rows" => config.rows = value()?.parse()?,
            "--trials" => config.trials = value()?.parse()?,
            "--mode" => config.mode = value()?,
            "--only" => config.only = Some(value()?),
            other => {
                return Err(format!(
                    "unknown flag {other}; usage: planbench [--rows N] [--trials N] \
                     [--mode suite|calibrate|planning|explain|spill] [--only QUERY]"
                )
                .into());
            }
        }
    }
    if config.rows < 10_000 {
        return Err("--rows must be at least 10000".into());
    }
    Ok(config)
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn fixture(scratch: &Scratch, rows: i64) -> BenchResult<RelationalDatabase> {
    let start = WalStart {
        identity: WalIdentity {
            database_id: [0x7b; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };
    let tx_config = TransactionConfig {
        buffer_pool: BufferPoolConfig {
            memory_budget_bytes: 128 << 20,
            ..BufferPoolConfig::default()
        },
        ..TransactionConfig::default()
    };
    let db = RelationalDatabase::create(
        scratch.0.join("tree"),
        scratch.0.join("wal"),
        (rows as usize) + 16_384,
        start,
        tx_config,
    )?;
    let mut s = Session::new(&db);
    for sql in [
        "CREATE TABLE t (id BIGINT PRIMARY KEY, a BIGINT NOT NULL, b BIGINT NOT NULL, \
         c BIGINT NOT NULL, e BIGINT NOT NULL, pad TEXT NOT NULL)",
        "CREATE INDEX t_b ON t (b)",
        "CREATE INDEX t_a ON t (a)",
        "CREATE UNIQUE INDEX t_c ON t (c)",
        "CREATE TABLE u (id BIGINT PRIMARY KEY, tid BIGINT NOT NULL, w BIGINT NOT NULL)",
        "CREATE INDEX u_tid ON u (tid)",
        "CREATE TABLE v (id BIGINT PRIMARY KEY, label TEXT NOT NULL)",
    ] {
        s.execute(sql, &[])?;
    }
    let insert = |s: &mut Session<'_>, table: &str, count: i64, row: &dyn Fn(i64) -> String| {
        let mut id = 0;
        while id < count {
            let end = (id + 200).min(count);
            let values: Vec<String> = (id..end).map(row).collect();
            s.execute(
                &format!("INSERT INTO {table} VALUES {}", values.join(", ")),
                &[],
            )?;
            id = end;
        }
        BenchResult::Ok(())
    };
    insert(&mut s, "t", rows, &|id| {
        let h = mix(id as u64);
        format!(
            "({id}, {}, {}, {}, {}, 'pad-{:036}')",
            h % 1_000,
            (h >> 20) % 10,
            (id * 7_919 + 13) % rows,
            (h >> 40) % 100,
            id
        )
    })?;
    let users = rows / 4;
    insert(&mut s, "u", users, &|id| {
        let h = mix(id as u64 ^ 0x55);
        format!("({id}, {}, {})", h % rows as u64, (h >> 32) % 100)
    })?;
    insert(&mut s, "v", 100, &|id| format!("({id}, 'label-{id}')"))?;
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

/// Runs a prepared statement once and folds its rows into (rows, checksum).
fn visit(
    s: &mut Session<'_>,
    statement: &mut PreparedStatement,
    params: &[Value],
) -> BenchResult<(u64, i64)> {
    let mut acc = (0_u64, 0_i64);
    s.visit_prepared_ref(statement, params, 1 << 16, |_, row| {
        acc.0 += 1;
        acc.1 = acc.1.wrapping_add(row.iter().map(int).sum::<i64>());
        ControlFlow::Continue(())
    })?;
    Ok(acc)
}

/// Median microseconds per call of `run` over `trials` trials of `ops` calls.
fn time(
    trials: usize,
    ops: usize,
    mut run: impl FnMut(usize) -> BenchResult<()>,
) -> BenchResult<f64> {
    let mut samples = Vec::with_capacity(trials);
    run(0)?;
    for _ in 0..trials {
        let start = Instant::now();
        for op in 0..ops {
            run(op)?;
        }
        samples.push(start.elapsed().as_secs_f64() * 1e6 / ops as f64);
    }
    samples.sort_by(f64::total_cmp);
    Ok(samples[samples.len() / 2])
}

fn calibrate(db: &RelationalDatabase, config: &Config) -> BenchResult<()> {
    let rows = config.rows;
    let mut s = Session::new(db);
    println!("path,rows_per_op,us_per_op,ns_per_row");
    let report = |name: &str, per_op: f64, us: f64| {
        println!(
            "{name},{per_op},{us:.2},{:.1}",
            us * 1_000.0 / per_op.max(1.0)
        );
    };
    let trials = config.trials;
    let mut full = s.prepare("SELECT id FROM t WHERE pad = 'none'")?;
    let us = time(trials, 3, |_| visit(&mut s, &mut full, &[]).map(drop))?;
    report("full_scan_filter", rows as f64, us);
    let mut range = s.prepare("SELECT e FROM t WHERE id >= ? AND id < ?")?;
    let span = rows / 10;
    let us = time(trials, 5, |op| {
        let low = (op as i64 * 7_919) % (rows - span);
        visit(
            &mut s,
            &mut range,
            &[Value::Int64(low), Value::Int64(low + span)],
        )
        .map(drop)
    })?;
    report("pk_range", span as f64, us);
    let mut by_a = s.prepare("SELECT e FROM t WHERE a = ?")?;
    let us = time(trials, 50, |op| {
        visit(&mut s, &mut by_a, &[Value::Int64((op * 37 % 1_000) as i64)]).map(drop)
    })?;
    report("index_fetch", rows as f64 / 1_000.0, us);
    let mut covered = s.prepare("SELECT id FROM t WHERE b = ?")?;
    let us = time(trials, 5, |op| {
        visit(&mut s, &mut covered, &[Value::Int64((op % 10) as i64)]).map(drop)
    })?;
    report("index_covered", rows as f64 / 10.0, us);
    let mut point = s.prepare("SELECT e FROM t WHERE id = ?")?;
    let us = time(trials, 2_000, |op| {
        visit(
            &mut s,
            &mut point,
            &[Value::Int64((op as i64 * 7_919) % rows)],
        )
        .map(drop)
    })?;
    report("point_lookup", 1.0, us);
    let mut unique = s.prepare("SELECT e FROM t WHERE c = ?")?;
    let us = time(trials, 2_000, |op| {
        visit(
            &mut s,
            &mut unique,
            &[Value::Int64((op as i64 * 7_919) % rows)],
        )
        .map(drop)
    })?;
    report("unique_lookup", 1.0, us);
    let mut probe =
        s.prepare("SELECT u.id, t.e FROM u JOIN t ON t.id = u.tid WHERE u.id >= ? AND u.id < ?")?;
    let us = time(trials, 20, |op| {
        let low = (op as i64 * 997) % (rows / 4 - 1_000);
        visit(
            &mut s,
            &mut probe,
            &[Value::Int64(low), Value::Int64(low + 1_000)],
        )
        .map(drop)
    })?;
    report("join_pk_probe", 1_000.0, us);
    let mut hash = s.prepare("SELECT t.id FROM t JOIN v ON v.label = t.pad")?;
    let us = time(trials, 3, |_| visit(&mut s, &mut hash, &[]).map(drop))?;
    report("hash_probe_scan", rows as f64, us);
    let mut sort = s.prepare("SELECT id, e FROM t ORDER BY e, pad")?;
    let us = time(trials, 2, |_| visit(&mut s, &mut sort, &[]).map(drop))?;
    report("sort", rows as f64, us);
    let mut group = s.prepare("SELECT e, COUNT(*) FROM t GROUP BY e")?;
    let us = time(trials, 3, |_| visit(&mut s, &mut group, &[]).map(drop))?;
    report("hash_group", rows as f64, us);
    Ok(())
}

/// The suite: name, SQL, parameters.
fn queries(rows: i64) -> Vec<(&'static str, String, Vec<Value>)> {
    let tail = rows - rows / 20;
    let q = |name, sql: &str| (name, sql.to_owned(), Vec::new());
    vec![
        q("q01_low_sel_index", "SELECT SUM(e) FROM t WHERE b = 3"),
        q("q02_high_sel_index", "SELECT SUM(e) FROM t WHERE a = 5"),
        q(
            "q03_pk_range_vs_eq",
            "SELECT SUM(e) FROM t WHERE b = 3 AND id < 2000",
        ),
        q(
            "q04_two_indexes",
            "SELECT SUM(e) FROM t WHERE b = 3 AND a = 5",
        ),
        q(
            "q05_wide_range",
            "SELECT SUM(e) FROM t WHERE a >= 100 AND a < 900",
        ),
        q(
            "q06_narrow_range",
            "SELECT SUM(e) FROM t WHERE a >= 100 AND a < 103",
        ),
        q("q07_covered_count", "SELECT COUNT(*) FROM t WHERE b = 3"),
        q("q08_unique", "SELECT e FROM t WHERE c = 12345"),
        (
            "q09_pk_tail",
            format!("SELECT SUM(e) FROM t WHERE id > {tail}"),
            Vec::new(),
        ),
        q(
            "q10_limit_pk_order",
            "SELECT id, e FROM t WHERE b = 3 ORDER BY id LIMIT 10",
        ),
        q(
            "q11_limit_index_first",
            "SELECT id, e FROM t WHERE a = 5 ORDER BY id LIMIT 10",
        ),
        q(
            "q12_order_index_limit",
            "SELECT id, a FROM t ORDER BY a, id LIMIT 10",
        ),
        q("q13_group_indexed", "SELECT b, COUNT(*) FROM t GROUP BY b"),
        q(
            "q14_group_filtered",
            "SELECT a, SUM(e) FROM t WHERE b = 3 GROUP BY a",
        ),
        q(
            "q15_join_selective_last",
            "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid WHERE t.a = 5",
        ),
        q(
            "q16_join_selective_first",
            "SELECT COUNT(*) FROM t JOIN u ON u.tid = t.id WHERE t.a = 5",
        ),
        q(
            "q17_join_small_dimension",
            "SELECT COUNT(*) FROM t JOIN v ON v.id = t.e WHERE v.label = 'label-7'",
        ),
        q(
            "q18_join_every_row",
            "SELECT SUM(t.e) FROM t JOIN v ON v.id = t.e",
        ),
        q(
            "q19_three_tables",
            "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid JOIN v ON v.id = t.e \
             WHERE v.label = 'label-3' AND u.w = 7",
        ),
        q(
            "q20_join_range",
            "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid WHERE u.id < 500",
        ),
        (
            "q21_param_equality",
            "SELECT SUM(e) FROM t WHERE a = ?".to_owned(),
            vec![Value::Int64(5)],
        ),
        (
            "q22_param_range_and_eq",
            "SELECT SUM(e) FROM t WHERE b = ? AND id < ?".to_owned(),
            vec![Value::Int64(3), Value::Int64(2_000)],
        ),
        q("q23_distinct", "SELECT DISTINCT b FROM t WHERE a < 50"),
        q(
            "q24_left_join",
            "SELECT COUNT(*) FROM v LEFT JOIN t ON t.e = v.id",
        ),
        // Phase 14G: covering reads under a join, ORDER BY served through a join, comparisons
        // copied across a join equality, and HAVING moved below the aggregation.
        q(
            "q25_join_covering",
            "SELECT COUNT(*), SUM(t.id) FROM v JOIN t ON t.a = v.id",
        ),
        q(
            "q26_join_order_limit",
            "SELECT u.id, t.e FROM u JOIN t ON t.id = u.tid ORDER BY u.id LIMIT 10",
        ),
        q(
            "q27_join_transitive",
            "SELECT COUNT(*) FROM u JOIN t ON t.id = u.tid WHERE t.id < 400",
        ),
        q(
            "q28_having_pushdown",
            "SELECT b, COUNT(*), SUM(e) FROM t GROUP BY b HAVING b = 3",
        ),
    ]
}

/// Median microseconds per run of one plan, with about 40 ms per trial.
fn measure(
    s: &mut Session<'_>,
    statement: &mut PreparedStatement,
    params: &[Value],
    trials: usize,
) -> BenchResult<(f64, (u64, i64))> {
    let start = Instant::now();
    let result = visit(s, statement, params)?;
    let once = start.elapsed().as_secs_f64().max(1e-6);
    let ops = ((0.04 / once) as usize).clamp(1, 5_000);
    let us = time(trials, ops, |_| visit(s, statement, params).map(drop))?;
    Ok((us, result))
}

fn suite(db: &RelationalDatabase, config: &Config) -> BenchResult<()> {
    let mut s = Session::new(db);
    let queries = queries(config.rows);
    // Rule plans: prepared before any statistics exist.
    let mut rule_statements = Vec::new();
    for (_, sql, _) in &queries {
        rule_statements.push(s.prepare(sql)?);
    }
    s.execute("ANALYZE", &[])?;
    println!("query,plan,chosen,rules,estimate_us,us,ratio_to_best,rows,checksum");
    let mut summary = Vec::new();
    for ((name, sql, params), rules) in queries.iter().zip(rule_statements) {
        if config.only.as_deref().is_some_and(|only| only != *name) {
            continue;
        }
        let chosen = s.prepare(sql)?;
        let alternatives = {
            let mut read = db.begin_read()?;
            chosen.plan_alternatives(&mut read)?
        };
        let text = |root: &pinsql::PlanNode| {
            pinsql::LogicalPlan {
                root: root.clone(),
                parameters: Vec::new(),
                dependencies: Vec::new(),
            }
            .to_string()
        };
        let chosen_text = text(&chosen.plan().root);
        let rules_text = text(&rules.plan().root);
        // Distinct plans, each measured once per round; rounds alternate the order.
        let mut plans: Vec<(String, String, f64, PreparedStatement)> = Vec::new();
        for alternative in &alternatives {
            let plan_text = text(&alternative.root);
            if alternative.label == "rules" || plans.iter().any(|p| p.1 == plan_text) {
                continue;
            }
            let mut statement = s.prepare(sql)?;
            statement.use_plan_root(alternative.root.clone());
            plans.push((
                alternative.label.clone(),
                plan_text,
                alternative.estimate.total / 1_000.0,
                statement,
            ));
        }
        if !plans.iter().any(|p| p.1 == rules_text) {
            let rule_estimate = alternatives
                .iter()
                .find(|a| a.label == "rules")
                .map_or(0.0, |a| a.estimate.total / 1_000.0);
            plans.push(("rules".to_owned(), rules_text.clone(), rule_estimate, rules));
        }
        let rounds = 3;
        let mut times: Vec<Vec<f64>> = vec![Vec::new(); plans.len()];
        let mut results = vec![(0_u64, 0_i64); plans.len()];
        for round in 0..rounds {
            for step in 0..plans.len() {
                let index = if round % 2 == 0 {
                    step
                } else {
                    plans.len() - 1 - step
                };
                let (us, result) = measure(&mut s, &mut plans[index].3, params, config.trials)?;
                times[index].push(us);
                results[index] = result;
            }
        }
        let medians: Vec<f64> = times
            .iter_mut()
            .map(|t| {
                t.sort_by(f64::total_cmp);
                t[t.len() / 2]
            })
            .collect();
        let best = medians.iter().copied().fold(f64::INFINITY, f64::min);
        let rules_index = plans
            .iter()
            .position(|p| p.1 == rules_text)
            .expect("rule plan");
        if std::env::var_os("PLANBENCH_PLANS").is_some() {
            for (label, plan_text, _, _) in &plans {
                eprintln!("# {name} {label}\n{plan_text}");
            }
        }
        if std::env::var_os("PLANBENCH_ESTIMATES").is_some() {
            for alternative in &alternatives {
                eprintln!("# estimates {}", alternative.label);
                pinsql::plan::cost::estimate_each(&alternative.root, &mut |node, estimate| {
                    let text = pinsql::LogicalPlan {
                        root: node.clone(),
                        parameters: Vec::new(),
                        dependencies: Vec::new(),
                    }
                    .to_string();
                    eprintln!(
                        "#   {:?} <- {}",
                        estimate,
                        text.lines().next().unwrap_or("")
                    );
                });
            }
        }
        for (index, (label, plan_text, estimate, _)) in plans.iter().enumerate() {
            if results[index] != results[rules_index] {
                return Err(format!(
                    "{name}: plan {label} returned {:?}, the rule plan {:?}",
                    results[index], results[rules_index]
                )
                .into());
            }
            println!(
                "{name},\"{label}\",{},{},{estimate:.1},{:.2},{:.3},{},{}",
                *plan_text == chosen_text,
                index == rules_index,
                medians[index],
                medians[index] / best,
                results[index].0,
                results[index].1
            );
        }
        let chosen_us = plans
            .iter()
            .position(|p| p.1 == chosen_text)
            .map(|index| medians[index])
            .ok_or_else(|| format!("{name}: the chosen plan is not among the alternatives"))?;
        let rules_us = medians[rules_index];
        summary.push((
            *name,
            chosen_us / best,
            rules_us / best,
            chosen_us / rules_us,
        ));
    }
    println!("# summary: query,chosen_vs_best,rules_vs_best,chosen_vs_rules");
    for (name, chosen, rules, versus) in &summary {
        println!("# {name},{chosen:.3},{rules:.3},{versus:.3}");
    }
    let within = summary.iter().filter(|(_, c, _, _)| *c <= 1.10).count();
    let regressions = summary.iter().filter(|(_, _, _, v)| *v > 1.10).count();
    println!(
        "# chosen within 10% of the fastest: {within} of {}; slower than the rule plan by over 10%: {regressions}",
        summary.len()
    );
    Ok(())
}

/// Microseconds to prepare each suite query (parse, bind, plan) without and with statistics:
/// the cost of the search itself.
#[inline(never)]
fn planning(db: &RelationalDatabase, config: &Config) -> BenchResult<()> {
    let mut s = Session::new(db);
    let queries = queries(config.rows);
    let mut before = Vec::new();
    for (_, sql, _) in &queries {
        before.push(time(config.trials, 200, |_| {
            s.prepare(sql).map(drop).map_err(Into::into)
        })?);
    }
    s.execute("ANALYZE", &[])?;
    println!("query,rules_prepare_us,cost_prepare_us,alternatives");
    for ((name, sql, _), rules) in queries.iter().zip(before) {
        if config.only.as_deref().is_some_and(|only| only != *name) {
            continue;
        }
        let cost = time(config.trials, 200, |_| {
            s.prepare(sql).map(drop).map_err(Into::into)
        })?;
        let statement = s.prepare(sql)?;
        let count = statement.plan_alternatives(&mut db.begin_read()?)?.len() - 1;
        println!("{name},{rules:.2},{cost:.2},{count}");
    }
    Ok(())
}

/// `EXPLAIN ANALYZE` against the plain statement: each round times both, alternating, and the
/// ratio is taken per round.
fn explain(db: &RelationalDatabase, config: &Config) -> BenchResult<()> {
    let mut s = Session::new(db);
    s.execute("ANALYZE", &[])?;
    let reads = [
        (
            "pk_range32",
            "SELECT id, a FROM t WHERE id >= $1 AND id < $2",
        ),
        (
            "index_range32_covering",
            "SELECT id, c FROM t WHERE c >= $1 AND c < $2",
        ),
        (
            "pk_range32_filter",
            "SELECT id, a FROM t WHERE id >= $1 AND id < $2 AND e >= 0",
        ),
    ];
    let span = config.rows - 64;
    let bounds = |op: usize| {
        let low = (mix(op as u64) % span as u64) as i64;
        [Value::Int64(low), Value::Int64(low + 32)]
    };
    println!("read,plain_us,analyze_us,ratio,tree_us,tree_profiled_us,profiled_ratio,rows");
    for (name, sql) in reads {
        if config.only.as_deref().is_some_and(|only| only != name) {
            continue;
        }
        let mut plain = s.prepare(sql)?;
        let mut analyzed = s.prepare(&format!("EXPLAIN ANALYZE {sql}"))?;
        let check = s.execute_prepared(&mut plain, &bounds(1))?;
        let QueryResult::Select { rows, .. } = check else {
            return Err("expected rows".into());
        };
        let count = rows.into_vecs().len();
        let mut ratios = Vec::new();
        let mut tree_ratios = Vec::new();
        let (mut plain_times, mut analyze_times) = (Vec::new(), Vec::new());
        let (mut tree_times, mut profiled_times) = (Vec::new(), Vec::new());
        for _ in 0..config.trials.max(3) * 2 {
            let p = time(1, 2_000, |op| {
                s.execute_prepared(&mut plain, &bounds(op))
                    .map(drop)
                    .map_err(Into::into)
            })?;
            let a = time(1, 2_000, |op| {
                s.execute_prepared(&mut analyzed, &bounds(op))
                    .map(drop)
                    .map_err(Into::into)
            })?;
            ratios.push(a / p);
            plain_times.push(p);
            analyze_times.push(a);
            let mut tree = |profiled: bool| {
                time(1, 2_000, |op| {
                    s.run_discarding(&mut plain, &bounds(op), profiled)
                        .map(drop)
                        .map_err(Into::into)
                })
            };
            let t = tree(false)?;
            let q = tree(std::env::var_os("PLANBENCH_AA").is_none())?;
            tree_ratios.push(q / t);
            tree_times.push(t);
            profiled_times.push(q);
        }
        let median = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        println!(
            "{name},{:.2},{:.2},{:.3},{:.2},{:.2},{:.3},{count}",
            median(plain_times),
            median(analyze_times),
            median(ratios),
            median(tree_times),
            median(profiled_times),
            median(tree_ratios)
        );
    }
    Ok(())
}

/// A full sort and a hash join, each run with room in memory and with a spill threshold of
/// about a tenth of what it holds. Rows are visited, not collected.
fn spill(db: &RelationalDatabase, config: &Config) -> BenchResult<()> {
    let roomy = Limits {
        max_result_bytes: 1 << 30,
        spill_threshold_bytes: usize::MAX,
        ..Limits::DEFAULT
    };
    let mut setup = Session::with_limits(db, roomy);
    setup.execute(
        "CREATE TABLE r (id BIGINT PRIMARY KEY, k BIGINT NOT NULL, w TEXT NOT NULL)",
        &[],
    )?;
    let users = config.rows / 4;
    let mut id = 0;
    while id < users {
        let end = (id + 200).min(users);
        let values: Vec<String> = (id..end)
            .map(|n| {
                format!(
                    "({n}, {}, 'w-{n:0>40}')",
                    mix(n as u64 ^ 9) % config.rows as u64
                )
            })
            .collect();
        setup.execute(&format!("INSERT INTO r VALUES {}", values.join(", ")), &[])?;
        id = end;
    }
    let reads = [
        ("full_sort", "SELECT id, e, pad FROM t ORDER BY e, pad"),
        (
            "hash_join",
            "SELECT t.id, t.pad, r.w FROM t JOIN r ON r.k = t.c",
        ),
    ];
    println!("read,rows,memory_ms,spill_ms,ratio,threshold_bytes,row_bytes");
    for (name, sql) in reads {
        if config.only.as_deref().is_some_and(|only| only != name) {
            continue;
        }
        let plan = setup.execute(&format!("EXPLAIN {sql}"), &[])?;
        if let QueryResult::Select { rows, .. } = plan {
            for line in rows.into_vecs() {
                println!("# plan {name}: {:?}", line[0]);
            }
        }
        let mut held = 0usize;
        let mut statement = setup.prepare(sql)?;
        let checksum = |s: &mut Session<'_>, statement: &mut PreparedStatement| {
            let mut rows = 0u64;
            let mut sum = 0u64;
            let mut bytes = 0usize;
            s.visit_prepared_ref(statement, &[], 1 << 20, |_, row| {
                rows += 1;
                for value in row {
                    bytes += 16;
                    match value {
                        ValueRef::Int64(v) => {
                            sum = sum.wrapping_mul(31).wrapping_add(*v as u64);
                        }
                        ValueRef::Text(t) => {
                            bytes += t.len();
                            sum = sum.wrapping_mul(31).wrapping_add(t.len() as u64);
                        }
                        _ => {}
                    }
                }
                ControlFlow::Continue(())
            })?;
            BenchResult::Ok((rows, sum, bytes))
        };
        let (rows, expected, bytes) = checksum(&mut setup, &mut statement)?;
        held = held.max(bytes);
        let threshold = (held / 10).max(1 << 16);
        let mut spilling = Session::with_limits(
            db,
            Limits {
                spill_threshold_bytes: threshold,
                ..roomy
            },
        );
        let mut spilled_statement = spilling.prepare(sql)?;
        let (_, got, _) = checksum(&mut spilling, &mut spilled_statement)?;
        if got != expected {
            return Err(format!("{name}: spilled rows differ").into());
        }
        let (mut memory, mut spill, mut ratios) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..config.trials.max(3) {
            let start = Instant::now();
            checksum(&mut setup, &mut statement)?;
            let m = start.elapsed().as_secs_f64() * 1e3;
            let start = Instant::now();
            checksum(&mut spilling, &mut spilled_statement)?;
            let p = start.elapsed().as_secs_f64() * 1e3;
            ratios.push(p / m);
            memory.push(m);
            spill.push(p);
        }
        let median = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        println!(
            "{name},{rows},{:.1},{:.1},{:.3},{threshold},{held}",
            median(memory),
            median(spill),
            median(ratios)
        );
    }
    Ok(())
}

fn main() -> BenchResult<()> {
    let config = parse_args()?;
    let base = PathBuf::from(
        env::var_os("PINBENCH_WORK_DIR")
            .ok_or("PINBENCH_WORK_DIR is not set; point it at the benchmark volume")?,
    );
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let scratch = Scratch(base.join(format!("planbench-{}-{nonce}", std::process::id())));
    fs::create_dir(&scratch.0)?;
    let db = fixture(&scratch, config.rows)?;
    println!(
        "# planbench rows={} trials={} mode={}",
        config.rows, config.trials, config.mode
    );
    match config.mode.as_str() {
        "calibrate" => calibrate(&db, &config),
        "suite" => suite(&db, &config),
        "planning" => planning(&db, &config),
        "explain" => explain(&db, &config),
        "spill" => spill(&db, &config),
        other => Err(format!("unknown mode {other}").into()),
    }
}
