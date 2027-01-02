# Release-gate scoreboard

Commit `0f60e7e`, 2027-01-02T01:27:03Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 13% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 13% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.16 µs | 1.98 µs | 1.68× [1.33, 2.36] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.55 µs | 3.53 µs | 1.01× [0.97, 1.51] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.46 µs | 2.60 µs | 1.06× [1.02, 1.46] | 4/4 | Passed (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.91 µs | 5.73 µs | 0.98× [0.96, 1.47] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 127.53 µs | 153.80 µs | 1.22× [1.20, 1.79] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.04 µs | 2.84 µs | 1.37× [1.33, 2.11] | 4/4 | Passed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.54 µs | 1.80 µs | 1.11× [0.85, 1.37] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.30 µs | 4.49 µs | 0.85× [0.70, 1.01] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 226.16 µs | 291.75 µs | 1.29× [0.93, 1.67] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.40 µs | 4.08 µs | 0.93× [0.48, 0.96] | 0/4 | Failed (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.46 µs | 5.30 µs | 0.96× [0.91, 1.30] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.06 µs | 3.85 µs | 0.94× [0.89, 1.40] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.14 µs | 6.43 µs | 0.90× [0.55, 1.47] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 127.95 µs | 140.86 µs | 1.10× [0.67, 1.77] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 8.83 µs | 7.46 µs | 0.84× [0.74, 0.85] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.36 µs | 1.86 µs | 1.25× [1.05, 1.46] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 4.93 µs | 4.77 µs | 0.90× [0.78, 0.98] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 227.61 µs | 346.33 µs | 1.30× [1.09, 1.95] | 4/4 | Passed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 3.83 µs | 3.66 µs | 0.95× [0.84, 1.55] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.25 µs | 6.01 µs | 0.70× [0.36, 0.75] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.53 µs | 6.01 µs | 1.05× [0.53, 1.14] | 2/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,510/s | 2,434/s | 1.77× [1.62, 2.17] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,109/s | 2,287/s | 2.73× [2.39, 2.93] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,871/s | 2,118/s | 3.84× [3.34, 4.04] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,271,194/s | 499,030/s | 2.45× [2.40, 3.12] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,359,712/s | 679,064/s | 2.06× [1.62, 2.10] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,316,101/s | 801,666/s | 1.70× [1.42, 1.99] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 548,746/s | 403,790/s | 1.35× [1.16, 1.61] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 908,862/s | 491,749/s | 1.95× [1.59, 2.38] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,135,150/s | 557,791/s | 1.98× [1.82, 2.08] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,480/s | 2,942/s | 1.12× [0.93, 1.47] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,480/s | 1,983/s | 2.39× [1.78, 2.63] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,581/s | 1,962/s | 2.33× [1.85, 2.46] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 96.46 µs | 134.40 µs | 1.41× [0.86, 1.81] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 58.97 µs | 9.83 µs | 0.19× [0.11, 0.23] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 153.09 µs | 144.45 µs | 0.98× [0.59, 1.17] | 2/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 43.1 MiB | 34.5 MiB | 0.80× [0.79, 0.82] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Failed (provisional)
- **Covering index scans:** Unresolved (provisional)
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
- **Memory consumption:** Failed (provisional)
