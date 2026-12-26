# Phase 14F: cost-based planning (cloud VM, provisional)

4-CPU cloud VM, Linux, everything cached. Commit a7eb6cb is the base ("base"); the 14F build is
"new". Not release evidence.

* `calibrate-200k.csv`: `planbench --mode calibrate`, per-row costs behind the model's constants.
* `planbench-suite-200k.csv`: `planbench --trials 3`. Every alternative plan of each of 24 queries,
  measured in 3 alternating rounds; `chosen` marks the cost planner's plan, `rules` the plan
  prepared before `ANALYZE`. Summary lines at the end: the chosen plan is within 10% of the
  fastest for 24 of 24, and never more than 10% slower than the rule plan. Every alternative
  returned the same row count and checksum.
* `planning-200k.csv`: `planbench --mode planning`, microseconds per prepare without and with
  statistics, and how many plans the search compared.
* `idxbench/`: `idxbench` 6 alternating rounds of base, new (no statistics, `rules-*`) and new with
  `--analyze 1` (`cost-*`). Every read within 3.3% across both comparisons; plans unchanged.
* `sqlbench/`: `sqlbench` 8 alternating rounds, base and new (taken before the search was pruned;
  the path without statistics is unchanged since). `summary.txt` has median ratios: SQL paths
  within 4.2%; `relational_typed` range 1.08 (it calls no changed code; an A/A run of one binary
  spreads about 2%).

SQLite differential: `sqldiff --profile query --analyze-every 25`, seeds 1 to 60, and
`--analyze-every 5`, seeds 61 to 120, 400 statements each, against SQLite 3.45.1: 0 mismatches.
