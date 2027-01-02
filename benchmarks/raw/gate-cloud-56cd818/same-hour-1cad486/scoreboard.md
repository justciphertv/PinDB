# Release-gate scoreboard

Commit `1cad486`, 2027-01-02T01:22:26Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.59 µs | 1.93 µs | 1.19× [1.01, 1.72] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.75 µs | 3.62 µs | 0.97× [0.64, 1.00] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.56 µs | 2.67 µs | 1.03× [0.67, 1.04] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 6.09 µs | 7.40 µs | 1.24× [0.60, 1.51] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 135.05 µs | 158.24 µs | 1.18× [0.81, 1.66] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.33 µs | 2.68 µs | 1.14× [0.94, 1.29] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.67 µs | 1.73 µs | 0.97× [0.91, 1.22] | 1/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.58 µs | 4.41 µs | 0.77× [0.70, 1.00] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 263.62 µs | 294.98 µs | 1.31× [0.88, 1.48] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 4.94 µs | 4.32 µs | 0.88× [0.42, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 5.54 µs | 4.70 µs | 0.86× [0.77, 1.06] | 1/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.33 µs | 3.69 µs | 0.88× [0.78, 0.89] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 7.25 µs | 6.35 µs | 0.89× [0.80, 0.91] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 127.25 µs | 138.36 µs | 1.09× [1.08, 1.10] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.75 µs | 7.61 µs | 0.78× [0.68, 0.90] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.65 µs | 1.78 µs | 1.13× [0.86, 1.25] | 3/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.20 µs | 4.90 µs | 1.01× [0.65, 1.02] | 3/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 251.19 µs | 318.90 µs | 1.38× [0.83, 1.42] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.42 µs | 4.03 µs | 0.98× [0.56, 1.40] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 8.37 µs | 6.50 µs | 0.80× [0.50, 0.96] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 5.49 µs | 6.50 µs | 1.22× [0.76, 1.49] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 3,896/s | 2,005/s | 1.90× [1.43, 3.71] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 5,757/s | 2,136/s | 2.53× [2.35, 3.76] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,129/s | 2,184/s | 3.26× [2.83, 4.21] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,145,338/s | 490,819/s | 2.45× [2.26, 2.72] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,268,866/s | 646,519/s | 1.94× [1.85, 2.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,247,561/s | 723,045/s | 1.79× [1.45, 2.15] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 523,975/s | 341,726/s | 1.68× [1.19, 1.98] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 953,472/s | 490,333/s | 1.94× [1.79, 2.11] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,063,171/s | 496,049/s | 2.14× [1.62, 2.41] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,196/s | 2,757/s | 1.18× [0.96, 1.97] | 3/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,480/s | 1,969/s | 1.67× [1.62, 2.06] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,388/s | 1,776/s | 2.36× [1.93, 2.82] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 128.78 µs | 107.34 µs | 0.87× [0.68, 1.03] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 63.40 µs | 8.37 µs | 0.12× [0.11, 0.22] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 187.12 µs | 115.72 µs | 0.62× [0.50, 0.78] | 0/4 | Failed (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 49.5 MiB | 34.5 MiB | 0.70× [0.69, 0.74] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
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
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
