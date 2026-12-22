# Sharing page images with the log's delta bases (rejected)

Base `3173dac` (engine code identical to `df2119c`). The opt-in compact log format (WAL
revision 2) keeps a copy of each logged page, so that later changes can be stored as differences.
The prototype shared the staged page image instead of copying its 8 KiB. File formats and flushes
were unchanged, and the default log format (revision 1) was not affected.

**Rejected: indexed inserts allocated about 20% fewer bytes, but no end-to-end gain was
confirmed on either system.** The rule set before the final runs was to keep it only if indexed
inserts got faster end to end and nothing else was clearly slower. The code was removed;
`rejected.patch` holds it.

`base` and `same` are identical binaries, so `same/base` shows the noise. `defer` is the
prototype. Ratios below 1 are faster, except for reads per second. Rounds won are in brackets.

## End to end, prepared SQL, mean time per operation

Against the average of the two identical builds in the same round, with 95% bootstrap intervals
(`pooled.py`).

| | Linux, runs 1 and 2, 60 rounds | Windows, 24 rounds |
|---|---|---|
| Indexed insert | 0.983 (33/60) [0.956 1.018] | 0.981 (15/24) [0.958 1.003] |
| Plain insert | 0.993 (31/60) [0.955 1.016] | 0.981 (16/24) [0.923 1.006] |
| Indexed update | 0.982 (34/60) [0.960 1.015] | 0.993 (14/24) [0.985 1.003] |

Both systems lean about 2% faster on indexed inserts. That is too small to confirm here.

## Write profile, against `base`

| | Bytes, Linux | Wall, Linux, 12 rounds | Wall, `same/base` | Wall, Windows, 6 rounds | Wall, `same/base` |
|---|---|---|---|---|---|
| Prepared indexed insert | 0.793 | 0.978 (6/12) | 0.999 | 0.980 (3/6) | 1.012 |
| Unprepared indexed insert | 0.791 | 0.977 (7/12) | 1.037 | 0.972 (5/6) | 1.029 |
| Native indexed insert | 0.816 | 0.994 (6/12) | 0.948 | 0.985 (4/6) | 1.009 |
| Native indexed insert, batch | 0.778 | 1.059 (4/12) | 0.997 | 0.993 (4/6) | 1.012 |
| Plain insert, scattered keys | 0.816 | 0.933 (9/12) | 1.008 | 0.877 (6/6) | 0.984 |
| Indexed update | 0.878 | 0.970 (7/12) | 1.109 | 0.991 (3/6) | 0.941 |

Plain inserts with scattered keys were the exception: 7% and 12% less wall time. They were not the
target, and the end-to-end benchmark does not cover them. This would be the case to test first if
the idea is revisited.

## Reads during writes

Linux, 10 rounds in two runs: with four mixed workers, reads per second were 0.901 (3/10) against
0.860 for the identical build. Commit p99 with 16 mixed workers was 1.320 (2/10) against 0.998,
so a slower tail there is not ruled out. Windows, 4 rounds: reads per second were within 4%.

## Limits

- Windows timings are provisional: the measured drive is about 98% full.
- SQLite was not rerun.
- All 99 crash-matrix, database and write-buffer tests passed on Windows. The full gates were
  not run on the prototype.

## Files

`ixrun2.sh` ran the end-to-end and reader rounds and `fgprof.sh` the profile.
`summary.py <dir>` summarises a result directory; `pooled.py <dir>...` makes the first table.
