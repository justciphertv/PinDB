# Release-gate scoreboard

Commit `2a69f34`, 2026-12-29T02:41:12Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 52% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.20 µs | 1.78 µs | 1.50× [1.10, 1.74] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.46 µs | 3.89 µs | 1.14× [1.09, 1.17] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.42 µs | 2.81 µs | 1.16× [1.08, 1.17] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.33 µs | 6.31 µs | 1.19× [1.15, 1.21] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 121.17 µs | 180.92 µs | 1.51× [1.41, 1.60] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.01 µs | 2.56 µs | 1.27× [1.23, 1.32] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.34 µs | 1.32 µs | 1.02× [0.87, 1.13] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.24 µs | 3.42 µs | 0.81× [0.80, 0.92] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 163.64 µs | 185.33 µs | 1.17× [1.00, 1.28] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.48 µs | 3.53 µs | 0.99× [0.73, 1.04] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.13 µs | 4.59 µs | 0.88× [0.51, 0.90] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.99 µs | 3.28 µs | 0.82× [0.50, 0.83] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.74 µs | 6.52 µs | 0.96× [0.54, 0.98] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 124.77 µs | 167.36 µs | 1.34× [1.27, 1.34] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 6.77 µs | 5.48 µs | 0.78× [0.58, 0.83] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.36 µs | 1.29 µs | 0.97× [0.92, 0.99] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.49 µs | 3.92 µs | 0.83× [0.69, 0.88] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 237.51 µs | 185.49 µs | 0.77× [0.67, 0.84] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.03 µs | 4.06 µs | 0.99× [0.95, 1.02] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.45 µs | 6.87 µs | 0.91× [0.90, 0.96] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.44 µs | 6.87 µs | 1.52× [1.47, 1.61] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 6,998/s | 3,684/s | 1.95× [1.55, 2.13] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 9,165/s | 2,807/s | 3.27× [3.00, 3.65] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 11,857/s | 2,553/s | 4.68× [3.95, 5.02] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 2,150,983/s | 712,322/s | 2.90× [2.66, 3.10] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,992,684/s | 1,055,425/s | 2.00× [1.81, 2.27] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 2,101,518/s | 1,204,734/s | 1.72× [1.71, 1.78] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 759,401/s | 512,703/s | 1.51× [1.27, 1.86] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,512,045/s | 727,716/s | 2.01× [1.69, 2.64] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,674,912/s | 815,729/s | 2.08× [1.88, 2.11] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 5,470/s | 4,175/s | 1.31× [1.12, 1.85] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 5,883/s | 3,504/s | 1.74× [1.64, 1.89] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 7,235/s | 2,412/s | 3.08× [2.45, 3.56] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 58.73 µs | 94.51 µs | 1.69× [1.45, 1.80] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 34.81 µs | 6.87 µs | 0.19× [0.17, 0.22] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 98.28 µs | 103.27 µs | 1.09× [0.96, 1.16] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 59.2 MiB | 34.4 MiB | 0.58× [0.57, 0.63] | 0/4 | Failed (provisional) |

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
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
