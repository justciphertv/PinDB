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
