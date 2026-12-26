# Release-gate scoreboard

Commit `2d25788`, 2026-12-26T18:07:33Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 85% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2 --commit-flushes 1`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.43 µs | 1.87 µs | 1.31× [0.95, 1.80] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.11 µs | 4.36 µs | 1.18× [0.98, 1.65] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.26 µs | 3.10 µs | 1.17× [1.02, 1.68] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.99 µs | 5.69 µs | 1.13× [0.71, 1.65] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 113.88 µs | 153.78 µs | 1.35× [0.89, 1.91] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.28 µs | 2.81 µs | 1.14× [0.92, 1.40] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 3.01 µs | 1.89 µs | 0.63× [0.57, 0.78] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 7.62 µs | 4.36 µs | 0.57× [0.52, 0.65] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 511.17 µs | 318.07 µs | 0.60× [0.46, 0.73] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.71 µs | 4.01 µs | 0.83× [0.62, 0.96] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 6.23 µs | 4.69 µs | 0.73× [0.41, 0.93] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.01 µs | 3.52 µs | 0.69× [0.44, 0.75] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.20 µs | 6.46 µs | 0.80× [0.43, 0.86] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 153.94 µs | 136.60 µs | 0.92× [0.53, 1.13] | 2/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.17 µs | 7.01 µs | 0.77× [0.56, 0.82] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.67 µs | 1.67 µs | 0.62× [0.49, 0.72] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 7.99 µs | 4.51 µs | 0.57× [0.45, 0.67] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 440.60 µs | 304.07 µs | 0.69× [0.58, 0.73] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 5.24 µs | 3.74 µs | 0.75× [0.52, 1.78] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.86 µs | 5.83 µs | 0.84× [0.60, 0.87] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.18 µs | 5.83 µs | 1.38× [0.99, 1.45] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,924/s | 2,497/s | 1.57× [1.27, 1.78] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,551/s | 1,979/s | 2.83× [2.58, 2.98] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 6,588/s | 2,186/s | 3.03× [2.82, 3.20] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,359,218/s | 490,255/s | 2.91× [2.48, 3.27] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,359,340/s | 682,678/s | 1.95× [1.88, 2.11] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,409,353/s | 757,786/s | 1.87× [1.74, 1.98] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 638,796/s | 367,903/s | 1.71× [1.40, 1.94] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,012,115/s | 552,064/s | 1.80× [1.37, 2.16] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,166,152/s | 563,607/s | 2.11× [1.96, 2.18] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,440/s | 2,776/s | 1.20× [1.12, 1.40] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,849/s | 2,578/s | 1.55× [1.29, 2.32] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,153/s | 1,986/s | 2.13× [1.89, 2.28] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 106.73 µs | 87.47 µs | 0.84× [0.57, 1.43] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 61.32 µs | 6.03 µs | 0.10× [0.08, 0.18] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 174.51 µs | 92.96 µs | 0.56× [0.40, 0.89] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 55.7 MiB | 34.6 MiB | 0.62× [0.61, 0.62] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
