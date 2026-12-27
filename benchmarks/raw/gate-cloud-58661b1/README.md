# Release-gate runs after the Dec 27 memory and insert work (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `58661b1` from a clean tree, Dec 27, 2026 about 5:20 PM US Central,
on the same kind of 4-CPU cloud VM as this morning's runs at `33bada6`
([gate-cloud-33bada6](../gate-cloud-33bada6/README.md)). Scoreboards: [run1](run1/scoreboard.md),
[run2](run2/scoreboard.md). Provisional (system SQLite 3.45.1, a virtual disk, 8 and 16 threads
oversubscribe 4 CPUs); no status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes.

**Workloads of 43:** run 1 23 passed, 11 unresolved, 9 failed; run 2 25, 7, 11. At `33bada6`: 19, 17, 7 and
19, 10, 14.

**Since 33bada6** (memory handed back at shutdown and after commits, ADR 0031; unique-index checks reuse
searched leaves). PinDB advantage, run 1 and run 2 (this morning's in brackets):

- **Peak memory:** 0.57/0.59x (0.38/0.38x): 58.5 MiB against SQLite's 34.4. Still failing.
- **Writes:** indexed inserts 100k 0.88/0.91x (0.85/0.72x), 1M 0.83/0.86x (0.91/0.78x); plain inserts 100k
  0.94/0.91x (0.93/0.75x), 1M 0.86/0.83x (0.96/0.81x); durable updates vary with fsync, 0.65-0.82x (0.61-0.86x).
  Concurrent writers at 16 threads 4.35/4.40x (3.23/3.42x).
- **Startup:** clean open 1.04/1.29x (1.95/1.82x) and open to first row 0.73/0.95x (1.38/1.22x) look worse,
  but PinDB's own times are about the same (clean open 73-90 us against 63-88 this morning): SQLite ran
  faster on this machine tonight (90-92 us against 119-160). First read after open 0.20/0.20x (0.23/0.25x).
- **Reads:** 100k all passing; at 1M, prefix 0.88/0.91x, composite 0.81/0.84x, unique 0.81/0.83x, range32
  0.94/0.98x, pk 1.00/1.08x, range1024 1.32/1.29x. Concurrent readers pass.
- **Unchanged:** file size 0.86x, WAL bytes per commit (passing).
