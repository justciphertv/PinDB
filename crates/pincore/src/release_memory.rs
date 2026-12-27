// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Hands memory that a closed database freed back to the operating system.
//!
//! glibc returns freed memory to the system only from the top of a heap, and a thread's
//! later small allocations land in the freed region and hold it. A database whose commits ran
//! on the calling thread (ADR 0029) frees its pages into that thread's heap, which then stays
//! resident after shutdown. `malloc_trim` releases the free pages anywhere in every heap. See
//! `docs/adr/0031-release-freed-memory-on-shutdown.md`.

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
    use super::release_free_memory;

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
