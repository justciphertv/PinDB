# Release-gate scoreboard

Commit `56cd818`, 2027-01-02T01:13:34Z. Intel(R) Xeon(R) Processor @ 2.10GHz, 4 CPUs, ext4 on /dev/vda with 14% free, device vda model=unknown, write cache write back, Linux 6.18.44-fc-v5796 x86_64. SQLite 3.45.1 (system). PinDB formats `--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. 4 rounds, fixture sizes 100000 1000000, threads 1,4,8,16.

**Provisional run.** Every status below is provisional because:

- SQLite is 3.45.1, not the target 3.55.0
- SQLite came from the system library, not an amalgamation
- the work volume has 14% free, below 20%

PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.

| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |
|---|---|---|---|---:|---:|---|---|---|
| Prepared point reads | pk_point, 100k | Faster | 2–3× | 1.46 µs | 2.17 µs | 1.46× [0.97, 2.13] | 3/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 100k | Faster | 2× | 3.48 µs | 3.77 µs | 1.07× [0.63, 1.53] | 3/4 | Unresolved (provisional) |
| Covering index scans | composite_eq_range, 100k | Faster | 2× | 2.48 µs | 2.67 µs | 1.12× [0.69, 1.33] | 3/4 | Unresolved (provisional) |
| Covering index scans | range32, 100k | Faster | 2× | 5.99 µs | 5.81 µs | 0.97× [0.60, 1.07] | 2/4 | Unresolved (provisional) |
| Covering index scans | range1024, 100k | Faster | 2× | 129.31 µs | 155.28 µs | 1.20× [1.14, 1.29] | 4/4 | Passed (provisional) |
| Non-covering index lookups | unique_point, 100k | Faster | 1.5–2× | 2.14 µs | 2.94 µs | 1.32× [0.93, 1.73] | 3/4 | Unresolved (provisional) |
| Plain batch inserts | insert_plain, 100k | Faster | 2× | 1.83 µs | 1.63 µs | 0.93× [0.65, 1.22] | 2/4 | Unresolved (provisional) |
| Indexed batch inserts | insert_indexed, 100k | Faster | 2× | 5.33 µs | 4.32 µs | 0.81× [0.69, 1.17] | 1/4 | Unresolved (provisional) |
| Single-writer durable transactions | update_indexed, 100k | Faster | 1.5× | 243.13 µs | 316.01 µs | 1.39× [0.87, 2.07] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 100k | Smaller | 10–20% smaller | 15.37 MB | 17.06 MB | 1.11× [1.11, 1.11] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 100k | Lower | 30–50% lower | 84.2 KB | 311.1 KB | 3.70× [3.70, 3.70] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 100k | Lower | 30–50% lower | 28.3 KB | 53.3 KB | 1.88× [1.88, 1.88] | 4/4 | Passed (provisional) |
| Prepared point reads | pk_point, 1M | Faster | 2–3× | 5.14 µs | 4.68 µs | 0.98× [0.77, 1.05] | 1/4 | Unresolved (provisional) |
| Covering index scans | prefix_eq16, 1M | Faster | 2× | 6.84 µs | 5.13 µs | 0.83× [0.61, 0.90] | 0/4 | Failed (provisional) |
| Covering index scans | composite_eq_range, 1M | Faster | 2× | 4.33 µs | 4.34 µs | 0.86× [0.83, 1.27] | 1/4 | Unresolved (provisional) |
| Covering index scans | range32, 1M | Faster | 2× | 8.91 µs | 6.67 µs | 0.81× [0.61, 1.01] | 1/4 | Unresolved (provisional) |
| Covering index scans | range1024, 1M | Faster | 2× | 130.27 µs | 139.91 µs | 1.09× [0.69, 1.26] | 3/4 | Unresolved (provisional) |
| Non-covering index lookups | unique_point, 1M | Faster | 1.5–2× | 9.74 µs | 7.45 µs | 0.75× [0.72, 0.92] | 0/4 | Failed (provisional) |
| Plain batch inserts | insert_plain, 1M | Faster | 2× | 1.54 µs | 1.63 µs | 1.08× [1.03, 1.38] | 4/4 | Passed (provisional) |
| Indexed batch inserts | insert_indexed, 1M | Faster | 2× | 5.95 µs | 4.56 µs | 0.79× [0.72, 0.87] | 0/4 | Failed (provisional) |
| Single-writer durable transactions | update_indexed, 1M | Faster | 1.5× | 286.20 µs | 312.18 µs | 1.16× [0.89, 1.22] | 3/4 | Unresolved (provisional) |
| Database footprint | file bytes, 1M | Smaller | 10–20% smaller | 157.79 MB | 174.00 MB | 1.10× [1.10, 1.10] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_indexed, 1M | Lower | 30–50% lower | 142.8 KB | 302.3 KB | 2.12× [2.12, 2.12] | 4/4 | Passed (provisional) |
| Write amplification | WAL bytes per commit, insert_plain, 1M | Lower | 30–50% lower | 35.6 KB | 54.2 KB | 1.53× [1.53, 1.53] | 4/4 | Passed (provisional) |
| Unprepared SQL reads | point_read (sql_unprepared), 100k | Faster | 1.5–2× | 4.32 µs | 3.65 µs | 0.92× [0.81, 1.16] | 1/4 | Unresolved (provisional) |
| Range scans | range_read (sql_prepared), 100k | Faster | 2× | 9.10 µs | 6.39 µs | 0.73× [0.53, 0.97] | 0/4 | Failed (provisional) |
| Range scans | range_read (sql_visit_ref), 100k | Faster | 2× | 6.48 µs | 6.39 µs | 1.07× [0.81, 1.37] | 2/4 | Unresolved (provisional) |
| Concurrent durable transactions | writers, 4 threads | Faster | 5–10× | 4,584/s | 2,274/s | 2.02× [1.89, 2.39] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 8 threads | Faster | 5–10× | 6,310/s | 2,168/s | 2.96× [2.57, 3.46] | 4/4 | Passed (provisional) |
| Concurrent durable transactions | writers, 16 threads | Faster | 5–10× | 7,648/s | 2,186/s | 3.50× [3.23, 4.33] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 4 threads | Faster | 2–4× | 1,281,954/s | 498,483/s | 2.53× [2.19, 2.84] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 8 threads | Faster | 2–4× | 1,342,157/s | 632,621/s | 2.07× [1.89, 2.26] | 4/4 | Passed (provisional) |
| Concurrent readers | readers, 16 threads | Faster | 2–4× | 1,305,747/s | 704,903/s | 1.89× [1.67, 2.02] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 4 threads | Faster | 2–3× | 615,843/s | 368,561/s | 1.70× [1.33, 1.95] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 8 threads | Faster | 2–3× | 863,257/s | 475,062/s | 1.82× [1.53, 2.15] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_reads, 16 threads | Faster | 2–3× | 1,118,686/s | 530,608/s | 2.14× [1.99, 2.32] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 4 threads | Faster | 2–3× | 3,921/s | 2,749/s | 1.35× [1.11, 1.57] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 8 threads | Faster | 2–3× | 4,203/s | 2,068/s | 2.03× [1.80, 2.18] | 4/4 | Passed (provisional) |
| Mixed workloads | mixed_writes, 16 threads | Faster | 2–3× | 4,410/s | 2,042/s | 2.24× [2.03, 2.57] | 4/4 | Passed (provisional) |
| Startup | clean open, 100k | Faster | 2× | 106.19 µs | 92.42 µs | 0.89× [0.65, 1.67] | 1/4 | Unresolved (provisional) |
| Startup | first read after open, 100k | Faster | 2× | 57.33 µs | 6.53 µs | 0.12× [0.10, 0.23] | 0/4 | Failed (provisional) |
| Startup | open to first row, 100k | Faster | 2× | 171.40 µs | 98.95 µs | 0.63× [0.47, 1.03] | 1/4 | Unresolved (provisional) |
| Memory consumption | peak RSS over the concurrency cells, 16 MiB cache | Lower | 20–30% lower | 35.7 MiB | 34.6 MiB | 0.97× [0.94, 1.00] | 1/4 | Unresolved (provisional) |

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
- **Mixed workloads:** Passed (provisional)
- **Startup:** Failed (provisional)
- **Memory consumption:** Unresolved (provisional)
