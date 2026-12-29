# Release-gate run after writing the log ahead (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` once at `2a69f34` from a clean tree, Dec 29, 2026 about 8:40 PM US Central
(Dec 28). Scoreboard: [run1](run1/scoreboard.md). Provisional (system SQLite 3.45.1, a virtual disk, 8 and 16
threads oversubscribe 4 CPUs); no status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes.

**A different machine again.** `env.txt` shows a 2.10 GHz Xeon; the `9aadfd1` runs
([gate-cloud-9aadfd1](../gate-cloud-9aadfd1/README.md)) had 2.80 GHz. Compare PinDB-to-SQLite ratios, not times.

**Workloads of 43:** 25 passed, 5 unresolved, 13 failed (`9aadfd1`: 26, 3, 14 and 24, 4, 15).

**Writes, since 9aadfd1** (the WAL written ahead with zeros, ADR 0032). PinDB advantage (`9aadfd1` run 1 in
brackets):

- Plain batch inserts: 1.02x at 100k (0.77x), 0.97x at 1M (0.76x).
- Indexed batch inserts: 0.81x at 100k (0.72x), 0.83x at 1M (0.71x).
- Durable 1-row updates: 1.17x at 100k (0.75x), 3 of 4 rounds won; 0.77x at 1M (0.73x).

**Startup** looks lower here (open to first row 1.09x, against 1.32/1.43x), but the old and new builds
measure the same on this machine: `scripts/openab.sh`-style rounds, 25 opens each, open to first row
73-102 µs for `9aadfd1`, 71-77 µs for `2a69f34`, 79-84 µs for SQLite.

Memory (peak 59.2 against 34.4 MiB, 0.58x), reads and the concurrency cells are where they were.
