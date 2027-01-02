# Release-gate scoreboard

Commit `5b68d22`, 2027-01-02T10:22:18Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 15% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 15% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.41 µs | 1.66 µs | 1.44× [0.87, 1.73] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.05 µs | 3.48 µs | 1.16× [1.04, 1.47] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.39 µs | 2.60 µs | 1.20× [0.92, 1.45] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.90 µs | 5.65 µs | 1.14× [1.07, 1.48] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 108.95 µs | 153.11 µs | 1.53× [1.32, 1.76] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.00 µs | 2.52 µs | 1.34× [1.13, 1.46] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.57 µs | 1.65 µs | 0.98× [0.89, 1.47] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.73 µs | 4.36 µs | 0.84× [0.84, 1.13] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 201.27 µs | 348.38 µs | 1.80× [1.25, 2.23] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.87 µs | 3.74 µs | 0.91× [0.85, 1.14] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.17 µs | 4.27 µs | 0.91× [0.70, 1.01] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.51 µs | 2.94 µs | 0.82× [0.72, 0.96] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.90 µs | 5.75 µs | 0.87× [0.67, 1.00] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 113.48 µs | 130.09 µs | 1.14× [0.94, 1.24] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.77 µs | 6.56 µs | 0.78× [0.72, 1.00] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.53 µs | 1.75 µs | 1.03× [0.90, 1.20] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.67 µs | 4.65 µs | 0.80× [0.67, 1.09] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 290.56 µs | 282.73 µs | 0.98× [0.84, 1.04] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.87 µs | 3.76 µs | 1.03× [0.90, 1.33] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 5.91 µs | 5.92 µs | 1.00× [0.89, 1.19] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.09 µs | 5.92 µs | 1.17× [1.14, 1.37] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,807/s | 2,260/s | 2.11× [1.73, 2.80] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,132/s | 2,181/s | 3.05× [2.51, 3.45] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,320/s | 2,191/s | 3.80× [3.07, 4.30] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,222,164/s | 478,972/s | 2.48× [1.99, 2.87] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,199,741/s | 693,252/s | 1.81× [1.61, 2.05] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,247,150/s | 723,293/s | 1.72× [1.51, 1.78] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 631,353/s | 393,824/s | 1.63× [1.38, 1.76] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 876,446/s | 539,665/s | 1.62× [1.35, 1.93] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,160,535/s | 585,708/s | 2.02× [1.64, 2.18] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,370/s | 2,919/s | 1.24× [1.07, 1.47] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,893/s | 2,008/s | 1.94× [1.30, 2.55] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,474/s | 2,019/s | 2.19× [2.11, 2.67] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 100.17 µs | 100.86 µs | 0.93× [0.89, 1.64] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 51.53 µs | 6.70 µs | 0.12× [0.10, 0.25] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 152.23 µs | 109.97 µs | 0.66× [0.61, 1.21] | 1/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 35.6 MiB | 34.6 MiB | 0.97× [0.93, 1.01] | 1/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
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
- **Memory consumption:** Unresolved (provisional)
