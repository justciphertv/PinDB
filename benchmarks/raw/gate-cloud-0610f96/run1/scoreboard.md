# Release-gate scoreboard

Commit `0610f96`, 2026-12-31T18:22:39Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 37% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5836 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.73 µs | 2.76 µs | 1.55× [1.36, 1.70] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 6.80 µs | 6.29 µs | 0.95× [0.86, 1.00] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 4.61 µs | 4.53 µs | 1.02× [0.94, 1.05] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 11.13 µs | 9.82 µs | 0.94× [0.85, 1.00] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 211.15 µs | 260.31 µs | 1.24× [1.16, 1.99] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 3.20 µs | 3.83 µs | 1.18× [1.02, 1.45] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.07 µs | 2.20 µs | 1.16× [0.79, 1.50] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.87 µs | 5.65 µs | 1.12× [0.74, 1.20] | 3/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 254.56 µs | 345.82 µs | 1.46× [1.02, 1.66] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 6.04 µs | 4.85 µs | 0.79× [0.26, 0.99] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 8.77 µs | 6.38 µs | 0.65× [0.54, 0.85] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 6.29 µs | 4.37 µs | 0.69× [0.51, 0.93] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 12.10 µs | 10.17 µs | 0.83× [0.52, 0.94] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 220.73 µs | 214.53 µs | 0.97× [0.74, 1.10] | 2/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 11.14 µs | 7.72 µs | 0.67× [0.59, 0.84] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.26 µs | 2.18 µs | 0.84× [0.73, 1.37] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.02 µs | 5.73 µs | 0.95× [0.76, 1.10] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 278.78 µs | 313.12 µs | 1.12× [1.00, 1.36] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 6.18 µs | 6.47 µs | 1.04× [0.96, 1.33] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 9.06 µs | 8.19 µs | 0.92× [0.76, 1.05] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.40 µs | 8.19 µs | 1.48× [1.30, 1.88] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,770/s | 1,996/s | 2.09× [1.71, 2.55] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,185/s | 1,985/s | 3.29× [2.62, 3.43] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,080/s | 2,181/s | 4.09× [3.20, 4.34] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,682,028/s | 658,794/s | 2.59× [2.36, 2.73] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,674,554/s | 974,642/s | 1.74× [1.60, 2.01] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,747,216/s | 972,234/s | 1.73× [1.48, 1.98] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 666,547/s | 376,469/s | 1.83× [1.12, 2.35] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 952,655/s | 642,166/s | 1.42× [1.33, 1.66] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,255,773/s | 709,093/s | 1.81× [1.59, 1.96] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,902/s | 2,680/s | 1.46× [1.29, 3.05] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,596/s | 1,962/s | 1.92× [1.40, 2.12] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,565/s | 1,742/s | 2.77× [2.15, 2.94] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 120.15 µs | 141.41 µs | 1.13× [0.84, 2.36] | 2/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 49.05 µs | 10.48 µs | 0.21× [0.14, 0.41] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 174.84 µs | 154.08 µs | 0.87× [0.63, 1.64] | 2/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 49.5 MiB | 34.5 MiB | 0.70× [0.66, 0.75] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Passed (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
