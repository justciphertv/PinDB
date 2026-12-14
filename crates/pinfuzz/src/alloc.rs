// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Counting global allocator. This is the only module in `pinfuzz` that may
//! contain `unsafe` code.
//!
//! `GlobalAlloc` is an `unsafe trait`, so its implementation has to be an
//! `unsafe impl`. The implementation does nothing except forward to
//! `std::alloc::System` and update atomic counters. It also refuses requests
//! above a configurable limit by returning null. Code that uses `try_reserve`
//! sees an `Err` and the harness reports it as an excessive allocation. Code
//! that aborts on allocation failure aborts the process. `--paranoid` writes
//! each input to disk before the case runs, so that abort is still attributable.

#![allow(unsafe_code)]

use std::{
    alloc::{GlobalAlloc, Layout, System},
    ptr,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

/// Forwards to `System` while counting live and peak bytes.
pub struct Counting;

static LIMIT: AtomicUsize = AtomicUsize::new(usize::MAX);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// Largest rejected request plus one. Zero means no rejection is pending.
static EXCESS: AtomicUsize = AtomicUsize::new(0);

/// Sets the largest single allocation request that is allowed.
pub fn set_limit(bytes: usize) {
    LIMIT.store(bytes, Relaxed);
}

/// Starts a case. Returns the live byte count the case is measured against.
pub fn begin_case() -> usize {
    let live = LIVE.load(Relaxed);
    PEAK.store(live, Relaxed);
    live
}

/// Peak live bytes above `base` since `begin_case`.
pub fn peak_since(base: usize) -> usize {
    PEAK.load(Relaxed).saturating_sub(base)
}

/// Returns the size of the largest rejected request since the last call.
pub fn take_excess() -> Option<usize> {
    match EXCESS.swap(0, Relaxed) {
        0 => None,
        marked => Some(marked - 1),
    }
}

fn admit(size: usize) -> bool {
    if size <= LIMIT.load(Relaxed) {
        return true;
    }
    EXCESS.fetch_max(size.saturating_add(1), Relaxed);
    false
}

fn adjust(old: usize, new: usize) {
    if new >= old {
        let live = LIVE.fetch_add(new - old, Relaxed) + (new - old);
        PEAK.fetch_max(live, Relaxed);
    } else {
        LIVE.fetch_sub(old - new, Relaxed);
    }
}

// SAFETY: every method forwards its arguments unchanged to `System`, which
// upholds the `GlobalAlloc` contract. The only extra behavior is returning null
// for oversized requests. That is a permitted failure result for `alloc` and
// `realloc`, and it leaves an existing block untouched.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !admit(layout.size()) {
            return ptr::null_mut();
        }
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            adjust(0, layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !admit(layout.size()) {
            return ptr::null_mut();
        }
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            adjust(0, layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        adjust(layout.size(), 0);
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !admit(new_size) {
            return ptr::null_mut();
        }
        let moved = unsafe { System.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            adjust(layout.size(), new_size);
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_requests_are_refused_and_reported() {
        set_limit(1 << 20);
        let large = Layout::from_size_align(2 << 20, 8).expect("valid layout");
        // SAFETY: a refused request returns null and allocates nothing, so there
        // is no block to free. The test asserts that null is returned.
        let refused = unsafe { Counting.alloc(large) };
        assert!(refused.is_null());
        assert_eq!(take_excess(), Some(2 << 20));
        assert_eq!(take_excess(), None);

        let small = Layout::from_size_align(4096, 8).expect("valid layout");
        // SAFETY: `small` is a valid layout and the block is freed with it.
        let block = unsafe { Counting.alloc(small) };
        assert!(!block.is_null());
        // SAFETY: `block` came from `Counting.alloc` with the same layout.
        unsafe { Counting.dealloc(block, small) };
        assert_eq!(take_excess(), None);
        set_limit(usize::MAX);
    }
}
