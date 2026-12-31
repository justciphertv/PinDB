# Release-gate scoreboard

Commit `6fe7151`, 2026-12-31T16:05:47Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 46% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5836 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.82 µs | 2.83 µs | 1.55× [1.50, 1.66] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 5.63 µs | 6.06 µs | 1.08× [0.93, 1.26] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 4.25 µs | 4.61 µs | 1.37× [1.02, 1.78] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 7.80 µs | 9.58 µs | 1.23× [0.98, 1.56] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 188.81 µs | 259.01 µs | 1.37× [1.29, 1.70] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 3.21 µs | 3.93 µs | 1.22× [1.19, 1.45] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.42 µs | 2.89 µs | 1.12× [0.94, 1.35] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.55 µs | 5.79 µs | 0.84× [0.80, 1.14] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 328.44 µs | 506.72 µs | 1.54× [1.03, 2.00] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.61 µs | 4.69 µs | 0.82× [0.77, 0.87] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 8.00 µs | 6.22 µs | 0.80× [0.55, 1.03] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.94 µs | 5.47 µs | 0.88× [0.60, 1.03] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 10.55 µs | 9.59 µs | 0.91× [0.63, 1.02] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 197.69 µs | 213.77 µs | 1.14× [1.04, 1.20] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.45 µs | 7.58 µs | 0.82× [0.68, 1.12] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.49 µs | 2.25 µs | 0.89× [0.61, 1.34] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 7.71 µs | 5.90 µs | 0.76× [0.70, 0.91] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 456.11 µs | 469.82 µs | 1.02× [0.67, 1.38] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 6.46 µs | 6.40 µs | 0.99× [0.93, 1.04] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 11.44 µs | 10.10 µs | 0.89× [0.84, 0.91] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 7.06 µs | 10.10 µs | 1.42× [1.35, 1.46] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,430/s | 1,909/s | 1.90× [1.64, 2.32] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 4,156/s | 1,497/s | 2.70× [1.83, 3.38] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 5,320/s | 2,055/s | 2.41× [1.74, 3.93] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,547,001/s | 597,109/s | 2.60× [1.53, 3.17] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,537,294/s | 891,078/s | 1.75× [1.44, 1.88] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,588,500/s | 1,042,384/s | 1.52× [1.43, 1.62] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 697,747/s | 437,449/s | 1.62× [1.36, 1.76] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 932,720/s | 649,881/s | 1.44× [1.20, 1.71] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,285,370/s | 755,804/s | 1.74× [1.43, 1.82] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,322/s | 1,974/s | 1.16× [0.64, 1.54] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 2,335/s | 1,649/s | 1.50× [0.88, 2.13] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,771/s | 1,590/s | 2.16× [1.62, 4.63] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 93.69 µs | 162.03 µs | 1.78× [1.13, 2.02] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 57.13 µs | 13.98 µs | 0.26× [0.19, 0.33] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 148.99 µs | 178.25 µs | 1.22× [0.83, 1.35] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 55.3 MiB | 34.6 MiB | 0.63× [0.61, 0.63] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
