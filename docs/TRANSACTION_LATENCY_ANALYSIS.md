# Transaction latency and group commit

The queue still drains available work immediately. The default cap remains 16. PinBench can attach a group observer and set a lower cap. Each sample records group size, maximum admission and queue wait, formation time and total worker service time. The service span includes staging, WAL append, persistence, publication, and response delivery. The observer adds measurement work on the writer thread. [Group sample files](../benchmarks/raw/phase-7-8/)

| Journal | Group cap | Eight-writer tx/s | p50 | p99 |
| --- | ---: | ---: | ---: | ---: |
| Buffered | 1 | 652 | 10.85 ms | 15.03 ms |
| Buffered | 4 | 2,427 | 3.14 ms | 4.33 ms |
| Buffered | 16 | 2,409 | 3.04 ms | 4.43 ms |
| Direct | 1 | 1,209 | 6.26 ms | 9.26 ms |
| Direct | 4 | 3,875 | 1.82 ms | 2.97 ms |
| Direct | 16 | 4,074 | 1.83 ms | 2.43 ms |

The direct cap-16 trial exceeded the prior 3,719 tx/s and reached the 2.52 ms p99 milestone in this run. The buffered cap-16 trial remained close to the previous 2,408 tx/s. The reproduced unprofiled buffered baseline hit 2,484 tx/s at 3.91 ms p99. Workload timing and profiling differ across these samples. A lone request still commits immediately, and cap 1 pays for separate durability barriers under load. At cap 16, the median observed eight-writer drain had four requests. Maximum queue wait within a group was typically 1.55 ms buffered and 0.91 ms direct. Formation was typically 0.20 µs in both modes. The historical p99 cause remains unisolated. [Baseline queue data](../benchmarks/raw/phase-7-8/baseline-queue.csv)

In the repeated 100-update hot-page test, full and compact records measured 635 and 658 tx/s with buffered journaling. The direct equivalents were 1,255 and 1,245 tx/s. Direct p99 rose from 1.32 ms to 1.47 ms in the compact run. Compact records save bytes, while sync cost remains on the acknowledgment path. [WAL cycle runs](../benchmarks/raw/phase-7-8/)

A 40,000-cycle mixed run measured a median 640 cycles/s at 1.36 ms p50 and 7.03 ms p99. Each cycle issues a durable replacement, reads it, and scans 32 rows. The run rotates every 50 commits and includes that work in timing. The next profiling step should attribute each tail sample to WAL sync, journal sync, tree publication and scheduler delay in the same group. Timed group formation remains an experiment for a later workload with controlled arrival rates. [Sustained results](../benchmarks/raw/phase-7-8/sustained.csv)

## Follow-up per-commit phases

The queue observer now reports staging, WAL append, WAL sync, journal persistence and tree publication for the same drain. `wal_append_ns` includes `wal_sync_ns`. Group WAL encoding is in staging, while the single-batch path includes encoding in append. Tree publication times the tree image writes after cache invalidation. This is worker-side profiling. Queue wait includes group formation up to the measurement timestamp and the oldest-request interval ends when the worker finishes sending its responses. Producer scheduling after that point is outside the sample. A group rejected during preparation can be retried request by request. That drain retains its queue timing and leaves commit phases blank.

Twenty trials at each of one, two and eight producers with drain cap 16 produced 507 buffered and 499 direct eight-writer groups. The table shows milliseconds. Tail medians use the slowest 1% of groups by oldest request time. The phase percentiles are independent and cannot be added to recover a group percentile.

| Phase | Buffered p50 | Buffered p99 | Buffered tail median | Direct p50 | Direct p99 | Direct tail median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Queue wait, group max | 1.657 | 20.622 | 20.519 | 1.121 | 23.027 | 22.762 |
| Staging | 0.125 | 0.654 | 0.238 | 0.127 | 0.383 | 0.147 |
| WAL sync | 0.744 | 18.279 | 1.681 | 0.821 | 22.669 | 1.179 |
| Journal persistence | 0.686 | 17.292 | 1.445 | 0.090 | 10.691 | 0.124 |
| Tree publication | 0.026 | 0.140 | 0.064 | 0.025 | 0.088 | 0.036 |
| Worker service | 1.702 | 20.624 | 4.168 | 1.139 | 23.058 | 22.938 |
| Oldest request | 3.380 | 24.073 | 24.461 | 2.305 | 26.490 | 27.992 |

In five of the six slowest buffered groups, 20–22 ms of queue wait coincided with the immediately preceding group's persistence stall. One prior journal flush took 20.14 ms and four prior WAL flushes took 18.04–19.58 ms. In direct mode, the longest sampled group experienced about 22.76 ms of queuing and 24.07 ms in its own WAL flush. Another long direct group spent 25.95 ms in its journal write-through. Across both modes, tree publication stayed below 0.15 ms at group p99. These timings locate the elapsed time in OS calls and queuing. They cannot separate device service from file system or scheduler delays.

The 20-trial profiled/unprofiled eight-writer client runs measured 1,681/2,044 tx/s and 19.36/5.96 ms p99 buffered, and 1,984/3,637 tx/s and 20.60/2.98 ms p99 direct. A second experiment alternated two five-trial runs per mode. Buffered profile/plain measured 2,607/2,521 tx/s and 4.23/4.04 ms p99. Direct measured 904/2,255 tx/s and 19.88/14.15 ms p99. Storage service times fluctuated substantially between runs. The direct slowdown remains unresolved and these comparisons do not isolate instrumentation overhead. The older Phase 7–8 tail regression is still a separate historical observation. Production drain policy, durability barriers, and checkpoint scheduling were left as they were. [Raw queue CSVs](../benchmarks/raw/scan-commit-profiling/)

## Phase 9 shared transaction latency

The shared-handle benchmark times each client's transaction acquisition, logical staging, queue wait, and durable outcome. Its writer uses the existing WAL and recovery journal, then installs page versions and publishes a boundary before responding. The per-stage observer earlier in this file measures the lower-level `WalCommitQueue`. [The shared coordinator now has dedicated stage timings](#shared-coordinator-commit-phases).

At eight producers the optional direct-journal shared handle reached 4,434 changed transactions/s with 2.48 ms p99. The reproduced raw queue measured 3,865 tx/s at 2.64 ms p99, and a later raw repeat measured 4,342 tx/s at 2.58 ms p99. The requests had different key orders, and all three runs preserve one WAL commit boundary per changed transaction. Buffered 50/50 mixed traffic measured 4.65 ms combined p99 across 20 trials and about 80 seconds of timed work. That percentile includes both read and write requests.

Single-thread snapshot acquisition and release took 0.10 µs p50 at both 16K and one million rows. At 64 simultaneous acquisition workers it reached 296.3 µs p99. Sharding the registry or deriving pins from a narrower publication interface is a candidate for the next measured experiment. [Qualification data](BENCHMARK_RESULTS.md#phase-9-transactional-storage)

## Snapshot admission follow-up

Snapshot registration now uses a sharded registry. Current-boundary transaction admission and release no longer take the version gate. At 64 reader threads, the final alternating-series test reduced acquire-and-release p99 from 276.65 to 2.80 µs. With a point operation inside each transaction, p99 moved from 989.05 to 31.45 µs. Raw storage timings and point-only timings with an existing shared snapshot represent different parts of the read path. [Benchmark evidence](BENCHMARK_RESULTS.md#snapshot-admission-follow-up)

## Shared coordinator commit phases

Engine revision 6a8adef exposes an opt-in bounded stream of shared database drain timings through `Database::from_tree_profiled`. PinBench enables it with `--transaction-profile` on a transaction mix. Send attempts are nonblocking and may drop samples if the channel is full. PinBench sizes its channel for a trial and drains it after the rotation barrier. It checks that the samples account for every submitted request in its successful workloads.

The queue span runs from submission to drain completion. Service includes staging, persistence, visibility, releasing pins and sending replies. The WAL append span includes WAL sync. Shared tree publication includes invalidating changed cache entries. A group that failed preparation and retried individually is flagged. Its service includes the retries and its phase fields describe the initial attempt. The tail group ranking uses maximum queue wait plus total service, which approximates the oldest request's worker completion time. It excludes producer scheduling after response delivery. [Raw timing files](../benchmarks/raw/shared-commit-tail/) · [Reproduction](benchmarking.md#shared-coordinator-timing)

| Worker phase | Direct median | Direct p99 | Buffered median | Buffered p99 |
| --- | ---: | ---: | ---: | ---: |
| Maximum queue wait | 925.90 µs | 1,566.00 µs | 1,549.10 µs | 2,941.40 µs |
| Validation and staging | 97.20 µs | 180.80 µs | 115.60 µs | 315.30 µs |
| History reservation | 0.70 µs | 1.40 µs | 0.70 µs | 3.30 µs |
| History capture | 8.80 µs | 17.10 µs | 8.50 µs | 34.70 µs |
| WAL sync | 705.70 µs | 1,283.30 µs | 702.30 µs | 1,477.70 µs |
| Journal persistence | 76.40 µs | 138.10 µs | 641.75 µs | 1,365.80 µs |
| Publication gate wait | 0.10 µs | 0.10 µs | 0.10 µs | 0.50 µs |
| Tree writes and invalidation | 10.10 µs | 17.20 µs | 11.90 µs | 39.40 µs |
| Version visibility publication | 2.60 µs | 4.90 µs | 3.10 µs | 16.60 µs |
| Pin release and triggered reclamation | 2.90 µs | 5.80 µs | 3.50 µs | 16.20 µs |

Each mode covers 50 trials of 104 changed transactions at eight producers. The direct trial had 1,274 drains. Within its slowest 1% of groups, WAL plus journal persistence had a 1.33 ms median in the group and a 1.32 ms median in its immediate predecessor. Visibility and pin release in those tail groups had medians of 2.90 and 3.40 µs. The buffered trial had 1,102 drains. Persistence in its slowest 1% had a 2.64 ms median in the group and 2.83 ms in the preceding group. Independently computed phase percentiles cannot be added to derive a request percentile.

The direct 90/10 mixed run saw a 13.40 ms WAL sync and the next group experienced 14.51 ms of queue wait. Across that run, publication-gate wait had 0.8 µs p99 and pin release had 96.3 µs p99. The elapsed timing locates stalls in the persistence and queueing spans, with device, filesystem and scheduler contributions unresolved.

The pre-sharding 8b6bc08 and post-sharding 468fec9 binaries were rerun in alternating order without profiling, 60 trials per build. Direct-journal throughput moved from 4,413 to 4,007 tx/s and p99 moved from 2.410 to 2.513 ms. The earlier report measured higher post-sharding throughput and a similar direction for p99. The stage samples support a diagnosis of the current slow groups, while the cause of the revision-to-revision difference remains unisolated.

Client results also varied with profiling. The trace-enabled direct runs measured 4,035 tx/s with 2.58 ms p99. The same binary with tracing disabled measured 3,977 tx/s and 2.63 ms p99. The baseline binary measured 4,081 tx/s and 2.70 ms p99 in the initial control block. These differences do not establish a profiling overhead estimate.

A trial removed the first staging fork in a group. In four-request drains, direct median staging moved from 92.8 to 95.8 µs and buffered staging moved from 95.7 to 94.5 µs. Client throughput and p99 improved in those separate runs, while the measured staging effect varied by group size and journal mode. The change was reverted. The raw archive preserves both candidate and control runs.

Windows validation passed 168 default tests, 169 direct-journal tests, 169 all-features tests, and four lifetime doctests. The new test verifies that an undrained diagnostics channel cannot block durable commits and that a no-op leaves all persistence phases absent. Formatting and warnings-denied Clippy passed, including Linux x86-64, Linux ARM64, and macOS ARM64 cross-target checks.

## Bounded group coalescing

Engine revision `342bb66` adds a short opt-in yielding window at database construction. The default writer drains ready requests immediately. The comparison starts at `bc8d8aa`. When the first empty poll follows at least two requests, the worker yields and probes the FIFO again until the target window expires. The first maintenance barrier ends collection and stays next in queue. A single ready request commits immediately. The group cap, separate WAL records, journal barrier and response ordering still apply. The API limits the requested window to 250 µs. Scheduling can extend measured formation time beyond the target.

On Windows x86-64 with the same 16,384-row dataset and eight synchronous producers, the final alternating repeat measured the following. Each row is the median of 50 client trials per mode and setting. Group size is averaged over the corresponding trace. Formation p99 pools worker groups. [Raw evidence](../benchmarks/raw/commit-coalescing/) · [Reproduction](benchmarking.md#commit-coalescing)

| Journal | Requested window | Changed tx/s | Client p99 | Mean writes/group | Group formation p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Direct | Immediate | 3,907 | 2.576 ms | 4.11 | 1.2 µs |
| Direct | 80 µs | 5,129 | 2.303 ms | 6.44 | 84.6 µs |
| Direct | 200 µs | 4,716 | 2.361 ms | 6.51 | 202.3 µs |
| Buffered | Immediate | 978 | 19.195 ms | 4.10 | 1.8 µs |
| Buffered | 80 µs | 724 | 20.530 ms | 6.34 | 86.6 µs |
| Buffered | 200 µs | 357 | 44.109 ms | 6.17 | 215.2 µs |

The direct 80 µs repeat raised throughput by 31.3% and lowered p99 by 10.6%. The WAL sync itself did not get faster. Mean group size rose 56.7%, so fewer barriers served the same number of independently logged transactions. In the 90/10 direct mixed repeat, overall throughput rose from 39,125 to 43,645 operations/s and combined p99 moved from 2.435 to 2.447 ms. The 100-trial unprofiled process probe measured 106.67 µs of process CPU per changed transaction for immediate draining and 114.18 µs for 80 µs, including fixture and rotation work. The yielding loop may consume CPU while waiting.

The first buffered screen favored 80 µs at eight writers, moving from 2,515 to 3,753 tx/s and from 4.065 to 2.960 ms p99. The buffered confirmation later encountered long persistence stalls and reversed that outcome. Buffered WAL sync p99 ranged from 21.86 to 76.25 ms across the three settings in that confirmation, and increasing the coalescing window did not stabilize it. In the separate buffered 90/10 repeat, the 80 µs window moved overall throughput from 23,645 to 29,749 operations/s and combined p99 from 3.933 to 3.618 ms. The process CPU probe for buffered writes moved from 126.20 to 147.24 µs per changed transaction.

The one-producer screen saw essentially equal throughput with the 80 µs option in both journal modes. At two producers, throughput moved from 1,262 to 1,249 tx/s direct and 713 to 708 tx/s buffered. At 16 producers, the screening throughput moved from 6,348 to 8,271 tx/s direct and 4,141 to 6,188 tx/s buffered. These width checks were shorter than the eight-producer confirmation. The CPU cost and journal variability warrant keeping immediate admission as the default.

An experimental parked wait used the same eligibility and an 80 µs timeout. Formation p99 reached 14.78 ms direct and 14.34 ms buffered on this host, and eight-writer client p99 reached about 16.5 ms in both modes. The parked variant was dropped. This result concerns the observed Windows scheduler behavior. The archived patch reproduces the experimental flag.

New tests cover preserving the first maintenance barrier and rejecting a window above 250 µs. Existing commit visibility and modeled recovery coverage continued to pass. All timings use the storage-level shared manager. Adaptive tuning across platforms and latency under externally paced arrivals remain unmeasured.

Windows passed 170 default tests, 171 direct-journal tests, 171 all-features tests, and four compile-fail doctests. Formatting and warnings-denied Clippy passed, including cross-target checks for Linux x86-64, Linux ARM64, and macOS ARM64. The parked patch was applied in a disposable checkout and its two targeted policy tests passed.
