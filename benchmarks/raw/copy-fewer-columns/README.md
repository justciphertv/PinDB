# Copying fewer columns

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose this step on Dec 23,
2026 ("Copy fewer columns"). Two commits, no change to the file format, the log format or the
commit protocol:

- c21ba60: every scan under a sort, an aggregation or a join copies only the columns the query
  reads above it, marked after planning (`crates/pinsql/src/plan/used.rs`); the rest stay NULL.
- 9c62a87: a bare column of an owned row (sort keys, group keys, aggregate arguments,
  projections) is evaluated as a clone, without the general evaluator.

**Instructions per row** (callgrind, `joinbench`, 200,000 orders), 8b6dc35 against 9c62a87:
`top_k` about 191 fewer (12%), `group_scan` about 368 fewer, `left_join` about 367 fewer,
`pk_join` about 140 fewer (2%: that query reads every column, and most of its time is the tree
walk of each probe).

**joinbench, three-way.** `joinbench-three-way.csv`: 6 rounds of `--trials 5`, rotating order:
PinDB at 8b6dc35 (before), PinDB at 9c62a87 (after), and `sqlite-joinbench` (SQLite 3.45.1).
Checksums match in every round. Medians, microseconds per statement:

| Workload | Before | After | After / before | After faster | After / SQLite |
|---|---:|---:|---:|---:|---:|
| `top_k` | 47,070 | 32,525 | 0.680 | 5 of 6 | 2.72 |
| `group_scan` | 83,579 | 68,942 | 0.812 | 6 of 6 | 0.62 |
| `left_join` | 3,907 | 3,413 | 0.918 | 6 of 6 | 2.42 |
| `group_join` | 4,157 | 3,607 | 0.886 | 5 of 6 | 2.16 |
| `pk_join` | 1,249 | 951 | 0.802 | 5 of 6 | 2.32 |
| `pk_lookups` | 1,089 | 1,032 | 0.953 | 4 of 6 | 0.61 |
| `full_scan` | 17,727 | 14,230 | 0.887 | 5 of 6 | 2.05 |

The time gains run larger than the instruction counts, from fewer allocations and less memory
touched per row; `full_scan` and `pk_lookups` run code these commits do not change, so their rows
show this VM's noise (about 10%). Read the `pk_join` row with that in mind.

**Read paths.** `sqlbench-ab.csv`: 8 alternating rounds of `sqlbench --trials 5`, 8b6dc35 against
9c62a87. No path slower: prepared point read 0.872, prepared range 0.963, borrowed range visit
0.976, unprepared point read 0.950, raw storage paths 0.96 to 1.00.

**Correctness.** The SQLite differential passes (`query` profile seeds 1 to 60, `base` and
`indexed` 1 to 20), and the pinsql suite, the join and filter tests included, passes.
