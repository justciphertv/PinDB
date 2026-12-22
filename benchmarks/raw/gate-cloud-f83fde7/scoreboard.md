# Release-gate scoreboard

Commit `f83fde7`, 2026-12-22T21:44:52Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 81% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v4990 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.85 µs | 1.63 µs | 0.88× [0.84, 0.95] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.83 µs | 3.46 µs | 0.89× [0.68, 0.91] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.06 µs | 2.51 µs | 0.82× [0.80, 0.83] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.43 µs | 5.50 µs | 1.02× [0.99, 1.02] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 110.52 µs | 148.82 µs | 1.34× [1.34, 1.37] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 3.37 µs | 2.46 µs | 0.73× [0.68, 0.82] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.70 µs | 1.45 µs | 0.54× [0.47, 0.56] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 8.23 µs | 3.84 µs | 0.48× [0.44, 0.49] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 500.10 µs | 291.49 µs | 0.55× [0.47, 0.62] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 125.1 KB | 311.1 KB | 2.49× [2.49, 2.49] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 33.1 KB | 53.3 KB | 1.61× [1.60, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 6.82 µs | 3.73 µs | 0.55× [0.53, 0.59] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 11.05 µs | 4.23 µs | 0.39× [0.37, 0.41] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 9.22 µs | 3.25 µs | 0.35× [0.33, 0.38] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 12.47 µs | 6.03 µs | 0.48× [0.47, 0.51] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 131.71 µs | 136.39 µs | 1.04× [1.03, 1.05] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 15.00 µs | 6.21 µs | 0.41× [0.41, 0.42] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.65 µs | 1.45 µs | 0.51× [0.45, 0.59] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 8.20 µs | 3.89 µs | 0.49× [0.43, 0.53] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 648.58 µs | 274.77 µs | 0.46× [0.35, 0.50] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 224.4 KB | 302.3 KB | 1.35× [1.32, 1.35] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 44.7 KB | 54.2 KB | 1.21× [1.20, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.31 µs | 3.57 µs | 0.84× [0.78, 0.88] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.79 µs | 5.78 µs | 0.75× [0.73, 0.79] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.41 µs | 5.78 µs | 1.07× [1.06, 1.14] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,397/s | 3,044/s | 1.28× [0.98, 1.67] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,210/s | 2,144/s | 2.36× [2.15, 2.73] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,230/s | 2,196/s | 3.20× [3.03, 3.56] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 536,376/s | 499,895/s | 1.07× [0.98, 1.19] | 3/4 | Unresolved (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 544,362/s | 700,737/s | 0.77× [0.69, 0.84] | 0/4 | Failed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 539,843/s | 767,381/s | 0.71× [0.60, 0.82] | 0/4 | Failed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 377,680/s | 441,086/s | 0.84× [0.71, 0.91] | 0/4 | Failed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 443,626/s | 542,989/s | 0.81× [0.76, 0.85] | 0/4 | Failed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 491,502/s | 568,553/s | 0.85× [0.82, 0.94] | 0/4 | Failed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,174/s | 2,913/s | 1.07× [1.03, 1.21] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 2,920/s | 2,617/s | 1.10× [0.92, 1.35] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,017/s | 1,991/s | 1.53× [1.14, 1.61] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 18.769 ms | 90.46 µs | 0.00× [0.00, 0.01] | 0/4 | Failed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 78.75 µs | 7.22 µs | 0.09× [0.07, 0.16] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 49.5 MiB | 34.4 MiB | 0.70× [0.65, 0.71] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Failed (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Unresolved (provisional)
- **Concurrent readers:** Failed (provisional)
- **Mixed workloads:** Failed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
