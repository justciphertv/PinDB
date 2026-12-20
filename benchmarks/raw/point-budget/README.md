# SQL point-read result budget fix

`sqlbench --trials 3`, 100k rows, 6 alternating rounds, before/after built from the same tree.
Windows NVMe (C:, ~97% full): provisional.

| Path | Before median ns/op | After median ns/op |
|---|---:|---:|
| sql_prepared point_read | 1777 | 1668 |
| sql_unprepared point_read | 6530 | 6267 |

Overhead is below the noise floor; no speedup is claimed. Raw rounds: `results.csv`.
