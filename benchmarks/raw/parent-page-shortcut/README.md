# Parent-page shortcut for sorted inserts (rejected)

Base `006bf90`. A commit applies its keys in sorted order. The prototype remembered the parent
of the last leaf it inserted into and, when the next key fell under the same parent, went
straight there instead of descending from the root. File formats and flushes were unchanged.

**Rejected: tree staging got cheaper, but no end-to-end gain for indexed inserts was
repeatable.** The code was removed; `rejected-v2.patch` holds the last version.

- v1 stored the parent in the remembered insert position. Plain-insert staging rose about 6%
  on Windows (faster in 0 and 1 of 12 rounds).
- v2 boxed the parent and edited staged pages in place, to avoid that cost.

`base` and `same` are identical binaries, so `same/base` shows the noise. `defer` is the
prototype. Ratios are medians of per-round ratios (below 1 is faster), with rounds won.

## v2 end to end, prepared SQL, mean time per operation

New build against the average of the two identical base builds in the same round. Brackets are
95% bootstrap intervals (`pooled.py`).

| | Linux run 1 | Linux run 2 | Linux, both | Windows |
|---|---|---|---|---|
| Indexed insert | 0.911 (17/24) [0.835 0.981] | 1.003 (11/24) [0.910 1.020] | 0.956 (28/48) [0.902 1.006] | 0.977 (9/12) [0.933 1.025] |
| Plain insert | 0.958 (18/24) [0.922 0.984] | 1.054 (8/24) [0.932 1.108] | 0.983 (26/48) [0.935 1.040] | 0.960 (9/12) [0.945 0.985] |
| Indexed update | 0.990 (13/24) [0.944 1.029] | 0.910 (16/24) [0.885 1.004] | 0.969 (29/48) [0.909 1.004] | 0.989 (8/12) [0.962 1.010] |

For indexed inserts, the identical builds differed by 4% over the two Linux runs (0.958, 33 of
48 rounds), as much as the prototype's apparent gain. On Windows, identical builds differed by
10% on plain inserts, so the 4% there is not evidence either.

v1 on Linux: indexed insert 1.022 (8/18), plain insert 0.982 (10/18), against `base` alone.

## Tree staging per commit, against `base`

| | v1 Linux | v1 Windows | v2 Linux | v2 Windows |
|---|---|---|---|---|
| Prepared indexed insert | 0.918 (12/18) | 0.918 (11/12) | 0.998 (6/12) | 0.921 (11/12) |
| Native indexed insert | 0.942 (11/18) | 0.862 (11/12) | 0.880 (9/12) | 0.828 (12/12) |
| Prepared plain insert | 1.043 (7/18) | 1.060 (1/12) | 1.120 (4/12) | 1.018 (2/12) |

The profiler suite executed 3.8% fewer user instructions on Linux with v2 (three runs each,
`linux/v2-instructions`). Those runs were meant to select one workload, but this profiler build
ignores `PINPROFILE_ONLY`, so files named `indexed` and `plain` both cover the whole suite.

## Limits

- Windows timings are provisional: the measured drive is 98% full.
- SQLite was not rerun.
- The v1 Windows end-to-end run was stopped early to test v2; `windows/v1-e2e-partial` has what
  finished and is not summarised.
- v1 passed the B+ tree, page-buffer and crash-recovery tests. For v2, the crash tests were
  stopped once it was rejected: 56 of 114 tests had finished, none failing.

## Files

`fgprof.sh` and `ixrun2.sh` ran the rounds. `summary.py <dir>` summarises any result directory;
`pooled.py <dir>...` produces the end-to-end table.
