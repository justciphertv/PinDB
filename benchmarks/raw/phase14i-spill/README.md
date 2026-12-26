# Phase 14I: sorts and hash joins that spill to temporary files (cloud VM, provisional)

4-CPU cloud VM, Linux, everything cached, temporary files on the same disk. The 14H build
(3e18f8b) is "old"; the 14I build is "new". Not release evidence.

* `planbench-spill-200k.csv`: `planbench --mode spill --trials 5`. Each read is visited (not
  collected) with room in memory and with `spill_threshold_bytes` a tenth of its rows' bytes
  (`row_bytes`, values counted at 16 bytes plus TEXT bytes), median of 5 alternating rounds:
  * full sort of 200,000 rows by `(e, pad)`: 0.66x the in-memory time (ten 20,000-row runs sort
    faster than one 200,000-row sort; the merge is cheap);
  * hash join of 200,000 by 50,000 rows returning 50,000: 2.2x, most of it the sort that puts
    the joined rows back in the in-memory order.
  Both give the same rows, in the same order, as in memory (checked by the benchmark).
* `calibrate-sort-old-new.txt`: `planbench --mode calibrate` full sort of 200,000 rows in memory,
  5 alternating rounds, microseconds: old median 340,665, new 325,980. The sort now runs through
  the spilling sorter, unchanged in memory.
* `joinbench/`, `sqlbench/`, `idxbench/`: 6, 8 and 4 alternating rounds; `rerun/` has joinbench
  and idxbench again with 8 rounds. Every workload within 3.8%, except idxbench `pk_point`
  (1.04x to 1.06x in both runs). `pk_point` runs the point fast path, which 14I does not change:
  under callgrind the prepared point read of `sqlbench` runs 129.9M instructions new against
  130.1M old, so the difference is timing, most likely code layout.

SQLite differential against SQLite 3.45.1 with PinSQL spilling at every row
(`sqldiff --spill-threshold 1`): `--profile query` seeds 1 to 40, `--profile indexed --unordered`
seeds 1 to 20, and `--spill-threshold 600 --analyze-every 7` query seeds 41 to 80: 0 mismatches.
