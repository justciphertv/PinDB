# ADR 0031. Freed memory goes back to the system at shutdown and while writing

**Status: Accepted.** The owner chose it on Dec 27, 2026 ("Free memory on close"), knowing that it adds one
`unsafe` call. Measurements: [release-memory-on-shutdown](../../benchmarks/raw/release-memory-on-shutdown/README.md).
No file or format changes. The `unsafe` block was reviewed on Dec 31, 2026 (below), by the same assistant that
wrote it, so whether that counts as the independent review AGENTS.md asks for is the owner's decision.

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

## Addendum: release every 100 ms (Jan 1, 2027)

The owner chose to lower peak memory next ("Lower memory"). The gate's concurrency cells last well under a second
each, so a release at most once a second rarely ran inside them. `RELEASE_INTERVAL` is now 100 ms. Six alternating
runs of the gate's `concbench` settings on the cloud VM: highest cell 48.0 to 52.2 MiB before, 42.5 to 45.3 MiB
after (SQLite 34.5). Batch inserts and durable updates at 100,000 and 1,000,000 rows were level (14 and 6
alternating rounds), and the release's `madvise` calls took about 15 ms more over a 3-second run with up to 16
threads. The call, where it runs and its safety argument are unchanged.

With one glibc heap (`MALLOC_ARENA_MAX=1`, a test only) the same cells peak at about 37 MiB. Of PinDB's own heap
the largest parts are the writer's cache of recently rewritten pages (`STAGING_CACHE_PAGES`, 2,048 decoded nodes)
and the WAL v2 delta anchors (up to 2,048 page images until the next checkpoint). Shrinking the first to 256 pages
saved about 6 MiB more but made durable updates at 100,000 rows 12 to 18% slower, so it was left as it is.
Halving the anchors saved little. [ADR 0035](0035-shared-committed-nodes.md) later shared those nodes with the
read cache, which let the writer's cache shrink to 256 pages.

## Review of the unsafe call (Dec 31, 2026)

Reviewed at `1cad486` by Claude, which also wrote the call (Dec 27), on the owner's request ("Review the unsafe
call"). Not independent of the author. Verdict: **sound as written; no change needed.**

- **Invariant.** `libc::malloc_trim(__pad: size_t) -> c_int` (libc 0.2.192) matches glibc's `int malloc_trim(size_t
  pad)`. It takes no pointers, so no Rust reference or allocation is passed to C. glibc documents it as MT-Safe: it
  takes each arena's lock in turn and gives back only free chunks (shrinking the heap top, or `MADV_DONTNEED` on free
  pages inside it), so live allocations, including those other threads are using, are not touched. Ignoring the
  return value is correct; it only says whether anything was released.
- **Where it compiles.** The `unsafe` block and the `libc` dependency exist only for
  `cfg(all(target_os = "linux", target_env = "gnu"))`; Windows, macOS, musl and Android get the empty function. The
  allowance is `#[allow(unsafe_code)]` on that one function, under the crate's `unsafe_code = "deny"`. With a
  different global allocator on glibc the call only trims glibc's own heap, which is harmless.
- **Where it runs.** `Database::shutdown` after the worker is joined and the shared state dropped, and
  `commit_here` after the coordinator lock is released (`database.rs` around line 472), so no PinDB lock is held
  during the call. It is never called from a signal handler or after `fork`.
- **Tests.** The three focused tests in `release_memory.rs` pass, including releases while four threads allocate and
  check their buffers. As an extra check, the `release_memory`, `database::` (99) and `relational::` (137) unit
  tests and a 16-thread `concbench` run passed with glibc's heap checker preloaded
  (`libc_malloc_debug.so`, `glibc.malloc.check=3`, `glibc.malloc.perturb=165`), which aborts on heap corruption.
- **Costs, not safety.** The call is process-wide and holds each arena's lock briefly, so threads of the host process
  allocating in that arena wait for it; the one commit per second that runs it pays about 1 ms, as the addendum
  measured. It runs before that commit's own write set is dropped (`WriteTransaction::commit`), so those buffers are
  released by the next call.
- **Other unsafe code.** This is not the only `unsafe` in `pincore`: `format/accelerated.rs` (hardware CRC32C since
  Dec 16, guarded by runtime feature detection; see `HARDWARE_ACCELERATION.md`) has its own narrow allowance; it was
  reviewed separately on the same day (`HARDWARE_ACCELERATION.md`). The counting allocators in `pinfuzz` and `pinprofile` are tools, not library code.

