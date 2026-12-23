# WAL space reuse as the default

Cloud VM, 4 vCPUs, Linux, build with reuse on by default (ADR 0021). `idxbench-default-threshold.csv`
(setting, round, workload, path, rows, ops, mean ns, p50 ns, p99 ns): four alternating rounds at the default
64 MiB checkpoint threshold, 100,000 rows, 6,000 durable updates per round (enough log to reuse both files).
`off` is `--wal-reuse 0`, `on` the new default, `sqlite` SQLite 3.45.1 (provisional reference). Median p50:

| Workload | reuse off | reuse on (default) | SQLite |
|---|---:|---:|---:|
| durable indexed update | 427 µs | 346 µs | 122 µs |
| indexed insert, per row | 8.14 µs | 8.76 µs | 3.17 µs |
| plain insert, per row | 2.49 µs | 2.18 µs | 0.92 µs |
| primary-key point read | 4.02 µs | 4.19 µs | 2.03 µs |

Inserts and reads run in batches too short to reach a rotation, so their differences are noise. With 8 MiB
checkpoints (`../crc-interleave/`) the update gain was 476 to 302 µs. `pinpower kill-cycles` with the new
default and 1 MiB checkpoints: seed 41 (12 cycles, 2 writers), seeds 7 and 99 (16 cycles, 4 writers), all PASS;
the final WAL headers were salted (68 bytes), so reuse was on.
