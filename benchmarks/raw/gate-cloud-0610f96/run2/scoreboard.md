# Release-gate scoreboard

Commit `0610f96`, 2026-12-31T18:27:30Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 37% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5836 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.68 µs | 2.21 µs | 1.62× [0.99, 1.78] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 5.23 µs | 4.27 µs | 0.98× [0.65, 1.21] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 3.31 µs | 3.03 µs | 1.08× [0.70, 1.14] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 10.52 µs | 7.30 µs | 0.86× [0.62, 1.06] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 155.41 µs | 221.83 µs | 1.29× [1.14, 1.74] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.65 µs | 2.74 µs | 1.14× [1.02, 1.30] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.99 µs | 1.83 µs | 0.86× [0.84, 1.00] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.77 µs | 4.56 µs | 0.87× [0.57, 0.94] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 213.73 µs | 254.31 µs | 1.11× [0.97, 1.98] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.21 µs | 4.45 µs | 0.97× [0.81, 1.34] | 2/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 6.58 µs | 6.23 µs | 0.89× [0.66, 1.54] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.63 µs | 4.93 µs | 1.07× [0.62, 1.34] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.82 µs | 10.91 µs | 1.19× [0.75, 1.50] | 3/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 147.99 µs | 254.81 µs | 1.72× [0.93, 1.81] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.18 µs | 7.47 µs | 0.86× [0.80, 1.04] | 1/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.54 µs | 1.75 µs | 1.12× [0.76, 1.40] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.32 µs | 5.10 µs | 0.80× [0.74, 1.05] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 263.93 µs | 297.83 µs | 1.08× [0.86, 1.34] | 2/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.28 µs | 4.10 µs | 0.94× [0.73, 1.00] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.12 µs | 9.23 µs | 1.13× [0.84, 1.45] | 3/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.84 µs | 9.23 µs | 1.84× [1.53, 2.31] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,480/s | 2,042/s | 2.34× [1.92, 3.12] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,755/s | 2,266/s | 2.98× [2.84, 3.44] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 9,343/s | 2,192/s | 4.49× [4.23, 4.71] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,791,588/s | 672,791/s | 2.72× [2.36, 2.87] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,761,978/s | 964,947/s | 1.94× [1.71, 2.19] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,852,084/s | 1,063,741/s | 1.72× [1.69, 1.84] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 668,218/s | 422,278/s | 1.57× [1.37, 1.89] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,276,842/s | 659,344/s | 1.83× [1.80, 2.13] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,528,350/s | 758,237/s | 2.02× [1.77, 2.23] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 4,040/s | 2,897/s | 1.42× [1.39, 1.45] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,660/s | 2,080/s | 2.17× [1.82, 2.57] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,962/s | 1,894/s | 2.63× [2.32, 3.07] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 109.05 µs | 157.75 µs | 1.77× [0.66, 1.79] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 43.22 µs | 12.27 µs | 0.31× [0.11, 0.37] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 151.10 µs | 174.65 µs | 1.28× [0.48, 1.44] | 3/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 51.1 MiB | 34.6 MiB | 0.68× [0.67, 0.73] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Unresolved (provisional)
- **Non-covering index lookups:** Unresolved (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Unresolved (provisional)
- **Database footprint:** Passed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Passed (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
