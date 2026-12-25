# Release-gate runs at 2fc02ac on a slower, noisier VM (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `2fc02ac`, from a clean tree, early on Dec 25, 2026 (US Central), on
the same kind of 4-CPU cloud VM as [gate-cloud-792ebea](../gate-cloud-792ebea/README.md). Scoreboards:
[run1/scoreboard.md](run1/scoreboard.md) and [run2/scoreboard.md](run2/scoreboard.md). The owner asked for this run
("Fresh scoreboard"). Everything here is provisional (system SQLite 3.45.1, a virtual disk, 4 CPUs).

**Workloads of 43:** run 1 15 passed, 13 unresolved, 15 failed; run 2 16, 10, 17. At 792ebea: 24, 1, 18.

**The machine was slower than for the 792ebea run, for SQLite too.** SQLite's own figures, same binary and flags:
pk_point at 100k 1.79 to 2.16-2.48 µs, unique_point at 1M 5.37 to 7.90-8.97 µs, update_indexed at 100k 202 to
349-371 µs, writers at 4 threads 3,737 to 1,582-1,894 per second, readers at 4 threads
860k to 485k-543k per second. Intervals are wider, so many cells that passed with 3 or 4 of 4 rounds won before are
unresolved now.

**Startup** looks worse (clean open 2.03x to 1.07-1.29x, open to first row 1.41x to 0.73-0.88x), but no commit since
792ebea caused it: `startup-bisect/` runs concbench's startup rows for 792ebea, e9144cb, 0d6e839 and 2fc02ac three
times each on the same machine at the same hour, and all four take about 60 µs for the first read and 100-120 µs to
open (p50), against 30 and 53 µs for 792ebea in its own gate run. SQLite's startup did not slow; PinDB's open and
first read touch the disk in ways SQLite's do not.

**Where the read changes since 792ebea show through the noise** (both runs agree): unique_point at 1M 0.56x to
0.75-0.76x SQLite's speed, pk_point at 1M 0.72x to 0.88-0.90x, unique_point at 100k 0.89x to 0.87-1.09x
(unresolved in run 2, 3 of 4 rounds won). Inserts (0.50-0.60x) and durable updates (0.44-0.67x) are still behind.
