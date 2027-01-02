# Release-gate scoreboard

Commit `56cd818`, 2027-01-02T01:04:32Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.52 µs | 2.46 µs | 1.67× [1.26, 2.09] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.57 µs | 5.19 µs | 1.46× [1.04, 1.58] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.48 µs | 3.75 µs | 1.51× [0.75, 1.72] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.87 µs | 8.46 µs | 1.45× [1.00, 1.62] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 138.32 µs | 232.53 µs | 1.73× [1.19, 1.88] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.80 µs | 3.65 µs | 1.43× [1.11, 1.60] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.04 µs | 1.65 µs | 0.85× [0.60, 1.30] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 6.35 µs | 4.97 µs | 0.80× [0.54, 0.97] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 276.46 µs | 330.34 µs | 1.35× [0.90, 1.45] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 6.04 µs | 4.25 µs | 0.70× [0.18, 0.97] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 6.27 µs | 5.14 µs | 0.82× [0.60, 0.92] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.54 µs | 3.91 µs | 0.86× [0.59, 0.99] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.49 µs | 6.72 µs | 0.84× [0.57, 0.95] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 136.86 µs | 143.32 µs | 1.04× [0.76, 1.08] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 10.47 µs | 7.88 µs | 0.78× [0.54, 0.89] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.73 µs | 1.74 µs | 1.00× [0.79, 1.07] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.46 µs | 4.85 µs | 0.73× [0.67, 0.97] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 318.43 µs | 308.88 µs | 1.04× [0.72, 1.09] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.14 µs | 3.83 µs | 0.92× [0.75, 0.98] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.70 µs | 6.28 µs | 0.72× [0.67, 0.74] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.70 µs | 6.28 µs | 1.12× [1.08, 1.12] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,315/s | 1,980/s | 2.17× [1.65, 2.77] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,357/s | 2,129/s | 2.65× [2.33, 3.23] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,354/s | 2,118/s | 3.50× [3.12, 3.86] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,241,334/s | 479,055/s | 2.72× [2.36, 3.02] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,288,281/s | 611,168/s | 2.00× [1.69, 2.28] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,275,651/s | 696,217/s | 1.69× [1.68, 2.55] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 557,341/s | 328,580/s | 1.61× [1.54, 2.03] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 868,052/s | 450,012/s | 1.99× [1.71, 2.47] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,111,069/s | 546,569/s | 2.07× [1.91, 2.17] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,207/s | 2,500/s | 1.27× [1.14, 1.37] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,406/s | 1,752/s | 2.00× [1.76, 2.27] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,912/s | 1,723/s | 2.33× [2.23, 2.73] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 135.15 µs | 139.71 µs | 0.95× [0.59, 1.27] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 64.01 µs | 11.02 µs | 0.16× [0.09, 0.20] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 197.05 µs | 150.93 µs | 0.70× [0.45, 0.96] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 35.7 MiB | 34.5 MiB | 0.97× [0.92, 1.01] | 1/4 | Unresolved (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Unresolved (provisional)
- **Indexed batch inserts:** Failed (provisional)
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
