# Phase 14H: EXPLAIN COSTS and EXPLAIN ANALYZE (cloud VM, provisional)

4-CPU cloud VM, Linux, everything cached. The 14G build (96bdde2) is "old"; the 14H build is
"new". Not release evidence.

* `explain-200k-run1..3.csv`: `planbench --mode explain --trials 6`, 200,000 rows, three 32-row
  reads (a primary-key range, a covering unique-index range, a primary-key range with a
  residual filter), 12 alternating rounds of 2,000 executions each. Columns:
  * `plain_us`, `analyze_us`, `ratio`: the prepared statement and its prepared `EXPLAIN ANALYZE`
    through `execute_prepared`, which includes the text `EXPLAIN ANALYZE` returns.
  * `tree_us`, `tree_profiled_us`, `profiled_ratio`: the same plan run as a plain execution runs
    it, rows discarded, unmeasured and measured (`Session::run_discarding`). This is the cost
    of measuring: 0.998 to 1.046 (acceptance: under 5%).
* `explain-200k-aa.csv`: the same with `PLANBENCH_AA=1`, which runs the unmeasured plan in both
  columns: 0.998 to 1.004, the spread of the method.
* `joinbench/`, `sqlbench/`, `idxbench/`: 6, 8 and 4 alternating rounds, old and new, with
  `summary.txt`: every workload within 2.8% (`range1024` 1.022 and 1.028 in 4 rounds, the only
  lean past 2%).

SQLite differential against SQLite 3.45.1, 0 mismatches: `sqldiff --profile query` seeds 1 to
40 (`ANALYZE` every 10 statements) and 41 to 70 (none), `--profile indexed --unordered` seeds 1
to 20 (every 7).
