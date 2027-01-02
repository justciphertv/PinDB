# Release-gate scoreboard

Commit `54fa9c3`, 2027-01-02T11:00:54Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.39 µs | 2.01 µs | 1.36× [1.04, 2.19] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.24 µs | 3.62 µs | 1.12× [0.66, 1.24] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.92 µs | 2.65 µs | 0.93× [0.76, 1.27] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 6.45 µs | 5.87 µs | 0.96× [0.64, 1.28] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 149.00 µs | 150.39 µs | 1.07× [0.82, 1.46] | 2/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.25 µs | 2.52 µs | 1.12× [0.65, 1.89] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.48 µs | 1.51 µs | 1.03× [0.81, 1.40] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.48 µs | 4.54 µs | 1.03× [0.75, 1.12] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 222.62 µs | 297.59 µs | 1.26× [1.09, 1.70] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.25 µs | 4.20 µs | 0.97× [0.87, 1.14] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.73 µs | 4.53 µs | 0.96× [0.66, 1.31] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.76 µs | 3.44 µs | 0.92× [0.63, 1.13] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.15 µs | 6.08 µs | 0.99× [0.55, 1.26] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 111.19 µs | 137.51 µs | 1.30× [0.69, 1.38] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.58 µs | 6.92 µs | 0.87× [0.79, 1.13] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.22 µs | 1.91 µs | 1.42× [1.08, 1.93] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.68 µs | 4.89 µs | 1.07× [0.84, 1.19] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 217.07 µs | 310.64 µs | 1.41× [1.06, 1.93] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.70 µs | 3.46 µs | 0.85× [0.78, 1.00] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.25 µs | 5.88 µs | 0.95× [0.87, 1.15] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.32 µs | 5.88 µs | 1.11× [1.03, 1.30] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,178/s | 2,018/s | 2.59× [1.59, 2.92] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,596/s | 2,138/s | 3.06× [2.60, 3.71] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,220/s | 2,124/s | 3.88× [3.80, 3.97] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,345,251/s | 485,324/s | 2.68× [2.56, 3.02] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,378,380/s | 721,542/s | 1.96× [1.79, 2.17] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,395,304/s | 790,489/s | 1.72× [1.46, 2.13] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 542,504/s | 382,060/s | 1.41× [1.27, 1.58] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 832,670/s | 515,767/s | 1.71× [1.37, 1.94] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,139,344/s | 605,869/s | 1.88× [1.76, 2.22] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,265/s | 2,365/s | 1.33× [1.17, 1.44] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,562/s | 1,992/s | 2.30× [1.74, 2.55] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,676/s | 1,873/s | 2.52× [1.84, 3.00] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 130.37 µs | 191.67 µs | 1.47× [0.83, 3.15] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 59.45 µs | 12.35 µs | 0.19× [0.14, 0.62] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 188.81 µs | 204.76 µs | 1.04× [0.64, 2.39] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 35.7 MiB | 34.6 MiB | 0.97× [0.92, 0.99] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Passed (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Failed (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
