# Release-gate scoreboard

Commit `792ebea`, 2026-12-25T00:32:58Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 58% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.20 µs | 1.79 µs | 1.49× [1.35, 1.56] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.59 µs | 4.05 µs | 1.13× [1.06, 1.17] | 4/4 | Passed (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.61 µs | 2.93 µs | 1.13× [1.10, 1.15] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.63 µs | 6.62 µs | 1.18× [1.13, 1.20] | 4/4 | Passed (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 125.04 µs | 188.06 µs | 1.51× [1.50, 1.51] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.83 µs | 2.55 µs | 0.89× [0.83, 0.91] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 2.13 µs | 1.32 µs | 0.66× [0.53, 0.73] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.91 µs | 3.56 µs | 0.61× [0.56, 0.66] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 310.22 µs | 201.84 µs | 0.65× [0.57, 0.69] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.67 µs | 3.34 µs | 0.72× [0.69, 0.74] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 6.38 µs | 4.60 µs | 0.73× [0.71, 0.81] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.01 µs | 3.35 µs | 0.68× [0.65, 0.70] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.22 µs | 6.63 µs | 0.80× [0.78, 0.85] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 134.33 µs | 170.99 µs | 1.28× [1.26, 1.28] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.50 µs | 5.37 µs | 0.56× [0.55, 0.58] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 2.09 µs | 1.30 µs | 0.61× [0.54, 0.68] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 6.31 µs | 3.84 µs | 0.60× [0.58, 0.65] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 338.28 µs | 203.41 µs | 0.64× [0.55, 0.69] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.20 µs | 4.10 µs | 0.97× [0.96, 0.99] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.45 µs | 7.12 µs | 0.95× [0.93, 0.99] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.66 µs | 7.12 µs | 1.52× [1.45, 1.59] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 5,919/s | 3,737/s | 1.52× [1.25, 2.16] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 8,519/s | 2,769/s | 3.03× [2.77, 3.78] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 10,202/s | 2,463/s | 4.15× [3.88, 4.47] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 2,022,102/s | 860,006/s | 2.36× [1.89, 2.78] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,956,912/s | 1,151,355/s | 1.68× [1.66, 1.88] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,977,186/s | 1,227,172/s | 1.59× [1.56, 1.69] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 898,278/s | 568,183/s | 1.58× [1.26, 1.77] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 1,260,239/s | 784,896/s | 1.59× [1.49, 1.75] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,751,629/s | 889,271/s | 1.94× [1.85, 2.08] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 4,554/s | 4,449/s | 1.03× [0.74, 1.18] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 6,034/s | 3,416/s | 1.80× [1.47, 2.14] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 6,388/s | 2,747/s | 2.37× [1.82, 2.93] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 53.15 µs | 104.90 µs | 2.03× [1.64, 2.13] | 4/4 | Passed (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 28.47 µs | 7.77 µs | 0.27× [0.23, 0.33] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 82.15 µs | 113.11 µs | 1.41× [1.09, 1.51] | 4/4 | Passed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 55.4 MiB | 34.5 MiB | 0.62× [0.62, 0.63] | 0/4 | Failed (provisional) |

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
