# Phase 14G: pushdown and index choice (cloud VM, provisional)

4-CPU cloud VM, Linux, everything cached. The 14F build (d63c019) is "old"; the 14G build is
"new". Not release evidence.

* `planbench-suite-200k.csv`: `planbench --trials 3`, 28 queries (q25 to q28 are new for 14G).
  The chosen plan is within 10% of the fastest for 28 of 28, and never more than 10% slower
  than the rule plan. Every alternative returned the same row count and checksum.
* `planbench-q25-q28-14f.csv`: the same four new queries on the 14F build, for comparison:
  q25 join with a covering index read 18.4 ms (now 6.4 ms), q26 join `ORDER BY ... LIMIT`
  57 ms (now 7.5 µs), q27 comparison carried across a join equality 53 ms by the rules
  (now 57 µs), q28 `HAVING` on a group column 46.5 ms (now 15 ms).
* `joinbench/`: 6 alternating rounds, old and new: every workload within 1.7%.
* `sqlbench/`: 8 alternating rounds: every path within 3.0%.
* `idxbench/`: 4 alternating rounds without statistics (the rule planner): every read within
  3.1%; plans unchanged.

`summary.txt` in each folder has the median ratio (new / old) and how many rounds new was faster.

SQLite differential against SQLite 3.45.1, 0 mismatches in every run: `sqldiff --profile query`
seeds 1 to 220 (without `ANALYZE`, and with it every 4, 6 or 10 statements), `--profile indexed
--unordered` seeds 1 to 90 (with and without, every 7 or 8), and the base profile seeds 1 to 60
(every 5 or 9).
