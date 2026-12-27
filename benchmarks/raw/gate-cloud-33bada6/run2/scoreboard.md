# Release-gate scoreboard

Commit `33bada6`, 2026-12-27T16:00:51Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 74% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.42 µs | 2.33 µs | 1.53× [1.04, 2.43] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.63 µs | 4.14 µs | 1.12× [1.04, 1.19] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.50 µs | 3.15 µs | 1.15× [1.12, 1.38] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 6.04 µs | 6.82 µs | 1.16× [0.71, 1.47] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 143.32 µs | 194.56 µs | 1.36× [0.95, 2.03] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.64 µs | 3.88 µs | 1.38× [0.95, 1.88] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.31 µs | 1.60 µs | 0.75× [0.59, 0.77] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.64 µs | 4.82 µs | 0.72× [0.65, 0.94] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 311.89 µs | 243.22 µs | 0.74× [0.66, 0.90] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.35 µs | 3.59 µs | 0.83× [0.76, 1.01] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.78 µs | 4.55 µs | 0.60× [0.51, 0.68] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.78 µs | 3.50 µs | 0.77× [0.52, 0.80] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.61 µs | 6.82 µs | 0.91× [0.57, 0.94] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 142.46 µs | 170.72 µs | 1.24× [0.81, 1.65] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.78 µs | 5.88 µs | 0.67× [0.63, 0.74] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.15 µs | 1.81 µs | 0.81× [0.68, 0.92] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.41 µs | 4.97 µs | 0.78× [0.66, 0.96] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 325.94 µs | 193.40 µs | 0.61× [0.53, 0.69] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.68 µs | 4.23 µs | 0.96× [0.70, 1.24] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.40 µs | 8.56 µs | 1.01× [0.61, 1.40] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.09 µs | 8.56 µs | 1.69× [0.98, 2.15] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,965/s | 3,051/s | 1.27× [1.10, 2.45] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,848/s | 2,348/s | 2.40× [2.19, 2.81] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,533/s | 2,193/s | 3.42× [3.24, 3.58] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,712,533/s | 662,347/s | 2.61× [2.33, 2.79] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,759,945/s | 986,080/s | 1.80× [1.61, 2.11] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,840,983/s | 1,077,280/s | 1.72× [1.46, 2.19] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 639,635/s | 444,713/s | 1.40× [0.96, 1.80] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,138,942/s | 633,327/s | 1.82× [1.47, 2.40] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,561,146/s | 780,570/s | 1.95× [1.62, 2.09] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,870/s | 3,142/s | 0.96× [0.91, 1.09] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,064/s | 2,368/s | 1.72× [1.62, 1.85] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,930/s | 2,080/s | 2.39× [1.90, 2.60] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 88.24 µs | 160.19 µs | 1.82× [1.66, 1.93] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 48.67 µs | 12.04 µs | 0.25× [0.23, 0.27] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 142.30 µs | 172.38 µs | 1.22× [1.15, 1.34] | 4/4 | Passed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 91.5 MiB | 34.4 MiB | 0.38× [0.36, 0.40] | 0/4 | Failed (provisional) |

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
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
