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

The shared-handle benchmark times each client's transaction acquisition, logical staging, queue wait, and durable outcome. Its writer uses the existing WAL and recovery journal, then installs page versions and publishes a boundary before responding. The per-stage observer earlier in this file measures the lower-level `WalCommitQueue`. Separate stage timings for the shared coordinator remain follow-up work.

At eight producers the optional direct-journal shared handle reached 4,434 changed transactions/s with 2.48 ms p99. The reproduced raw queue measured 3,865 tx/s at 2.64 ms p99, and a later raw repeat measured 4,342 tx/s at 2.58 ms p99. The requests had different key orders, and all three runs preserve one WAL commit boundary per changed transaction. Buffered 50/50 mixed traffic measured 4.65 ms combined p99 across 20 trials and about 80 seconds of timed work. That percentile includes both read and write requests.

Single-thread snapshot acquisition and release took 0.10 µs p50 at both 16K and one million rows. At 64 simultaneous acquisition workers it reached 296.3 µs p99. Sharding the registry or deriving pins from a narrower publication interface is a candidate for the next measured experiment. [Qualification data](BENCHMARK_RESULTS.md#phase-9-transactional-storage)

## Snapshot admission follow-up

Snapshot registration now uses a sharded registry. Current-boundary transaction admission and release no longer take the version gate. At 64 reader threads, the final alternating-series test reduced acquire-and-release p99 from 276.65 to 2.80 µs. With a point operation inside each transaction, p99 moved from 989.05 to 31.45 µs. Raw storage timings and point-only timings with an existing shared snapshot represent different parts of the read path. [Benchmark evidence](BENCHMARK_RESULTS.md#snapshot-admission-follow-up)
