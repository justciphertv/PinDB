# Release-gate runs after Phase 14 and the review fixes (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` twice at `b7434a5`, from a clean tree, on Dec 26, 2026 around 11:30 AM US Central,
on the same kind of 4-CPU cloud VM as [gate-cloud-792ebea](../gate-cloud-792ebea/README.md) and
[gate-cloud-2fc02ac](../gate-cloud-2fc02ac/README.md). Scoreboards: [run1/scoreboard.md](run1/scoreboard.md) and
[run2/scoreboard.md](run2/scoreboard.md). The owner asked for a fresh scoreboard after Phase 14 to choose the next step.
Everything here is provisional (system SQLite 3.45.1, not 3.55.0; a virtual disk; 4 CPUs, so the 8- and 16-thread cells
oversubscribe the machine). No status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes because of these runs.

**Workloads of 43:** run 1 19 passed, 7 unresolved, 17 failed; run 2 22, 4, 17. At 792ebea (Dec 24): 24, 1, 18. At
2fc02ac (Dec 25): 15-16, 10-13, 15-17.

**The machine.** SQLite's reads ran at about the Dec 24 speed (pk_point at 100k 1.67-1.87 µs against 1.79; prefix_eq16
at 1M 4.51-4.58 against 4.60), but its durable and threaded work was slower: update_indexed at 100k 286-319 µs against
202, insert_plain at 100k 1.50-1.55 µs against 1.32, writers at 4 threads about 2,000 per second against 3,737, readers
at 4 threads 523k-534k per second against 860k. The VM also flips between a fast and a slow mode from one process to the
next (see `same-hour-ab/`), so intervals are wide and several cells moved by 20% or more between the two runs.

**Since 792ebea** (Phase 14A-14I, the 31 review fixes, and the read work from 792ebea to 9063f3d):

- **Better:** unique_point at 100k 0.89x to 1.13-1.38x (passes in run 2), unique_point at 1M 0.56x to 0.68-0.81x,
  pk_point at 1M 0.72x to 0.75-0.92x. Concurrent readers 1.82-2.61x and mixed reads 1.65-2.27x, all passing.
- **Unchanged:** covering reads at 1M 0.60-0.83x (range1024 0.89-1.13x), file size 0.86x, peak memory 0.61-0.62x
  (55.8 against 34.5 MiB), WAL bytes per commit 1.32-2.45x.
- **Lower ratios, mostly from the machine:** inserts 0.50-0.58x (0.60-0.66x), durable updates 0.50-0.66x (0.64-0.65x),
  unprepared SQL point read 0.74-0.82x (0.97x; SQLite took 3.5 µs today against 4.1), prepared SQL range read
  0.76-0.84x (0.95x). Startup: clean open 1.05-1.67x (2.03x), open to first row 0.83-1.11x (1.41x), first read alone
  0.18-0.19x (0.27x).

**Same-hour check** (`same-hour-ab/`), to tell code changes from the machine: 792ebea, a7eb6cb (review fixes done,
before 14E) and b7434a5 run back to back on this VM.

- concbench startup rows, 6 rounds, median of p50: open 67.8, 71.8, 69.6 µs; first read 41.3, 40.5, 42.3 µs; open to
  first row 105.3, 112.5, 111.2 µs. No startup regression.
- sqlbench, 6 rounds, median of p50: unprepared point read 3.53, 3.29, 3.41 µs; prepared range read 6.31, 6.44, 6.39 µs.
  Level with 792ebea; b7434a5 is 3.6% slower than a7eb6cb on the unprepared read, within what 14E-14I reported.
- idxbench at 100k, 12 rounds, mean per op: inserts and durable updates level (insert_plain 3.39, 3.45, 3.25 µs;
  insert_indexed 8.24, 8.31, 8.52 µs). Reads: best of 12 rounds level within 4% (pk_point 1.21, 1.14, 1.15 µs;
  unique_point 2.80, 2.00, 2.08 µs), but the medians put b7434a5 6-15% behind a7eb6cb (pk_point 1.20 against
  1.38 µs, unique_point 2.09 against 2.33) because more of its rounds landed in the VM's slow mode. A small read
  slowdown from the planner stages is not ruled out; an instruction-count comparison would settle it.

**Largest gaps left** (both runs, cloud): inserts 0.50-0.58x and durable updates 0.50-0.66x, where the two flushes per
commit are the main cost; 1M-row reads with a 16 MiB cache 0.60-0.92x; peak memory 0.62x; first read after open
0.18x (SQLite reads its schema in that step, PinDB at open); SQL statement paths 0.74-0.84x; file size 0.86x.
