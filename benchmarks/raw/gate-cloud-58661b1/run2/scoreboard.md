# Release-gate scoreboard

Commit `58661b1`, 2026-12-27T23:24:21Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 53% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.14 µs | 1.62 µs | 1.42× [1.40, 1.48] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.26 µs | 3.80 µs | 1.16× [1.00, 1.22] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.32 µs | 2.71 µs | 1.17× [1.09, 1.23] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.44 µs | 6.17 µs | 1.14× [1.05, 1.21] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 117.29 µs | 175.21 µs | 1.51× [1.40, 1.55] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 1.93 µs | 2.35 µs | 1.22× [1.20, 1.23] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.52 µs | 1.38 µs | 0.91× [0.46, 1.43] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.27 µs | 3.87 µs | 0.91× [0.71, 1.10] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 296.06 µs | 179.92 µs | 0.65× [0.53, 0.75] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.36 µs | 3.55 µs | 1.08× [0.94, 1.18] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.77 µs | 4.35 µs | 0.91× [0.89, 0.94] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.77 µs | 3.17 µs | 0.84× [0.79, 0.87] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.52 µs | 6.34 µs | 0.98× [0.85, 1.10] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 123.49 µs | 157.35 µs | 1.29× [1.23, 1.31] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 6.31 µs | 5.33 µs | 0.83× [0.82, 0.88] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.48 µs | 1.26 µs | 0.83× [0.73, 0.93] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.57 µs | 3.90 µs | 0.86× [0.71, 0.86] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 230.02 µs | 183.40 µs | 0.81× [0.63, 0.89] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.80 µs | 3.85 µs | 1.02× [1.01, 1.03] | 4/4 | Passed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.07 µs | 6.77 µs | 0.95× [0.93, 1.36] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.26 µs | 6.77 µs | 1.57× [1.55, 2.29] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,920/s | 3,512/s | 1.46× [1.38, 1.72] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 7,384/s | 3,095/s | 2.68× [1.81, 3.27] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 10,015/s | 2,340/s | 4.40× [3.53, 4.73] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 2,196,393/s | 774,042/s | 2.82× [2.44, 3.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 2,067,907/s | 1,071,675/s | 2.01× [1.54, 2.36] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 2,133,442/s | 1,206,052/s | 1.77× [1.69, 1.87] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 911,510/s | 555,007/s | 1.63× [1.32, 1.93] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,291,565/s | 714,695/s | 1.79× [1.75, 2.78] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,697,350/s | 895,851/s | 1.89× [1.81, 2.00] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 4,203/s | 4,088/s | 1.11× [0.92, 1.62] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 5,388/s | 3,188/s | 1.75× [1.45, 1.88] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 6,798/s | 2,296/s | 3.09× [2.20, 3.30] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 73.00 µs | 91.74 µs | 1.29× [1.10, 2.08] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 33.02 µs | 6.24 µs | 0.20× [0.16, 0.32] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 105.53 µs | 97.98 µs | 0.95× [0.80, 1.56] | 2/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 58.5 MiB | 34.4 MiB | 0.59× [0.57, 0.60] | 0/4 | Failed (provisional) |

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
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
