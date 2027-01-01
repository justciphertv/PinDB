// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Hands memory that a closed database freed back to the operating system.
//!
//! glibc returns freed memory to the system only from the top of a heap, and a thread's
//! later small allocations land in the freed region and hold it. A database whose commits ran
//! on the calling thread (ADR 0029) frees its pages into that thread's heap, which then stays
//! resident after shutdown. `malloc_trim` releases the free pages anywhere in every heap. While a
//! database runs, threads that commit their own transactions leave freed memory in their heaps
//! the same way, so a commit on the calling thread also releases it, at most every 100 ms. See
//! `docs/adr/0031-release-freed-memory-on-shutdown.md`.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The shortest time between two releases while databases run.
const RELEASE_INTERVAL: Duration = Duration::from_millis(100);

/// Milliseconds since this process first asked, before which no periodic release runs.
static NEXT_RELEASE_MS: AtomicU64 = AtomicU64::new(0);

/// Releases free memory unless another call did within [`RELEASE_INTERVAL`]. Costs one clock
/// read and one atomic load when it is not due.
pub(crate) fn release_free_memory_periodically() {
    if !cfg!(all(target_os = "linux", target_env = "gnu")) {
        return;
    }
    static START: OnceLock<Instant> = OnceLock::new();
    let now =
        u64::try_from(START.get_or_init(Instant::now).elapsed().as_millis()).unwrap_or(u64::MAX);
    if claim_release(&NEXT_RELEASE_MS, now, RELEASE_INTERVAL) {
        release_free_memory();
    }
}

/// Whether the caller at `now_ms` takes the next release: it is due and no other caller took it.
fn claim_release(next_ms: &AtomicU64, now_ms: u64, interval: Duration) -> bool {
    let next = next_ms.load(Ordering::Relaxed);
    let interval = u64::try_from(interval.as_millis()).unwrap_or(u64::MAX);
    now_ms >= next
        && next_ms
            .compare_exchange(
                next,
                now_ms.saturating_add(interval),
                Ordering::Relaxed,
                Ordering::Relaxed,
            )
            .is_ok()
}

/// Asks glibc to return free heap pages to the system. Does nothing with other allocators.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code)]
pub(crate) fn release_free_memory() {
    // SAFETY: `malloc_trim` takes a padding size and no pointers. It changes only glibc's own
    // bookkeeping, under each arena's lock, and gives back only pages that hold no live
    // allocation, so no memory that Rust code can reach is touched. It may be called from any
    // thread at any time, including while other threads allocate. Its result (whether any
    // memory was released) is not needed.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Asks glibc to return free heap pages to the system. Does nothing with other allocators.
#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub(crate) fn release_free_memory() {}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU64;
    use std::time::Duration;

    use super::{claim_release, release_free_memory, release_free_memory_periodically};

    #[test]
    fn one_caller_takes_each_release_and_the_next_waits_an_interval() {
        let next = AtomicU64::new(0);
        let second = Duration::from_secs(1);
        assert!(claim_release(&next, 5, second));
        assert!(!claim_release(&next, 5, second));
        assert!(!claim_release(&next, 1_004, second));
        assert!(claim_release(&next, 1_005, second));
        assert!(!claim_release(&next, 1_006, second));
        // A long pause allows one release, not one for each missed interval.
        assert!(claim_release(&next, 60_000, second));
        assert!(!claim_release(&next, 60_001, second));
    }

    #[test]
    fn many_threads_asking_at_once_release_once() {
        let next = AtomicU64::new(0);
        let taken = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|_| scope.spawn(|| claim_release(&next, 10, Duration::from_secs(1))))
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .filter(|&taken| taken)
                .count()
        });
        assert_eq!(taken, 1);
        release_free_memory_periodically();
    }

    #[test]
    fn releasing_while_other_threads_allocate_keeps_their_memory_intact() {
        let workers: Vec<_> = (0..4u8)
            .map(|seed| {
                std::thread::spawn(move || {
                    let mut kept = Vec::new();
                    for round in 0..2_000usize {
                        let fill = seed.wrapping_add(round as u8);
                        kept.push(vec![fill; 8192]);
                        if kept.len() > 64 {
                            kept.drain(..32);
                        }
                        let last = kept.last().unwrap();
                        assert!(last.iter().all(|&byte| byte == fill));
                    }
                    kept
                })
            })
            .collect();
        for _ in 0..50 {
            release_free_memory();
        }
        for (seed, worker) in workers.into_iter().enumerate() {
            let kept = worker.join().unwrap();
            for (index, buffer) in kept.iter().enumerate() {
                let round = 2_000 - kept.len() + index;
                assert!(
                    buffer
                        .iter()
                        .all(|&byte| byte == (seed as u8).wrapping_add(round as u8))
                );
            }
        }
    }
}
