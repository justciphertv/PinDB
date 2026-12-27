# Release-gate scoreboard

Commit `33bada6`, 2026-12-27T15:56:08Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 74% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.79 µs | 2.83 µs | 1.52× [0.99, 1.93] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.63 µs | 4.34 µs | 1.24× [0.65, 1.73] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.52 µs | 3.09 µs | 1.24× [0.68, 1.87] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.73 µs | 7.05 µs | 1.19× [0.75, 1.78] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 126.13 µs | 205.28 µs | 1.58× [1.42, 2.18] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 3.09 µs | 3.52 µs | 1.11× [0.89, 1.51] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.99 µs | 1.94 µs | 0.93× [0.88, 1.08] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.07 µs | 5.02 µs | 0.85× [0.70, 0.91] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 326.31 µs | 253.08 µs | 0.77× [0.68, 1.02] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.10 µs | 3.90 µs | 1.04× [0.46, 1.17] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.87 µs | 5.13 µs | 0.82× [0.78, 0.99] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.43 µs | 3.62 µs | 0.80× [0.55, 0.89] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.78 µs | 7.09 µs | 0.91× [0.90, 1.08] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 133.36 µs | 171.55 µs | 1.29× [1.25, 1.36] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.41 µs | 6.27 µs | 0.81× [0.62, 1.22] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.83 µs | 1.82 µs | 0.96× [0.82, 1.05] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.32 µs | 5.20 µs | 0.91× [0.71, 1.06] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 281.06 µs | 237.72 µs | 0.86× [0.78, 1.08] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.15 µs | 4.31 µs | 1.03× [0.61, 1.19] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.78 µs | 9.20 µs | 1.14× [0.93, 1.46] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.79 µs | 9.20 µs | 1.65× [1.50, 2.37] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,333/s | 2,977/s | 1.21× [1.04, 1.25] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,817/s | 2,535/s | 2.53× [2.10, 2.65] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,347/s | 2,277/s | 3.23× [3.01, 4.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,715,140/s | 656,440/s | 2.69× [2.32, 2.90] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,824,894/s | 955,085/s | 1.90× [1.86, 1.99] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,853,642/s | 1,071,679/s | 1.73× [1.65, 1.95] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 691,389/s | 409,483/s | 1.69× [1.64, 1.74] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,164,083/s | 674,842/s | 1.77× [1.40, 2.10] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,540,238/s | 835,801/s | 1.81× [1.73, 2.41] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,188/s | 3,050/s | 1.04× [0.87, 1.23] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,929/s | 2,136/s | 1.86× [1.62, 2.01] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,736/s | 2,204/s | 2.18× [1.88, 2.81] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 63.01 µs | 119.25 µs | 1.95× [1.09, 2.61] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 40.16 µs | 10.10 µs | 0.23× [0.18, 0.37] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 96.39 µs | 130.29 µs | 1.38× [0.78, 1.86] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 89.9 MiB | 34.5 MiB | 0.38× [0.36, 0.39] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
