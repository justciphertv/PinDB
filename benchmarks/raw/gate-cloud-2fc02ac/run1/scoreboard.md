# Release-gate scoreboard

Commit `2fc02ac`, 2026-12-25T07:10:04Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 58% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5705 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.74 µs | 2.48 µs | 1.25× [1.11, 1.69] | 4/4 | Passed (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 4.15 µs | 4.32 µs | 1.00× [0.77, 1.45] | 2/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.81 µs | 3.25 µs | 0.98× [0.81, 1.68] | 2/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 7.08 µs | 5.78 µs | 0.86× [0.75, 1.30] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 136.88 µs | 183.80 µs | 1.36× [0.92, 1.77] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 4.23 µs | 3.43 µs | 0.87× [0.75, 0.87] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 3.75 µs | 2.20 µs | 0.60× [0.46, 0.72] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 9.87 µs | 5.10 µs | 0.54× [0.43, 0.58] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 830.42 µs | 349.17 µs | 0.44× [0.34, 0.79] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 19.79 MB | 17.06 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 127.1 KB | 311.1 KB | 2.45× [2.45, 2.45] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 31.4 KB | 53.3 KB | 1.70× [1.70, 1.70] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.14 µs | 4.15 µs | 0.88× [0.73, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 7.18 µs | 5.07 µs | 0.77× [0.68, 0.83] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 5.65 µs | 3.88 µs | 0.74× [0.63, 0.77] | 0/4 | Failed (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.48 µs | 6.67 µs | 0.76× [0.57, 0.82] | 0/4 | Failed (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 129.76 µs | 136.99 µs | 1.03× [0.80, 1.19] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 10.58 µs | 7.90 µs | 0.76× [0.73, 0.80] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 3.67 µs | 2.19 µs | 0.60× [0.46, 0.68] | 0/4 | Failed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 10.17 µs | 5.35 µs | 0.53× [0.50, 0.56] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 678.61 µs | 411.76 µs | 0.60× [0.48, 0.81] | 0/4 | Failed (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 203.33 MB | 174.00 MB | 0.86× [0.86, 0.86] | 0/4 | Failed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 228.6 KB | 302.3 KB | 1.32× [1.32, 1.32] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 40.8 KB | 54.2 KB | 1.33× [1.33, 1.33] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 5.66 µs | 3.53 µs | 0.79× [0.55, 1.28] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 7.20 µs | 7.65 µs | 1.12× [0.62, 1.35] | 2/4 | Unresolved (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 4.81 µs | 7.65 µs | 1.70× [0.93, 2.05] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 2,634/s | 1,582/s | 1.69× [0.83, 2.43] | 3/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 4,483/s | 1,984/s | 2.10× [2.02, 2.59] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 5,331/s | 1,997/s | 2.69× [2.57, 2.91] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,315,717/s | 485,292/s | 2.54× [2.33, 3.26] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,286,631/s | 657,963/s | 1.87× [1.78, 2.07] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,302,991/s | 818,490/s | 1.62× [1.42, 1.71] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 549,236/s | 393,904/s | 1.54× [1.11, 1.59] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 870,481/s | 501,213/s | 1.80× [1.44, 2.27] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,047,376/s | 550,919/s | 1.94× [1.84, 2.33] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 2,068/s | 2,392/s | 0.94× [0.79, 1.10] | 2/4 | Unresolved (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 3,236/s | 1,910/s | 1.43× [1.30, 1.85] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 3,382/s | 1,750/s | 1.78× [1.60, 2.13] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 94.83 µs | 138.26 µs | 1.29× [0.89, 1.90] | 3/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 56.56 µs | 10.15 µs | 0.17× [0.12, 0.19] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 145.58 µs | 147.75 µs | 0.88× [0.62, 1.11] | 1/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 54.5 MiB | 34.5 MiB | 0.63× [0.61, 0.66] | 0/4 | Failed (provisional) |

## Gate rows

- **Prepared point reads:** Unresolved (provisional)
- **Covering index scans:** Failed (provisional)
- **Non-covering index lookups:** Failed (provisional)
- **Plain batch inserts:** Failed (provisional)
- **Indexed batch inserts:** Failed (provisional)
- **Single-writer durable transactions:** Failed (provisional)
- **Database footprint:** Failed (provisional)
- **Write amplification:** Passed (provisional)
- **Unprepared SQL reads:** Unresolved (provisional)
- **Range scans:** Unresolved (provisional)
- **Concurrent durable transactions:** Unresolved (provisional)
- **Concurrent readers:** Passed (provisional)
- **Mixed workloads:** Unresolved (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Failed (provisional)
