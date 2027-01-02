# Release-gate runs after the result-row and insert work (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` three times at `54fa9c3` from a clean tree, Jan 2, 2027 about 6 AM US Central.
Scoreboards: [run1](run1/scoreboard.md), [run2](run2/scoreboard.md), [run3](run3/scoreboard.md). Provisional
(system SQLite 3.45.1, a virtual disk, 8 and 16 threads oversubscribe 4 CPUs); no status in
docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes.
Earlier the same morning, three runs at `5b68d22` ([run1](same-hour-5b68d22-run1/scoreboard.md),
[run2](same-hour-5b68d22-run2/scoreboard.md), [run3](same-hour-5b68d22-run3/scoreboard.md)) and one at `56cd818`
([same-hour-56cd818](same-hour-56cd818/scoreboard.md)) on the same machine.

**Workloads of 43 (passed, unresolved, failed):** `54fa9c3` 23/17/3, 22/16/5, 28/13/2. `5b68d22` 24/16/3, 22/15/6,
22/16/5. `56cd818` same morning 21/16/6; on Jan 1 ([gate-cloud-56cd818](../gate-cloud-56cd818/README.md)) 23/9/11,
23/15/5, 20/18/5.

**Why `54fa9c3` and not `5b68d22`:** the `5b68d22` runs had concurrent readers at 2.12-2.48x SQLite (4 threads)
against 2.96x for `56cd818` the same morning. Paired `concbench` runs (6 rounds, 4 threads, 100k reads per
thread) put `5b68d22` at 0.84x the reads per second of `9aee848`, with the same instructions per read under
cachegrind. The cause was `5b68d22` reusing one shared node box per commit batch; `54fa9c3` removes that reuse, and
the same paired runs then give 0.99x (4 threads) and 1.00x (16 threads).

PinDB advantage at `54fa9c3`, runs 1/2/3 (`56cd818` same morning in brackets):

- **Indexed inserts:** 100k 1.03/0.87/1.02x (0.83x), 1M 1.07/0.95/1.03x (0.88x). Jan 1: 0.80-0.81x and 0.73-0.93x.
- **SQL range reads, 100k:** prepared 0.95/0.76/1.08x (0.70x), visit_ref 1.11/1.13/1.26x (1.07x).
- **1M reads:** pk 0.97/1.06/1.21x (1.11x), prefix 0.96/0.97/1.34x (0.85x), composite 0.92/0.99/1.07x (0.89x),
  range32 0.99/1.08/1.25x (0.91x), range1024 1.30/1.27/1.54x (1.08x), unique 0.87/0.94/0.95x (0.93x).
- **Concurrent readers:** 4 threads 2.68/2.68/2.74x (2.96x), 8 threads 1.96/2.09/1.83x (2.11x), 16 threads
  1.72/1.67/1.68x (1.88x); all passing.
- **Startup:** first read after open 0.19/0.15/0.13x (0.14x), open to first row 1.04/0.77/0.71x (0.70x), clean
  open 1.47/1.08/1.00x (0.96x). Still the largest gap.
- **Memory:** 0.97/0.99/0.95x (0.97x), still just short of SQLite.
- **Durable updates:** 100k 1.26/1.16/1.44x (1.65x), 1M 1.41/0.95/1.56x (0.99x).
- **File size, write volume, writer and mixed concurrency cells:** unchanged, all passing.
