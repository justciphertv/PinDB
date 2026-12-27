# Release-gate runs after the Dec 26-27 speed work (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `33bada6`, from a clean tree, on Dec 27, 2026 around 10 AM US
Central, on a 4-CPU cloud VM like the earlier runs (this one boots a newer kernel). Scoreboards:
[run1/scoreboard.md](run1/scoreboard.md) and [run2/scoreboard.md](run2/scoreboard.md). The owner asked for a
fresh scoreboard. Everything here is provisional (system SQLite 3.45.1, not 3.55.0; a virtual disk; 8 and 16
threads oversubscribe the 4 CPUs). No status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes.

**Workloads of 43:** run 1 19 passed, 17 unresolved, 7 failed; run 2 19, 10, 14. At `b7434a5` (Dec 26,
[gate-cloud-b7434a5](../gate-cloud-b7434a5/README.md)): 19, 7, 17 and 22, 4, 17.

**The machine.** SQLite's 100k reads ran slower than on Dec 26 (pk_point 2.33-2.83 us against 1.67), which
flatters PinDB's 100k read ratios; its 1M reads and its writes were close to Dec 26.

**Since b7434a5** (one flush per commit as an option, commit on the calling thread, the lighter write set, less
page work at commit, the four-way page cache by default, reused page buffers). PinDB advantage, run 1 and run 2:

- **Better:** plain inserts 100k 0.54/0.50x to 0.93/0.75x, 1M 0.56/0.57x to 0.96/0.81x; indexed inserts 100k
  0.53/0.56x to 0.85/0.72x, 1M 0.58/0.54x to 0.91/0.78x; durable updates 100k 0.65/0.50x to 0.77/0.74x, 1M
  0.66/0.52x to 0.86/0.61x; pk_point 1M 0.92/0.75x to 1.04/0.83x; range32 1M 0.83/0.64x to 0.91/0.91x;
  composite 1M 0.73/0.67x to 0.80/0.77x; range1024 1M 1.13/0.89x to 1.29/1.24x; unprepared SQL point read
  0.82/0.74x to 1.03/0.96x; prepared SQL range read 0.84/0.76x to 1.14/1.01x; clean open 1.05/1.67x to
  1.95/1.82x; open to first row 0.83/1.11x to 1.38/1.22x; first read alone 0.18/0.19x to 0.23/0.25x.
- **About the same:** unique_point 1M 0.81/0.68x to 0.81/0.67x; prefix_eq16 1M 0.77/0.60x to 0.82/0.60x;
  file size 0.86x; WAL bytes per commit (passing); threaded writers and readers (passing, readers at 8 and 16
  threads a little lower).
- **Worse:** peak memory over the concurrency cells 0.62/0.61x to 0.38/0.38x (89.9 MiB against SQLite's 34.5).

**Peak memory.** Bisected with `concbench --rows 100000 --threads 1`: 12.5 MiB at `55054a7`, 46 MiB at
`55bac53` (commit on the calling thread, ADR 0029). Under massif the heap peaks at the same 35 MB in both; the
difference is what stays resident after loading. concbench loads 100k rows in 800-row commits, and since
`55bac53` those commits are staged on the loading thread, whose allocator keeps most of the freed memory
(the worker's gives it back). A patch that sends commits of more than 1,024 writes to the worker
([large-commits-to-worker/](large-commits-to-worker/)) brought concbench back to 12.8 MiB at one thread and
45.5 MiB at 16, but made 500-row indexed inserts 21% slower and single-row updates 12% slower (8 rounds, fsync
replaced by a no-op, `t*.csv`, `to` without and `tn` with the patch). It is not applied.
