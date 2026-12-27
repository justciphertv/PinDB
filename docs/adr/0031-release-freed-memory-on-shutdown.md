# ADR 0031. Freed memory goes back to the system at shutdown and while writing

**Status: Accepted.** The owner chose it on Dec 27, 2026 ("Free memory on close"), knowing that it adds one
`unsafe` call. Measurements: [release-memory-on-shutdown](../../benchmarks/raw/release-memory-on-shutdown/README.md).
No file or format changes. The `unsafe` block still needs the independent review that AGENTS.md asks for.

## Context

Since [ADR 0029](0029-commit-on-the-calling-thread.md) a commit can run on the thread that made it, so the
pages and buffers of a load come from that thread's heap. On Linux with glibc, a heap gives memory back to
the system only from its top, and the thread's later small allocations land in the freed region and hold it.
`concbench` loads 100k rows on its main thread, shuts the database down and reopens it: after shutdown 0.86
MB of the main heap was in use and 31-35 MB was free but still resident. Before ADR 0029 the same memory sat
in the commit worker's heap, which glibc deletes once it is empty, so the release gate's peak memory went
from 55.8 to 89.9 MiB (SQLite 34.5).

Changes in safe code did not release it: dropping this thread's reader-cache copies and spare page buffers
at close, reusing one WAL group buffer across commits, and glibc's trim and mmap threshold settings. Sending
commits of over 1,024 writes to the worker did, but made 500-row indexed inserts 21% and updates 12% slower.

## Decision

`Database::shutdown` calls glibc's `malloc_trim(0)` once the worker is joined and the database's memory is
freed (`crates/pincore/src/release_memory.rs`). It is the only `unsafe` in that module, under a narrow
`#[allow(unsafe_code)]`, with its invariant written next to it: the call takes no pointers and returns only
pages that hold no live allocation. On other targets (Windows, macOS, musl) the function does nothing. The
`libc` crate, already in the lockfile through `getrandom`, becomes a direct dependency of `pincore` on Linux
with glibc only.

## Consequences

- The gate's concurrency cells peak at 68-69 MiB instead of 92-94 (three runs each); one-thread reads at
  12.3 MiB instead of 43.6, against SQLite's 9.2. Reads and writes are level; shutdown takes about 1 ms more.
- `malloc_trim` is process-wide: it also returns free memory that other parts of the host process freed.
  That memory is faulted back in when it is next used.
- Memory freed while a database stays open is not affected. A process that loads on one thread and then
  works from others keeps the loader's freed memory, as it did with the worker before ADR 0029.
- About 12 MiB of the regression is left at 16 threads, from writer threads committing in their own heaps.

## Addendum: release while databases run (Dec 27, 2026)

The owner chose to also release during work ("Release while working"). With one glibc heap for the whole
process (`MALLOC_ARENA_MAX=1`, a test only) the gate's cells peak at 42 MiB against 66-70: the rest is
freed memory that writer threads leave in their own heaps, held by the pages they put in the shared cache.
Checkpointing sooner did not change it.

A commit on the calling thread now ends with `release_free_memory_periodically`, which calls `malloc_trim`
when no call in the process has run for a second: one clock read and one atomic load otherwise, and about
1 ms for the one commit that runs it. Commits on the worker do not call it, since they would hold the
coordinator. The gate's highest cell fell from 67.8 to 58.2 MiB (three rounds each), and from 81.1 to 59.1
MiB with 2,000 updates per thread; reads and writes were level with fsync off (five and six rounds;
[release-memory-while-working](../../benchmarks/raw/release-memory-while-working/README.md)).
