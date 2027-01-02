# Release-gate scoreboard

Commit `0610f96`, 2027-01-02T01:18:00Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.48 µs | 1.72 µs | 1.15× [1.03, 1.97] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.56 µs | 3.47 µs | 0.96× [0.63, 1.10] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.10 µs | 2.53 µs | 0.84× [0.67, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.76 µs | 5.51 µs | 0.94× [0.58, 1.02] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 126.99 µs | 152.05 µs | 1.19× [0.82, 1.23] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.14 µs | 2.80 µs | 1.20× [1.16, 1.48] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.74 µs | 1.50 µs | 0.89× [0.70, 0.98] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.95 µs | 4.21 µs | 0.79× [0.66, 0.88] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 263.18 µs | 267.56 µs | 1.09× [0.85, 1.19] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.92 µs | 4.05 µs | 0.90× [0.73, 0.95] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.31 µs | 4.67 µs | 0.87× [0.85, 0.95] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.02 µs | 3.55 µs | 0.89× [0.84, 0.93] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 6.94 µs | 6.20 µs | 0.89× [0.87, 1.02] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 125.50 µs | 137.59 µs | 1.09× [1.02, 1.26] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.67 µs | 7.28 µs | 0.82× [0.80, 0.91] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.36 µs | 1.86 µs | 1.39× [0.89, 1.62] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.00 µs | 4.46 µs | 0.93× [0.66, 1.02] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 272.88 µs | 278.58 µs | 1.19× [0.84, 1.43] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.79 µs | 3.75 µs | 0.99× [0.90, 1.47] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.19 µs | 5.76 µs | 0.80× [0.78, 0.87] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.44 µs | 5.76 µs | 1.30× [1.18, 1.40] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,840/s | 2,056/s | 2.33× [1.27, 2.62] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,275/s | 2,165/s | 2.86× [2.64, 3.15] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 8,076/s | 2,183/s | 3.80× [3.29, 3.86] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,245,786/s | 500,931/s | 2.49× [2.22, 2.86] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,336,958/s | 720,170/s | 1.89× [1.54, 2.00] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,314,213/s | 724,938/s | 1.82× [1.43, 1.92] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 558,257/s | 383,388/s | 1.46× [1.23, 1.65] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,018,414/s | 494,903/s | 1.97× [1.40, 2.26] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,148,586/s | 521,179/s | 2.11× [2.05, 2.43] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,309/s | 3,388/s | 1.02× [0.84, 1.13] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,897/s | 2,075/s | 1.83× [1.46, 2.12] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,535/s | 1,989/s | 2.14× [1.93, 2.85] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 122.35 µs | 86.70 µs | 0.73× [0.64, 0.83] | 0/4 | Failed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 61.16 µs | 6.23 µs | 0.10× [0.09, 0.13] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 181.90 µs | 92.93 µs | 0.52× [0.46, 0.60] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 49.7 MiB | 34.6 MiB | 0.70× [0.67, 0.71] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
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
- **Memory consumption:** Failed (provisional)
