// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Exclusive phase attribution for write-path profiling.
//!
//! Without the `staging-profile` feature every item here compiles to nothing. With it, a
//! thread is always in exactly one [`Phase`]; entering a [`scope`] switches the phase and
//! dropping the guard restores the previous one. Time and allocation calls between two switches
//! are charged to the phase that was current, so the phases of a thread never overlap and their
//! sum is the time spent inside any scope. `Phase::Other` (outside every scope) is not charged.
//!
//! Allocation calls come from a probe the harness registers with [`set_alloc_probe`] (the
//! calling thread's allocation count). Counters are process-wide atomics, summed over threads.
//! This module changes no engine behavior and no persistent state.

/// A mutually exclusive region of the write path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    /// Outside every scope (not charged).
    Other = 0,
    /// SQL text to AST.
    SqlParse,
    /// Binding and planning a parsed statement.
    SqlBind,
    /// Plan revalidation and parameter checks before execution.
    SqlValidate,
    /// Expression evaluation, row assembly and SQL-level row checks.
    SqlEval,
    /// Statement savepoint bookkeeping.
    SqlSavepoint,
    /// Row value encoding.
    RowEncode,
    /// Primary-key encoding.
    KeyEncode,
    /// CHECK and foreign-key evaluation.
    Constraint,
    /// Duplicate and unique probes (reads of the overlay or tree).
    DupCheck,
    /// Index entry generation.
    IndexEntry,
    /// Transaction overlay accounting and insertion.
    Overlay,
    /// Commit: conflict selection.
    CommitSelect,
    /// Commit: mutation list construction.
    CommitBatch,
    /// Commit: stage fork.
    StageFork,
    /// Commit: B+ tree descent, slot edits, splits (excluding the phases below).
    TreeMutate,
    /// Commit: root-to-leaf descent (excluding page reads).
    TreeDescend,
    /// Commit: taking a shared node for modification (move or 8 KiB copy).
    TreeOwn,
    /// Commit: slot edit in the leaf and buffering the node (`put`), excluding splits.
    TreeEdit,
    /// Commit: reading, checksumming and decoding committed pages.
    BaseRead,
    /// Commit: encoding and checksumming changed nodes into staged images.
    EncodeCrc,
    /// Commit: allocating and encoding split pages.
    PageAlloc,
    /// Commit: collecting changed frames.
    FrameCollect,
    /// Commit: building WAL frames (record encoding and WAL checksums).
    WalFrame,
    /// Commit: preparing the stage for publication.
    StagePrepare,
    /// Commit: history reservation (including garbage collection of retired versions).
    HistReserve,
    /// Commit: capturing before-images for history.
    HistCapture,
    /// Commit: WAL write (excluding the sync).
    WalWrite,
    /// Commit: WAL sync.
    WalSync,
    /// Commit: recovery journal write and sync.
    Journal,
    /// Publication: waiting for the history gate.
    PubGate,
    /// Publication: buffer-pool and cache invalidation.
    PubInvalidate,
    /// Publication: tree-file image writes.
    PubTreeWrite,
    /// Publication: allocator transfer and staging-cache admission.
    PubAdmit,
    /// Publication: history insertion.
    PubHistory,
    /// Publication: pin table update.
    PubPins,
    /// Commit tail: outcomes, sample reporting, pin release.
    CommitTail,
}

/// Every phase in order, for reporting.
pub const PHASES: [Phase; 37] = [
    Phase::Other,
    Phase::SqlParse,
    Phase::SqlBind,
    Phase::SqlValidate,
    Phase::SqlEval,
    Phase::SqlSavepoint,
    Phase::RowEncode,
    Phase::KeyEncode,
    Phase::Constraint,
    Phase::DupCheck,
    Phase::IndexEntry,
    Phase::Overlay,
    Phase::CommitSelect,
    Phase::CommitBatch,
    Phase::StageFork,
    Phase::TreeMutate,
    Phase::TreeDescend,
    Phase::TreeOwn,
    Phase::TreeEdit,
    Phase::BaseRead,
    Phase::EncodeCrc,
    Phase::PageAlloc,
    Phase::FrameCollect,
    Phase::WalFrame,
    Phase::StagePrepare,
    Phase::HistReserve,
    Phase::HistCapture,
    Phase::WalWrite,
    Phase::WalSync,
    Phase::Journal,
    Phase::PubGate,
    Phase::PubInvalidate,
    Phase::PubTreeWrite,
    Phase::PubAdmit,
    Phase::PubHistory,
    Phase::PubPins,
    Phase::CommitTail,
];

impl Phase {
    /// A stable snake-case name for reports.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Other => "other",
            Phase::SqlParse => "sql_parse",
            Phase::SqlBind => "sql_bind_plan",
            Phase::SqlValidate => "sql_validate",
            Phase::SqlEval => "sql_eval_rows",
            Phase::SqlSavepoint => "sql_savepoint",
            Phase::RowEncode => "row_encode",
            Phase::KeyEncode => "key_encode",
            Phase::Constraint => "constraints",
            Phase::DupCheck => "dup_check",
            Phase::IndexEntry => "index_entries",
            Phase::Overlay => "overlay",
            Phase::CommitSelect => "commit_select",
            Phase::CommitBatch => "commit_batch",
            Phase::StageFork => "stage_fork",
            Phase::TreeMutate => "tree_mutate",
            Phase::TreeDescend => "tree_descend",
            Phase::TreeOwn => "tree_own",
            Phase::TreeEdit => "tree_edit",
            Phase::BaseRead => "base_read",
            Phase::EncodeCrc => "encode_crc",
            Phase::PageAlloc => "page_alloc",
            Phase::FrameCollect => "frame_collect",
            Phase::WalFrame => "wal_frame",
            Phase::StagePrepare => "stage_prepare",
            Phase::HistReserve => "hist_reserve",
            Phase::HistCapture => "hist_capture",
            Phase::WalWrite => "wal_write",
            Phase::WalSync => "wal_sync",
            Phase::Journal => "journal",
            Phase::PubGate => "pub_gate",
            Phase::PubInvalidate => "pub_invalidate",
            Phase::PubTreeWrite => "pub_tree_write",
            Phase::PubAdmit => "pub_admit",
            Phase::PubHistory => "pub_history",
            Phase::PubPins => "pub_pins",
            Phase::CommitTail => "commit_tail",
        }
    }
}

/// Event counters that are not phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Counter {
    /// Commit groups prepared.
    Commits = 0,
    /// Page images staged by commits.
    FramesStaged,
    /// Before-images decoded and retained in version history.
    HistoryCaptured,
    /// Commits that retained history while no snapshot other than the committing writers existed.
    HistoryUnobservableCommits,
    /// Before-images retained by those commits.
    HistoryUnobservablePages,
    /// Commits that retained history while at least one other snapshot was active.
    HistoryObservableCommits,
    /// Before-images retained by those commits.
    HistoryObservablePages,
    /// Write keys retained in history.
    HistoryKeys,
    /// Page images written to the tree file by publication.
    TreeImagesWritten,
    /// Bytes written to the tree file by publication.
    TreeBytesWritten,
    /// Write requests those images took; consecutive pages share one.
    TreeWrites,
}

/// Every counter in order, for reporting.
pub const COUNTERS: [Counter; 11] = [
    Counter::Commits,
    Counter::FramesStaged,
    Counter::HistoryCaptured,
    Counter::HistoryUnobservableCommits,
    Counter::HistoryUnobservablePages,
    Counter::HistoryObservableCommits,
    Counter::HistoryObservablePages,
    Counter::HistoryKeys,
    Counter::TreeImagesWritten,
    Counter::TreeBytesWritten,
    Counter::TreeWrites,
];

impl Counter {
    /// A stable snake-case name for reports.
    pub fn name(self) -> &'static str {
        match self {
            Counter::Commits => "commits",
            Counter::FramesStaged => "frames_staged",
            Counter::HistoryCaptured => "history_captured",
            Counter::HistoryUnobservableCommits => "history_unobservable_commits",
            Counter::HistoryUnobservablePages => "history_unobservable_pages",
            Counter::HistoryObservableCommits => "history_observable_commits",
            Counter::HistoryObservablePages => "history_observable_pages",
            Counter::HistoryKeys => "history_keys",
            Counter::TreeImagesWritten => "tree_images_written",
            Counter::TreeBytesWritten => "tree_bytes_written",
            Counter::TreeWrites => "tree_writes",
        }
    }
}

/// Accumulated cost of one phase since the last [`reset`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseTotals {
    /// Nanoseconds charged.
    pub nanos: u64,
    /// Times the phase was entered.
    pub entries: u64,
    /// Allocation calls charged (zero without a probe).
    pub allocs: u64,
}

#[cfg(feature = "staging-profile")]
mod active {
    use super::{COUNTERS, PHASES, Phase, PhaseTotals};
    use std::{
        cell::Cell,
        sync::{
            OnceLock,
            atomic::{AtomicU64, Ordering::Relaxed},
        },
        time::Instant,
    };

    const N: usize = 37;
    static NANOS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static ENTRIES: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static ALLOCS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static EVENTS: [AtomicU64; 11] = [const { AtomicU64::new(0) }; 11];
    static PROBE: OnceLock<fn() -> u64> = OnceLock::new();

    thread_local! {
        static STATE: (Cell<u8>, Cell<Option<Instant>>, Cell<u64>) =
            const { (Cell::new(0), Cell::new(None), Cell::new(0)) };
    }

    pub fn set_alloc_probe(probe: fn() -> u64) {
        let _ = PROBE.set(probe);
    }

    fn switch(next: u8) -> u8 {
        let now = Instant::now();
        let allocs = PROBE.get().map_or(0, |probe| probe());
        STATE.with(|(current, last, last_allocs)| {
            let previous = current.get();
            if previous != 0
                && let Some(since) = last.get()
            {
                let index = usize::from(previous);
                NANOS[index].fetch_add(
                    u64::try_from(now.duration_since(since).as_nanos()).unwrap_or(u64::MAX),
                    Relaxed,
                );
                ALLOCS[index].fetch_add(allocs.saturating_sub(last_allocs.get()), Relaxed);
            }
            if next != 0 && next != previous {
                ENTRIES[usize::from(next)].fetch_add(1, Relaxed);
            }
            current.set(next);
            last.set(Some(now));
            last_allocs.set(allocs);
            previous
        })
    }

    pub struct Scope(u8);

    pub fn scope(phase: Phase) -> Scope {
        Scope(switch(phase as u8))
    }

    impl Drop for Scope {
        fn drop(&mut self) {
            switch(self.0);
        }
    }

    pub fn count(counter: super::Counter, amount: u64) {
        EVENTS[counter as usize].fetch_add(amount, Relaxed);
    }

    pub fn totals() -> Vec<(Phase, PhaseTotals)> {
        PHASES[..N]
            .iter()
            .enumerate()
            .skip(1)
            .map(|(index, phase)| {
                (
                    *phase,
                    PhaseTotals {
                        nanos: NANOS[index].load(Relaxed),
                        entries: ENTRIES[index].load(Relaxed),
                        allocs: ALLOCS[index].load(Relaxed),
                    },
                )
            })
            .collect()
    }

    pub fn events() -> Vec<(super::Counter, u64)> {
        COUNTERS
            .iter()
            .map(|counter| (*counter, EVENTS[*counter as usize].load(Relaxed)))
            .collect()
    }
}

#[cfg(feature = "staging-profile")]
pub use active::{Scope, count, events, scope, set_alloc_probe, totals};

/// Guard that restores the previous phase when dropped (a no-op without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
pub struct Scope;

// Preserve the guard's explicit end-of-scope API in non-profiling builds.
#[cfg(not(feature = "staging-profile"))]
impl Drop for Scope {
    #[inline(always)]
    fn drop(&mut self) {}
}

/// Switches to `phase` until the guard drops (a no-op without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
#[inline(always)]
pub fn scope(_phase: Phase) -> Scope {
    Scope
}

/// Adds to an event counter (a no-op without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
#[inline(always)]
pub fn count(_counter: Counter, _amount: u64) {}

/// Registers the per-thread allocation counter (a no-op without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
pub fn set_alloc_probe(_probe: fn() -> u64) {}

/// Cumulative per-phase totals (empty without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
pub fn totals() -> Vec<(Phase, PhaseTotals)> {
    Vec::new()
}

/// Cumulative event counters (empty without `staging-profile`).
#[cfg(not(feature = "staging-profile"))]
pub fn events() -> Vec<(Counter, u64)> {
    Vec::new()
}
