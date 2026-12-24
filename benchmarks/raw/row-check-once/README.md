# Row checks once per cached leaf

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Check once per
page" on Dec 24, 2026. One commit; no change to the file format, the log format or the commit
protocol. Design and consequences: [ADR 0024](../../../docs/adr/0024-row-checks-once-per-cached-leaf.md).

**Instructions** (callgrind, `joinbench --trials 3`, the visits only, against c85ebf7):
`full_scan` 2,712M to 2,409M (−11%), `top_k` 2,989M to 2,685M (−10%). A repeated full scan went
from 444 to 386 instructions per row; the first scan of a leaf does a little more, since it
checks the leaf's rows and then reads them.

**joinbench, per workload.** `joinbench-scans.csv`: 10 alternating rounds of `--trials 3
--only W` against c85ebf7, and 6 rounds of c85ebf7 against itself as a control.

| Workload | After / before | After faster | Same-build control |
|---|---:|---:|---:|
| `full_scan` | 0.894 | 10 of 10 | 0.96 |
| `top_k` | 0.906 | 9 of 10 | 1.00 |
| `group_scan` | 0.998 | 5 of 10 | 1.02 |

`group_scan` spends most of its time hashing groups, so it is level. A first three-way run
against SQLite on all workloads read the scans 7 to 16% slower, then this focused run and its
control read them faster; that first run was noise.

**sqlbench.** `sqlbench.csv`: 8 alternating rounds of `--trials 5` against bd59b6c. Every read
path came out between 0.81 and 1.12, inside this VM's spread; short range reads do not check
or mark the leaves they read only part of.

**Tests:** `scans_check_a_leaf_once_and_still_refuse_a_damaged_row` (a damaged row written under
a checked leaf is refused on every scan of a new snapshot; the old snapshot still reads its
rows), `every_row_layout_has_its_own_check_mark`, and
`a_node_taken_for_change_loses_its_mark_and_a_plain_copy_keeps_it`.
