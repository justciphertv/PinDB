# Release-gate scoreboard

Commit `56cd818`, 2027-01-02T10:33:08Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 15% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 15% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.10 µs | 1.74 µs | 1.59× [1.18, 1.79] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.32 µs | 3.47 µs | 1.06× [0.83, 1.09] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.31 µs | 2.47 µs | 1.09× [0.93, 1.12] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.44 µs | 5.57 µs | 1.04× [0.90, 1.11] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 125.07 µs | 148.75 µs | 1.20× [1.04, 1.23] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 1.94 µs | 2.38 µs | 1.26× [0.92, 1.33] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.41 µs | 1.66 µs | 1.03× [0.82, 1.56] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.63 µs | 3.99 µs | 0.83× [0.83, 0.90] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 213.84 µs | 311.02 µs | 1.65× [0.86, 1.74] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.76 µs | 4.26 µs | 1.11× [0.93, 1.31] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.98 µs | 4.35 µs | 0.85× [0.80, 0.98] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.70 µs | 3.38 µs | 0.89× [0.80, 1.01] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.49 µs | 6.42 µs | 0.91× [0.82, 1.07] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 126.55 µs | 137.74 µs | 1.08× [1.04, 1.10] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.42 µs | 7.39 µs | 0.93× [0.77, 1.09] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.45 µs | 1.55 µs | 1.11× [0.84, 1.32] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.01 µs | 4.38 µs | 0.88× [0.81, 1.01] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 257.80 µs | 249.63 µs | 0.99× [0.75, 1.33] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.47 µs | 3.50 µs | 1.13× [0.66, 1.68] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.88 µs | 5.66 µs | 0.70× [0.64, 0.77] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.23 µs | 5.66 µs | 1.07× [0.99, 1.15] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,777/s | 2,053/s | 2.33× [1.28, 2.75] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 7,152/s | 2,259/s | 3.26× [2.89, 3.55] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 9,236/s | 2,271/s | 4.05× [3.93, 4.14] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,408,271/s | 490,860/s | 2.96× [2.45, 2.97] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,480,201/s | 679,134/s | 2.11× [1.91, 2.37] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,423,140/s | 746,482/s | 1.88× [1.59, 2.27] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 745,416/s | 404,292/s | 1.77× [1.68, 1.91] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 989,649/s | 491,034/s | 1.93× [1.65, 2.16] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,214,867/s | 527,938/s | 2.30× [2.00, 2.47] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,938/s | 2,712/s | 1.32× [1.02, 2.04] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 5,043/s | 2,430/s | 2.07× [1.77, 2.46] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 5,379/s | 2,052/s | 2.77× [2.50, 2.84] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 107.56 µs | 101.08 µs | 0.96× [0.89, 1.01] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 51.91 µs | 8.18 µs | 0.14× [0.14, 0.18] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 160.68 µs | 114.88 µs | 0.70× [0.68, 0.76] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 35.8 MiB | 34.6 MiB | 0.97× [0.93, 1.00] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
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
