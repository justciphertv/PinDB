# Staging a new row and its index entries directly

Base `2397e48` (engine code identical to `df2119c`). A single-row insert into a table with secondary indexes used
to collect the row and its index entries in a temporary map, then search the transaction's pending changes twice per
key: once to work out the size charge and once to insert. The entries' keys are always distinct, so they now go
straight into the pending changes with one search each (`WriteTransaction::apply_entries`).

Limits, conflict checks, savepoint undo, unique checks, file formats and both flushes are unchanged. The old path still
runs when a transaction first writes to a table, when it is close enough to a size limit that the exact charge
matters, for tables with foreign keys, and for updates, upserts and batch inserts.

**Kept.** The rule set beforehand was to keep it only if indexed inserts got faster end to end and nothing else was
clearly slower.

`base` and `same` are identical binaries, so `same / base` shows the noise. `defer` is the change. Ratios are medians of
paired per-round ratios; below 1 is faster, except for reads and commits per second. Rounds won are in round brackets, 95%
bootstrap intervals in square ones. Key format 2, row format 3, WAL record revision 2, Rust 1.98.1. Windows timings are
**provisional**: that drive is 98% full.

## End to end, prepared SQL, mean time per operation

Against the mean of the two identical builds (`pooled.py <dir>`).

| | Linux, 36 rounds | Same / base | Windows, 24 rounds | Same / base |
|---|---|---|---|---|
| Indexed insert | 0.933 (24/36) [0.845, 0.993] | 0.991 [0.960, 1.103] | 0.914 (21/24) [0.897, 0.959] | 1.006 [0.975, 1.030] |
| Plain insert | 1.043 (15/36) [0.964, 1.143] | 0.968 [0.903, 1.076] | 0.982 (14/24) [0.964, 1.048] | 0.991 [0.978, 1.032] |
| Indexed update | 0.948 (22/36) [0.904, 1.060] | 1.005 [0.974, 1.103] | 0.979 (16/24) [0.969, 1.011] | 0.967 [0.954, 1.006] |

Plain inserts and updates do not use the new path. No p99 change was resolved.

## Write profile, against `base` (`summary.py <dir>`)

| | Statement, Linux, 12 rounds | Wall, Linux | Wall, same / base | Statement, Windows, 6 rounds | Wall, Windows | Wall, same / base |
|---|---|---|---|---|---|---|
| Prepared indexed insert | 0.909 (10/12) | 1.024 (4/12) | 1.052 | 0.835 (6/6) | 0.970 (6/6) | 0.991 |
| Unprepared indexed insert | 0.839 (11/12) | 0.918 (10/12) | 1.034 | 0.897 (6/6) | 0.970 (5/6) | 1.017 |
| Native indexed insert | 0.838 (8/12) | 0.947 (7/12) | 1.026 | 0.822 (6/6) | 0.965 (6/6) | 0.997 |
| Native indexed insert, batch | 1.076 (2/12) | 1.029 (4/12) | 1.067 | 1.023 (1/6) | 1.000 (3/6) | 0.999 |

Statements are consistently cheaper. On Linux the prepared wall time did not improve in this profile, because commit time
varied by more than the saving. The batch path is unchanged code.

## Reads during writes (`extra.py readers <dir>`)

Half readers, half writers, against the mean of the identical builds.

| | Linux, 1 worker | Linux, 4 workers | Windows, 1 worker | Windows, 4 workers |
|---|---|---|---|---|
| Rounds | 24 | 24 | 12 | 12 |
| Reads per second | 0.995 [0.937, 1.033] | 1.016 [0.941, 1.093] | 1.013 [0.968, 1.041] | 0.995 [0.981, 1.009] |
| Commits per second | 1.000 [0.978, 1.044] | 0.957 [0.914, 1.138] | 0.965 [0.939, 1.016] | 0.992 [0.983, 1.002] |
| Commit p99 | 0.877 [0.748, 1.155] | 0.967 [0.794, 1.311] | 1.011 [0.898, 1.263] | 1.083 [0.712, 1.754] |

No difference was resolved. The p99 intervals are wide, so a small tail change is not ruled out.

## SQLite 3.55.0, Linux, 12 rounds (`extra.py sqlite linux/sqlite`)

`synchronous=FULL`, the same 16 MiB cache and an equivalent 64 MiB checkpoint budget. Median µs per row or update.

| | Before | After | SQLite | After / SQLite | Rounds won against SQLite |
|---|---:|---:|---:|---|---|
| Indexed insert | 8.73 | 7.46 | 4.60 | 1.44 [1.35, 1.75] | 0/12 |
| Plain insert | 2.80 | 2.75 | 1.00 | 2.63 [2.45, 2.77] | 0/12 |
| Indexed update | 653 | 747 | 524 | 1.38 [1.28, 1.51] | 0/12 |

SQLite won every round. In these rounds indexed inserts took 0.841 (10/12) [0.700, 0.975] of the previous build's time;
the 36-round comparison above is the better estimate of the gain. The paired ratio for updates was 0.963 (7/12), although
their separate medians moved the other way. The release gate stays open.

## Files

`ixrun2.sh` ran the end-to-end rounds, `fgprof.sh` the profile and `readers-sqlite.sh` the Linux reader and SQLite rounds.
The Windows reader rounds used the same loop with 12 rounds.
