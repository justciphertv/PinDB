# Phase 13.5 report: storage-engine hardening, optimization and qualification

Phase 13.5 started from the Phase 13 checkpoint (`3f5e9a8`, docs `1eb4a89`). It fixed the
correctness findings of an external architecture review, optimized the B+ tree write path and
read paths, removed the history lock from snapshot page loads, profiled startup, memory and
concurrency, compared PinDB with SQLite 3.55.0, and requalified on Windows and Linux. It ends
at the Phase 14 readiness decision in section 9.

Windows numbers: Windows 11, Intel i9-9900K, Intel SSDPEKNW010T8 NVMe (C:). **During the final
measurements C: had 36–37 GB free of 953 GB (3.9%), below the 15–20% the directive asks for, so
durable-write and flush figures are provisional.** Linux numbers come from the boxd VM
`pindb-linux` (Ubuntu 24.04.5, 4 vCPU, 16 GiB, virtual disk) and are never compared with
Windows timings. Physical power-loss testing has **not** been run
([PHYSICAL_DURABILITY_TESTING.md](PHYSICAL_DURABILITY_TESTING.md)). No on-disk format, WAL
format or commit protocol changed in this phase; the two-flush commit stays the default and the
Windows direct journal stays opt-in.

## 1. Executive summary

- **Correctness:** seven fixes from the review, including a Windows bug where a page write
  could land at the wrong file offset while snapshot readers read the same file (`dba78ea`) and
  a false `HistoryFull` commit rejection (`6437393`). No open software defect is known.
- **Write path:** commit staging no longer re-reads or copies pages it already holds. Scattered
  512-key staging fell from 9.0 to about 4.5–5.2 ms; indexed inserts from 27.8 to 25.0 µs/row.
  SQLite needs 6.5 µs. The insert targets (≤15 µs indexed, ≤5 µs plain) were **missed**.
- **Reads:** prepared point reads −12.4% (`62e6aa8`); non-covering unique lookups 12.7 → 10.3 µs
  (target ≤8 µs **missed**; cached 3.4 µs beats SQLite's 5.3 µs).
- **Concurrency:** commits no longer wait for snapshot readers doing disk I/O: publication's
  lock wait p99 fell from up to 25 ms to under 1 µs, and read throughput rose 4–20%.
- **Qualification:** Windows 646/647/647 tests and Linux 643 per configuration pass with 0
  failures; SQL differential, recovery stress and 207.9M SQL fuzz executions found nothing.
- **Decision:** ready to start Phase 14 (section 9). Not ready for a public developer preview
  until the items in [DEVELOPER_PREVIEW_CHECKLIST.md](DEVELOPER_PREVIEW_CHECKLIST.md) are closed.

## 2. Commits

| Commit | Stage | Change |
|---|---|---|
| `e8d9da0` | 13.5 step 1 | Decoded-node buffer and bounded staging cache for commit staging |
| `dba78ea` | review P0 | Positioned reads/writes for buffered tree pages (Windows shared-cursor bug) |
| `a7375b5` | review P0 | Type-enforced commit retry classification (only pre-WAL failures retry) |
| `6437393` | review P0 | Reclaim eligible history in bounded rounds before rejecting a commit |
| `f82bc08` | review P1 | Incremental transaction key accounting |
| `2be8a7a` | review P1 | Poisoned commit-queue admission lock no longer panics later callers |
| `e204549` | review P1 | Result-chunk list reserves only the remaining room |
| `6b2e457` | review P1 | Tightest literal range bound on a key column |
| `95768ac` | B–D | Skip redundant reads, copies and re-checks when staging page writes; in-place group WAL encoding |
| `acbbe53` | G–H | Snapshot page loads read storage without the history lock (optimistic, retried, locked fallback) |
| `878142c` | 1C | Share decoded nodes during staging; copy only on a node's first change |
| `a4ac360`, `08d96fa` | 1D, 7 | Insert re-measure; Linux qualification at 878142c |
| `4e053ac` | 2 | Non-covering lookup profile; slotted-area validation with one allocation |
| `be4a29f` | 2 | Pack leaves for key runs inside the shared tree (7/8 full instead of half) |
| `0bf1b44` | 4 | Tightest parameter range bound chosen at execution |
| `b6fda85` | 6 | Research: mutable pages, WAL volume, transaction capacity |
| `ae357b2` | 3 | Snapshot-load benchmark and snapio load-batching fix |
| `62e6aa8` | 4B | Shared result columns (`Arc<[ResultColumn]>`), borrowed point rows in visits |
| `ca4297c`, `09336c5` | 4B | Shared-columns concurrency test, API migration notes, gate log. **`ca4297c` carries a wrong commit message** (reused by mistake from `ae357b2`); `09336c5` records the correction |
| `e0c2437` | 5A/5B/6 | Startup phase timers, `pinprofile startup`, snapio 5B columns, SQLite amalgamation build switch, storage roadmap |
| `8a55974`, `ca8ca1e`, `e071b49` | 5A/5B/6/7 | Evidence: startup/memory, SQLite 3.55.0, snapshot concurrency, Linux qualification |

## 3. Correctness fixes

| Fix | Failure before | Evidence |
|---|---|---|
| Positioned buffered page I/O (`dba78ea`) | On Windows a cloned file handle shares one cursor, so a snapshot reader's seek could redirect a concurrent page write | New test failed every run before, passed 10/10 after |
| Retry classification (`a7375b5`) | Correct already; now the type system prevents retrying a commit whose WAL append may have happened | Post-WAL failure test: every member `OutcomeUnknown`/`Closed`, recovery applies the group once |
| History reclamation (`6437393`) | A commit that fit only after reclaiming more than 64 history entries got `HistoryFull` | Regression test fails without the fix; extra 512 entries reclaimed in 127–200 µs |
| Key accounting (`f82bc08`) | O(n) rescan per write | 10,000-key transaction: 216 µs → ~1 µs per write; randomized savepoint walk checks the counter |
| Lock poisoning (`2be8a7a`) | A panic while holding the admission lock made later commits and shutdown panic | New test: later commits get `Closed`, shutdown completes |
| Chunk list (`e204549`) | List capacity grew to 7 against a cap of 4 (bytes and limits unaffected) | Test checks at most four retained chunks |
| Range bounds (`6b2e457`, `0bf1b44`) | `id > 10 AND id > 100` scanned from 10; with parameters the first bound was used and others filtered | 312-query index differential; 1,500 parameter sets; SQLite differential |

Lifecycle checks: the earlier relational teardown panic and SQL watchdog timeout have not
recurred in any fuzz or test run since their fixes (`93914f0`, `1f4d3eb`).

## 4. Performance: before and after

Paired A/B runs on Windows NVMe, medians of alternating rounds. Runs on different days drift
5–10% (for example scattered 512-key staging measured 4.48 ms and 5.34 ms for the same build on
two days), so compare within a row.

| Workload | Before | After | Change | Evidence |
|---|---:|---:|---:|---|
| Staging, 512 scattered keys | 9.00 ms (6b2e457) | 4.48 ms (95768ac) | −50% | `staging-write-path` |
| Staging, 2,000 sequential keys | 3.64 ms (acbbe53) | 2.79 ms (878142c) | −23.5% | `staging-shared-nodes` |
| Full-node copies per 512-key scattered commit | 1,530 | 412 | −73% | `staging-shared-nodes` |
| Redundant page re-reads per 512-key scattered commit | 412 | 0 | — | `staging-write-path` |
| Indexed insert (3 indexes), per row | 27.8 µs (6b2e457) | 25.0 µs (e0c2437) | −10% | `insert-remeasure-878142c`, `sqlite-3550-comparison` |
| Plain insert, per row | 9.20 µs | 8.85 µs | −4% | same |
| Unique-index lookup, non-covering, 16 MiB pool | 12.7 µs (878142c) | 10.3 µs (4e053ac/be4a29f) | −19% | `noncovering-lookup` |
| Prepared PK point read (`sqlbench`) | 1,573 ns (ae357b2) | 1,378 ns (62e6aa8) | −12.4% (8/8 rounds) | `wide-projection` |
| Streamed point read, allocations | 20.3 | 1.0 | −95% | `wide-projection` |
| Publication lock wait p99, 64 readers | 25,378 µs (95768ac) | 0.7 µs (head) | — | `snapshot-concurrency` |
| Durable update, indexed | 1,864 µs | 1,890 µs | flat | `sqlite-3550-comparison` |

Unchanged by design: covering scans, PK range reads and durable commit latency (dominated by
two device flushes). The prepared 32-row PK range measured 9.3 µs in the final comparison
against 8.0–8.6 µs at the Phase 12 close (`d38ea2a`); runs since Phase 13 sit at 8.9–9.3 µs.
That ~10% drift spans Phase 13's index-aware planning and the fuller drive and was not
attributed further.

## 5. SQLite 3.55.0 comparison

Same fixtures, seeds and checks; 100,000 rows; 16 MiB cache on both sides; SQLite WAL with
`synchronous=FULL`; 3 rotated rounds ([raw](../benchmarks/raw/sqlite-3550-comparison/)). PinDB
default build unless stated.

| Workload | PinDB | SQLite 3.55.0 |
|---|---:|---:|
| Prepared PK point read | **1.47 µs** | 4.17 µs |
| Unprepared PK point read | **5.86 µs** | 7.10 µs |
| Typed API point read (no SQL) | 1.38 µs | — |
| Prepared 32-row PK range | 9.33 µs | **8.60 µs** |
| Streamed 32-row PK range (`visit_prepared_ref`) | **5.97 µs** | 8.60 µs |
| Unique-index lookup, non-covering | 10.3 µs | **5.29 µs** |
| Covering 32-row index range | 10.8 µs | **8.29 µs** |
| Covering 1,024-row index range | 218 µs | **167 µs** |
| Plain batch insert, per row | 8.85 µs | **2.41 µs** |
| Indexed batch insert, per row | 25.0 µs | **6.51 µs** |
| Durable update, default two-flush | 1.59 ms | **0.76 ms** |
| Durable update, experimental direct journal | 0.93 ms | 0.76 ms |

PinDB leads on prepared point reads, unprepared point reads and streamed ranges; it takes about
1.3× SQLite's time on covering ranges, on non-covering lookups by about 2×, on inserts by 3.7–3.8×, and on durable updates by 2.1×
(1.2× with the experimental direct journal). Not compared with SQLite: concurrency, startup,
footprint, WAL growth and peak memory (the SQLite harnesses are single-threaded).

## 6. Startup, memory and storage

[Raw data](../benchmarks/raw/startup-memory/).

- **Clean open is linear in the tree file:** 3.9 ms at 10k rows (3 MB), 36 ms at 100k
  (32 MB), 373 ms at 1M (320 MB), 3.4 s at 10M (3.2 GB) on Windows; 25 ms and 225 ms at
  100k/1M on the Linux VM. About 78% is the full page scan that rebuilds the free list and the
  full tree validation. Validation was not weakened.
- **Recovery opens grow with the WAL:** about 0.5–1 ms per 50-update batch replayed. A 50-update
  batch logs about 0.6 MB of full page images.
- **`shutdown()` does not checkpoint and nothing checkpoints automatically.** Without
  application `checkpoint()` calls the WAL grows across sessions and every open replays it; 30
  open/close cycles at 1M rows averaged 2.68 s each on Windows after 1,000 uncheckpointed
  commits.
- **Memory is bounded by the buffer-pool budget:** live heap during reads stays at or below the
  budget plus 1–4 MB,
  +≤0.4 MB from 1 to 64 workers, 24–36 bytes after shutdown. No heap or descriptor growth over 30
  open/close cycles. Linux RSS runs 3–14× the live heap (glibc retention, thread stacks; split
  not measured).
- **Footprint:** 1M rows of `(BIGINT, BIGINT, TEXT)` with one secondary index occupy a 320 MB
  file set after checkpoint (17,053 page slots).

## 7. Concurrency

[Raw data](../benchmarks/raw/snapshot-concurrency/); 8 alternating rounds, 1–64 workers, read,
mixed, write-heavy and write-only mixes, checkpoint after each cell.

- Publication's wait for the history lock: p99 0.3–0.9 µs in every cell (95768ac: 212–25,378 µs).
- Read throughput +3.6% to +20.4% in every cell; read p99.9 lower in most cells.
- Costs: read p99 higher in the read mix at 4, 32 and 64 workers; WAL flush p99 up to 6× higher
  (mixed mix at 1–16 workers, write-heavy at 1–4), raising commit p99 there. Optimistic retries 190–3,522 per 2 s
  cell; the locked fallback never ran.
- **Write-only collapse:** reproduced in both builds (old build 2 of 8 rounds, head 3 of 8). In
  every collapsed cell WAL flush p50 rose from ~1 ms to 15–75 ms for tens of seconds. Not caused
  by WAL growth (checkpoints between cells) or by unlocked loads; attributed to device flush
  latency on the nearly full QLC drive, device root cause **unresolved**.
- Windows only: point reads that miss the pool do not scale with workers (flat 1→64 at 4–64 MiB
  budgets); on the Linux VM they scale 3.2× (4 MiB). Cause not isolated.

## 8. Failed and rejected experiments

| Experiment | Result |
|---|---|
| Reusable per-row buffer and split scan closure for rows over 16 columns | Wide rows fell to ~5 allocations per query, but narrow 1–8 column ranges slowed 4–7% in every variant; rejected |
| Single-flush commit as default (Phase 12H) | A one-barrier commit cannot detect loss of the newest acknowledged batch; stays opt-in |
| WAL zero-byte elision | Scattered pages are ~90% full; saves <10% of WAL bytes; not built |
| Removing the remaining staging copies | The 412 remaining copies per scattered commit are the copy-on-first-write that keeps committed pages and snapshots immutable; kept |
| `perf` on the boxd VM | Kernel lacks perf events; in-process timers used instead |
| First snapio A/B (Stage 3) | Benchmark loader exceeded the 1,024-page WAL batch limit from ~20k rows; harness fixed, not an engine bug |

## 9. Phase 14 readiness decision

**Decision: ready to begin Phase 14** ([proposal](PHASE14_PROPOSAL.md)), with the conditions below.
Correctness and stability criteria are met: no known open defect, full test, differential,
recovery and fuzz qualification on Windows and Linux, and bounded memory. The missed performance
targets are understood, documented, and do not affect correctness.

| Item | Classification |
|---|---|
| Physical power-loss qualification of the two-flush default and the direct journal | Hardware-dependent qualification; **release blocker** for any durability claim beyond process-kill and simulated faults |
| No checkpoint on shutdown or automatic checkpoint; WAL and recovery time grow without application checkpoints | **Release blocker** for a developer preview (behaviour change, not format) |
| Public API stability policy (the `columns` type changed this phase) | **Release blocker** for a developer preview |
| Native macOS runtime suite | Hardware-dependent qualification |
| Write-only throughput collapse (device flush latency) | Hardware-dependent; re-measure on a drive with ≥15–20% free |
| Indexed insert 25 µs vs target 15 µs and SQLite 6.5 µs; plain insert 8.9 µs vs 5 µs | Non-blocking performance limitation |
| Non-covering lookup 10.3 µs vs target 8 µs (pool misses) | Non-blocking performance limitation |
| Durable commit 1.59 ms vs SQLite 0.76 ms (two flushes) | Non-blocking; single flush stays opt-in pending power-loss qualification |
| Startup linear in file size (3.4 s at 10M rows) | Non-blocking; deferred research (persistent allocation metadata) |
| Windows miss-path throughput does not scale with readers | Non-blocking; profile in Phase 15 |
| Higher read p99 and WAL flush p99 under many concurrent readers | Non-blocking performance limitation |
| Transaction limits (4,096 keys, 1 MiB, 1,024 WAL pages per commit) | Non-blocking limitation; deferred research |
| Mutable pages, compact records, WAL compression, async I/O | Deferred architectural research ([STORAGE_ROADMAP.md](research/STORAGE_ROADMAP.md)) |
| Phase 14 blockers | **None** |

Phase 14 conditions: keep the two-flush default and the opt-in direct journal; no format or
protocol change; Phase 14 operators must run under explicit memory budgets; `sqlbench` and
`idxbench` must not regress more than 5%.

## 10. Cross-platform qualification

| Platform | Revision | Result |
|---|---|---|
| Windows 11 | `e071b49` (final) | fmt, Clippy `-D warnings`; tests 646 default / 647 all-features / 647 direct-journal, 0 failed; 6 doctests ([gate log](../benchmarks/raw/windows-qual-e071b49/gate.log)) |
| Windows 11 | `e071b49` | SQL differential, 3,000 statements, seeds 1–5, base and indexed profiles: see [status](../benchmarks/raw/windows-qual-e071b49/sqldiff-status.txt) |
| Linux VM | `e0c2437` | fmt, Clippy; 643 / 643 / 643 tests, 0 failed; 6 doctests; recovery stress 10×; SQL differential 10/10 with 0 mismatches (SQLite 3.45.1); `sql_exec` fuzz 207.9M executions and all 15 targets, 0 findings ([raw](../benchmarks/raw/linux-qual-e0c2437/)) |
| macOS | — | Not run natively. CI defines a macOS job; no runtime qualification is claimed |

Commits after `e0c2437` change only the profiling harness and documentation, so the Linux
engine result applies to the final revision's engine.

## 11. Evidence

`benchmarks/raw/`: `staging-write-path`, `staging-shared-nodes`, `insert-remeasure-878142c`,
`noncovering-lookup`, `param-bounds`, `snapshot-io`, `wide-projection`, `startup-memory`,
`sqlite-3550-comparison`, `snapshot-concurrency`, `linux-qual-878142c`, `linux-qual-e0c2437`.
Research: [MUTABLE_SLOTTED_PAGES.md](research/MUTABLE_SLOTTED_PAGES.md),
[STORAGE_ROADMAP.md](research/STORAGE_ROADMAP.md). API migration:
[QUERY_MEMORY.md](QUERY_MEMORY.md#result-columns-phase-135-62e6aa8).
