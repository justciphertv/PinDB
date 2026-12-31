// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Per-statement execution state shared by every operator of one plan: the parameter values,
//! the memory meter and the cancellation check. See `docs/SQL_EXECUTION.md` (operators).

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use pincore::relational::Value;

use crate::exec::profile::Profile;
use crate::{Error, ErrorKind, Limits, Result};

/// Rows an operator processes between two looks at the cancellation flag. One relaxed atomic
/// load per this many rows keeps the check off the per-row path; a full scan of 1M rows checks
/// the flag about a thousand times.
pub const CANCEL_CHECK_ROWS: u32 = 1024;

/// A flag that asks running statements to stop.
///
/// Clone the token, hand one clone to [`Session::set_cancel_token`](crate::Session::set_cancel_token)
/// and call [`cancel`](CancelToken::cancel) on another, from any thread. A statement that sees the
/// flag stops with [`ErrorKind::Cancelled`] and returns no partial result; a write statement's
/// effects are rolled back as for any other error. The flag stays set until
/// [`reset`](CancelToken::reset), so every later statement of a session holding the token is
/// cancelled too.
///
/// Operators look at the flag every [`CANCEL_CHECK_ROWS`] rows they read or produce, so the
/// delay between `cancel` and the error is the time to process that many rows.
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks every statement that watches this token to stop.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }

    /// Clears the flag so the session can run statements again.
    pub fn reset(&self) {
        self.flag.store(false, Ordering::Relaxed);
    }

    pub(crate) fn flag(&self) -> &AtomicBool {
        &self.flag
    }
}

/// Counts rows and looks at the cancellation flag every [`CANCEL_CHECK_ROWS`] of them.
pub(crate) struct CancelCheck<'a> {
    flag: Option<&'a AtomicBool>,
    countdown: Cell<u32>,
}

impl<'a> CancelCheck<'a> {
    pub(crate) fn new(flag: Option<&'a AtomicBool>) -> Self {
        Self {
            flag,
            countdown: Cell::new(CANCEL_CHECK_ROWS),
        }
    }

    /// Notes one row. Every [`CANCEL_CHECK_ROWS`] calls it reads the flag.
    #[inline]
    pub(crate) fn tick(&self) -> Result<()> {
        let left = self.countdown.get() - 1;
        if left != 0 {
            self.countdown.set(left);
            return Ok(());
        }
        self.countdown.set(CANCEL_CHECK_ROWS);
        self.check()
    }

    /// Reads the flag now.
    pub(crate) fn check(&self) -> Result<()> {
        match self.flag {
            Some(flag) if flag.load(Ordering::Relaxed) => Err(cancelled()),
            _ => Ok(()),
        }
    }
}

pub(crate) fn cancelled() -> Error {
    Error::new(ErrorKind::Cancelled, "statement cancelled")
}

/// The per-statement memory budget. Every operator that holds rows (sort buffers, hash tables,
/// collected results) charges what it holds here and fails with `LimitExceeded` when the budget
/// is spent, rather than growing without bound. It starts at
/// [`Limits::max_result_bytes`](crate::Limits::max_result_bytes).
pub(crate) struct MemoryMeter<'a> {
    budget: usize,
    remaining: Cell<usize>,
    /// Under `EXPLAIN ANALYZE`: notes which operator holds what.
    profile: Option<&'a Profile>,
}

impl<'a> MemoryMeter<'a> {
    pub(crate) fn new(budget: usize, profile: Option<&'a Profile>) -> Self {
        Self {
            budget,
            remaining: Cell::new(budget),
            profile,
        }
    }

    pub(crate) fn charge(&self, bytes: usize) -> Result<()> {
        let left = self
            .remaining
            .get()
            .checked_sub(bytes)
            .ok_or_else(memory_limit)?;
        self.remaining.set(left);
        if let Some(profile) = self.profile {
            profile.charge(bytes);
        }
        Ok(())
    }

    /// The whole budget. No row an operator holds can be larger, so the values of a row are
    /// checked against it as they are built, before the operator charges the row; an operator
    /// that spills may still find room for it by writing what it holds to disk.
    pub(crate) fn budget(&self) -> usize {
        self.budget
    }

    /// Whether `bytes` more can be charged now. An operator that can write what it holds to
    /// disk does so when the answer is no, rather than fail: several operators share the
    /// budget, and each spill threshold alone does not keep them inside it.
    pub(crate) fn fits(&self, bytes: usize) -> bool {
        bytes <= self.remaining.get()
    }

    /// Returns bytes an operator no longer holds.
    pub(crate) fn release(&self, bytes: usize) {
        self.remaining
            .set(self.remaining.get().saturating_add(bytes));
        if let Some(profile) = self.profile {
            profile.release(bytes);
        }
    }
}

pub(crate) fn memory_limit() -> Error {
    Error::new(
        ErrorKind::LimitExceeded,
        "statement exceeds query result memory limit",
    )
}

/// What every operator of one execution shares.
pub(crate) struct ExecContext<'a> {
    pub(crate) params: &'a [Value],
    pub(crate) meter: MemoryMeter<'a>,
    pub(crate) cancel: CancelCheck<'a>,
    /// Under `EXPLAIN ANALYZE`: what each operator does.
    pub(crate) profile: Option<&'a Profile>,
    /// Bytes a sort or hash join holds before it writes temporary files
    /// ([`Limits::spill_threshold_bytes`]); `usize::MAX` never.
    pub(crate) spill_at: usize,
    /// Most bytes of temporary files ([`Limits::max_spill_bytes`]), and what was written.
    pub(crate) spill_cap: u64,
    pub(crate) spilled: Cell<u64>,
    /// The spill directory, fixed when the statement starts.
    pub(crate) spill: super::spill::StatementSpill,
}

impl<'a> ExecContext<'a> {
    pub(crate) fn new(
        params: &'a [Value],
        limits: &Limits,
        cancel: Option<&'a CancelToken>,
    ) -> Self {
        Self::profiled(params, limits, cancel, None)
    }

    pub(crate) fn profiled(
        params: &'a [Value],
        limits: &Limits,
        cancel: Option<&'a CancelToken>,
        profile: Option<&'a Profile>,
    ) -> Self {
        Self {
            params,
            meter: MemoryMeter::new(limits.max_result_bytes, profile),
            cancel: CancelCheck::new(cancel.map(CancelToken::flag)),
            profile,
            spill_at: limits.spill_threshold_bytes,
            spill_cap: limits.max_spill_bytes,
            spilled: Cell::new(0),
            spill: super::spill::StatementSpill::now(),
        }
    }
}
