# PinDB benchmark results

**Evidence cutoff:** December 13, 2026. **Engine revision:** [`3e89809`](https://github.com/justciphertv/PinDB/commit/3e898095ebd2f8a2214dd50782f1307807ffeee1). Historical tables name the revision used for each result. The measured SQLite implementation is the Windows native SQLite 3.43.2 library.

## Summary

PinDB's default build sustained **2,301** durable single-key transactions/s with eight submitting threads. SQLite sustained **692** under the same closed-loop workload. SQLite led the matched single-writer file-backed reads and durable updates. PinDB's opt-in direct journal improved single-writer commits on this NTFS machine.

The latest Windows suites passed **136 default** and **137 direct-journal** tests, with **0 failures** in each. Tests verify the prototype's transaction and recovery behavior under modeled failures. Production ACID compliance, physical power-loss behavior, and PinDB SQL query performance remain unverified.

## Hardware and benchmark configuration

- Intel Core i9-9900K at a reported 3.60 GHz, 16 logical processors, 23.94 GiB physical memory reported by Windows. Windows build 10.0.26200, x86-64. The benchmarks used the same local NTFS volume as the system temporary directory. Storage device model, controller, cache policy, and power settings were unrecorded. [Hardware capture](benchmarks/raw/report-validation/hardware.csv)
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

The [crash matrix](crates/pincore/src/wal_tree/crash_matrix.rs) modifies file images captured from completed operations and then reopens via the regular recovery path. It covers partial WAL records, torn journal and tree writes, tree splits, page reclamation and reuse, loss of all post-checkpoint tree writes, and rotation in both directions. Tail repair rejects a missing acknowledged prefix and preserves the validated prefix of a torn unacknowledged group. Separate queue fault injection verified that possibly committed requests are not retried, and unattempted requests are rejected after worker shutdown.

The direct journal stays opt-in. It requests aligned, unbuffered write-through on Windows and relies on storage honoring that request. The full logical recovery suite passed with the feature enabled. Hardware write-through behavior under a power cut remains unverified. [Microsoft file I/O documentation](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew#caching-behavior)

## Passed, failed, and unrun tests

| Configuration | Passed | Failed | Ignored | Evidence |
| --- | ---: | ---: | ---: | --- |
| Windows default, workspace and all targets | 136 | 0 | 0 | [Named test log](benchmarks/raw/verification/default.txt) |
| Windows with direct journal, workspace and all targets | 137 | 0 | 0 | [Named test log](benchmarks/raw/verification/direct-journal.txt) |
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

The isolated journal probe measured 625.7 µs p50 for the buffered slot write and flush and 54.0 µs p50 for the aligned write-through slot. The CRC change also moved matched direct-journal PinBench point lookups from 77.2 to 26.2 µs p50 and ten-key commits from 3.22 to 1.49 ms p50. The [codec CSVs](benchmarks/raw/crc32c/) include page encode, page decode, and WAL decode.

## Current bottlenecks and opportunities

- **Durable syncs dominate slow writes.** The earlier matched SQLite write profile attributed a median **41.2%** of PinDB single-update trial time to the independent journal sync. A 4,000-commit trace contained a 302.3 ms commit with 299.3 ms inside the journal sync. Another post-change trace reached 18.3 ms with 17.0 ms inside the WAL sync. The traces locate the waits at the call boundaries. The underlying device or scheduler cause of the original spikes remains unconfirmed.
- **The default path still pays two persistence barriers.** Grouping amortizes them under concurrent load, and Windows direct journal mode reduces the cost of the journal barrier. Qualification across storage hardware, simulated and physical failure tests, and reproducible checkpoint latency measurements are needed before broadening that mode.
- **Read API work and page access remain opportunities.** The checksum optimization made a measurable difference. The current read comparison also includes different page caching and result ownership models. Measure page reads, copies, allocations, and cache hit rates before selecting a change.
- **Space efficiency and write amplification need attribution.** PinDB's fixture occupied more logical file bytes after checkpoint. Measuring leaf occupancy, pages dirtied per update, WAL bytes per logical write, and actual device I/O would separate format overhead from allocator and workload effects.
- **Concurrent latency needs queue metrics.** The one-worker queue improved throughput at eight producers. Queue depth, realized group size, time waiting for admission, and WAL/checkpoint interference are unmeasured in the current paired runs.

## Raw results and reproduction

This report archives **55 CSV files**. The historical data files retain their original columns, which can differ between experiments. The sync-tail probe files contain both summary lines and per-commit lines beginning with `trace,`. Each trace line records trial, commit index, total nanoseconds, WAL sync nanoseconds, journal sync nanoseconds, and tree sync nanoseconds.

| Dataset | Archive |
| --- | --- |
| Current paired reads, concurrent writes, footprint, RAM, and host data | [Report validation](benchmarks/raw/report-validation/) |
| Historical memory and initial file-backed reads and writes | [Memory reads](benchmarks/raw/memory-reads/), [Initial WAL](benchmarks/raw/initial-wal/) |
| Sync profiling, file control, and checkpoint policy | [Sync profiling](benchmarks/raw/sync-profiling/), [Stall probes](benchmarks/raw/sync-stall-probes/), [Deferred tree sync](benchmarks/raw/deferred-tree-sync/) |
| Historical SQLite comparisons | [Atomic batches](benchmarks/raw/sqlite-batches/), [Concurrent writes](benchmarks/raw/sqlite-concurrency/) |
| Group commit, staged image sharing, and automatic queue | [Group commit](benchmarks/raw/group-commit/), [Shared staging](benchmarks/raw/shared-staging/), [Automatic queue](benchmarks/raw/automatic-queue/) |
| Windows journal and CRC32C experiments | [Direct journal](benchmarks/raw/direct-journal/), [CRC32C](benchmarks/raw/crc32c/) |
| Named local test outcomes | [Verification logs](benchmarks/raw/verification/) |

Run [PinBench](crates/pincore/examples/pinbench.rs) at the report's engine revision to reproduce the default workloads.

```sh
cargo run --release -p pincore --example pinbench --locked --offline > memory.csv
cargo run --release -p pincore --example pinbench --locked --offline -- --wal > wal.csv
cargo run --release -p pincore --example pinbench --locked --offline -- --queue > queue.csv
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue > queue-direct.csv
cargo test --workspace --all-targets --locked --offline
cargo test --workspace --all-targets --locked --offline --features windows-direct-journal
```

The SQLite harness used prepared `SELECT v FROM storage WHERE k = ?1`, `SELECT k,v FROM storage WHERE k >= ?1 AND k < ?2 ORDER BY k`, and `UPDATE storage SET v = ?2 WHERE k = ?1` statements on `storage(k BLOB PRIMARY KEY, v BLOB NOT NULL) WITHOUT ROWID`. Writes used `BEGIN IMMEDIATE` and `COMMIT` at the specified transaction size. New runs should record the library version, storage device, filesystem, and power settings with the CSVs.
