# Phase 14A: operator tree, memory meter, cancellation

Cloud VM, 4 vCPUs, Linux, overlay disk. Provisional, like every cloud result: the qualifying
Windows baseline is not done yet.

`sqlbench-ab.csv`: `sqlbench --trials 5` (100,000 rows, 16 MiB cache), 8 alternating rounds
(baseline first in odd rounds), latency profile. `base` is fe210a2, `new` is the 14A commit.
Each file's rows are the median over its 5 trials. `sqlbench-ab-summary.txt` gives the median
over rounds and the number of rounds the new build was faster.

| Workload | Path | Baseline ns | 14A ns | Ratio |
|---|---|---:|---:|---:|
| point_read | sql_prepared | 2101.9 | 2094.1 | 0.996 |
| range_read (32 rows) | sql_prepared | 12280.0 | 12038.8 | 0.980 |
| range_read (32 rows) | sql_visit_ref | 8754.7 | 8328.3 | 0.951 |

All three are inside the ±5% acceptance band. The `update_one` rows are durable commits on the
overlay disk and swing by tens of percent between rounds on paths this change does not touch
(`raw_autocommit` 1.11x), so they say nothing about it.

`cancelbench.csv`: `cancelbench --runs 20` (1,000,000 rows). A full scan that matches no row is
cancelled from another thread 20 ms after it starts; the time is from the `cancel` call to the
`Cancelled` error. Worst case 0.25 ms in this file (0.26 ms in an earlier run of 20); the
acceptance bound is 10 ms.
