# Phase 12 performance report

Phase 12 (2026-12-15 to 2026-12-16) worked on read-path cost, result materialization, the SQL
frontend and durable-commit latency, without changing the on-disk format, MVCC or the recovery
contract. This report covers the whole phase and, in detail, the final stabilization round. It
ends with a readiness assessment for Phase 13 (secondary indexes and advanced constraints).

Hardware: Windows 11 (10.0.26200), Core i9-9900K, internal NVMe SSD (Intel SSDPEKNW010T8);
USB-attached hard drive (Seagate ST12000DM0007) where stated; Linux results come from a 4-vCPU
Ubuntu 24.04 VM (boxd, glibc), whose virtual disk cannot qualify flush barriers. Rust 1.98.1,
release builds. Durable timings are compared only on the same device.

## 1. Summary

| Workload (Windows NVMe, ns/op unless stated) | Phase 12 start (`b71315c`) | Phase 12 end | SQLite 3.43.2 |
|---|---:|---:|---:|
| Prepared point read | 3,257 | 1,619 | 3,954 |
| Typed API point read | 2,220 | 1,302 | — |
| Unprepared point read | 8,350 | 5,340 | 6,844 |
| Prepared 32-row range (owned rows) | 19,654 | 8,302 | 8,643 |
| Streamed 32-row range (`visit_prepared_ref`) | — | 5,039 | 8,643 |
| Durable single-row update, default two-flush commit | 1.53 ms | 1.48 ms | 0.77 ms |
| Durable update, opt-in `windows-direct-journal` | — | 0.90 ms | 0.77 ms |

Phase-end figures are the stabilization `sqlbench` run (`ff45346` against the stabilization
tree, three alternating rounds); they predate the key-comparison change in section 5, which
measured a further 5–9% on point and range reads in the profiler. SQLite figures are from the
Phase 12A run on the same machine with the corrected harness (the original 19.7 µs PinDB range
figure included a harness bug that allocated a string per checked row; about 30% of that gap).

## 2. What changed during the phase

| Commit | Change |
|---|---|
| `20e016f` | Borrowed SQL row values (`visit_prepared_ref`), positional projection, catalog name-resolution hints |
| `1047a5b` | Fair NVMe SQLite comparison; harness bug fixed on both sides |
| `291ad1f` | Bound-table memo per storage descriptor (bind 22 → 12 allocations) |
| `2be3384` | Linux tests and fuzzing (168.7 million `sql_exec` executions, no findings) |
| `1977d6c` | Vectorized slotted free-space validation (load and reopen −18%) |
| `ae8674c` | Contiguous result rows (`pinsql::Rows`) |
| `ff45346` | Single-flush commit qualification; two-flush default kept |
| stabilization | Result-chunk cache, chunked key comparison, owned range upper bound, pre-sized token vector, `pinprofile workers`, `pinpower` durability harness |

## 3. QueryResult storage and the chunk cache

The 12G contiguous layout packs result rows into 125 KiB chunks. It cut allocations by up to
99.9% and made Windows results of 32 rows or more 7–45% faster, but on Linux with default glibc
malloc single-threaded results of about 10,000 rows or more became 16–54% slower: glibc returned
the freed chunks to the OS and the next query faulted them back in.

The stabilization round adds a bounded per-thread cache of emptied chunks (details, bounds and
design choice in [query memory](QUERY_MEMORY.md#result-chunk-cache-phase-12-stabilization)):

| Linux, one thread, ns/op | Original (`1977d6c`) | 12G (`ae8674c`) | 12G + cache | Cache off |
|---|---:|---:|---:|---:|
| blobs, 10,000 rows | 2.40 M | 3.71 M | 2.28 M | 2.42 M |
| wide, 10,000 rows | 4.94 M | 6.98 M | 4.70 M | 7.06 M |
| narrow, 100,000 rows | 11.7 M | 13.6 M | 10.7 M | 13.3 M |
| nullable, 100,000 rows | 16.1 M | 19.1 M | 13.5 M | 16.7 M |
| blobs, 100,000 rows | 33.7 M | 39.7 M | 25.7 M | 40.3 M |
| wide, 100,000 rows | 78.5 M | 71.8 M | 48.7 M | 71.6 M |

Acceptance against the stabilization objectives:

| Objective | Result |
|---|---|
| Recover the Linux large-result regression | Met on one thread: every regressed cell is now 5–24% faster than the original layout (wide 100,000 rows, not regressed, is 38% faster). Multi-worker Linux never regressed (per-thread arenas); there the cache is +61% at best and otherwise within the VM's ±20% noise. |
| No material point-read regression | Met: single-row results bypass the cache; `sqlbench` prepared point read 1,594 → 1,619 ns (+1.5%, within noise); paired single-row TEXT trials show no difference. |
| Bounded memory | Met for the cache: at most four chunks and 512 KiB per thread, 16 MiB per process by allocation capacity (measured maximum 16,768,000 bytes with 64 workers). |
| No unbounded retention as threads increase | Met: the process bound holds at 64 workers; a thread's chunks are freed when it exits. |
| Disabling restores uncached behavior | Met within run-to-run noise (cache-off columns above). |

**Limitation.** On glibc the speedup works because a cached chunk near the top of the heap stops
glibc from returning the freed memory below it to the OS. Resident memory after large queries
on one thread therefore stays near the largest result's footprint, as it did before 12G
(wide 100,000 rows: 114.9 MB with the cache, 65.3 MB with it off, 117.9 MB with the original
layout). That memory is bounded by the largest result (itself bounded by `max_result_bytes`) but
is held by the allocator and not counted by the cache limits. Setting both cache limits to zero,
calling `trim_result_cache()`, or streaming with `visit_prepared_ref` avoids it.

**Decision.** The cache is on by default (512 KiB per thread, 16 MiB per process): it recovers a
measured regression, costs nothing on small results, and is fully bounded and switchable. The
retained-heap effect is documented rather than hidden.

## 4. The single-row TEXT difference

A single profiler run after 12G had shown single-row `SELECT * FROM texts WHERE id = ?` about
12% slower. Fifteen paired rounds per platform with alternating order found no difference: every
95% confidence interval for the paired difference includes zero (Windows 12G: +1.6% [−1.8,
+4.9]; Linux 12G: +0.7% [−5.7, +7.1]), the slower build won about half the rounds, allocation
counts were identical (9.6 per call), and uncounted p50 latency was unchanged (Windows 1,700 ns
both). The earlier figure was one unpaired run. [Full table](SQL_BENCHMARKS.md#phase-12-stabilization-2026-12-16)

## 5. B+ tree range start-up

Range start-up was about 24% of a borrowed 32-row range (1.40 of 5.70 µs on Windows). A Linux
profile of a raw point lookup attributed 26% to `Node::search`, 7% to slot decoding, about 10% to
`memcmp`, 15% to page resolution through the snapshot and node cache, and 7% to snapshot pins.

* **Kept:** chunked big-endian key comparison in `Node::search` (point lookups −8% to −9%, range
  setup −8%, 32-row borrowed range −4.9%, paired over five rounds, every round faster), and moving
  the encoded upper bound into the cursor (one allocation fewer per range).
* **Not changed:** holding the history lock across the whole descent (delays commit
  publication), cross-statement leaf hints (freed and reused pages would need version checks in
  every snapshot), node-cache locking (shared with point reads, uncontended).

Correctness: the comparison is checked against byte order on generated keys; every recovery,
concurrency, snapshot and crash-matrix test passes on Windows and Linux, and the B+ tree, page
and WAL fuzz targets ran clean on Linux.

## 6. SQL parser allocations

Pre-sizing the token vector removed two of the parser's twelve allocations and cut tokenize time
by 33–35% (Windows 695 → 465 ns; Linux 602 → 393 ns). The remaining ten are the token vector,
the select-list vector, five identifier strings and two boxed sub-expressions. Removing the last
seven would change the public AST (`Ident::name`, `Expr::Binary`) at about 120 call sites for
about 2% of an unprepared point read, so the 5–8 allocation target was not pursued. A binary
search over reserved words was tried for keyword recognition (13% of parse time) and made parse
12.7% slower; it was reverted.

## 7. Durable commits

Phase 12H found that a commit with a single barrier cannot keep lost-tail detection: if the
device drops the newest flushed WAL bytes, nothing durable names that batch. The two-flush
default (WAL flush, then recovery-journal flush) stays. The opt-in `windows-direct-journal` build
already uses one cache flush plus a write-through journal slot:

| Metric | Default | Direct journal |
|---|---:|---:|
| NVMe durable update, mean (p50) | 1.54 ms (1.45) | 0.90 ms (0.83) |
| NVMe 1 / 8 / 32 writers, tx/s | 646 / 2,363 / 5,941 | 1,183 / 4,164 / 9,273 |
| USB HDD durable update, mean | 69.3 ms | 42.4 ms |

The USB HDD acknowledged write-through journal writes in 0.5 ms and paid for them at the next
flush, so on that stack the direct journal keeps acknowledged commits but delays lost-tail
detection for the newest commit until the next flush.
[Analysis](research/UNIFIED_COMMIT_WAL.md#phase-12h-single-flush-qualification-2026-12-15)

**Qualification package.** `crates/pinpower` and
[Physical durability testing](PHYSICAL_DURABILITY_TESTING.md) provide deterministic
transactions, an acknowledgment ledger kept off the device under test (file on another device,
or a TCP ledger server on another machine), WAL/journal and full page validation, transaction
consistency and durability checks, repeated recovery cycles and a process-kill driver. Results so
far are process termination only:

| Platform | Journal | Kill cycles | Acknowledged commits | Lost | Torn | Strict opens |
|---|---|---:|---:|---:|---:|---:|
| Windows NVMe | buffered (default) | 8 | 3,495 | 0 | 0 | 8/8 |
| Windows NVMe | direct | 6 | 2,704 | 0 | 0 | 6/6 |
| Linux VM | buffered | 20 | 21,546 | 0 | 0 | 20/20 |

**Physical power-interruption testing has not been run.** It needs disposable hardware and an
operator; the procedure and acceptance criteria are in the testing document.

## 8. Failed and rejected experiments

| Experiment | Outcome |
|---|---|
| One growing vector per result (12G) | Growth copies; wide 10,000–100,000-row results 15–50% slower, up to 1.5× peak memory |
| 8,192-value result chunks (12G) | Above glibc's 128 KiB mmap threshold; each chunk mapped and unmapped per result on Linux |
| `#[inline]` on row value accessors | No gain beyond noise; reverted |
| Single-barrier commit designs A and B (12H) | Cannot detect loss of the newest acknowledged WAL batch; stopped |
| Mirrored two-file commit (12H) | Parallel flushes did not overlap on NTFS; no gain over the direct journal |
| Binary-search keyword lookup | Parse 12.7% slower; reverted |
| Inline identifiers and paired boxes in the AST | About 2% of an unprepared read for a public AST change; not pursued |
| Database-scoped or hybrid chunk pool | Per-chunk synchronization with no measured need over thread-local reuse; not built |
| History lock across descent; leaf hints | Correctness cost under concurrent writers and page reuse; not built |

## 9. Correctness status

| Item | Status |
|---|---|
| Relational teardown panic | Fixed in `93914f0` (worker teardown separated from blocking shutdown). No recurrence in any test run since. |
| SQL execution watchdog timeout | Fixed in `1f4d3eb` (fuzz-harness timer attribution). Linux: 168.7 million `sql_exec` executions at `291ad1f`, and 63.8 million in 300 s plus 30 s on each of 15 targets at the stabilization tree, with no panics, hangs or allocation failures. The original build's historical timeouts were not reproduced and their root cause there remains unexplained (`docs/FUZZING_REPORT.md`). |
| Test isolation in the result-cache unit tests | Found this round: a unit test calling the process-wide `trim_result_cache()` could empty another test's cache mid-assertion when run in parallel (one Linux failure). The cross-thread trim test moved to the single-test `tests/result_cache.rs` binary; the library suite then passed 20 consecutive runs on Linux and 15 on Windows. Not an engine defect. |
| SQLite differential | 15,000 generated statements (seeds 1–3) matched SQLite 3.40.1 with no mismatches. |
| Physical power loss | Not tested. Blocks any change to the commit default. |
| USB HDD write-through behavior | Documented (section 7); affects the opt-in direct journal only. |

No known software correctness defect is open.

## 10. Verification

| Check | Windows NVMe | Linux VM |
|---|---|---|
| `cargo fmt --check` | clean | clean |
| `cargo clippy --workspace --all-targets --all-features -D warnings` | clean | clean |
| Default tests | 562 passed, 0 failed | 560 passed, 0 failed |
| All-features tests | 563 passed, 0 failed | 560 passed, 0 failed |
| `windows-direct-journal` tests | 563 passed, 0 failed | 560 passed, 0 failed (feature is a no-op on Linux) |
| Doctests | 6 passed | 6 passed |
| Lifecycle and recovery | included in the suites (crash matrix, reopen, teardown, bootstrap) | included |
| SQL differential | 15,000 statements, 0 mismatches | — |
| Fuzzing | — | 15 targets, no findings |
| Process-kill recovery (`pinpower`) | 14 cycles, PASS | 20 cycles, PASS |
| Performance regression (`sqlbench` against `ff45346`) | no change outside noise | — |

## 11. Phase 13 readiness

Phase 13 adds secondary indexes and advanced constraints.

**Ready.**

* No known software correctness defect is open; the earlier teardown panic and watchdog timeout
  are fixed and did not recur under Linux fuzzing.
* The read path an index lookup will use (B+ tree descent, snapshot page resolution, borrowed
  row decoding) is profiled, with a stage harness (`pinprofile rows`) to measure index probes the
  same way.
* Result memory is bounded (`max_result_bytes`, the chunk cache bounds) and streaming is
  available, so index range scans can return large results without new memory machinery.
* The crash matrix, process-kill harness and SQLite differential provide the scaffolding to
  qualify index maintenance under crashes and against a reference engine.

**Constraints Phase 13 must respect.**

* Index maintenance writes more keys per commit; the two-flush commit cost (1.5 ms on NVMe,
  about 70 ms on the USB HDD) will dominate write-heavy constraint workloads. The direct journal
  is not a substitute until physical power-loss testing passes.
* Index keys share the B+ tree and its comparison path; the chunked key comparison and the
  composite-key encoding are what index probes will exercise.
* The dialect has no `ORDER BY`, `GROUP BY`, `DISTINCT` or joins; constraint checks that need
  blocking operators must charge their retained rows against `max_result_bytes`.

**Open, not blocking.** Physical power-loss qualification; the glibc retained-heap trade-off of
the chunk cache; the remaining parser allocations.

**Assessment:** ready to begin Phase 13.

## Raw data

[phase12-stabilization](../benchmarks/raw/phase12-stabilization/) (Windows and Linux result and
worker matrices, one-million-row runs, resident memory, paired single-row trials, range
start-up, Linux profiles, `sqlbench` check, SQL differential, Linux qualification, scripts) ·
[sql-contiguous-rows](../benchmarks/raw/sql-contiguous-rows/) ·
[single-flush-commit](../benchmarks/raw/single-flush-commit/) ·
[sql-borrowed-rows](../benchmarks/raw/sql-borrowed-rows/)
