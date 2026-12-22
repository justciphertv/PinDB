# WAL space reuse at the default 64 MiB checkpoint threshold

The [first engine run](../engine/README.md) used 8 MiB checkpoints. This one uses the default 64 MiB, so the
log rotates far less often. Engine: `fda14bb`, plus checkpoint counts printed by `idxbench`.

100,000 rows, 16 MiB cache, key format 2, row format 3, prepared statements, 500-row insert commits, both
flushes kept. Each process runs updates, then indexed inserts, then plain inserts, with four trials of each.
`off` and `same` are identical runs with reuse off; their difference is noise. Ratios are medians of paired
per-round means, with the rounds won in brackets. Script: `r64.sh`; tables: `python summary.py linux w1`.

**Result: on Linux the gain holds once a log has been rotated into reused space. On Windows there is none.**

## Linux: 4-CPU VM, ext4 on virtio, 56% full

WAL record revision 1 (the default), 12 rounds. SQLite 3.55.0, `synchronous=FULL`, 8,168 frames of 8 KiB per
checkpoint, which is the same 64 MiB budget.

| Workload | Off | On | On / off | On / same | Same / off | SQLite | On / SQLite | Off / SQLite |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Plain insert, µs/row | 2.50 | **1.96** | 0.806 (12/12) | 0.790 (12/12) | 0.975 (6/12) | 0.95 | 2.08 | 2.61 |
| Indexed update, µs | 667 | **394** | 0.606 (12/12) | 0.616 (12/12) | 0.935 (8/12) | 177 | 2.25 | 3.64 |
| Indexed insert, µs/row | 13.5 | 13.1 | 0.972 (9/12) | 0.998 (6/12) | 0.957 (8/12) | 4.42 | 2.98 | 3.05 |

p99, on / off: plain insert 0.911 (10/12, control 0.942), update 0.798 (11/12, control 0.906), indexed insert
0.850 (11/12, control 0.943). **SQLite won all three workloads in every round.** The indexed insert mean is
within noise.

Record revision 2, 9 rounds, no SQLite:

| Workload | Off | On | On / off | On / same | Same / off | Rotations while timed |
|---|---:|---:|---:|---:|---:|---:|
| Plain insert, µs/row | 2.29 | **1.93** | 0.807 (9/9) | 0.812 (9/9) | 1.019 (3/9) | 0 |
| Indexed update, µs | 609 | 573 | 0.992 (5/9) | 0.933 (5/9) | 1.005 (3/9) | 0 |
| Indexed insert, µs/row | 11.6 | 11.3 | 0.984 (6/9) | 1.016 (2/9) | 1.003 (4/9) | 5 |

## Windows: NVMe, NTFS, **provisional** (drive 98% full)

| Workload | Rev 1 on / off, 8 rounds | Same / off | Rev 2 on / off, 6 rounds | Same / off |
|---|---:|---:|---:|---:|
| Plain insert | 1.028 (3/8) | 0.991 (5/8) | 0.994 (3/6) | 0.996 (4/6) |
| Indexed update | 0.986 (7/8) | 0.992 (5/8) | 1.006 (2/6) | 1.007 (3/6) |
| Indexed insert | 0.991 (5/8) | 1.005 (3/8) | 0.983 (4/6) | 0.988 (3/6) |

No useful gain. Plain inserts with revision 1 were slower in 5 of 8 rounds, and in the last two trials of
each run they were 1.043 of `off` (1/8). A small loss there is not ruled out.

## When it starts to help

Reuse does nothing until the log being written has old space under it, so it depends on log volume:

| Workload | Log per commit, revision 1 | Revision 2 | Rotations while timed, revision 1 / 2 |
|---|---:|---:|---:|
| Indexed update | 41 KB | 6.8 KB | 6 / 0 |
| Indexed insert, 500 rows | 1.1 MB | 275 KB | 19 / 5 |
| Plain insert, 500 rows | 57–58 KB | 39–40 KB | 1 / 0 |

The revision 2 updates came first, never rotated, and gained nothing measurable. The revision 2 plain inserts
did not rotate either, but followed indexed inserts that had, and gained 19%. The log
alternates between two files, so a new database should see no benefit until it has filled both, about 128 MiB
of log at the default threshold.

## Limits

- One virtual disk and one nearly full NVMe drive. Update counts differ: 2,500 per trial for revision 1 and
  500 for revision 2, so the two revisions' update times should not be compared.
- The workloads run in a fixed order in one process, so later ones inherit earlier rotations.
- Speed only. This run adds no recovery evidence, and **physical power loss is not tested.**
