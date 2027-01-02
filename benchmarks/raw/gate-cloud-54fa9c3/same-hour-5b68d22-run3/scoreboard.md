# Release-gate scoreboard

Commit `5b68d22`, 2027-01-02T10:29:58Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 15% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 15% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.25 µs | 1.64 µs | 1.34× [0.88, 1.39] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.09 µs | 3.42 µs | 1.12× [0.52, 1.20] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.32 µs | 2.51 µs | 1.09× [0.54, 1.18] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 4.88 µs | 5.49 µs | 1.11× [0.91, 1.20] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 98.80 µs | 148.04 µs | 1.37× [1.35, 1.67] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.16 µs | 2.52 µs | 1.17× [0.76, 1.33] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.49 µs | 1.44 µs | 0.94× [0.73, 1.11] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 4.37 µs | 3.84 µs | 0.83× [0.63, 1.01] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 190.40 µs | 247.08 µs | 1.27× [1.15, 1.32] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 3.72 µs | 3.64 µs | 0.97× [0.90, 1.04] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 4.48 µs | 4.45 µs | 0.96× [0.82, 1.14] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 3.46 µs | 3.26 µs | 0.93× [0.81, 1.16] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 5.81 µs | 5.93 µs | 1.02× [0.91, 1.19] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 98.53 µs | 135.62 µs | 1.34× [1.25, 1.53] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 7.71 µs | 6.07 µs | 0.78× [0.70, 0.81] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.17 µs | 1.39 µs | 1.27× [1.15, 1.36] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.30 µs | 3.94 µs | 0.92× [0.78, 1.02] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 200.43 µs | 240.59 µs | 1.29× [0.84, 1.49] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.87 µs | 3.46 µs | 0.92× [0.86, 0.94] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 6.13 µs | 5.08 µs | 0.78× [0.59, 0.88] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.24 µs | 5.08 µs | 0.91× [0.67, 1.04] | 1/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,518/s | 3,468/s | 1.54× [1.42, 2.06] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 7,329/s | 2,729/s | 2.66× [2.50, 3.55] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 9,564/s | 2,279/s | 4.19× [3.94, 5.41] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,204,810/s | 521,750/s | 2.23× [2.09, 3.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,200,346/s | 754,632/s | 1.59× [1.49, 2.01] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,266,608/s | 750,020/s | 1.74× [1.45, 2.03] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 647,306/s | 427,626/s | 1.52× [1.43, 1.67] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 836,286/s | 513,442/s | 1.65× [1.59, 2.18] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,147,220/s | 610,079/s | 1.93× [1.64, 2.01] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 4,355/s | 3,692/s | 1.16× [1.05, 1.84] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,817/s | 2,390/s | 2.01× [1.65, 2.52] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 5,094/s | 2,044/s | 2.49× [2.31, 2.68] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 87.75 µs | 84.24 µs | 0.89× [0.84, 1.27] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 42.36 µs | 5.96 µs | 0.13× [0.11, 0.18] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 130.25 µs | 89.34 µs | 0.64× [0.58, 0.89] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 37.1 MiB | 34.6 MiB | 0.93× [0.92, 1.00] | 0/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Unresolved (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Failed (provisional)
- **Range scans:** Failed (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Unresolved (provisional)
