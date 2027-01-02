# Release-gate scoreboard

Commit `54fa9c3`, 2027-01-02T11:08:43Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.25 µs | 1.89 µs | 1.33× [1.21, 2.20] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.14 µs | 4.18 µs | 1.31× [1.09, 1.58] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.28 µs | 2.73 µs | 1.19× [1.09, 1.33] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.97 µs | 6.23 µs | 1.25× [1.11, 1.86] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 110.10 µs | 153.46 µs | 1.47× [1.30, 2.13] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.07 µs | 2.84 µs | 1.36× [0.88, 1.77] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.86 µs | 1.80 µs | 0.99× [0.82, 1.08] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.03 µs | 4.49 µs | 1.02× [0.72, 1.46] | 2/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 193.91 µs | 343.03 µs | 1.44× [1.12, 2.60] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.01 µs | 4.64 µs | 1.21× [1.01, 1.30] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.53 µs | 6.02 µs | 1.34× [0.79, 1.72] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.68 µs | 4.34 µs | 1.07× [0.86, 1.38] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.12 µs | 7.89 µs | 1.25× [1.04, 1.39] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 109.48 µs | 171.80 µs | 1.54× [1.08, 1.92] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.13 µs | 8.10 µs | 0.95× [0.76, 1.22] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.62 µs | 1.96 µs | 1.30× [1.12, 1.49] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.06 µs | 5.18 µs | 1.03× [0.99, 1.10] | 3/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 238.11 µs | 382.84 µs | 1.56× [1.47, 1.71] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.66 µs | 3.51 µs | 0.99× [0.89, 1.53] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.17 µs | 6.69 µs | 1.08× [0.62, 1.54] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.31 µs | 6.69 µs | 1.26× [0.73, 1.85] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,929/s | 2,258/s | 2.02× [1.33, 2.23] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,639/s | 2,119/s | 2.56× [2.39, 3.03] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,702/s | 2,185/s | 3.53× [3.21, 3.79] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,268,411/s | 459,821/s | 2.74× [2.32, 3.19] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,331,169/s | 710,444/s | 1.83× [1.60, 2.05] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,303,274/s | 780,545/s | 1.68× [1.29, 2.21] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 604,540/s | 350,306/s | 1.75× [1.12, 1.98] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 996,615/s | 497,985/s | 2.00× [1.54, 2.32] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,119,243/s | 548,861/s | 2.03× [1.85, 2.40] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,330/s | 2,707/s | 1.23× [0.92, 2.42] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,297/s | 2,078/s | 2.04× [1.34, 2.60] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,247/s | 1,852/s | 2.25× [2.07, 2.68] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 122.15 µs | 119.78 µs | 1.00× [0.77, 1.28] | 2/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 57.36 µs | 8.21 µs | 0.13× [0.11, 0.20] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 181.15 µs | 128.09 µs | 0.71× [0.48, 0.93] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 36.6 MiB | 34.5 MiB | 0.95× [0.94, 1.01] | 1/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Passed (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Passed (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Unresolved (provisional)
