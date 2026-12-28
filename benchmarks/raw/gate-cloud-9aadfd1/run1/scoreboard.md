# Release-gate scoreboard

Commit `9aadfd1`, 2026-12-28T05:46:28Z. Intel(R) Xeon(R) Processor @ 2.80GHz, 4 CPUs, ext4 on /dev/vda with 52% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.56 µs | 2.52 µs | 1.63× [1.48, 1.73] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 4.85 µs | 5.37 µs | 1.11× [1.08, 1.14] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.44 µs | 4.01 µs | 1.16× [1.14, 1.22] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 7.58 µs | 8.37 µs | 1.10× [1.06, 1.13] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 163.54 µs | 224.01 µs | 1.37× [1.36, 1.39] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.92 µs | 3.58 µs | 1.27× [1.12, 1.34] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.22 µs | 1.75 µs | 0.77× [0.73, 0.87] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.34 µs | 4.49 µs | 0.72× [0.64, 0.75] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 427.94 µs | 336.51 µs | 0.75× [0.58, 1.31] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.97 µs | 4.97 µs | 1.00× [0.94, 1.03] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.33 µs | 6.57 µs | 0.90× [0.86, 0.92] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.69 µs | 4.88 µs | 0.85× [0.83, 0.88] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 9.75 µs | 8.99 µs | 0.93× [0.91, 0.95] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 169.71 µs | 206.61 µs | 1.22× [1.20, 1.23] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.98 µs | 8.73 µs | 0.87× [0.86, 0.90] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.33 µs | 1.77 µs | 0.76× [0.65, 1.00] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.88 µs | 4.89 µs | 0.71× [0.66, 0.82] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 404.03 µs | 307.69 µs | 0.73× [0.68, 0.94] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.99 µs | 6.01 µs | 1.19× [1.15, 1.23] | 4/4 | Passed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 9.58 µs | 8.77 µs | 0.92× [0.88, 0.94] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 6.49 µs | 8.77 µs | 1.35× [1.32, 1.38] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 2,989/s | 1,988/s | 1.51× [1.45, 1.61] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 4,909/s | 2,035/s | 2.27× [2.13, 2.45] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 6,880/s | 2,189/s | 3.14× [2.92, 3.17] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,622,216/s | 615,136/s | 2.62× [2.51, 3.10] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,715,422/s | 794,586/s | 2.23× [2.08, 2.37] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,809,484/s | 863,160/s | 2.11× [1.99, 2.19] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 651,694/s | 381,121/s | 1.77× [1.50, 2.60] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,412,120/s | 581,985/s | 2.41× [2.06, 2.46] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,514,647/s | 638,748/s | 2.33× [2.07, 2.54] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,454/s | 2,772/s | 0.91× [0.74, 1.11] | 1/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,215/s | 2,048/s | 1.57× [1.55, 1.72] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,358/s | 2,083/s | 2.04× [1.94, 2.54] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 92.19 µs | 155.90 µs | 1.75× [1.44, 1.84] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 40.06 µs | 12.40 µs | 0.31× [0.27, 0.34] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 133.44 µs | 171.09 µs | 1.32× [1.03, 1.37] | 4/4 | Passed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 57.1 MiB | 34.4 MiB | 0.60× [0.60, 0.61] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Passed (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
