# PinDB vs SQLite on the sqlbench fixture (2026-12-15)

PinDB commit fc7e7e1 (`sqlbench` release build) against `benchmarks/sqlite-sqlbench.c` linked to the
Windows system SQLite (`winsqlite3` 3.43.2, WAL, synchronous=FULL, 8 KiB pages, 16 MiB cache).
100,000 rows, 3 trials per run, 10,000 reads per trial.

- `nvme{1,2,3}-{pindb,sqlite}.csv`: NVMe (Intel SSDPEKNW010T8), 300 updates per trial. Run order
  alternated: pairs 1 and 3 ran PinDB first, pair 2 ran SQLite first.
- `hdd1-{pindb,sqlite}.csv`: USB HDD (Seagate ST12000DM0007), 100 updates per trial, PinDB first.
- `*-trials.csv`: per-trial rows from stderr. `env-nvme.csv`, `env-hdd.csv`: `bench-env.ps1` output.

Summary and interpretation: [docs/SQL_BENCHMARKS.md](../../../docs/SQL_BENCHMARKS.md#sqlite-comparison-2026-12-15).
Do not compare update latencies across the two devices.
