# Release-gate scoreboard

Commit `b7434a5`, 2026-12-26T17:30:13Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 87% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.47 µs | 1.67 µs | 1.19× [0.95, 1.42] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.19 µs | 3.58 µs | 1.12× [0.74, 1.14] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.29 µs | 2.51 µs | 1.09× [0.73, 1.18] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.90 µs | 5.52 µs | 1.14× [1.11, 1.16] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 111.52 µs | 149.51 µs | 1.34× [1.31, 1.39] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.25 µs | 2.63 µs | 1.13× [0.96, 1.28] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.79 µs | 1.50 µs | 0.54× [0.48, 0.63] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.87 µs | 3.75 µs | 0.53× [0.48, 0.58] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 441.95 µs | 285.84 µs | 0.65× [0.41, 0.77] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.56 µs | 4.18 µs | 0.92× [0.37, 0.97] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.91 µs | 4.58 µs | 0.77× [0.76, 0.79] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.79 µs | 3.48 µs | 0.73× [0.70, 0.74] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.61 µs | 6.25 µs | 0.83× [0.79, 0.84] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 121.88 µs | 137.08 µs | 1.13× [1.11, 1.14] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.75 µs | 7.07 µs | 0.81× [0.62, 0.84] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.92 µs | 1.62 µs | 0.56× [0.45, 0.78] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 7.42 µs | 4.32 µs | 0.58× [0.51, 0.64] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 485.29 µs | 333.87 µs | 0.66× [0.53, 0.93] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.31 µs | 3.50 µs | 0.82× [0.65, 0.96] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.02 µs | 5.98 µs | 0.84× [0.83, 0.90] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.26 µs | 5.98 µs | 1.38× [1.36, 1.46] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,145/s | 2,031/s | 1.33× [1.03, 1.83] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,174/s | 2,148/s | 2.38× [2.28, 2.54] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,123/s | 2,046/s | 3.39× [2.96, 3.69] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,386,122/s | 533,508/s | 2.61× [2.50, 2.82] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,422,772/s | 712,217/s | 2.01× [1.82, 2.24] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,466,711/s | 805,522/s | 1.82× [1.78, 1.95] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 725,582/s | 415,297/s | 1.75× [1.61, 1.91] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,106,104/s | 573,121/s | 1.94× [1.69, 2.34] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,314,231/s | 578,722/s | 2.27× [1.86, 2.47] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,893/s | 2,753/s | 1.02× [0.81, 1.18] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,676/s | 2,597/s | 1.42× [1.32, 1.57] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,071/s | 2,037/s | 1.96× [1.81, 2.41] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 98.35 µs | 99.65 µs | 1.05× [0.70, 1.83] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 55.60 µs | 8.81 µs | 0.18× [0.12, 0.20] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 151.73 µs | 114.30 µs | 0.83× [0.55, 1.18] | 1/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 55.8 MiB | 34.5 MiB | 0.62× [0.61, 0.64] | 0/4 | Failed (provisional) |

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
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
