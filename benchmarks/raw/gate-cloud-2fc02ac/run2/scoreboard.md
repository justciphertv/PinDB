# Release-gate scoreboard

Commit `2fc02ac`, 2026-12-25T07:16:36Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 58% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.79 µs | 2.16 µs | 1.17× [0.79, 1.76] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.76 µs | 3.71 µs | 0.96× [0.77, 1.92] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.75 µs | 2.65 µs | 1.01× [0.60, 1.26] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.73 µs | 5.63 µs | 1.09× [0.62, 1.19] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 123.63 µs | 150.08 µs | 1.32× [0.81, 1.33] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 3.19 µs | 3.69 µs | 1.09× [0.97, 1.35] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 3.64 µs | 1.94 µs | 0.56× [0.42, 0.67] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 9.41 µs | 4.88 µs | 0.50× [0.47, 0.59] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 642.71 µs | 370.84 µs | 0.59× [0.37, 0.99] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.67 µs | 4.96 µs | 0.90× [0.82, 0.96] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.62 µs | 5.81 µs | 0.75× [0.70, 0.90] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 6.62 µs | 4.54 µs | 0.68× [0.60, 0.83] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 9.80 µs | 7.53 µs | 0.77× [0.74, 0.92] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 134.38 µs | 147.54 µs | 1.15× [1.00, 1.25] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 11.78 µs | 8.97 µs | 0.75× [0.70, 0.84] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 3.77 µs | 2.07 µs | 0.56× [0.49, 0.57] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 9.54 µs | 5.32 µs | 0.53× [0.49, 0.62] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 635.23 µs | 396.57 µs | 0.67× [0.53, 0.73] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.38 µs | 4.06 µs | 1.00× [0.82, 1.17] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.35 µs | 6.13 µs | 0.76× [0.69, 0.93] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.01 µs | 6.13 µs | 1.29× [1.13, 1.41] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 2,682/s | 1,894/s | 1.42× [1.14, 1.63] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 3,708/s | 1,483/s | 2.30× [2.09, 3.39] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 5,106/s | 1,863/s | 3.02× [2.25, 3.35] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,231,445/s | 542,874/s | 2.26× [2.22, 2.28] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,173,074/s | 703,080/s | 1.81× [1.50, 2.02] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,228,355/s | 726,971/s | 1.69× [1.62, 1.76] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 568,690/s | 344,011/s | 1.70× [1.56, 1.81] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 907,091/s | 526,747/s | 1.70× [1.57, 2.12] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,043,648/s | 545,918/s | 1.84× [1.67, 2.30] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,197/s | 2,142/s | 0.98× [0.93, 1.68] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 2,570/s | 1,766/s | 1.50× [1.39, 1.83] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,381/s | 1,588/s | 2.19× [2.10, 2.36] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 89.96 µs | 98.60 µs | 1.07× [0.93, 1.43] | 2/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 54.46 µs | 8.52 µs | 0.14× [0.13, 0.19] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 142.76 µs | 106.40 µs | 0.73× [0.64, 0.98] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 54.4 MiB | 34.5 MiB | 0.63× [0.62, 0.65] | 0/4 | Failed (provisional) |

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
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
