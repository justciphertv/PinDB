# Release-gate runs with compact leaves (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` three times at `0610f96` from a clean tree, Dec 31, 2026 about 12:30 PM US
Central. The gate's PinDB runs now create files with `--leaf-format 2` (compact leaves, ADR 0033).
Scoreboards: [run1](run1/scoreboard.md), [run2](run2/scoreboard.md), [run3](run3/scoreboard.md). Provisional
(system SQLite 3.45.1, a virtual disk, 8 and 16 threads oversubscribe 4 CPUs); no status in
docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes. Same 2.10 GHz Xeon as `6fe7151`. Run 1 was noisy (its
first 1M round ran PinDB's prefix scan 1.5x slower than the other three), so a third run was added.

**Workloads of 43:** run 1 24 passed, 11 unresolved, 8 failed; run 2 21, 18, 4; run 3 26, 14, 3. At `6fe7151`
this morning: 21, 14, 8 and 22, 14, 7.

PinDB advantage, runs 1/2/3 (`6fe7151` runs 1/2 in brackets):

- **File size:** 1.10x at 1M and 1.11x at 100k, now passing (0.86x). 157.8 MB against SQLite's 174.0 MB.
- **WAL bytes per commit, indexed inserts:** 1M 2.12x (1.32x), 100k 3.70x (2.45x).
- **Memory:** 0.70/0.68/0.67x (0.59/0.63x), 49.5 against 34.5 MiB; still failing.
- **1M reads:** pk 0.79/0.97/1.00x (0.95/0.82x), prefix 0.65/0.89/1.14x (0.77/0.80x), composite
  0.69/1.07/1.21x (0.81/0.88x), range32 0.83/1.19/1.22x (0.85/0.91x), range1024 0.97/1.72/1.42x
  (1.21/1.14x), unique 0.67/0.86/0.85x (0.71/0.82x).
- **100k covering scans, slightly slower on cached pages:** prefix 0.95/0.98/0.96x (1.02/1.08x), composite
  1.02/1.08/0.79x (1.11/1.37x), range32 0.94/0.86/0.85x (1.05/1.23x). Each returned key is rebuilt from the
  leaf's shared prefix.
- **Writes:** indexed inserts 100k 1.12/0.87/0.84x, 1M 0.95/0.80/0.95x; durable updates 100k 1.46/1.11/1.23x,
  1M 1.12/1.08/1.03x.
- **Startup:** first read after open 0.21/0.31/0.23x, still failing; clean open and open to first row noisy.
- **Concurrency cells:** all passing, as before.
