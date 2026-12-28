# Release-gate scoreboard

Commit `9aadfd1`, 2026-12-28T05:51:50Z. Intel(R) Xeon(R) Processor @ 2.80GHz, 4 CPUs, ext4 on /dev/vda with 52% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.58 µs | 2.57 µs | 1.59× [1.29, 1.70] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 4.82 µs | 5.42 µs | 1.13× [1.11, 1.18] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.26 µs | 4.05 µs | 1.23× [1.22, 1.37] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 7.71 µs | 8.43 µs | 1.10× [1.08, 1.28] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 163.55 µs | 223.99 µs | 1.37× [1.36, 1.72] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.89 µs | 3.54 µs | 1.25× [1.16, 1.32] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.46 µs | 1.62 µs | 0.67× [0.58, 0.75] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.85 µs | 4.31 µs | 0.65× [0.57, 0.68] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 447.79 µs | 260.73 µs | 0.56× [0.54, 0.68] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.00 µs | 5.14 µs | 1.03× [0.98, 1.11] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.22 µs | 6.42 µs | 0.89× [0.87, 0.91] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.79 µs | 4.66 µs | 0.81× [0.78, 0.84] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 10.05 µs | 8.96 µs | 0.90× [0.87, 0.92] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 170.03 µs | 205.64 µs | 1.21× [1.20, 1.22] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 10.02 µs | 8.56 µs | 0.86× [0.82, 0.91] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.32 µs | 1.67 µs | 0.71× [0.68, 0.81] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.71 µs | 4.54 µs | 0.70× [0.63, 0.74] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 396.89 µs | 255.84 µs | 0.67× [0.47, 0.73] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.99 µs | 5.94 µs | 1.19× [0.98, 1.22] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 9.58 µs | 8.63 µs | 0.90× [0.90, 0.93] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 6.35 µs | 8.63 µs | 1.37× [1.33, 1.43] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,001/s | 2,394/s | 1.33× [0.94, 1.69] | 2/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,064/s | 2,330/s | 2.22× [2.11, 2.50] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,676/s | 2,199/s | 3.29× [3.03, 3.73] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,859,992/s | 613,806/s | 3.00× [2.52, 5.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,786,466/s | 768,194/s | 2.29× [2.19, 2.52] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,801,491/s | 856,544/s | 2.10× [1.85, 2.24] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 858,849/s | 403,578/s | 2.14× [2.07, 2.30] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,358,342/s | 578,044/s | 2.45× [1.98, 2.73] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,711,436/s | 643,513/s | 2.67× [2.21, 2.89] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,669/s | 2,926/s | 1.00× [0.90, 1.16] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,299/s | 2,047/s | 1.61× [1.56, 1.86] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,420/s | 1,892/s | 2.19× [2.03, 3.07] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 85.48 µs | 167.21 µs | 1.95× [1.73, 2.26] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 39.87 µs | 13.50 µs | 0.35× [0.31, 0.37] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 129.14 µs | 181.85 µs | 1.43× [1.22, 1.64] | 4/4 | Passed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 59.3 MiB | 34.4 MiB | 0.58× [0.54, 0.61] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Unresolved (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
