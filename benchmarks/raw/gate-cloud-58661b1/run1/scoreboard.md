# Release-gate scoreboard

Commit `58661b1`, 2026-12-27T23:20:35Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 53% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.06 µs | 1.74 µs | 1.58× [1.56, 1.79] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.30 µs | 3.85 µs | 1.16× [1.15, 1.18] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.31 µs | 2.67 µs | 1.14× [1.05, 1.24] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.19 µs | 6.20 µs | 1.19× [1.16, 1.24] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 115.32 µs | 175.51 µs | 1.50× [1.45, 1.58] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 1.93 µs | 2.43 µs | 1.27× [1.22, 1.32] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.47 µs | 1.38 µs | 0.94× [0.75, 1.17] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.35 µs | 3.87 µs | 0.88× [0.74, 1.06] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 249.97 µs | 206.96 µs | 0.82× [0.57, 1.15] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.29 µs | 3.57 µs | 1.00× [0.61, 1.14] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.91 µs | 4.31 µs | 0.88× [0.84, 1.40] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.92 µs | 3.17 µs | 0.81× [0.73, 1.36] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.78 µs | 6.29 µs | 0.94× [0.91, 0.98] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 122.06 µs | 161.05 µs | 1.32× [1.31, 1.34] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 6.54 µs | 5.27 µs | 0.81× [0.78, 0.85] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.73 µs | 1.49 µs | 0.86× [0.59, 1.21] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.84 µs | 4.01 µs | 0.83× [0.65, 1.07] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 247.75 µs | 195.56 µs | 0.81× [0.62, 0.95] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.78 µs | 3.91 µs | 1.06× [0.92, 1.08] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.21 µs | 6.59 µs | 0.91× [0.83, 0.93] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.39 µs | 6.59 µs | 1.48× [1.40, 1.53] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,178/s | 3,551/s | 1.50× [1.21, 1.62] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 7,233/s | 2,805/s | 2.53× [2.33, 2.65] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 9,907/s | 2,282/s | 4.35× [3.81, 4.51] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,929,335/s | 778,060/s | 2.47× [2.23, 2.81] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 2,070,045/s | 1,131,127/s | 1.79× [1.77, 1.96] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 2,078,364/s | 1,270,161/s | 1.68× [1.54, 1.93] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 963,440/s | 505,433/s | 1.87× [1.43, 2.28] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,439,793/s | 764,017/s | 1.88× [1.62, 1.90] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,744,979/s | 844,722/s | 2.15× [2.01, 2.54] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 4,264/s | 4,393/s | 0.97× [0.85, 1.39] | 1/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 5,243/s | 2,942/s | 1.68× [1.36, 1.89] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 5,910/s | 2,404/s | 2.65× [2.09, 2.97] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 89.80 µs | 90.10 µs | 1.04× [0.92, 1.09] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 41.20 µs | 7.51 µs | 0.20× [0.14, 0.20] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 131.21 µs | 97.84 µs | 0.73× [0.66, 0.84] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 60.6 MiB | 34.5 MiB | 0.57× [0.56, 0.57] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
