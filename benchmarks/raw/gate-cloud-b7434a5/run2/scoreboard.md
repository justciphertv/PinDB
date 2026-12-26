# Release-gate scoreboard

Commit `b7434a5`, 2026-12-26T17:35:02Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 87% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.26 µs | 1.87 µs | 1.48× [1.04, 2.27] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.04 µs | 4.25 µs | 1.39× [1.15, 1.71] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.17 µs | 2.77 µs | 1.25× [1.15, 1.61] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.97 µs | 5.80 µs | 1.15× [1.13, 1.67] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 110.57 µs | 149.75 µs | 1.35× [1.30, 1.36] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.14 µs | 2.95 µs | 1.38× [1.14, 1.77] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 3.26 µs | 1.55 µs | 0.50× [0.44, 0.71] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 7.84 µs | 4.31 µs | 0.56× [0.51, 0.65] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 597.18 µs | 318.56 µs | 0.50× [0.45, 0.89] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.15 µs | 3.90 µs | 0.75× [0.47, 0.94] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.72 µs | 4.51 µs | 0.60× [0.35, 0.77] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.97 µs | 3.58 µs | 0.67× [0.34, 0.77] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 9.92 µs | 6.36 µs | 0.64× [0.40, 0.82] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 157.27 µs | 138.32 µs | 0.89× [0.56, 1.11] | 2/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 10.15 µs | 6.90 µs | 0.68× [0.41, 0.79] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 3.03 µs | 1.78 µs | 0.57× [0.48, 0.69] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 8.08 µs | 4.34 µs | 0.54× [0.47, 0.60] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 511.77 µs | 303.18 µs | 0.52× [0.46, 0.99] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.64 µs | 3.51 µs | 0.74× [0.68, 0.97] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.10 µs | 5.92 µs | 0.76× [0.55, 0.91] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.17 µs | 5.92 µs | 1.19× [0.90, 1.44] | 2/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,250/s | 1,962/s | 1.67× [1.15, 1.83] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 4,721/s | 2,186/s | 2.02× [1.61, 2.62] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 6,650/s | 2,188/s | 3.04× [2.94, 3.52] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,363,098/s | 522,745/s | 2.58× [2.44, 2.78] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,544,536/s | 753,720/s | 2.06× [1.83, 2.31] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,496,498/s | 777,222/s | 1.87× [1.75, 2.15] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 685,203/s | 423,303/s | 1.65× [1.53, 1.70] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,022,615/s | 513,776/s | 1.99× [1.75, 2.20] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,266,967/s | 580,824/s | 2.18× [2.09, 2.37] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,891/s | 2,540/s | 1.04× [0.98, 1.34] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,264/s | 2,019/s | 1.65× [1.33, 2.06] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,844/s | 1,865/s | 1.97× [1.82, 2.22] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 87.09 µs | 131.43 µs | 1.67× [1.23, 1.99] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 51.03 µs | 10.09 µs | 0.19× [0.16, 0.26] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 139.79 µs | 140.31 µs | 1.11× [0.75, 1.26] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 56.8 MiB | 34.5 MiB | 0.61× [0.60, 0.61] | 0/4 | Failed (provisional) |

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
