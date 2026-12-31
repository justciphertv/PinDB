# Release-gate runs after the update work of Dec 30 (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `6fe7151` from a clean tree, Dec 31, 2026 about 10 AM US Central.
Scoreboards: [run1](run1/scoreboard.md), [run2](run2/scoreboard.md). Provisional (system SQLite 3.45.1, a
virtual disk, 8 and 16 threads oversubscribe 4 CPUs); no status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md
changes. `env.txt` shows a 2.10 GHz Xeon, as for `2a69f34`; this VM was noisy, so many rows have wide
intervals and read as unresolved.

**Workloads of 43:** run 1 21 passed, 14 unresolved, 8 failed; run 2 22, 14, 7. At `2a69f34`: 25, 5, 13.

**Since 2a69f34** (one-flush pages held until recorded, `ce7b79b`; leaf merge tried only under half full,
`6fe7151`; review 2 fixes). PinDB advantage, run 1 and run 2 (`2a69f34` in brackets):

- **Durable 1-row updates:** 100k 1.37/1.54x (1.17x), passing; 1M 1.10/1.02x (0.77x).
- **Inserts:** plain 100k 0.90/1.12x (1.02x), 1M 1.05/0.89x (0.97x); indexed 100k 0.86/0.84x (0.81x),
  1M 0.81/0.76x (0.83x), the one write row still failing.
- **1M reads:** pk 0.95/0.82x (0.99x), unique 0.71/0.82x (0.78x), prefix 0.77/0.80x (0.88x), composite
  0.81/0.88x (0.82x), range32 0.85/0.91x (0.96x); 100k reads pass or are unresolved near 1.0-1.5x.
- **Startup:** clean open 1.88/1.78x, open to first row 1.27/1.22x, first read after open alone 0.24/0.26x.
- **Unchanged:** memory 0.59/0.63x (58 against 35 MiB), file size 0.86x, WAL bytes per commit (passing),
  concurrency cells (passing).
