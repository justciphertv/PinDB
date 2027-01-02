# Release-gate scoreboard

Commit `54fa9c3`, 2027-01-02T11:05:20Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.15 µs | 1.81 µs | 1.47× [1.29, 1.76] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.13 µs | 3.29 µs | 1.12× [0.85, 1.49] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.21 µs | 2.40 µs | 1.12× [0.94, 1.45] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.98 µs | 5.60 µs | 1.13× [1.02, 1.51] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 111.25 µs | 146.13 µs | 1.31× [1.13, 1.60] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.08 µs | 2.38 µs | 1.24× [0.98, 1.49] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.50 µs | 1.49 µs | 1.02× [0.83, 1.26] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.79 µs | 4.23 µs | 0.87× [0.77, 1.06] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 230.46 µs | 258.67 µs | 1.16× [0.90, 1.65] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.75 µs | 3.89 µs | 1.06× [0.82, 1.09] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.46 µs | 4.35 µs | 0.97× [0.94, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.38 µs | 3.35 µs | 0.99× [0.97, 1.03] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 5.68 µs | 6.07 µs | 1.08× [0.83, 1.13] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 107.29 µs | 137.17 µs | 1.27× [1.27, 1.46] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.28 µs | 6.78 µs | 0.94× [0.72, 0.95] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.45 µs | 1.63 µs | 1.03× [0.66, 2.03] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.52 µs | 4.38 µs | 0.95× [0.73, 1.08] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 245.24 µs | 229.24 µs | 0.95× [0.83, 1.23] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.74 µs | 3.35 µs | 0.90× [0.46, 1.27] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.14 µs | 5.96 µs | 0.76× [0.57, 0.99] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.28 µs | 5.96 µs | 1.13× [0.66, 1.21] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,176/s | 2,459/s | 2.15× [1.70, 2.46] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 7,137/s | 2,338/s | 3.27× [1.83, 3.53] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,686/s | 2,189/s | 3.96× [3.41, 4.58] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,319,064/s | 495,103/s | 2.68× [2.38, 3.12] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,419,168/s | 667,454/s | 2.09× [2.03, 2.54] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,331,934/s | 824,998/s | 1.67× [1.40, 1.88] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 675,833/s | 421,529/s | 1.52× [1.41, 1.84] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,002,556/s | 531,574/s | 1.88× [1.66, 2.17] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,212,155/s | 574,681/s | 2.07× [2.00, 2.36] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,909/s | 3,097/s | 1.31× [1.12, 1.55] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,187/s | 2,236/s | 1.92× [1.38, 2.45] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 5,093/s | 2,018/s | 2.38× [2.25, 3.06] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 91.78 µs | 96.03 µs | 1.08× [0.78, 1.23] | 2/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 44.21 µs | 7.69 µs | 0.15× [0.14, 0.20] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 137.54 µs | 102.95 µs | 0.77× [0.59, 0.88] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 34.9 MiB | 34.5 MiB | 0.99× [0.92, 1.00] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
