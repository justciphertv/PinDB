# Release-gate runs after the faster open (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `9aadfd1` from a clean tree, Dec 28, 2026 about 12 AM US Central.
Scoreboards: [run1](run1/scoreboard.md), [run2](run2/scoreboard.md). Provisional (system SQLite 3.45.1, a
virtual disk, 8 and 16 threads oversubscribe 4 CPUs); no status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md
changes.

**A different machine.** The container was rebuilt before these runs. `env.txt` shows a 2.80 GHz Xeon where
the `58661b1` runs ([gate-cloud-58661b1](../gate-cloud-58661b1/README.md)) had 2.10 GHz, and system calls cost
about four times as much (fstat 107 to 270 ns in a C loop). Compare ratios between these two runs, not
across machines.

**Workloads of 43:** run 1 26 passed, 3 unresolved, 14 failed; run 2 24, 4, 15. At `58661b1`: 23, 11, 9 and
25, 7, 11.

**Since 58661b1** (clean open reads the root once and builds less, `68ee1c5`; page buffers kept across a
reopen, `9aadfd1`). PinDB advantage, run 1 and run 2 (`58661b1` in brackets):

- **Startup:** clean open 1.75/1.95x (1.04/1.29x), 85-92 us against SQLite's 156-167; open to first row
  1.32/1.43x (0.73/0.95x), now passing; first read after open alone 0.31/0.35x (0.20/0.20x), 40 us against
  12-14. The category still fails on that row.
- **Writes:** plain inserts 100k 0.77/0.67x (0.94/0.91x), indexed 0.72/0.65x (0.88/0.91x); 1M 0.70-0.76x;
  durable updates 0.56-0.75x. This is the machine, not the code: idxbench at 100k, three rounds alternating
  the `58661b1` and `9aadfd1` gate binaries on this VM, gave plain inserts 2007-2169 and 1995-2060 ns per row,
  indexed 5608-6370 and 5524-6254, updates 401-457 and 397-431 us (SQLite 1476-1541, 4040-4391, 212-264).
- **Reads:** 100k all passing; 1M prefix 0.90/0.89x, composite 0.85/0.81x, unique 0.87/0.86x, range32
  0.93/0.90x, pk 1.00/1.03x, range1024 1.22/1.21x. Concurrent readers and mixed reads pass.
- **Memory:** peak 0.58/0.60x (0.57/0.59x), 57-59 MiB against 34.4.
- **Unchanged:** file size 0.86x, WAL bytes per commit (passing).
