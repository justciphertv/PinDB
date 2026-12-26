// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The text of `EXPLAIN COSTS` and `EXPLAIN ANALYZE`: the `EXPLAIN` plan, one node per line,
//! with the node's estimate (and, for `ANALYZE`, what it did) at the end of its line, then
//! summary lines. See `docs/SQL_EXECUTION.md` (`EXPLAIN`).

use std::fmt::Write;

use crate::exec::profile::NodeReport;
use crate::plan::cost::{self, Estimate};
use crate::plan::{JoinStrategy, PlanNode, Rejected, children, render};

/// One node of the plan in `EXPLAIN` order, with what its estimate means.
struct Line<'a> {
    node: &'a PlanNode,
    estimate: Option<Estimate>,
    /// The right side of an index nested-loop join: the estimate is per left row.
    per_loop: bool,
}

fn lines(root: &PlanNode) -> Vec<Line<'_>> {
    let mut estimates: Vec<(usize, Estimate)> = Vec::new();
    cost::estimate_each(root, &mut |node, estimate| {
        estimates.push((address(node), *estimate));
    });
    let mut out = Vec::new();
    let mut stack = vec![(root, false)];
    while let Some((node, per_loop)) = stack.pop() {
        let key = address(node);
        out.push(Line {
            node,
            estimate: estimates
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, estimate)| *estimate),
            per_loop,
        });
        let inputs = children(node);
        let probed = matches!(
            node,
            PlanNode::Join {
                strategy: JoinStrategy::IndexNestedLoop,
                ..
            }
        );
        for (position, child) in inputs.iter().enumerate().rev() {
            stack.push((child, per_loop || (probed && position == 1)));
        }
    }
    out
}

/// The plan's lines, each node's line followed by `note(node index)`. An `INSERT`'s row lines
/// get no note.
fn annotate(root: &PlanNode, mut note: impl FnMut(usize, &Line<'_>) -> String) -> String {
    let text = render(root);
    let mut rendered = text.lines();
    let mut out = String::new();
    for (position, line) in lines(root).iter().enumerate() {
        let Some(own) = rendered.next() else { break };
        let _ = writeln!(out, "{own}  ({})", note(position, line));
        if let PlanNode::Insert { rows, .. } = line.node {
            for _ in 0..rows.len() {
                if let Some(row) = rendered.next() {
                    let _ = writeln!(out, "{row}");
                }
            }
        }
    }
    out
}

fn estimate_text(line: &Line<'_>) -> String {
    match line.estimate {
        Some(estimate) => format!(
            "rows={}{} cost={}",
            rows(estimate.rows),
            if line.per_loop { " per loop" } else { "" },
            time(estimate.total)
        ),
        None => "no estimate".to_owned(),
    }
}

/// `EXPLAIN COSTS`: the plan with estimated rows and cost per operator, the plans the planner
/// compared and did not choose, and which tables have no statistics.
pub(crate) fn costs(root: &PlanNode, rejected: &[Rejected]) -> String {
    let mut out = annotate(root, |_, line| estimate_text(line));
    for plan in rejected {
        let _ = writeln!(
            out,
            "Rejected: {}  (rows={} cost={})",
            plan.label,
            rows(plan.estimate.rows),
            time(plan.estimate.total)
        );
    }
    let missing = without_statistics(root);
    if !missing.is_empty() {
        let _ = writeln!(
            out,
            "Statistics: none for {}, so estimates use defaults; ANALYZE gathers them",
            missing.join(", ")
        );
    }
    out
}

/// `EXPLAIN ANALYZE`: the plan with estimated and actual figures per operator (`report`, in
/// `EXPLAIN` order), then the total.
pub(crate) fn analyze(
    root: &PlanNode,
    report: &[NodeReport],
    produced: u64,
    elapsed_ns: u64,
) -> String {
    let mut out = annotate(root, |position, line| {
        let estimate = estimate_text(line);
        let Some(node) = report.get(position) else {
            return estimate;
        };
        format!("{estimate}; {}", actual(node))
    });
    let _ = writeln!(
        out,
        "Execution: {produced} rows, {}",
        time(elapsed_ns as f64)
    );
    out
}

fn actual(report: &NodeReport) -> String {
    if report.loops == 0 {
        return "not run".to_owned();
    }
    let mut text = "actual".to_owned();
    if let Some(rows) = report.rows {
        let _ = write!(text, " rows={rows}");
    }
    if let Some(read) = report.read {
        let _ = write!(text, " read={read}");
    }
    let _ = write!(text, " loops={}", report.loops);
    match report.own_ns {
        Some(ns) => {
            let _ = write!(text, " time={}", time(ns as f64));
        }
        None => text.push_str(", time counted above"),
    }
    if report.peak_bytes > 0 {
        let _ = write!(text, " memory={}", bytes(report.peak_bytes));
    }
    text
}

fn without_statistics(root: &PlanNode) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let PlanNode::Scan { table, .. } = node
            && table.statistics.is_none()
        {
            let name = format!("{}.{}", table.schema, table.name);
            if !out.contains(&name) {
                out.push(name);
            }
        }
        stack.extend(children(node));
    }
    out.sort();
    out
}

/// Estimated rows: whole numbers, and at least 1 when any.
fn rows(rows: f64) -> String {
    if rows > 0.0 && rows < 1.0 {
        return "1".to_owned();
    }
    format!("{rows:.0}")
}

/// Nanoseconds as ns, us, ms or s.
fn time(ns: f64) -> String {
    if ns < 1_000.0 {
        format!("{ns:.0}ns")
    } else if ns < 1_000_000.0 {
        format!("{:.1}us", ns / 1_000.0)
    } else if ns < 1_000_000_000.0 {
        format!("{:.2}ms", ns / 1_000_000.0)
    } else {
        format!("{:.2}s", ns / 1_000_000_000.0)
    }
}

fn bytes(bytes: usize) -> String {
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes}B")
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1}KiB", b / 1024.0)
    } else {
        format!("{:.1}MiB", b / (1024.0 * 1024.0))
    }
}

fn address(node: &PlanNode) -> usize {
    std::ptr::from_ref(node) as usize
}
