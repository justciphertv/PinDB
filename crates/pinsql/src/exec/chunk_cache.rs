// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A bounded, per-thread cache of empty result chunks (Phase 12 stabilization).
//!
//! A large materialized `SELECT` fills full chunks of exactly [`CHUNK_VALUES`] cells. When a
//! [`Rows`](super::Rows) is dropped, its full chunks are emptied and up to [`MAX_THREAD_CHUNKS`]
//! of them are kept on the dropping thread for the next result to reuse. A result whose only
//! chunk is a small first chunk (at most [`SMALL_VALUES`] cells) may instead leave that chunk as
//! the thread's one small chunk, and a result whose text fits one buffer of at most
//! [`SMALL_TEXT`] bytes may leave that buffer, emptied, as the thread's one text buffer. Cells
//! hold no heap data (a result's TEXT and BLOB payloads sit in its own buffers). Nothing else is
//! cached: the cache holds no values, no page guards, no snapshots and no database handles.
//!
//! Bounds:
//!
//! * per thread: at most [`MAX_THREAD_CHUNKS`] chunks and at most the policy's `thread_bytes` of
//!   chunk *capacity* (the allocation size, not the logical result size);
//! * per process: at most the policy's `process_bytes` of capacity across all threads, tracked by
//!   one atomic counter touched once per cached or reused chunk, never per row;
//! * a thread's chunks are freed when the thread exits, when [`trim_result_cache`] runs on it, or
//!   lazily on the thread's next cache access after any thread calls [`trim_result_cache`].
//!
//! The policy comes from the [`Limits`](crate::Limits) of the session that built the result.
//! A zero `thread_bytes` or `process_bytes` disables the cache: such results never touch it.

use std::cell::RefCell;
use std::mem::size_of;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use super::rows::{CHUNK_VALUES, Cell};

/// Most chunks one thread retains, whatever the byte limits allow.
pub const MAX_THREAD_CHUNKS: usize = 4;

/// Capacity in bytes of one cacheable chunk.
pub(crate) const CHUNK_BYTES: usize = CHUNK_VALUES * size_of::<Cell>();

/// Most cells of the one small first chunk a thread retains: 8 KiB with today's 16-byte cell.
/// Small results (a range of a few dozen rows) then reuse the previous result's chunk instead of
/// allocating and growing a new one.
pub(crate) const SMALL_VALUES: usize = 512;

/// Capacity in bytes charged for a retained small chunk: the most it can be.
const SMALL_BYTES: usize = SMALL_VALUES * size_of::<Cell>();

/// Most bytes of the one text buffer a thread retains from a dropped small result.
pub(crate) const SMALL_TEXT: usize = 16 << 10;

/// Capacity bytes retained by every thread's cache.
static RETAINED: AtomicUsize = AtomicUsize::new(0);
/// Bumped by [`trim_result_cache`]; a thread whose cache saw an older value empties it first.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Cache bounds carried by a result from its session's [`Limits`](crate::Limits).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct CachePolicy {
    thread_bytes: usize,
    process_bytes: usize,
}

impl CachePolicy {
    #[cfg(test)]
    pub(crate) const DISABLED: Self = Self {
        thread_bytes: 0,
        process_bytes: 0,
    };

    pub(crate) const fn new(thread_bytes: usize, process_bytes: usize) -> Self {
        Self {
            thread_bytes,
            process_bytes,
        }
    }

    /// Whether this policy can retain at least one chunk.
    pub(crate) const fn enabled(self) -> bool {
        self.thread_bytes >= CHUNK_BYTES && self.process_bytes >= CHUNK_BYTES
    }

    /// Chunks one thread may hold under this policy.
    const fn thread_chunks(self) -> usize {
        let by_bytes = self.thread_bytes / CHUNK_BYTES;
        if by_bytes < MAX_THREAD_CHUNKS {
            by_bytes
        } else {
            MAX_THREAD_CHUNKS
        }
    }
}

struct Local {
    chunks: Vec<Vec<Cell>>,
    /// One empty first chunk of a small result, at most [`SMALL_VALUES`] slots.
    small: Option<Vec<Cell>>,
    /// One empty text buffer of a small result, at most [`SMALL_TEXT`] bytes.
    text: Option<String>,
    generation: u64,
}

impl Local {
    /// Empties this thread's cache if a trim happened since it was last used.
    fn sync(&mut self) {
        let now = GENERATION.load(Ordering::Acquire);
        if self.generation != now {
            self.clear();
            self.generation = now;
        }
    }

    fn clear(&mut self) {
        let held = self.chunks.len() * CHUNK_BYTES
            + self.small.take().map_or(0, |_| SMALL_BYTES)
            + self.text.take().map_or(0, |_| SMALL_TEXT);
        self.chunks.clear();
        if held > 0 {
            RETAINED.fetch_sub(held, Ordering::Relaxed);
        }
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        self.clear();
    }
}

thread_local! {
    static LOCAL: RefCell<Local> = const {
        RefCell::new(Local {
            chunks: Vec::new(),
            small: None,
            text: None,
            generation: 0,
        })
    };
}

/// Takes an empty chunk of capacity [`CHUNK_VALUES`] from this thread's cache, if it has one.
pub(crate) fn acquire(policy: CachePolicy) -> Option<Vec<Cell>> {
    if !policy.enabled() {
        return None;
    }
    LOCAL
        .try_with(|local| {
            let mut local = local.try_borrow_mut().ok()?;
            local.sync();
            let chunk = local.chunks.pop()?;
            RETAINED.fetch_sub(CHUNK_BYTES, Ordering::Relaxed);
            Some(chunk)
        })
        .ok()
        .flatten()
}

/// Takes the thread's retained small chunk if it holds at least `min` slots.
pub(crate) fn acquire_small(policy: CachePolicy, min: usize) -> Option<Vec<Cell>> {
    if !policy.enabled() {
        return None;
    }
    LOCAL
        .try_with(|local| {
            let mut local = local.try_borrow_mut().ok()?;
            local.sync();
            if local.small.as_ref()?.capacity() < min {
                return None;
            }
            let chunk = local.small.take()?;
            RETAINED.fetch_sub(SMALL_BYTES, Ordering::Relaxed);
            Some(chunk)
        })
        .ok()
        .flatten()
}

/// Takes the thread's retained text buffer, emptied, if it has one.
pub(crate) fn acquire_text(policy: CachePolicy) -> Option<String> {
    if !policy.enabled() {
        return None;
    }
    LOCAL
        .try_with(|local| {
            let mut local = local.try_borrow_mut().ok()?;
            local.sync();
            let text = local.text.take()?;
            RETAINED.fetch_sub(SMALL_TEXT, Ordering::Relaxed);
            Some(text)
        })
        .ok()
        .flatten()
}

/// Offers the chunks of a dropped result to this thread's cache, last chunk first. A result
/// whose one chunk is a small first chunk (at most [`SMALL_VALUES`] slots) may leave it as the
/// thread's small chunk. Other chunks that are not exactly [`CHUNK_VALUES`] slots, or do not fit
/// the bounds, are freed as usual.
pub(crate) fn release(policy: CachePolicy, chunks: &mut Vec<Vec<Cell>>, text: &mut Vec<String>) {
    if !policy.enabled() {
        return;
    }
    let limit = policy.thread_chunks();
    // During thread teardown the cache may already be gone; the chunks are then simply freed.
    let _ = LOCAL.try_with(|local| {
        let Ok(mut local) = local.try_borrow_mut() else {
            return;
        };
        local.sync();
        // A result with one text buffer of at most SMALL_TEXT bytes leaves it, emptied, when
        // the thread holds none.
        if let [buffer] = text.as_slice()
            && buffer.capacity() <= SMALL_TEXT
            && local.text.is_none()
            && reserve(policy.process_bytes, SMALL_TEXT)
            && let Some(mut buffer) = text.pop()
        {
            buffer.clear();
            local.text = Some(buffer);
        }
        if let [chunk] = chunks.as_slice()
            && chunk.capacity() <= SMALL_VALUES
            && local
                .small
                .as_ref()
                .is_none_or(|small| small.capacity() < chunk.capacity())
        {
            // A replaced smaller chunk was already charged; a first one must fit the bound.
            let charged = local.small.is_some() || reserve(policy.process_bytes, SMALL_BYTES);
            if charged && let Some(mut chunk) = chunks.pop() {
                chunk.clear();
                local.small = Some(chunk);
            }
            return;
        }
        while local.chunks.len() < limit {
            let Some(mut chunk) = chunks.pop() else {
                return;
            };
            if chunk.capacity() != CHUNK_VALUES {
                continue;
            }
            if !reserve(policy.process_bytes, CHUNK_BYTES) {
                return;
            }
            // `try_reserve_exact` takes additional slots, not a total. Asking for the
            // remaining room keeps the list at MAX_THREAD_CHUNKS headers and allocates once.
            let room = MAX_THREAD_CHUNKS - local.chunks.len();
            if local.chunks.try_reserve_exact(room).is_err() {
                RETAINED.fetch_sub(CHUNK_BYTES, Ordering::Relaxed);
                return;
            }
            chunk.clear();
            local.chunks.push(chunk);
        }
    });
}

/// Adds `bytes` of retained capacity to the process-wide total if it stays within `limit`.
fn reserve(limit: usize, bytes: usize) -> bool {
    RETAINED
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |held| {
            held.checked_add(bytes).filter(|&next| next <= limit)
        })
        .is_ok()
}

/// Frees the calling thread's cached result chunks now, and makes every other thread free its
/// chunks on its next cache access. Threads that never run another query keep theirs until they
/// exit; the process-wide limit bounds that memory.
pub fn trim_result_cache() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
    let _ = LOCAL.try_with(|local| {
        if let Ok(mut local) = local.try_borrow_mut() {
            local.sync();
        }
    });
}

/// Bytes of chunk capacity currently retained by all threads' result caches.
pub fn result_cache_retained_bytes() -> usize {
    RETAINED.load(Ordering::Relaxed)
}

/// Capacity of the calling thread's chunk list, in chunk headers.
#[cfg(test)]
pub(crate) fn local_list_capacity() -> usize {
    LOCAL
        .try_with(|local| local.try_borrow().map_or(0, |l| l.chunks.capacity()))
        .unwrap_or(0)
}

/// Capacity of the calling thread's retained small chunk, if it holds one.
#[cfg(test)]
pub(crate) fn local_small() -> Option<usize> {
    LOCAL
        .try_with(|local| local.try_borrow().ok()?.small.as_ref().map(Vec::capacity))
        .ok()
        .flatten()
}

/// Chunks the calling thread's cache holds.
#[cfg(test)]
pub(crate) fn local_chunks() -> usize {
    LOCAL
        .try_with(|local| local.try_borrow().map_or(0, |l| l.chunks.len()))
        .unwrap_or(0)
}
