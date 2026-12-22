# Reading replaced versions only when a snapshot can need them

Before overwriting a page, a commit read its old image from the tree file, verified the checksum and kept a copy
for other snapshots. If only the committing group held a snapshot, publication then threw every copy away. Now
the worker checks for other snapshots first and skips the read when there are none. A snapshot that arrives
during the flushes is still served: publication checks again, and reads the versions before overwriting them.
Rules: [version reclamation](../../../docs/VERSION_RECLAMATION.md). Both flushes, the file formats, history
limits and conflict checks are unchanged.

This was found by a CPU profile of prepared indexed inserts on `3d769ee` (`linux/cpu-profile.txt`). The commit
thread took 73% of samples, and reading before-images took 11%. It differs from the rejected
[committed node reuse](../linux-reuse/README.md), which kept every copy but shared it with the staging cache.

`base` is `3d769ee`; `same` is a copy of the same binary, so `same / base` is noise; `defer` is the change. Key
format 2, row format 3, WAL record revision 2, Rust 1.98.1. Ratios are medians of paired per-round ratios, with
rounds won in brackets. Scripts: `ixrun.sh`, `ixrun2.sh`; tables: `python summary.py linux/m`.

Windows timings are **provisional**: that NVMe drive is 98% full.

## Commit phases

`pinprofile writepath`, 100,000 rows, 500-row commits, nine rounds on Linux and six on Windows (`m/prof-*`).

| Workload | Linux capture µs/commit | Linux worker time | Same / base | Windows capture | Windows worker time | Same / base |
|---|---:|---:|---:|---:|---:|---:|
| Prepared indexed insert | 285 → 2 | 0.886 (7/9) | 1.080 | 358 → 3 | 0.895 (6/6) | 0.998 |
| Native indexed insert | 219 → 2 | 0.882 (8/9) | 1.046 | 278 → 3 | 0.921 (5/6) | 1.009 |
| Prepared plain insert | 20 → 1 | 0.998 (5/9) | 1.041 | 23 → 2 | 1.010 (3/6) | 1.007 |
| Indexed update, one row | 26 → 1 | 0.920 (7/9) | 0.945 | 36 → 2 | 0.963 (5/6) | 0.977 |

Some of the saving comes back: writing the new images took 8% longer for indexed inserts on Linux and 20% longer
(about 7 µs) for updates on Windows, probably because the old image is no longer in the CPU cache.
Allocated bytes fell 12% per indexed insert and 15% per update.

## End to end

`idxbench`, 100,000 rows, 16 MiB cache, prepared statements, 1,000 updates and 120 batches of 500 inserts per
process, all six orders of the three builds in turn (`m2/e2e-*`).

| Workload | Linux base → defer, µs | Defer / base | Same / base | Windows base → defer, µs | Defer / base | Same / base |
|---|---:|---:|---:|---:|---:|---:|
| Indexed insert, per row | 6.64 → 6.33 | 0.943 (14/18) | 1.080 (6/18) | 10.97 → 10.85 | 0.970 (9/12) | 0.993 (6/12) |
| Indexed insert, per row, p99 | 8.26 → 8.54 | 1.006 (8/18) | 1.084 (2/18) | 18.59 → 21.44 | 1.043 (6/12) | 0.913 (7/12) |
| Indexed update | 555 → 528 | 0.935 (13/18) | 1.046 (6/18) | 1,792 → 1,744 | 0.952 (8/12) | 0.995 (6/12) |
| Indexed update, p99 | 830 → 770 | 0.943 (12/18) | 1.053 (6/18) | 4,105 → 3,940 | 0.852 (7/12) | 0.914 (7/12) |
| Plain insert, per row | 2.22 → 2.13 | 0.984 (10/18) | 1.063 (7/18) | 4.73 → 4.59 | 0.969 (9/12) | 1.003 (6/12) |
| Plain insert, per row, p99 | 2.90 → 2.83 | 1.001 (9/18) | 1.064 (8/18) | 7.84 → 7.34 | 0.977 (7/12) | 1.054 (5/12) |

Reads do not use the changed code and showed no consistent change on either system.

The first Linux run (`m/e2e-*`, 12 rounds, fewer inserts per process, unbalanced order) could not resolve the
change: indexed inserts 0.969 (8/12) while the identical control was 0.941 (9/12). Its SQLite 3.55.0 numbers
(`synchronous=FULL`, 8,168 checkpoint frames) are the current comparison. **SQLite won every write workload in
every round**: indexed inserts took 2.0 times its time, plain inserts 2.7 and indexed updates 1.7.

## With other snapshots open

`pinprofile snapio`, 100,000 keys, 2 s per cell, six rounds (`m2/snap-*`). `read` is that many readers renewing
their snapshots plus one writer; `mixed` is half readers, half writers. Here most commits still read the old
versions.

| Mix, workers | Metric | Linux defer / base | Same / base | Windows defer / base | Same / base |
|---|---|---:|---:|---:|---:|
| read, 1 | reads/s (higher is better) | 1.003 (4/6) | 0.847 (2/6) | 0.986 (2/6) | 0.965 (2/6) |
| read, 1 | read p99 | 1.026 (3/6) | 1.648 (1/6) | 0.956 (5/6) | 1.018 (2/6) |
| read, 1 | commit p50 | 0.958 (6/6) | 1.013 (2/6) | 0.982 (5/6) | 1.011 (2/6) |
| read, 1 | commit p99 | 0.967 (5/6) | 1.045 (2/6) | 0.675 (5/6) | 0.826 (5/6) |
| read, 4 | reads/s (higher is better) | 0.996 (3/6) | 0.987 (2/6) | 1.014 (4/6) | 0.990 (1/6) |
| read, 4 | read p99 | 0.984 (4/6) | 0.977 (4/6) | 0.975 (4/6) | 1.020 (2/6) |
| read, 4 | commit p50 | 0.978 (4/6) | 1.060 (1/6) | 0.997 (4/6) | 0.997 (4/6) |
| read, 4 | commit p99 | 0.999 (3/6) | 1.073 (2/6) | 0.982 (4/6) | 0.927 (3/6) |
| read, 16 | reads/s (higher is better) | 0.968 (2/6) | 0.983 (3/6) | 1.006 (4/6) | 0.999 (3/6) |
| read, 16 | read p99 | 1.016 (2/6) | 0.999 (3/6) | 0.980 (3/6) | 1.010 (2/6) |
| read, 16 | commit p50 | 0.851 (5/6) | 0.974 (3/6) | 1.002 (3/6) | 1.005 (2/6) |
| read, 16 | commit p99 | 0.755 (5/6) | 0.861 (5/6) | 1.060 (2/6) | 1.029 (2/6) |
| mixed, 1 | reads/s (higher is better) | 1.017 (3/6) | 0.945 (1/6) | 1.007 (3/6) | 1.008 (5/6) |
| mixed, 1 | read p99 | 1.040 (2/6) | 1.099 (2/6) | 0.988 (3/6) | 0.984 (4/6) |
| mixed, 1 | commit p50 | 1.025 (2/6) | 1.046 (2/6) | 0.990 (6/6) | 0.999 (3/6) |
| mixed, 1 | commit p99 | 1.018 (3/6) | 0.997 (3/6) | 0.897 (5/6) | 1.062 (2/6) |
| mixed, 4 | reads/s (higher is better) | 1.138 (4/6) | 0.964 (2/6) | 1.023 (5/6) | 0.989 (3/6) |
| mixed, 4 | read p99 | 0.861 (5/6) | 0.985 (3/6) | 0.963 (5/6) | 0.993 (3/6) |
| mixed, 4 | commit p50 | 0.975 (4/6) | 1.004 (3/6) | 0.996 (4/6) | 0.991 (4/6) |
| mixed, 4 | commit p99 | 0.944 (5/6) | 0.876 (5/6) | 0.982 (3/6) | 1.099 (2/6) |
| mixed, 16 | reads/s (higher is better) | 1.046 (5/6) | 1.029 (4/6) | 1.026 (5/6) | 1.021 (4/6) |
| mixed, 16 | read p99 | 0.935 (6/6) | 1.011 (2/6) | 0.930 (4/6) | 0.959 (4/6) |
| mixed, 16 | commit p50 | 0.995 (3/6) | 0.991 (3/6) | 0.951 (5/6) | 0.983 (5/6) |
| mixed, 16 | commit p99 | 0.928 (3/6) | 1.063 (3/6) | 0.971 (4/6) | 0.960 (3/6) |

## Tests

- One test opens a snapshot before the commit, during the flushes, under the gate before the count, and under
  the gate after it. It checks what each one sees and exactly which commits read old versions. Making the count
  under the gate always succeed fails this test.
- A failed read rejects the commit before the WAL append. After it, the commit is reported as unknown and
  recovery restores it.
- Three readers opening snapshots at random moments during 150 commits only ever see whole commits.

## Behavior change

With no other snapshot open, a commit no longer rereads the pages it replaces, so it no longer notices a bad
checksum on a page that staging served from its cache. The commit overwrites that page with a complete new image.
Staging still verifies every page it reads from the file.
