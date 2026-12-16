# PinDB benchmark results

## Phase 7–8 storage infrastructure results

The reproduced baseline was repository revision `0fae3a6` with engine revision `ac5abb2`. Local read code was checkpointed at `e6f9915`, the experimental compact WAL codec at `b0ce6ba` and queue and benchmark instrumentation at `d430116`. The older results below retain their original workloads, raw data and revisions.

| Metric | Baseline | Phase 7–8 |
| --- | ---: | ---: |
| 16,384-row borrowed mixed lookups/s | 2,771,503 | 2,795,639 |
| Four readers, paired 16,384-row lookups/s | 7,360,654 | 7,002,312 |
| 100,000-row lookups/s, default pool | 140,673 | 179,485 |
| One-million-row lookups/s, default pool | 59,696 | 82,128 |
| One-million-row lookups/s, 128 MiB configured | 59,696 with old default | 1,072,242 |
| Ten-million-row lookups/s, USB | 39,899 historical | 105,974 with 128 MiB |
| Hot-page WAL bytes per 64-byte replacement | 8,272 | 180.72 including the anchor |
| Eight writers, direct journal | 3,719/s and 3.09 ms p99 historical | 4,074/s and 2.43 ms p99 with cap 16 and observer |

At one million rows the 128 MiB run was 17.96× the reproduced fixed-cache baseline. The fixed-budget default improved 37.6%. The ten-million-row run reached 2.66× the historical result and an 80.74% engine hit rate. The paired four-reader repeat was 4.9% slower. Those runs use storage APIs, warm operating-system caches and short measured access batches. The phases differ in memory capacity as shown. [Large fixture and budget breakdown](LARGE_DATABASE_PERFORMANCE.md)

The standalone SQLite 3.55.0 prepared-SQL run with a 128 MiB cache setting reached 201,066 mixed lookups/s and 96,147 scans/s at one million rows. The optimized PinCore process with its own 128 MiB budget peaked at 85,098,496 bytes including setup. Direct-journal and compact-WAL results use explicit opt-ins. Random seed frames were unchanged. [Write amplification](WRITE_AMPLIFICATION_ANALYSIS.md) · [Queue profiling](TRANSACTION_LATENCY_ANALYSIS.md)

The Phase 7–8 host used Windows x64 on a Core i9-9900K, with an NTFS NVMe system volume for fixtures through one million rows and an NTFS USB volume at ten million. [Compiler and target](../benchmarks/raw/phase-7-8/compiler.txt)

The Phase 7–8 runs covered 16,384, 100,000, one million and ten million rows, eight pool budgets, one through 64 readers, cold-load counters, clustered and sequential accesses, random and ordered insertion, durable hot-page replacements, capped group commit and a sustained mixed run. Physical power loss, controlled OS-cold runs, 100 million rows, and Linux/macOS runtime behavior remain unverified. The published baseline workflow passed before these changes. [Raw phase data](../benchmarks/raw/phase-7-8/) · [Reproduction](benchmarking.md#phase-78-matrix)

### Phase 7–8 verification

On Windows x86-64, cargo fmt and all-features Clippy with warnings denied passed. The default suite passed 150 tests, Windows direct-journal passed 151, all features passed 151 and both compile-fail doctests passed. Compact WAL coverage includes torn tree and WAL images, interrupted checkpoint tails and WAL rotation. These are modeled recovery tests. Linux x86-64 and macOS ARM64 passed workspace all-target compile checks via Clippy with warnings denied. They were cross-compiled from Windows. [Test logs](../benchmarks/raw/phase-7-8/)

## Current storage optimization run

**Engine baseline** `16f84d0` includes the 16-byte CRC32C change that was already in the checkout. **Optimized engine** `ac5abb2` adds the committed read cache, lending cursor, denser right-edge splits, identical-write elision, and page-copy reduction. `00efc33` supplies the PinBench workload and CI changes. The historical report below retains its own evidence cutoff and engine revisions. [Optimization log](OPTIMIZATION_LOG.md)

The host was Windows 10.0.26200 x86-64 on a Core i9-9900K and 23.94 GiB visible RAM, using Balanced power mode. Unless stated otherwise, data used NTFS on the Intel SSDPEKNW010T8 NVMe system drive. The 10-million-row runs used an ST12000DM0007-2GR116 USB volume with NTFS. PinCore used Rust 1.98.1 in release mode. The standalone SQLite x64 reference is 3.55.0. The native reference remains Windows SQLite 3.43.2. SQLite queries use prepared statements, an 8 KiB page size, WAL mode and FULL synchronous durability. [Hardware and raw runs](../benchmarks/raw/storage-optimization) · [Reproduction](benchmarking.md) · [SQLite release](https://sqlite.org/download.html)

### Warm 16,384-row reads

The baseline and optimized owned paths ran in baseline–optimized–optimized–baseline order. The borrowed PinCore and SQLite variants use the same fixed query seed, mixed hit ratio and 32-row scan width. Each row below contains 14 trials. The two SQLite ownership variants consume borrowed column bytes or allocate and copy them. PinCore measures its ordered storage API. SQLite measures prepared SQL.

| Warm workload | Ops/s | p50 µs | p99 µs |
| --- | ---: | ---: | ---: |
| Baseline PinCore owned lookup | 39,216 | 24.50 | 40.40 |
| Optimized PinCore owned lookup | 2,564,084 | 0.30 | 0.50 |
| Optimized PinCore borrowed lookup | 2,781,661 | 0.30 | 0.55 |
| SQLite 3.55.0 borrowed lookup | 225,212 | 4.05 | 8.25 |
| SQLite 3.55.0 owned lookup | 233,756 | 4.10 | 7.35 |
| Windows SQLite 3.43.2 borrowed lookup | 197,439 | 4.20 | 9.45 |
| Windows SQLite 3.43.2 owned lookup | 137,332 | 7.35 | 13.10 |
| Baseline PinCore owned 32-row scan | 27,921 | 38.85 | 53.00 |
| Optimized PinCore owned 32-row scan | 274,899 | 3.50 | 4.30 |
| Optimized PinCore borrowed 32-row scan | 913,403 | 1.00 | 1.65 |
| SQLite 3.55.0 borrowed 32-row scan | 103,533 | 9.25 | 16.00 |
| SQLite 3.55.0 owned 32-row scan | 78,913 | 11.50 | 25.10 |
| Windows SQLite 3.43.2 borrowed 32-row scan | 97,141 | 9.75 | 22.45 |
| Windows SQLite 3.43.2 owned 32-row scan | 41,781 | 26.00 | 52.00 |

Owned lookups improved **65.4× (+6,438%)**, and owned scans improved **9.85× (+885%)**. The larger fixtures exceed the bounded cache and showed smaller gains. At one million rows, PinCore measured 63,058 mixed point lookups/s at 13.2 µs p50. At 10 million rows on the USB volume, it measured 39,899/s at 26.4 µs p50. [Read profiling, percentiles and larger fixtures](READ_PERFORMANCE_ANALYSIS.md)

### Scale comparison

These are warm borrowed reads. Each PinCore row summarizes three trials. The SQLite rows use seven. PinCore at 100,000 and one million rows used the same NVMe volume as SQLite. Both 10-million-row fixtures used the USB volume. Each engine used the same 32-row scan and mixed lookup distribution.

| Rows | PinCore / SQLite lookups/s | PinCore / SQLite point p50 µs | PinCore / SQLite scans/s | PinCore / SQLite scan p50 µs |
| --- | ---: | ---: | ---: | ---: |
| 100,000 | 130,158 / 108,848 | 11.6 / 9.4 | 93,091 / 63,839 | 12.7 / 14.8 |
| 1,000,000 | 63,058 / 79,932 | 13.2 / 10.5 | 48,824 / 50,457 | 16.6 / 19.2 |
| 10,000,000 | 39,899 / 59,218 | 26.4 / 14.6 | 32,440 / 39,741 | 28.8 / 23.4 |

Standalone SQLite led point lookup throughput at one million and 10 million rows. The 10-million-row PinCore node cache hit rate was 57.5%.

### Durability and writer concurrency

The table uses the serially collected repeat. Early overlapping trials are archived separately and include large system sync stalls. PinCore queue cells use 14 trials per build and SQLite cells use seven trials per policy. Every trial committed 104 single-key updates. Producers waited for acknowledgment before submitting the next request, and the fixture was checked after reopen. SQLite's managed path used FIFO admission to one connection with one committed transaction per request.

| Writers | Baseline default tx/s | Optimized default tx/s | Baseline direct tx/s | Optimized direct tx/s | SQLite independent tx/s | SQLite managed tx/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 692 | 702 | 1,212 | 1,241 | 1,043 | 1,120 |
| 2 | 725 | 716 | 1,264 | 1,277 | 969 | 1,065 |
| 8 | 2,412 | 2,408 | 3,702 | 3,719 | 686 | 1,037 |

Eight-writer default and direct throughput changed by **−0.2%** and **+0.5%**. Optimized corresponding throughput was **2.32×** and **3.59×** the SQLite managed queue. Eight-writer p99 increased from 4.25 to 4.62 ms in the default build and from 2.52 to 3.09 ms in the direct build. The direct p50 improved from 2.02 to 1.92 ms. The tail regression remains unexplained. The optimized direct build reached 0.77 ms p50 at one writer, compared with 0.87 ms for the SQLite managed path. [Quiet writer rounds](../benchmarks/raw/storage-optimization)

The independent WAL update trials measured 436 → 707 single-key commits/s and 273 → 469 ten-key commits/s. Median single-key commit latency fell from 1.47 to 1.35 ms. Baseline sync outliers contributed to the throughput difference. The sustained mixed run completed 40,000 cycles over 73.8 seconds of process time with 800 WAL rotations. It measured 613 cycles/s as the median trial throughput, 1.40 ms p50, 7.13 ms p99 and 8.53 ms p99.9. A cycle committed an update, looked it up and consumed a 32-row scan. [Raw mixed and sync runs](../benchmarks/raw/storage-optimization)

### Storage, memory and correctness

Ordered fixture occupancy grew from **50.2% to 88.8%**. Its checkpointed file set fell **42.7%**, from 2,474,036 to **1,417,268 bytes**, or **97.7%** of SQLite's measured 1,449,984 bytes. Ordered seed WAL bytes fell 30.4%, ordered delete WAL bytes fell 33.2%, and identical-value upserts produced zero WAL bytes. The random fixture consumed the same 1,802,240 tree bytes on both revisions and retained its existing write amplification. [Full byte attribution](STORAGE_EFFICIENCY_ANALYSIS.md)

PinCore's process peak working set in the fixture read run rose from 5,505,024 to 6,590,464 bytes. Standalone SQLite measured 7,135,232 bytes in its reference process. The PinCore node cache has a fixed slot budget. [Process probes](../benchmarks/raw/storage-optimization)

Windows passed **141 default tests**, **142 direct-journal tests**, and **two compile-fail lifetime doctests**. Formatting, Clippy with warnings denied, reference-map comparisons, and the torn-write matrix passed. The two-way file probe recovered the earlier engine's WAL using the newer build, then recovered the newer build's commits using the earlier build. No format migration was needed. Physical power-loss qualification remains open. [Verification artifacts](../benchmarks/raw/storage-optimization) · [Format contract](STORAGE_FORMAT.md)

The Windows checks ran locally. GitHub's cross-platform matrix awaits authorization to publish the feature branch to the configured remote. The local WSL2 fallback failed to start because the required virtualization platform was unavailable. [Local fallback result](../benchmarks/raw/storage-optimization/local-cross-platform-fallback.txt)

### Scope and next phase

The fixture tests covered 16,384, 100,000, one million, and 10 million rows. They also included random and sequential point variants, hit-only and miss-only workloads, short and long scans, random and ordered inserts, updates, deletes, concurrent readers and writers, and sustained checkpointing. The cold-cache experiment controlled the engine cache. A 100-million-row run, a controlled OS-cold run, per-process hardware branch and cache counters, and device-level write attribution remain outstanding.

Prioritize bounded cache behavior and miss-path I/O on larger fixtures. On the write side, measure random-batch locality and checkpoint I/O before trying a smaller redo encoding or trailing-extent reclamation. Keep the 8 KiB revision-1 format and durable commit protocol as the compatibility baseline. [Read analysis](READ_PERFORMANCE_ANALYSIS.md) · [Storage analysis](STORAGE_EFFICIENCY_ANALYSIS.md)

## Historical benchmark report

**Evidence cutoff:** December 13, 2026. **Engine revision:** [`3e89809`](https://github.com/justciphertv/PinDB/commit/3e898095ebd2f8a2214dd50782f1307807ffeee1). Historical tables name the revision used for each result. The measured SQLite implementation is the Windows native SQLite 3.43.2 library.

## Summary

PinDB's default build sustained **2,301** durable single-key transactions/s with eight submitting threads. SQLite sustained **692** under the same closed-loop workload. SQLite led the matched single-writer file-backed reads and durable updates. PinDB's opt-in direct journal improved single-writer commits on this NTFS machine.

The latest Windows suites passed **136 default** and **137 direct-journal** tests, with **0 failures** in each. Tests verify the prototype's transaction and recovery behavior under modeled failures. Production ACID compliance, physical power-loss behavior, and PinDB SQL query performance remain unverified.

## Hardware and benchmark configuration

- Intel Core i9-9900K at a reported 3.60 GHz, 16 logical processors, 23.94 GiB physical memory reported by Windows. Windows build 10.0.26200, x86-64. The benchmarks used the same local NTFS volume as the system temporary directory. Storage device model, controller, cache policy, and power settings were unrecorded. [Hardware capture](../benchmarks/raw/report-validation/hardware.csv)
- PinDB ran in Rust release mode using Rust 1.98.1, target `x86_64-pc-windows-msvc`. SQLite used the Windows `winsqlite3.dll` 3.43.2 native library and a native C harness built with MSVC `/O2`. The library source ID was `4310099cce5a487035fa535dd3002c59ac7f1d1bec68d7cf317fd3e769484790`. SQLite used prepared statements and an 8 KiB page size, with `journal_mode=WAL` and `synchronous=FULL` checked at runtime. The concurrent harness used one connection per producer and a 5-second busy timeout. Automatic checkpoints and SQLite checkpoint-on-close were disabled in the write harnesses.
- Both engines used 16,384 ordered 4-byte binary keys and 64-byte values. SQLite used a BLOB primary key on a `WITHOUT ROWID` table. PinCore directly stored the key and value bytes. Read trials used the same deterministic seed (91,731), 20,000 lookups split equally between hits and misses, and 2,000 scans of 32 entries. Both warmed the workload before timing it.
- In the current concurrent run, each trial completed 104 single-key durable transactions. Each producer waited for acknowledgment before submitting another. The engine order ran default PinDB, direct PinDB, SQLite, SQLite, direct PinDB, default PinDB. Within each run the producer count rotated between 1, 2, and 8. Commit timing included queue or lock waits. Setup, reopen checks, and checkpoints were outside the timed windows.
- Tables report the median across trials. Each trial's throughput is completed units divided by elapsed time. Each reported latency percentile is the median of the individual trial percentiles. A range operation is one complete 32-row scan. Relative percentages use SQLite as the denominator where the table says “PinDB vs. SQLite.”

## Read throughput and latency

Fresh matched reads at `3e89809`, with 14 trials per engine and workload. Both ran against the warmed file-backed fixture on NTFS. PinCore returns owned entries through its key-value API. The SQLite harness reads results through prepared SQL and checks result lengths and consumes the first and last bytes of SQLite's borrowed result buffers. The measured API paths therefore include different result handling costs.

| Workload | PinDB operations/s | SQLite operations/s | PinDB vs. SQLite throughput | p50 µs, PinDB / SQLite | p99 µs, PinDB / SQLite |
| --- | --- | --- | --- | --- | --- |
| Mixed point lookup | 36,122 | 243,840 | 0.15× (-85.2%) | 26.40 / 3.90 | 43.55 / 6.75 |
| 32-row range scan | 25,706 | 108,526 | 0.24× (-76.3%) | 42.05 / 8.80 | 58.90 / 13.95 |

For scans, multiply scans/s by 32 to obtain rows/s. The measured rates correspond to **822,591** rows/s for PinDB and **3,472,833** rows/s for SQLite. The SQLite values are query latencies for prepared statements. Equivalent PinDB SQL query latencies, cold-cache results, and mixed concurrent reads and writes are untested.

PinDB p50 was 6.77× (+576.9%) SQLite for a point lookup and 4.78× (+377.8%) for a range scan. These are latency ratios, so higher values indicate more time per operation.

Historical PinBench memory-only results at `6a958d4` measured **14,306** lookups/s at **68.80 µs p50** and **10,833** scans/s at **105.40 µs p50**. The initial file-backed baseline at `fc78bc7` measured **11,770** lookups/s and **9,018** scans/s. These historical runs belong to their own revisions and conditions.

## Durable writes and concurrent transactions

### Current build

The tables below use 14 trials per engine, journal mode, and writer count. Every run completed its reopen verification. Transaction throughput and request latency describe different outcomes. A system can finish more work while some individual requests wait longer.

| Journal mode | Submitting threads | PinDB tx/s | SQLite tx/s | PinDB vs. SQLite throughput | p50 ms, PinDB / SQLite | p99 ms, PinDB / SQLite |
| --- | --- | --- | --- | --- | --- | --- |
| Default | 1 | 681 | 1,257 | 0.54× (-45.8%) | 1.391 / 0.731 | 2.161 / 1.428 |
| Default | 2 | 743 | 1,193 | 0.62× (-37.7%) | 2.654 / 0.730 | 3.995 / 2.096 |
| Default | 8 | 2,301 | 692 | 3.32× (+232.4%) | 3.215 / 0.780 | 4.639 / 109.850 |
| Direct | 1 | 1,222 | 1,257 | 0.97× (-2.7%) | 0.774 / 0.731 | 1.241 / 1.428 |
| Direct | 2 | 1,305 | 1,193 | 1.09× (+9.4%) | 1.479 / 0.730 | 2.196 / 2.096 |
| Direct | 8 | 3,731 | 692 | 5.39× (+439.1%) | 1.991 / 0.780 | 2.624 / 109.850 |

At one writer, direct journal mode delivered **1.80× (+79.5%)** the throughput of the default build and a typical latency **44.4% lower**. Its typical single-writer commit took **1.06× (+5.9%)** as long as SQLite's, while its p99 was **13.1% lower** in this run. At eight writers, default PinDB delivered **3.32× (+232.4%)** SQLite throughput. SQLite's busy handler and per-connection writer lock behavior are part of this measured configuration. This workload does not generalize to SQLite behind an application-managed serialized connection, mixed traffic, or other platforms.

### Historical matched comparisons

The first matched write comparison used PinDB `a46d33e`, the default journal, and 100 overwrites per trial. A ten-key write here is one atomic transaction in each engine. With ten commits per trial, the per-trial p99 is the maximum by nearest-rank calculation.

| Keys per commit | PinDB updates/s | SQLite updates/s | PinDB vs. SQLite throughput | p50 ms, PinDB / SQLite | p99 ms, PinDB / SQLite |
| --- | --- | --- | --- | --- | --- |
| 1 | 596 | 1,143 | 0.52× (-47.9%) | 1.609 / 0.735 | 2.771 / 1.731 |
| 10 | 2,564 | 7,714 | 0.33× (-66.8%) | 3.810 / 1.160 | 4.530 / 2.221 |

The first matched automatic-queue comparison used PinDB `7d081aa` and the default journal.

| Submitting threads | PinDB updates/s | SQLite updates/s | PinDB vs. SQLite throughput | p50 ms, PinDB / SQLite | p99 ms, PinDB / SQLite |
| --- | --- | --- | --- | --- | --- |
| 1 | 575 | 1,261 | 0.46× (-54.4%) | 1.640 / 0.739 | 2.919 / 1.807 |
| 2 | 607 | 1,173 | 0.52× (-48.3%) | 3.219 / 0.737 | 6.011 / 2.929 |
| 8 | 1,581 | 688 | 2.30× (+129.9%) | 4.708 / 0.795 | 6.769 / 110.537 |

## Memory and storage consumption

A separate resource probe at `3e89809` used the same 16,384-row fixture and 104 individual overwrites on NTFS with the default PinDB journal. Results are medians over three runs. Working set is the highest Windows process peak working-set counter observed by an external poller. It includes the harness, runtime, and resident library pages. OS file-cache usage, engine-only allocations, private commitment, and allocator fragmentation were not measured. File values are exact logical lengths at each checkpoint, including sidecars. Allocated disk blocks and total bytes written to the device were unmeasured.

| Metric | PinDB default | SQLite | PinDB vs. SQLite |
| --- | --- | --- | --- |
| Peak process working set | 5.16 MiB | 6.14 MiB | 0.84× (-16.0%) |
| After fixture checkpoint | 2,474,036 bytes | 1,449,984 bytes | 1.71× (+70.6%) |
| After 104 updates, WAL retained | 3,334,324 bytes | 2,304,480 bytes | 1.45× (+44.7%) |
| After checkpoint and WAL retirement | 2,474,036 bytes | 1,449,984 bytes | 1.71× (+70.6%) |

At the final checkpoint PinDB stored 2,449,408 tree bytes plus its journal and WAL headers. SQLite stored 1,417,216 database bytes plus its shared-memory file. Different tree occupancy and layout may affect footprint. Those contributions were unmeasured.

## Durability, ACID scope, and crash recovery

| Property | Verified behavior | Untested or outside scope |
| --- | --- | --- |
| Atomicity | Single batches and scoped transactions commit or discard their staged mutations. Savepoints and whole-batch rollback passed. A group preserves separate WAL records. An unacknowledged group may recover a complete prefix. | SQL-level multi-table atomicity, catalog/index changes, and constraint transactions. |
| Consistency | Page and WAL checksums, binding and extent validation, corruption rejection, B+ tree invariants, slot generations, and reference-map model tests passed. | Production SQL constraints and semantic compatibility. Full compliance certification. |
| Isolation | One worker owns the tree. Queued mutations have FIFO admission and one publisher. Scoped transactions read their own writes. Owned snapshots retain prior values, and stale snapshot revisions reject guarded writes. | MVCC, SQL isolation levels, concurrent snapshot capture, and cross-process isolation. |
| Durability | WAL sync precedes journal persistence and publication. Recovery rejects loss of an acknowledged WAL suffix when its committed journal boundary survives. Redo rebuilt all committed changes from a checkpoint after discarding subsequent tree-file writes. | Physical power cuts, flush-ignoring storage, rollback or loss of both journal slots, durable publication of newly created filenames, and broad filesystem qualification. |

The [crash matrix](../crates/pincore/src/wal_tree/crash_matrix.rs) modifies file images captured from completed operations and then reopens via the regular recovery path. It covers partial WAL records, torn journal and tree writes, tree splits, page reclamation and reuse, loss of all post-checkpoint tree writes, and rotation in both directions. Tail repair rejects a missing acknowledged prefix and preserves the validated prefix of a torn unacknowledged group. Separate queue fault injection verified that possibly committed requests are not retried, and unattempted requests are rejected after worker shutdown.

The direct journal stays opt-in. It requests aligned, unbuffered write-through on Windows and relies on storage honoring that request. The full logical recovery suite passed with the feature enabled. Hardware write-through behavior under a power cut remains unverified. [Microsoft file I/O documentation](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew#caching-behavior)

## Passed, failed, and unrun tests

| Configuration | Passed | Failed | Ignored | Evidence |
| --- | ---: | ---: | ---: | --- |
| Windows default, workspace and all targets | 136 | 0 | 0 | [Named test log](../benchmarks/raw/verification/default.txt) |
| Windows with direct journal, workspace and all targets | 137 | 0 | 0 | [Named test log](../benchmarks/raw/verification/direct-journal.txt) |
| Formatting and all-feature Clippy with warnings denied | Passed | 0 | N/A | Local recheck at the engine revision |
| Linux, Windows and macOS CI at `3e89809` | Passed | 0 jobs | N/A | [GitHub Actions run](https://github.com/justciphertv/PinDB/actions/runs/49090781435) |

Earlier recorded suite totals include 9 bootstrap tests, 30 storage foundation tests, and 108 tests after the torn-write crash matrix. These counts were taken at their respective revisions and are not additive.

Historical regression work reproduced an incomplete WAL retirement on rotation retry, a copied page image where a fork should share it, and an unwanted tree sync in the commit hot path. The post-fix regressions pass. Intentionally rejected corrupt or incomplete recovery inputs are expected successes in the test suite. All archived benchmark trials completed their defined correctness checks. Timing outliers are represented in the raw results.

Physical power-loss runs, cross-process writer stress, long-duration mixed workloads, tests against a second filesystem, cold-cache latency, and SQL conformance were unrun.

## Measured optimization history

| Change and revision | Measured earlier result | Measured updated result | Difference |
| --- | --- | --- | --- |
| Defer tree sync to checkpoint, `a46d33e` | 5.80 ms single-key p99 | 3.17 ms single-key p99 | 1.83×, 45.3% lower |
| Atomic 10-key batches, `482af18` | 385 updates/s with one key | 1,693 updates/s with ten keys | 4.40× (+339.6%) |
| Ten separate records per sync pair, `791400a` | 566 transactions/s | 2,465 transactions/s | 4.36× (+335.6%) |
| Share staged images, `f9a1ee4` | 3.94 and 4.04 ms p50 | 3.81 and 3.89 ms p50 | Two rounds. Throughput varied materially |
| Direct journal, `650c77e` | 1.63 ms single-key p50 | 0.97 ms single-key p50 | 1.69×, 40.8% lower |
| CRC32C, `3e89809` | 60.28 µs one-page WAL encode | 7.20 µs one-page WAL encode | 8.37×, 88.0% lower |

The isolated journal probe measured 625.7 µs p50 for the buffered slot write and flush and 54.0 µs p50 for the aligned write-through slot. The CRC change also moved matched direct-journal PinBench point lookups from 77.2 to 26.2 µs p50 and ten-key commits from 3.22 to 1.49 ms p50. The [codec CSVs](../benchmarks/raw/crc32c) include page encode, page decode, and WAL decode.

## Current bottlenecks and opportunities

- **Durable syncs dominate slow writes.** The earlier matched SQLite write profile attributed a median **41.2%** of PinDB single-update trial time to the independent journal sync. A 4,000-commit trace contained a 302.3 ms commit with 299.3 ms inside the journal sync. Another post-change trace reached 18.3 ms with 17.0 ms inside the WAL sync. The traces locate the waits at the call boundaries. The underlying device or scheduler cause of the original spikes remains unconfirmed.
- **The default path still pays two persistence barriers.** Grouping amortizes them under concurrent load, and Windows direct journal mode reduces the cost of the journal barrier. Qualification across storage hardware, simulated and physical failure tests, and reproducible checkpoint latency measurements are needed before broadening that mode.
- **Read API work and page access remain opportunities.** The checksum optimization made a measurable difference. The current read comparison also includes different page caching and result ownership models. Measure page reads, copies, allocations, and cache hit rates before selecting a change.
- **Space efficiency and write amplification need attribution.** PinDB's fixture occupied more logical file bytes after checkpoint. Measuring leaf occupancy, pages dirtied per update, WAL bytes per logical write, and actual device I/O would separate format overhead from allocator and workload effects.
- **Concurrent latency needs queue metrics.** The one-worker queue improved throughput at eight producers. Queue depth, realized group size, time waiting for admission, and WAL/checkpoint interference are unmeasured in the current paired runs.

## Raw results and reproduction

The historical archive below contains **55 CSV files**. The historical data files retain their original columns, which can differ between experiments. The sync-tail probe files contain both summary lines and per-commit lines beginning with `trace,`. Each trace line records trial, commit index, total nanoseconds, WAL sync nanoseconds, journal sync nanoseconds, and tree sync nanoseconds.

| Dataset | Archive |
| --- | --- |
| Current paired reads, concurrent writes, footprint, RAM, and host data | [Report validation](../benchmarks/raw/report-validation) |
| Historical memory and initial file-backed reads and writes | [Memory reads](../benchmarks/raw/memory-reads), [Initial WAL](../benchmarks/raw/initial-wal) |
| Sync profiling, file control, and checkpoint policy | [Sync profiling](../benchmarks/raw/sync-profiling), [Stall probes](../benchmarks/raw/sync-stall-probes), [Deferred tree sync](../benchmarks/raw/deferred-tree-sync) |
| Historical SQLite comparisons | [Atomic batches](../benchmarks/raw/sqlite-batches), [Concurrent writes](../benchmarks/raw/sqlite-concurrency) |
| Group commit, staged image sharing, and automatic queue | [Group commit](../benchmarks/raw/group-commit), [Shared staging](../benchmarks/raw/shared-staging), [Automatic queue](../benchmarks/raw/automatic-queue) |
| Windows journal and CRC32C experiments | [Direct journal](../benchmarks/raw/direct-journal), [CRC32C](../benchmarks/raw/crc32c) |
| Named local test outcomes | [Verification logs](../benchmarks/raw/verification) |

Run [PinBench](../crates/pincore/examples/pinbench.rs) at the report's engine revision to reproduce the default workloads.

```sh
cargo run --release -p pincore --example pinbench --locked --offline > memory.csv
cargo run --release -p pincore --example pinbench --locked --offline -- --wal > wal.csv
cargo run --release -p pincore --example pinbench --locked --offline -- --queue > queue.csv
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue > queue-direct.csv
cargo test --workspace --all-targets --locked --offline
cargo test --workspace --all-targets --locked --offline --features windows-direct-journal
```

The SQLite harness used prepared `SELECT v FROM storage WHERE k = ?1`, `SELECT k,v FROM storage WHERE k >= ?1 AND k < ?2 ORDER BY k`, and `UPDATE storage SET v = ?2 WHERE k = ?1` statements on `storage(k BLOB PRIMARY KEY, v BLOB NOT NULL) WITHOUT ROWID`. Writes used `BEGIN IMMEDIATE` and `COMMIT` at the specified transaction size. New runs should record the library version, storage device, filesystem, and power settings with the CSVs.

## Follow-up scan admission and commit profiling

Baseline repository revision `12f7e05`. The follow-up engine and PinBench changes are in `75548c5`. The two policies below were measured in the same release binary on Windows x86-64 with data on the NTFS system drive. PinBench alternated policy order, resetting the pool and warming the first 1% of keys before each policy. A trial uses 24 waves of one cold scan followed by 512 hot point lookups. Sweeps start at evenly spaced offsets in the cold half and can overlap. Repeated scans start at the same offset. Each row reports the median of seven trials. The timed point and scan spans exclude fixture construction, warmup and cache counter collection.

| Rows and pool | Workload | Point p99 normal / bypass | Point lookups/s normal / bypass | Scan rows/s normal / bypass | Evictions normal / bypass |
| --- | --- | ---: | ---: | ---: | ---: |
| 100K, 1 MiB | 32,768-row sweep | 8.40 / 0.60 µs | 1.70M / 2.91M | 10.19M / 10.49M | 8,257 / 24 |
| 500K, 4 MiB | 100,000-row sweep | 8.90 / 1.10 µs | 0.81M / 2.07M | 9.30M / 9.70M | 24,605 / 12 |
| 100K, 4 MiB | 8,192-row sweep | 0.40 / 0.40 µs | 2.86M / 3.05M | 21.02M / 10.90M | 72 / 2 |
| 100K, 4 MiB | 8,192-row repeat | 0.40 / 0.40 µs | 3.08M / 3.09M | 49.84M / 11.82M | 0 / 0 |
| 100K, 16 MiB | 8,192-row repeat | 0.40 / 0.40 µs | 3.07M / 3.06M | 51.60M / 11.82M | 0 / 0 |

At 500K rows the over-capacity sweep improved hot lookup throughput 2.56× and cut lookup p99 by 87.6%. The same workload's median trial scan p99 rose from 12.42 to 14.61 ms even as aggregate scan throughput improved. The repeated 8,192-row range at 4 MiB lost about 76% of its row throughput with bypass. Short-range variants and the full per-trial data are archived. These trials interleave reads on one thread and use warm OS file data. They do not measure true concurrent scan traffic or physical disk reads. [Raw scan results](../benchmarks/raw/scan-commit-profiling/) · [Reproduction](benchmarking.md#scan-admission-and-commit-phase-reproduction)

For durable eight-writer measurements, group samples correlate queue delay with WAL sync, journal persistence, and tree publication in the same run. Five of the six slowest buffered groups followed a worker stall in the preceding group. The direct run captured an isolated 25.95 ms journal write-through and repeated WAL sync stalls. The current data are subject to large host variation and do not establish whether the observer changes throughput. [Latency analysis](TRANSACTION_LATENCY_ANALYSIS.md#follow-up-per-commit-phases)

Windows x86-64 passed 152 default tests, 153 direct-journal tests, 153 all-features tests, and two compile-fail doctests. Formatting and Clippy passed. The Linux x86-64 and macOS ARM64 all-target Clippy checks passed with warnings denied from the Windows host. Runtime testing in this pass was on Windows. [Validation evidence](../benchmarks/raw/scan-commit-profiling/)

## Phase 9 transactional storage

The starting revision was `4f7322d`. The shared transaction manager landed in `de5eb83`, the bounded history and recovery checkpoint in `9068822`, and the final benchmark driver in `c43124a`. The Phase 7–8 branch remains at its original revision. Phase 9 keeps the same page, WAL and journal formats. [API](TRANSACTION_API.md) · [Isolation](TRANSACTION_ISOLATION.md) · [MVCC design](MVCC_ARCHITECTURE.md) · [Reproduction](benchmarking.md#phase-9-transaction-benchmarks)

Runs used Windows x86-64 on a Core i9-9900K. The fixture through one million rows used the NTFS NVMe system volume. The ten-million-row fixture used the external NTFS test volume, with baseline and final seeding in separate invocations. The 30.4% lookup increase there is an observed difference across those runs. [Host configuration](../benchmarks/raw/phase-9/host.txt) The read trace alternates hits and misses with borrowed values and times 32-row scans. Each entry is a median of separate trials. The raw baseline calls the storage API directly. The transaction column holds one registered snapshot across the timed reads.

| Rows and pool | Baseline lookup/s | Snapshot lookup/s | Snapshot p50 / p99 | Baseline / snapshot 32-row scans/s |
| --- | ---: | ---: | ---: | ---: |
| 16,384, default direct | 2,766,711 | 2,693,966 | 0.30 / 0.50 µs | 978,282 / 920,768 |
| 100,000, 16 MiB direct | 2,078,440 | 2,077,491 | 0.40 / 0.70 µs | 746,826 / 780,032 |
| 1 million, 128 MiB four-way | 1,312,551 | 1,256,621 | 0.70 / 1.20 µs | 517,076 / 506,855 |
| 10 million, 128 MiB four-way | 86,053 | 112,257 | 10.30 / 24.10 µs | 59,104 / 80,408 |

The small snapshot workload retained 97.4% of the initial raw rate. The final repeat retained 95.7% at one million rows and approximately 100% at 100K. Earlier runs retained 87.0% at one million rows and 51.4% at 100K. The identical build later reached 2.08M/s at 100K with the same dataset and budget. A final native raw-API control measured 2.17M/s at 100K and 1.06M/s at one million. These repeats demonstrate material run-to-run variation. The 90% objective was met in the final one-million-row repeat and missed in the earlier run. The one-million-row current node-cache counters reported 98.4% hits over construction-independent warmup, point and scan accesses, excluding roots already pinned by the transaction. The separate instrumented one-million-row process reached 84,672,512 bytes peak working set and consumed 20.92 s of process CPU over 28.79 s wall, including fixture construction. [Raw phase data](../benchmarks/raw/phase-9/)

The 16K baseline–final–final–baseline raw repeat, with two runs per build, gave baseline and final medians of 2.29M/s and 2.56M/s for points and 811K/s and 766K/s for 32-row scans. Trial sets were variable. The initial transaction prototype hit 2.48M/s and 1.11M/s at 16K and one million rows. The current results use a lazily pinned decoded root and retained immutable historical nodes. The 100K 256-row scan check measured 118,253 scans/s at 14.2 µs p99.

### Concurrent reads and transaction acquisition

Small-fixture point and scan runs share one registered snapshot among the workers. The acquisition benchmark registers and drops a separate snapshot per operation. Snapshot-only acquisition and release measured 0.10 µs p50 at 16K and at one million rows. With 64 workers, acquisition p99 rose to 296.3 µs. The shared registry becomes a bottleneck under rapid transaction churn.

| Reader threads | Snapshot points/s | Snapshot acquisition p99 |
| ---: | ---: | ---: |
| 1 | 2,693,966 | 0.20 µs |
| 2 | 4,109,645 | 2.10 µs |
| 4 | 6,534,666 | 8.10 µs |
| 8 | 6,717,947 | 21.20 µs |
| 16 | 6,286,145 | 44.70 µs |
| 32 | 6,318,716 | 174.60 µs |
| 64 | 5,254,999 | 296.30 µs |

### Durable commits and mixed traffic

The eight-producer shared writer reached 4,434 tx/s with 2.48 ms p99 with the optional Windows direct journal. The reproduced raw queue reached 3,865 tx/s and 2.64 ms p99. A later raw queue control reached 4,342 tx/s and 2.58 ms p99. Both queues submit independent transactions through one coordinator, with somewhat different write-key ordering. The historical direct figure was 4,074 tx/s at 2.43 ms p99. Buffered pair-insert and pair-delete scenarios measured 652 and 650 tx/s. A savepoint rollback with a no-op commit measured 54,807/s. The forced-conflict scenario measured 696 pairs/s and rejected every stale writer after allowing the winner to commit.

Buffered mixed trials used eight callers and disjoint write keys within a trial. Each read starts its own transaction. The operation p99 combines read and write requests.

| Read / write mix | Reads/s | Writes/s | Combined p99 |
| --- | ---: | ---: | ---: |
| 99 / 1 | 218,013 | 2,204 | 1.96 ms |
| 95 / 5 | 46,195 | 2,431 | 3.35 ms |
| 90 / 10 | 22,641 | 2,515 | 3.69 ms |
| 70 / 30 | 5,441 | 2,332 | 5.39 ms |
| 50 / 50 | 2,534 | 2,534 | 4.59 ms |

The disjoint-key matrix saw no conflicts. A sustained 50/50 repeat completed 163,840 buffered writes and 163,840 read transactions over 80.39 seconds of measured work. The median trial delivered 5,061 combined operations/s and 4.65 ms p99. Rotation ran between trials and its time is outside those measured intervals.

### History pressure and recovery

A 4 MiB history budget held 488 page versions and 4,187,040 accounted bytes under repeated updates to one key while a long reader stayed open. The next write returned `HistoryFull` before appending WAL. The initial representation decoded historical pages on each lookup and measured 280,238 reads/s. Storing the validated decoded node once at capture yielded 3,790,751 reads/s in the replayed read trace. These are single-run pressure probes and their writer timings varied. The final run measured 460 buffered writes/s while pinned.

Rotation during the pinned snapshot took 5.78 ms. The remaining WAL files occupied 1,919,156 bytes before close and reopening took 24.72 ms. Dropping the reader reclaimed 64 entries, including 32 pages. A bounded 912-entry explicit pass removed the rest. Together those reclamations took 0.54 ms and reduced accounted history to zero. Peak process working set was 9,543,680 bytes, including setup. The benchmark verifies that the pinned reader sees the original value and that reopen restores only the last durable state.

### SQLite WAL snapshots

SQLite 3.55.0 used 8 KiB pages, FULL synchronous durability, prepared statements, explicit read transactions and comparable cache settings. The one-million-row read stayed inside one SQLite read transaction. The PinCore comparison uses the initial qualification timings taken alongside the SQLite series. PinCore uses its key-value storage API. The read shape and ownership are matched while SQL evaluation costs remain part of SQLite timings.

| Workload | PinCore shared API | SQLite prepared SQL |
| --- | ---: | ---: |
| 16K point lookups/s | 2,693,966 | 1,908,834 |
| 1M point lookups/s | 1,124,328 | 908,798 |
| 1M 32-row scans/s | 439,899 | 139,095 |
| 1M acquire, touch one key and release p50 | 0.40 µs | 4.10 µs |

SQLite independent writers measured 183 tx/s at eight writers. The application-managed SQLite queue measured 213 tx/s with one durable SQLite commit per request. SQLite millisecond stalls affected both runs. PinDB's shared coordinator can combine persistence barriers for separate transactions. These are different coordination mechanisms and the observed ratios are specific to this host and run.

### Phase 9 validation

Windows x86-64 passed 164 default tests, 165 direct-journal tests, 165 all-features tests, four compile-fail lifetime doctests and the transaction API example. Formatting and Clippy with warnings denied passed. The default and feature suites ran the existing crash matrix along with 12 shared-manager tests. The new tests cover simultaneous readers and writes, structural changes and reuse, byte lifetimes across writer reentry, snapshot acquisition after durable I/O but before publication, and reopen from a modeled torn root using compact WAL without historical memory.

All-target Clippy passed for Linux x86-64, Linux ARM64 and macOS ARM64. Windows provided the native runtime results. The installed WSL2 distributions could not start because the Windows hypervisor was unavailable. The pinned stable Rust toolchain had no Miri component. Deterministic synchronization tests and threaded reference checks were used, with a separate formal model still outstanding. Physical power-loss qualification, controlled OS-cold runs, and a 100-million-row run remain unverified. [Validation and raw results](../benchmarks/raw/phase-9/)

### Next phase

Measure snapshot admission contention under independent short transactions, then reduce registry hot spots without holding a gate across user code. Qualify long-reader memory and checkpoint behavior on native Linux and macOS. Use the verified transaction boundary for catalog and secondary-index changes before introducing SQL execution.

## Snapshot admission follow-up

Compared `8b6bc08` and `de38f6e` on the same Windows x86-64 host and the 16,384-row fixture. Each point uses the median of 18 trials, split across two runs per build in baseline–final–final–baseline order. The short benchmark opens and closes a read transaction per operation without touching a page. The separate touch workload also executes one borrowed point read. The point-only control shares one already-open snapshot. [Raw traces](../benchmarks/raw/snapshot-admission/) · [Reproduction](benchmarking.md#snapshot-admission-follow-up)

| Reader threads | Baseline opens and closes/s | Sharded opens and closes/s | Baseline p99 | Sharded p99 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 7,480,411 | 8,343,763 | 0.10 µs | 0.10 µs |
| 4 | 2,209,874 | 8,328,696 | 7.90 µs | 0.50 µs |
| 8 | 2,359,549 | 8,300,743 | 20.70 µs | 1.10 µs |
| 16 | 2,263,842 | 9,774,922 | 49.50 µs | 1.90 µs |
| 32 | 2,146,777 | 8,545,192 | 181.25 µs | 2.30 µs |
| 64 | 1,994,207 | 6,803,881 | 276.65 µs | 2.80 µs |

At 64 readers, a transaction that also touched one key improved from 0.87M to 2.74M operations/s. Its p99 fell from 989.05 to 31.45 µs. The first sharded prototype still used an ordered map for current pins. Its separate test block reached 7.06M opens and closes/s with one reader and 6.58M/s with 64. Counting current pins avoids allocating a map entry when the current boundary goes from zero to one active pin.

The already-open snapshot control at eight readers measured 7.50M/s baseline and 6.60M/s final in the main block. The corresponding 64-reader control moved from 4.99M/s to 5.40M/s. A longer alternating repeat at eight readers, 42 trials per build, measured 7.16M/s baseline and 7.17M/s final with 1.70 µs p99 in both builds. The 32-row scan control in that repeat moved from 1.95M/s to 1.93M/s. These controls are sensitive to run-to-run variation.

The eight-thread buffered 50/50 workload used disjoint write keys. Across ten trials per build, total throughput moved from 4,919 to 4,973 operations/s. Combined read/write p99 moved from 4.93 to 5.05 ms. There were no conflicts.

At eight producers with the optional Windows direct journal, the durable write-only workload measured 3,981 tx/s baseline and 4,088 tx/s after the change across 30 trials per build. Commit p99 increased from 2.41 to 2.58 ms. The writer now updates all registry descriptors as one publication and retains the existing WAL and journal barriers.

With a pinned reader and a 4 MiB history cap, both builds retained 488 page versions and 4,187,040 accounted bytes before returning a pre-WAL `HistoryFull`. Both reclaimed all accounted history after the reader closed. The final run spent 0.58 ms on release plus explicit reclaim and retained the same 1,919,156 WAL bytes.

Windows passed 167 default tests, 168 direct-journal tests, 168 all-features tests, and four compile-fail doctests. New tests cover unblocked snapshot churn while the version gate is held, exact capacity under simultaneous admission, and safe reclamation with an old snapshot in another shard. Existing publication, modeled crash recovery, pressure, and checkpoint tests passed. Formatting and warnings-denied Clippy passed, including cross-target checks for Linux x86-64, Linux ARM64, and macOS ARM64. [Test and benchmark evidence](../benchmarks/raw/snapshot-admission/)

## Shared commit tail follow-up

Same-drain timing separates the current shared writer's commit phases. At eight direct-journal producers, WAL sync measured 1.28 ms at group p99 beside 4.9 µs for version publication and 5.8 µs for releasing request pins and triggered reclamation. The direct 90/10 mixed trace captured a 13.40 ms WAL sync followed by 14.51 ms of queue wait in the subsequent group. The first staging fork experiment is archived with its controls and was reverted. [Analysis](TRANSACTION_LATENCY_ANALYSIS.md#shared-coordinator-commit-phases) · [Raw data](../benchmarks/raw/shared-commit-tail/)

## Commit coalescing follow-up

At eight direct-journal producers, the optional 80 µs yielding window increased average group size from 4.11 to 6.44 and raised changed-transaction throughput from 3,907 to 5,129/s. Client p99 moved from 2.576 to 2.303 ms. In an unprofiled process probe, CPU per changed transaction increased 7.0%. Default admission remains immediate. The full report includes buffered variance, mixed traffic, lower producer counts, and the discarded parked-wait experiment. [Commit latency report](TRANSACTION_LATENCY_ANALYSIS.md#bounded-group-coalescing) · [Raw runs](../benchmarks/raw/commit-coalescing/)

## Phase 10 native relational API

PinBench runs typed account rows against PinDB's native Rust API, then reads identical persisted keys through raw shared snapshots. A standalone SQLite build runs prepared SQL over the same logical accounts. See the [full Phase 10 report](RELATIONAL_PERFORMANCE.md) for figures, storage and WAL metrics, and reproduction commands. Historical measurements above retain their original fixtures and durability configurations.

## Phase 11 PinSQL

The verified `sqlbench` fixture uses 100,000 account rows, a 16 MiB buffer pool and three
warm, single-threaded trials. The table reports medians of trial means.

| Path | Point read (µs/op) | 32-row range (µs/op) |
| --- | ---: | ---: |
| Raw autocommit | 1.01 | 6.42 |
| Raw shared read transaction | 0.72 | 6.32 |
| Typed relational API | 2.26 | 14.01 |
| Prepared SQL | 4.77 | 22.87 |
| Unprepared SQL | 10.27 | 29.42 |

Durable single-row updates averaged about 73–74 ms across paths on the D: USB HDD. These
results apply to that device and workload. The SQLite differential run measures correctness
within a shared subset. [SQL benchmark methods](SQL_BENCHMARKS.md) · [Raw results](../benchmarks/raw/sql-phase-11)

## Phase 12G contiguous query results

`QueryResult::Select` rows moved from one `Vec` per row to contiguous 4,000-value chunks
(`pinsql::Rows`). Against `1977d6c`, `sqlbench` prepared 32-row ranges fell from 10.60 to
9.04 µs on Windows NVMe (-15%) and from 8.38 to 7.97 µs on the Linux VM (-5%); prepared point
reads stayed at 1.70 µs and 1.35–1.40 µs. In the five-shape `pinprofile results` matrix, owned
results of 32 rows or more were 7–45% faster on Windows except 16-column results at 10,000 and
100,000 rows (neutral within noise), allocations fell up to 99.9% (100,000 narrow rows:
100,023 → 71), and 100,000-row peak heap fell 6–33%. On Linux with default glibc malloc,
results of about 10,000 rows or more on blob, nullable and wide tables were 12–36% slower
because freed chunks are returned to the OS and faulted back in; with glibc trimming disabled
the new layout was faster in every case. [Query memory](QUERY_MEMORY.md#result-layout-phase-12g) ·
[SQL benchmarks](SQL_BENCHMARKS.md#phase-12g-contiguous-result-rows-2026-12-15) ·
[Raw data](../benchmarks/raw/sql-contiguous-rows/)

Verification on Windows: fmt and Clippy with warnings denied clean; 554 default, 555
all-features and 555 direct-journal tests and 6 doctests passed. Linux (boxd VM): 552 tests in
each configuration and 6 doctests passed; fmt and Clippy clean.

## Phase 12H single-flush commit qualification

No new commit protocol was built. A one-barrier commit cannot detect the loss of the newest
acknowledged WAL batch, and a mirrored two-file commit that keeps every guarantee measured no
faster than the existing opt-in `windows-direct-journal` build, which already issues one cache
flush per commit (WAL flush, then a write-through journal slot). Qualifying that build against
the default with identical settings:

| Metric | Default | Direct journal |
| --- | ---: | ---: |
| NVMe `sqlbench` durable update, mean (p50) | 1.54 ms (1.45) | 0.90 ms (0.83) |
| NVMe 1 / 8 / 32 writers, tx/s | 646 / 2,363 / 5,941 | 1,183 / 4,164 / 9,273 |
| NVMe 8 writers with 80 µs coalescing, tx/s | 3,260 | 4,624 |
| NVMe journal phase p50 (8 writers) | 669 µs | 68 µs |
| USB HDD `sqlbench` durable update, mean (p50) | 69.3 ms (66.7) | 42.4 ms (41.5) |
| USB HDD 32 writers, tx/s | 218 | 381 |

The historical 1.53 ms NVMe baseline reproduced (1.538 ms). The USB HDD acknowledged
write-through journal writes in 0.5 ms and paid for them at the next flush, so on that device
the direct journal keeps acknowledged commits durable but delays lost-tail detection for the
newest commit until the next flush; a new crash-matrix test models this. The default stays at
two flushes and the direct journal stays opt-in. [Analysis and recommendation](research/UNIFIED_COMMIT_WAL.md#phase-12h-single-flush-qualification-2026-12-15) ·
[Raw data](../benchmarks/raw/single-flush-commit/)

Verification on Windows: fmt and Clippy with warnings denied clean; 555 default, 556
all-features and 556 direct-journal tests and 6 doctests passed. Linux (boxd VM): 553 tests in
each configuration and 6 doctests passed; fmt and Clippy clean.

## Phase 12 stabilization

A bounded per-thread result-chunk cache (512 KiB per thread, 16 MiB per process, configurable
in `Limits`) recovers the Phase 12G Linux regression: single-threaded results of 10,000–100,000
rows that 12G made 16–54% slower than the original layout are now 5–24% faster than it, and
turning the cache off restores 12G behavior. Chunked key comparison in `Node::search` made point
lookups 8–9% and range setup 8% faster; the token vector is pre-sized (tokenize −33%). The
single-row TEXT difference reported after 12G did not reproduce in fifteen paired rounds per
platform. `sqlbench` against `ff45346` showed no change outside noise (prepared point read
1,594 → 1,619 ns). On glibc the cache keeps resident memory near the largest result's footprint
after large queries, as the pre-12G layout did. A new `pinpower` harness prepares physical
power-loss qualification; only process-kill cycles have run (Windows 14, Linux 20, all PASS).
[Phase 12 report](PHASE12_PERFORMANCE_REPORT.md) · [Raw data](../benchmarks/raw/phase12-stabilization/)

Verification on Windows: fmt and Clippy with warnings denied clean; 562 default, 563
all-features and 563 direct-journal tests and 6 doctests passed; 15,000 SQLite differential
statements matched. Linux (boxd VM): 560 tests in each configuration and 6 doctests passed; fmt
and Clippy clean; 15 fuzz targets ran with no findings.

