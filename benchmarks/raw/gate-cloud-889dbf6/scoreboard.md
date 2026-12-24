# Release-gate scoreboard

Commit `889dbf6`, 2026-12-24T17:58:10Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 65% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.26 µs | 2.05 µs | 1.62× [1.04, 1.75] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.14 µs | 3.44 µs | 1.10× [1.02, 1.13] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.27 µs | 2.56 µs | 1.16× [1.07, 1.36] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.04 µs | 5.37 µs | 1.06× [1.04, 1.16] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 110.54 µs | 150.16 µs | 1.33× [0.96, 1.44] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.62 µs | 2.52 µs | 0.92× [0.86, 1.04] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 3.20 µs | 1.97 µs | 0.60× [0.54, 0.76] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 7.37 µs | 4.88 µs | 0.62× [0.55, 0.71] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 511.90 µs | 373.49 µs | 0.76× [0.51, 1.04] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 6.13 µs | 3.66 µs | 0.60× [0.50, 0.73] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 9.83 µs | 4.25 µs | 0.43× [0.31, 0.56] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 7.97 µs | 3.18 µs | 0.40× [0.29, 0.61] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 11.24 µs | 5.97 µs | 0.53× [0.38, 0.82] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 130.64 µs | 136.03 µs | 1.05× [0.75, 1.63] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 13.09 µs | 6.44 µs | 0.50× [0.39, 0.57] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 3.48 µs | 1.73 µs | 0.47× [0.43, 0.68] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 8.29 µs | 4.30 µs | 0.51× [0.46, 0.61] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 594.05 µs | 348.95 µs | 0.57× [0.41, 0.74] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.96 µs | 3.66 µs | 0.89× [0.69, 1.00] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.72 µs | 5.89 µs | 0.90× [0.78, 0.93] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.45 µs | 5.89 µs | 1.32× [1.23, 1.41] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 2,967/s | 1,972/s | 1.59× [1.06, 1.73] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 4,524/s | 1,883/s | 2.28× [1.66, 2.72] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 6,627/s | 2,176/s | 3.13× [2.34, 3.64] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,284,663/s | 522,526/s | 2.42× [1.48, 2.84] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,388,654/s | 742,291/s | 1.90× [1.55, 2.03] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,388,319/s | 798,769/s | 1.74× [1.54, 1.86] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 621,386/s | 399,768/s | 1.65× [1.33, 1.80] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 974,774/s | 547,248/s | 1.84× [1.28, 1.95] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,156,029/s | 583,718/s | 2.04× [1.65, 2.10] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,581/s | 2,667/s | 1.14× [0.51, 1.17] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,037/s | 1,906/s | 1.54× [1.07, 1.85] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,656/s | 1,847/s | 1.91× [1.83, 2.18] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 224.88 µs | 102.33 µs | 0.41× [0.33, 0.58] | 0/4 | Failed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 65.30 µs | 6.75 µs | 0.10× [0.08, 0.11] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 81.0 MiB | 34.5 MiB | 0.43× [0.42, 0.43] | 0/4 | Failed (provisional) |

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
