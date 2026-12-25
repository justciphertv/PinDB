# Release-gate run after lighter read checks and startup work (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` at `792ebea`, from a clean tree, on the same kind of 4-CPU cloud VM as
[gate-cloud-889dbf6](../gate-cloud-889dbf6/README.md) (earlier on Dec 24), late on Dec 24, 2026 (US Central). The
scoreboard is [scoreboard.md](scoreboard.md); the machine record is [env.txt](env.txt); every CSV and log is here. The
owner asked for this run ("Fresh scoreboard").

**Everything here is provisional**, for the same reasons as before: system SQLite 3.45.1, not 3.55.0; a virtual disk;
4 CPUs, so the 8- and 16-thread cells oversubscribe the machine. No status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md
changes because of this run.

**Workloads:** 24 passed, 1 unresolved and 18 failed of 43, against 20, 5 and 17 of 42 at 889dbf6. The new row is
open to first row (4627941). Gate rows: write amplification, concurrent durable transactions and concurrent readers
pass; mixed workloads are unresolved (mixed_writes at 4 threads); the other eleven fail.

What changed since 889dbf6:

- **Startup** clean open went from 0.41x to 2.03x SQLite's speed (commit thread started with the first command,
  26a49fd; catalog marker read once, 9bad1c3), and opening to the first row is 1.41x (82 against 113 µs). The first
  read alone is 0.27x, up from 0.10x; SQLite reads its schema during that step, PinDB during open.
- **1M-row reads** with a 16 MiB cache: pk_point 0.60x to 0.72x, prefix_eq16 0.43x to 0.73x, composite_eq_range 0.40x
  to 0.68x, range32 0.53x to 0.80x, unique_point 0.50x to 0.56x, and range1024 now passes at 1.28x (page-check
  bitmap 43a793e, word-wise overlap check 2faa44b, lighter read checks 792ebea).
- **Concurrent durable writers** at 8 and 16 threads rose to 3.03x and 4.15x, and mixed writes at 8 and 16 threads to
  1.80x and 2.37x. Nothing in this range of commits targets them, so part of it is likely run-to-run variance.
- **Memory:** peak RSS over the concurrency cells 55.4 MiB against SQLite's 34.5 (0.62x; 0.43x at 889dbf6, before
  the reader-cache default fell to 32 pages).
- **Inserts** 0.61x to 0.66x and **durable updates** 0.64x to 0.65x are still behind; their main cost is the two
  flushes per commit.

Moved the other way: unique_point at 100k went from unresolved (0.92x) to failed (0.89x), and update_indexed at 100k
from unresolved (0.76x) to failed (0.65x). Concurrent readers are 1.59x to 2.36x, a little below 889dbf6's 1.74x to
2.42x, within the spread these cells showed on Dec 22 and 24.
