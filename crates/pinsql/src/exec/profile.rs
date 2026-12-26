// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! What `EXPLAIN ANALYZE` measures while a plan runs, per operator: how often it ran, the rows it
//! produced and read, its own time, and the most statement memory it held. See
//! `docs/SQL_EXECUTION.md` (`EXPLAIN ANALYZE`).
//!
//! Operators push rows into their parent's sink (ADR 0022), so the time of one operator's run
//! includes the work of every operator above it on the rows it passes up. The profile times each
//! run and a sample of the calls into the parent's sink, and subtracts: an operator's own time is
//! its run, minus the time spent in its sink, minus the same for its children. Timing every sink
//! call would cost two clock reads per row per operator, which on a 32-row read is a third of the
//! query; the profile times one call in [`SAMPLE_EVERY`] (and the first) and scales by the row
//! count, so own times are estimates while row counts are exact.
//!
//! Memory: every charge to the statement's memory meter goes to the operator that is running
//! at that moment, which the profile tracks as rows move up and down the tree.

use std::cell::Cell;
use std::ops::ControlFlow;
use std::time::Instant;

use pincore::relational::Value;

use crate::Result;
use crate::exec::ops::Sink;
use crate::plan::{AccessPath, PlanNode};

/// One sink call in this many is timed (the first, then every this many).
const SAMPLE_EVERY: u64 = 32;

/// Nothing is running: the caller's sink.
const NONE: usize = usize::MAX;

/// What one operator did.
#[derive(Default)]
pub(crate) struct NodeStats {
    /// Runs of the operator through the operator tree.
    loops: Cell<u64>,
    /// Rows it passed to its parent.
    rows: Cell<u64>,
    /// Times a scan opened, through the operator tree or inside another operator.
    scans: Cell<u64>,
    /// Rows a scan read from storage, before its residual filter.
    read: Cell<u64>,
    /// Time of every run, including its sink calls.
    run_ns: Cell<u64>,
    /// Time of the sampled sink calls, and how many were sampled.
    sampled_ns: Cell<u64>,
    samples: Cell<u64>,
    /// Statement memory charged while the operator ran, and the most at once.
    held: Cell<usize>,
    peak: Cell<usize>,
}

impl NodeStats {
    /// Notes one opened scan; returns `self` for [`NodeStats::row_read`].
    pub(crate) fn scan_opened(&self) -> &Self {
        add(&self.scans, 1);
        self
    }

    pub(crate) fn row_read(&self) {
        add(&self.read, 1);
    }

    /// Time spent in the parent's sink, scaled up from the sample.
    fn sink_ns(&self) -> u64 {
        let samples = self.samples.get();
        if samples == 0 {
            return 0;
        }
        let scaled =
            u128::from(self.sampled_ns.get()) * u128::from(self.rows.get()) / u128::from(samples);
        u64::try_from(scaled).unwrap_or(u64::MAX)
    }

    /// The run time minus the sink time: this operator and everything below it.
    fn below_ns(&self) -> u64 {
        self.run_ns.get().saturating_sub(self.sink_ns())
    }
}

fn add(cell: &Cell<u64>, n: u64) {
    cell.set(cell.get().saturating_add(n));
}

/// The measurements of one `EXPLAIN ANALYZE` run, one entry per plan node in pre-order (the
/// order `EXPLAIN` prints them).
pub(crate) struct Profile {
    nodes: Vec<Entry>,
    current: Cell<usize>,
}

struct Entry {
    /// The node's address, to find its entry.
    key: usize,
    /// The parent's position, or [`NONE`] for the root.
    parent: usize,
    /// For a scan, the address of its access path, which operators that read a scan without
    /// running it (a filter, a top-k, an index join) hold; else 0.
    access: usize,
    stats: NodeStats,
}

/// What one node did, as `EXPLAIN ANALYZE` reports it.
pub(crate) struct NodeReport {
    /// Runs, or scans opened; 0 when the node never ran.
    pub(crate) loops: u64,
    /// Rows passed to the parent, when known: a scan read inside another operator, with that
    /// operator's filter, reports only what it read.
    pub(crate) rows: Option<u64>,
    /// For scans, rows read from storage.
    pub(crate) read: Option<u64>,
    /// Own time in nanoseconds, estimated; `None` when it is counted in an operator above.
    pub(crate) own_ns: Option<u64>,
    pub(crate) peak_bytes: usize,
}

impl Profile {
    pub(crate) fn new(root: &PlanNode) -> Self {
        let mut nodes = Vec::with_capacity(count(root));
        add_node(&mut nodes, root, NONE);
        Self {
            nodes,
            current: Cell::new(NONE),
        }
    }

    fn position(&self, node: &PlanNode) -> Option<usize> {
        let key = address(node);
        self.nodes.iter().position(|entry| entry.key == key)
    }

    /// The entry of the scan that reads by `access`, if it is part of the profiled plan.
    pub(crate) fn scan(&self, access: &AccessPath) -> Option<&NodeStats> {
        let key = std::ptr::from_ref(access) as usize;
        let entry = self.nodes.iter().find(|entry| entry.access == key)?;
        Some(&entry.stats)
    }

    /// Runs `node` through `run`, measuring it. `run` gets the sink to pass rows to.
    pub(crate) fn run(
        &self,
        node: &PlanNode,
        sink: &mut Sink<'_>,
        run: impl FnOnce(&mut Sink<'_>) -> Result<ControlFlow<()>>,
    ) -> Result<ControlFlow<()>> {
        let Some(position) = self.position(node) else {
            return run(sink);
        };
        let entry = &self.nodes[position];
        let stats = &entry.stats;
        let parent = self.current.replace(position);
        add(&stats.loops, 1);
        if entry.parent == NONE {
            // The root's sink is the caller's, which counts the rows, times the whole run and
            // holds no memory ([`Profile::root_done`]): no wrapper, no clock, no sink time.
            let result = run(sink);
            self.current.set(parent);
            return result;
        }
        let mut rows = 0u64;
        let mut sampled_ns = 0u64;
        let mut samples = 0u64;
        let start = Instant::now();
        let result = run(&mut |row: &[Value]| {
            rows += 1;
            self.current.set(parent);
            let flow = if rows % SAMPLE_EVERY == 1 {
                let started = Instant::now();
                let flow = sink(row);
                sampled_ns = sampled_ns.saturating_add(nanos(started));
                samples += 1;
                flow
            } else {
                sink(row)
            };
            self.current.set(position);
            flow
        });
        add(&stats.run_ns, nanos(start));
        add(&stats.rows, rows);
        add(&stats.sampled_ns, sampled_ns);
        add(&stats.samples, samples);
        self.current.set(parent);
        result
    }

    /// Notes the rows the plan's root produced and the time the whole run took, which the
    /// caller measured.
    pub(crate) fn root_done(&self, rows: u64, run_ns: u64) {
        if let Some(entry) = self.nodes.first() {
            entry.stats.rows.set(rows);
            entry.stats.run_ns.set(run_ns);
        }
    }

    /// Charges `bytes` of statement memory to the running operator.
    pub(crate) fn charge(&self, bytes: usize) {
        if let Some(Entry { stats, .. }) = self.nodes.get(self.current.get()) {
            let held = stats.held.get().saturating_add(bytes);
            stats.held.set(held);
            stats.peak.set(stats.peak.get().max(held));
        }
    }

    pub(crate) fn release(&self, bytes: usize) {
        if let Some(Entry { stats, .. }) = self.nodes.get(self.current.get()) {
            stats.held.set(stats.held.get().saturating_sub(bytes));
        }
    }

    /// What each node did, in pre-order.
    pub(crate) fn report(&self) -> Vec<NodeReport> {
        let mut children_ns = vec![0u64; self.nodes.len()];
        for entry in &self.nodes {
            if entry.parent != NONE {
                children_ns[entry.parent] =
                    children_ns[entry.parent].saturating_add(entry.stats.below_ns());
            }
        }
        self.nodes
            .iter()
            .zip(children_ns)
            .map(|(entry, children)| {
                let stats = &entry.stats;
                let (loops, scans) = (stats.loops.get(), stats.scans.get());
                let ran = loops > 0;
                NodeReport {
                    loops: loops.max(scans),
                    rows: ran.then(|| stats.rows.get()),
                    // A scan that runs on its own, with no filter fused into it, passes on
                    // every row it reads and does not count them twice.
                    read: (entry.access != 0).then(|| {
                        if scans == 0 {
                            stats.rows.get()
                        } else {
                            stats.read.get()
                        }
                    }),
                    own_ns: ran.then(|| stats.below_ns().saturating_sub(children)),
                    peak_bytes: stats.peak.get(),
                }
            })
            .collect()
    }
}

/// Adds `node` and its subtree in pre-order, the order `EXPLAIN` prints them in.
fn add_node(nodes: &mut Vec<Entry>, node: &PlanNode, parent: usize) {
    let position = nodes.len();
    nodes.push(Entry {
        key: address(node),
        parent,
        access: match node {
            PlanNode::Scan { access, .. } => std::ptr::from_ref::<AccessPath>(access) as usize,
            _ => 0,
        },
        stats: NodeStats::default(),
    });
    crate::plan::visit_children(node, &mut |child| add_node(nodes, child, position));
}

fn count(node: &PlanNode) -> usize {
    let mut n = 1;
    crate::plan::visit_children(node, &mut |child| n += count(child));
    n
}

fn address(node: &PlanNode) -> usize {
    std::ptr::from_ref(node) as usize
}

fn nanos(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_nanos()).unwrap_or(u64::MAX)
}
