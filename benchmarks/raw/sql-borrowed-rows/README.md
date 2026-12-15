# Phase 12A borrowed rows: NVMe A/B against SQLite

Device: internal NVMe (Intel SSDPEKNW010T8), i9-9900K, Windows 10.0.26200 (`env-nvme.csv` from the
earlier SQLite run on the same machine). Scratch: `%LOCALAPPDATA%\Temp\pindb-p12` on C:.

Three rounds, each running in order:

- `nvme{i}-base-fixed.csv`: engine at b71315c with the Phase 12A `sqlbench` harness (non-allocating
  name check), built from a worktree without the `sql_visit_ref` path.
- `nvme{i}-12a.csv`: commit 20e016f.
- `nvme{i}-sqlite.csv`: `benchmarks/sqlite-sqlbench.c` at 20e016f, winsqlite3 3.43.2.

Every binary ran `--trials 3 --update-ops 300` (100,000 rows, 10,000 reads). `*-trials.csv` holds the
per-trial rows. Summary: [SQL benchmarks](../../../docs/SQL_BENCHMARKS.md#phase-12a-borrowed-rows-2026-12-15).
