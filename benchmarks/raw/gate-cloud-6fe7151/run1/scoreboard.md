# Release-gate scoreboard

Commit `6fe7151`, 2026-12-31T16:00:02Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 46% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5836 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.74 µs | 2.40 µs | 1.36× [1.16, 2.04] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 6.01 µs | 5.90 µs | 1.02× [0.70, 1.63] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.91 µs | 4.53 µs | 1.11× [0.82, 1.66] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 7.89 µs | 8.71 µs | 1.05× [0.91, 1.48] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 186.48 µs | 246.72 µs | 1.25× [0.94, 1.60] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.88 µs | 3.88 µs | 1.39× [0.87, 1.73] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.12 µs | 2.25 µs | 0.90× [0.49, 1.32] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.04 µs | 5.54 µs | 0.86× [0.64, 1.14] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 261.55 µs | 359.09 µs | 1.37× [1.07, 1.39] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.41 µs | 5.32 µs | 0.95× [0.75, 1.07] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 9.09 µs | 6.75 µs | 0.77× [0.63, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 6.81 µs | 5.49 µs | 0.81× [0.79, 1.00] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 11.93 µs | 10.03 µs | 0.85× [0.80, 0.87] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 199.96 µs | 232.60 µs | 1.21× [0.96, 1.30] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 10.75 µs | 7.66 µs | 0.71× [0.69, 0.75] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.26 µs | 2.27 µs | 1.05× [0.71, 1.33] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 7.31 µs | 5.90 µs | 0.81× [0.69, 0.93] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 361.73 µs | 394.06 µs | 1.10× [0.50, 1.40] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 6.58 µs | 5.40 µs | 0.82× [0.73, 1.28] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 9.10 µs | 9.84 µs | 1.02× [0.91, 1.16] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 6.33 µs | 9.84 µs | 1.53× [1.39, 1.93] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,538/s | 1,936/s | 1.82× [1.27, 2.52] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,423/s | 1,748/s | 3.23× [2.67, 4.30] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 6,633/s | 1,756/s | 3.57× [3.21, 6.11] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,675,634/s | 641,323/s | 2.57× [2.15, 2.72] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,595,108/s | 870,069/s | 1.78× [1.61, 1.99] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,659,183/s | 1,052,312/s | 1.53× [1.41, 1.86] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 645,707/s | 409,381/s | 1.58× [1.45, 1.67] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 960,426/s | 673,000/s | 1.54× [1.35, 1.76] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,282,867/s | 746,782/s | 1.68× [1.39, 2.00] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,345/s | 2,070/s | 1.61× [1.15, 1.74] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,924/s | 1,519/s | 2.61× [1.69, 2.93] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,449/s | 1,570/s | 3.06× [2.33, 3.55] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 89.04 µs | 163.50 µs | 1.88× [1.43, 2.12] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 53.03 µs | 12.36 µs | 0.24× [0.20, 0.31] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 142.65 µs | 174.82 µs | 1.27× [1.03, 1.46] | 4/4 | Passed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 58.5 MiB | 34.6 MiB | 0.59× [0.58, 0.62] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
