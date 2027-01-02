# Release-gate scoreboard

Commit `56cd818`, 2027-01-02T01:09:47Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.21 µs | 1.83 µs | 1.46× [1.40, 1.76] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.51 µs | 3.59 µs | 1.00× [0.62, 1.17] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.47 µs | 2.68 µs | 1.08× [0.68, 1.23] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.83 µs | 5.97 µs | 1.01× [0.65, 1.06] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 131.22 µs | 157.57 µs | 1.20× [0.84, 1.24] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.16 µs | 2.86 µs | 1.24× [1.18, 1.59] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.57 µs | 1.89 µs | 1.21× [0.89, 1.30] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.43 µs | 4.29 µs | 0.80× [0.67, 0.96] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 237.43 µs | 316.51 µs | 1.39× [1.10, 2.01] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.52 µs | 4.40 µs | 0.96× [0.81, 1.06] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.50 µs | 5.29 µs | 0.95× [0.62, 1.10] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.23 µs | 3.82 µs | 0.89× [0.70, 1.00] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.33 µs | 6.62 µs | 0.89× [0.67, 1.02] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 132.56 µs | 144.30 µs | 1.06× [0.76, 1.14] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.95 µs | 7.50 µs | 0.81× [0.73, 0.91] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.44 µs | 1.72 µs | 1.21× [1.09, 1.38] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.04 µs | 4.80 µs | 0.93× [0.82, 1.03] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 260.74 µs | 286.52 µs | 1.13× [0.88, 1.18] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.82 µs | 3.68 µs | 0.97× [0.95, 1.13] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.49 µs | 6.23 µs | 0.74× [0.68, 0.88] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.42 µs | 6.23 µs | 1.15× [1.07, 1.49] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,592/s | 2,650/s | 1.90× [1.40, 2.39] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,288/s | 2,007/s | 2.96× [2.83, 3.42] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,129/s | 2,065/s | 3.82× [3.45, 4.05] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,275,830/s | 493,438/s | 2.63× [2.30, 2.72] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,301,497/s | 645,490/s | 2.02× [1.86, 2.18] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,296,178/s | 735,055/s | 1.76× [1.72, 1.96] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 560,378/s | 370,617/s | 1.51× [1.25, 2.40] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 979,303/s | 480,352/s | 1.97× [1.89, 2.55] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,103,247/s | 541,179/s | 2.13× [1.91, 2.20] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,498/s | 2,704/s | 1.20× [1.16, 1.94] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,682/s | 2,059/s | 2.27× [1.59, 2.67] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,340/s | 1,894/s | 2.36× [2.00, 2.68] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 123.99 µs | 97.90 µs | 0.79× [0.61, 1.06] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 60.94 µs | 6.56 µs | 0.11× [0.08, 0.25] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 183.71 µs | 105.88 µs | 0.59× [0.44, 0.78] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 34.6 MiB | 34.5 MiB | 1.00× [0.94, 1.00] | 2/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Unresolved (provisional)
