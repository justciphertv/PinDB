# Handing cached pages to the commit (rejected)

Base `df2119c`. When a commit rewrites a committed page that is in the staging cache, the cache
and the commit share the decoded page, so the commit copies it before editing. The prototype
dropped the cache's reference first, so the commit could edit the page without a copy. File
formats and flushes were unchanged.

**Rejected: it allocated about 20% fewer bytes per indexed insert, but no end-to-end gain was
confirmed, and native indexed inserts leaned slower on Linux.** The rule set before the repeat
runs was to keep it only if indexed inserts got faster end to end and nothing else was clearly
slower. The code was removed; `rejected.patch` holds it with its test.

`base` and `same` are identical binaries, so `same/base` shows the noise. `defer` is the
prototype. Ratios below 1 are faster, with rounds won.

## End to end, prepared SQL, mean time per operation

Against the average of the two identical builds in the same round, with 95% bootstrap intervals
(`pooled.py`).

| | Linux, 24 rounds | Windows, runs 1 and 2, 36 rounds |
|---|---|---|
| Indexed insert | 0.947 (15/24) [0.840 1.008] | 0.992 (20/36) [0.977 1.014] |
| Plain insert | 1.005 (10/24) [0.938 1.057] | 0.986 (24/36) [0.953 0.999] |
| Indexed update | 0.969 (15/24) [0.924 1.006] | 1.009 (14/36) [0.983 1.013] |

Linux may hide a gain of a few percent: its interval is wide, and it was not repeated. The
Windows plain-insert interval just excludes 1, but that workload was not the target, and
its allocations fell only 3.5% in the Linux profile.

## Write profile on Linux, 18 rounds, against `base`

| | Bytes allocated | Tree staging | Wall time | Wall, `same/base` |
|---|---|---|---|---|
| Prepared indexed insert | 0.778 (18/18) | 0.943 (14/18) | 0.954 (13/18) | 0.983 (11/18) |
| Unprepared indexed insert | 0.796 (18/18) | 0.911 (15/18) | 0.932 (16/18) | 0.926 (11/18) |
| Native indexed insert | 0.840 (18/18) | 1.060 (8/18) | 1.073 (6/18) | 1.010 (8/18) |
| Native indexed insert, batch | 0.794 (18/18) | 1.038 (8/18) | 1.062 (7/18) | 1.021 (7/18) |
| Indexed update | 0.815 (18/18) | 1.000 (9/18) | 0.951 (12/18) | 0.985 (10/18) |

The native slowdown first appeared in 6 rounds. In the 12 later rounds alone, the one-row form was
again slower (1.077, 4/12, identical build 1.010); the batch form was within noise (1.056, 5/12,
identical build 1.046). Windows did not show it (0.995 and 1.011, 6 rounds). Its cause was not found.

## Reads during writes

The first four Linux rounds suggested 8% and 12% fewer reads per second with one and four
workers. That did not repeat over 24 rounds: 0.979 (10/24) and 0.999 (12/24), against 0.976 and
1.035 for the identical build. Windows, 6 rounds: 0.984 (2/6) and 1.011 (3/6).

## Limits

- Windows timings are provisional: the measured drive is about 98% full.
- SQLite was not rerun.
- The new test passed on Windows and failed with the change disabled. The full gates were not
  run on the prototype.

## Files

`ixrun2.sh` ran the end-to-end rounds, `fgprof.sh` the profile and `repeat.sh` the Linux repeat.
`linux/e2e` also holds the first four reader rounds; `linux/snapio` holds the 24-round repeat.
`summary.py <dir>` summarises a result directory; `pooled.py <dir>...` makes the first table.
