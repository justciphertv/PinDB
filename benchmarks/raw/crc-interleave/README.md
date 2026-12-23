# Three-stream hardware CRC32C

Cloud VM, 4 vCPUs, Linux. `main` is 9dad1d7, `crc` adds the interleaved CRC. CRC32C itself, release build, warm:
an 8 KiB buffer took 941 ns before and 359 ns after (8.7 to 22.8 GB/s), 4 KiB 423 to 208 ns; inputs under 1,536
bytes are unchanged.

`idxbench-ab.csv` (build-walreuse, round, workload, path, rows, ops, mean ns, p50 ns, p99 ns): four alternating
rounds, `--checkpoint-mib 8 --update-ops 3000`. Median p50:

| Workload | main | crc | main, WAL reuse | crc, WAL reuse |
|---|---:|---:|---:|---:|
| durable indexed update | 502 µs | 476 µs | 327 µs | 302 µs |
| indexed insert, per row | 9.83 µs | 9.01 µs | 9.62 µs | 8.63 µs |
| primary-key point read | 9.08 µs | 7.93 µs | 8.53 µs | 7.82 µs |

`idxbench-inserts-ab.csv`: six alternating rounds of inserts only (`--insert-batches 12`). Median p50 per row:
plain insert 2.47 to 2.23 µs, indexed insert 8.19 to 7.88 µs. (The four-round run above showed plain inserts slower;
the six-round rerun did not, so that was noise.) Provisional, like every cloud result.
