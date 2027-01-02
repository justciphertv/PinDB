# Release-gate scoreboard

Commit `5b68d22`, 2027-01-02T10:26:42Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 15% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 15% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.13 µs | 1.62 µs | 1.32× [1.06, 1.77] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.08 µs | 3.44 µs | 1.09× [0.65, 1.27] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.26 µs | 2.47 µs | 1.06× [0.70, 1.28] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.10 µs | 5.42 µs | 1.01× [0.67, 1.28] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 110.29 µs | 140.37 µs | 1.27× [1.09, 1.40] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 1.95 µs | 2.48 µs | 1.21× [0.80, 1.36] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.50 µs | 1.45 µs | 0.95× [0.88, 1.01] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.75 µs | 3.93 µs | 0.84× [0.79, 0.90] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 205.97 µs | 276.26 µs | 1.33× [1.02, 1.50] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.78 µs | 3.80 µs | 1.00× [0.84, 1.20] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.58 µs | 4.29 µs | 0.94× [0.79, 1.01] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.50 µs | 3.29 µs | 0.93× [0.82, 0.97] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.17 µs | 6.04 µs | 0.98× [0.70, 1.03] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 109.48 µs | 137.58 µs | 1.24× [1.10, 1.28] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.92 µs | 6.35 µs | 0.78× [0.68, 0.90] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.33 µs | 1.66 µs | 1.16× [1.11, 1.63] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.86 µs | 4.21 µs | 0.89× [0.69, 1.07] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 291.22 µs | 243.36 µs | 0.88× [0.72, 1.29] | 1/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.64 µs | 3.49 µs | 0.96× [0.93, 1.48] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.24 µs | 5.73 µs | 0.92× [0.74, 0.96] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.38 µs | 5.73 µs | 1.06× [0.84, 1.14] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,884/s | 3,100/s | 1.63× [1.35, 1.81] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,842/s | 2,508/s | 2.68× [2.47, 4.84] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 9,495/s | 2,287/s | 4.50× [3.67, 4.66] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,196,497/s | 560,696/s | 2.12× [1.84, 2.37] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,274,021/s | 747,633/s | 1.66× [1.51, 1.74] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,208,159/s | 783,474/s | 1.53× [1.37, 1.77] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 590,001/s | 405,872/s | 1.45× [1.10, 1.66] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 897,204/s | 534,145/s | 1.73× [1.44, 2.00] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,077,529/s | 542,432/s | 1.99× [1.55, 2.21] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,898/s | 3,145/s | 1.32× [0.87, 1.63] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,424/s | 2,603/s | 1.67× [1.63, 2.11] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,655/s | 2,016/s | 2.27× [2.19, 2.60] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 93.07 µs | 96.61 µs | 1.04× [0.64, 1.35] | 2/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 52.20 µs | 7.36 µs | 0.14× [0.11, 0.21] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 141.61 µs | 110.68 µs | 0.79× [0.47, 0.95] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 37.4 MiB | 34.6 MiB | 0.92× [0.90, 1.00] | 1/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Unresolved (provisional)
