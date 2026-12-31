# Release-gate scoreboard

Commit `0610f96`, 2026-12-31T18:31:16Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 37% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5836 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.63 µs | 2.27 µs | 1.50× [1.29, 1.77] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 4.27 µs | 4.09 µs | 0.96× [0.75, 1.04] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 4.26 µs | 3.00 µs | 0.79× [0.65, 1.06] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 10.06 µs | 7.41 µs | 0.85× [0.64, 0.91] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 210.18 µs | 211.54 µs | 1.18× [0.84, 1.24] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.00 µs | 2.83 µs | 1.37× [1.18, 1.47] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.95 µs | 1.90 µs | 0.83× [0.79, 1.32] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.79 µs | 5.14 µs | 0.84× [0.83, 1.03] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 280.19 µs | 337.18 µs | 1.23× [1.08, 1.26] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.53 µs | 4.83 µs | 1.00× [0.86, 1.42] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.82 µs | 6.87 µs | 1.14× [0.83, 1.38] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.75 µs | 5.13 µs | 1.21× [1.01, 1.44] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.84 µs | 9.60 µs | 1.22× [1.05, 1.34] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 143.45 µs | 236.54 µs | 1.42× [1.05, 1.73] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.06 µs | 7.66 µs | 0.85× [0.72, 1.10] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.82 µs | 1.55 µs | 1.09× [0.57, 1.25] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.43 µs | 5.44 µs | 0.95× [0.59, 1.09] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 333.74 µs | 344.71 µs | 1.03× [0.77, 1.50] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 6.57 µs | 4.47 µs | 0.68× [0.63, 1.51] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.19 µs | 9.66 µs | 1.13× [0.87, 1.22] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.78 µs | 9.66 µs | 1.99× [1.50, 2.14] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,358/s | 1,928/s | 2.21× [2.15, 3.26] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,120/s | 1,990/s | 3.25× [2.90, 3.61] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,616/s | 2,108/s | 3.58× [3.48, 4.76] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,583,824/s | 610,133/s | 2.70× [2.39, 2.83] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,794,958/s | 923,435/s | 1.94× [1.60, 2.04] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,754,758/s | 1,113,388/s | 1.61× [1.57, 1.69] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 689,999/s | 428,037/s | 1.73× [1.44, 2.02] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,206,758/s | 670,795/s | 1.74× [1.61, 2.19] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,477,849/s | 775,212/s | 2.00× [1.69, 2.24] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,432/s | 2,436/s | 1.52× [1.19, 1.61] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,810/s | 1,940/s | 2.00× [1.80, 2.16] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,569/s | 1,788/s | 2.55× [2.40, 2.86] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 114.75 µs | 153.78 µs | 1.31× [1.20, 1.38] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 48.27 µs | 11.32 µs | 0.23× [0.19, 0.28] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 174.58 µs | 165.84 µs | 0.95× [0.85, 1.07] | 1/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 51.3 MiB | 34.5 MiB | 0.67× [0.63, 0.68] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
