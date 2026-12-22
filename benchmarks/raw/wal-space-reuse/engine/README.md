# WAL space reuse in the engine

The opt-in prototype (`TransactionConfig::reuse_wal_space`, off by default) of
[the specification](../../../../docs/research/WAL_SPACE_REUSE.md), measured with `idxbench`. Both flushes stay.

100,000 rows, 16 MiB cache, key format 2, row format 3, prepared statements, 500-row insert commits, one
process per variant and round in rotated order. Checkpoints are every **8 MiB, not the default 64**, so that
both log files have been written before timing starts. `off` and `same` are identical runs with reuse off;
their difference is noise. Ratios are medians of paired per-round means. The default threshold is measured
[separately](../default-threshold/README.md). Summaries: `python summary.py linux w2 off`.

## Linux: 4-CPU VM, ext4 on virtio, 50% full

WAL record revision 2, 12 rounds. SQLite 3.55.0, `synchronous=FULL`, 1,021 frames of 8 KiB per checkpoint.

| Workload | Off | On | On / off | On / same | Same / off | SQLite |
|---|---:|---:|---:|---:|---:|---:|
| Plain insert, µs/row | 2.51 | **1.93** | 0.808 (12/12) | 0.828 (11/12) | 0.923 (9/12) | 0.98 |
| Indexed update, µs | 646 | **452** | 0.704 (12/12) | 0.704 (12/12) | 0.988 (7/12) | 372 |
| Indexed insert, µs/row | 7.56 | 7.17 | 0.964 (8/12) | 0.970 (7/12) | 0.977 (7/12) | 3.25 |

Median p99: plain insert 3.27 to 2.95 µs/row, update 969 to 849 µs, indexed insert 16.8 to 14.9 µs/row.
**SQLite won all three workloads in every round.** Plain inserts took about 2.0 times its time with reuse
on and 2.5 times with it off.

Record revision 1, 8 rounds: plain insert 0.838 (7/8, control 0.990), update 0.843 (8/8, control 1.073),
indexed insert 1.011 (4/8, control 1.083). The indexed insert result is noise in both tables.

## Windows: NVMe, NTFS, **provisional** (drive 98–99% full)

Record revision 2, 8 rounds.

| Workload | Off | On | On / off | Same / off |
|---|---:|---:|---:|---:|
| Plain insert, µs/row | 5.44 | 5.28 | 0.979 (7/8) | 0.997 (4/8) |
| Indexed update, µs | 1,645 | 1,684 | 1.013 (3/8) | 0.989 (5/8) |
| Indexed insert, µs/row | 11.08 | 11.19 | 1.002 (3/8) | 1.008 (1/8) |

No useful gain. The file-level probe predicted at most 8% of commit I/O here.

## Default path

The old build (`base`, 252e785) against the new one with reuse off, 64 MiB checkpoints, Linux, 10 rounds:
`python summary.py linux d base`. No write or read workload separated from the old build's own repeat
(plain insert 0.970 against 0.891 for the repeat; update 1.058, 4/10, against 1.010).

## Recovery evidence

- `crash_matrix::reuse`: 15 tests. The exhaustive form (`PINDB_WAL_REUSE_EXHAUSTIVE=1`: every header and
  marker byte, 200 random histories) passed on Linux.
- Each rule was disabled in turn. Without the cut at open 7 tests fail, without the salt 4, and without the
  marker check 7 (`linux-recovery/lx.out`).
- The existing library tests with reuse forced on: 342 pass and 6 fail. All 6 assert the plain layout (the
  retired file is empty, or records start at byte 52), not recovered contents.
- `wal_reuse` fuzz target: 10.9 million cases, no failure. The fuzzer has no coverage feedback.
- `pinpower kill-cycles` with 1 MiB checkpoints. Windows NVMe: 40 of 40 cycles for each record revision.
  Linux: 10 runs with reuse on, 7 completed. The other 3 stopped because strict open refused a torn last
  record, which also stopped 3 of 6 runs with reuse off. All 6 torn databases opened with tail repair and
  kept every acknowledged commit. An earlier Windows run on a hard disk stopped when a cycle was too short
  for any commit to finish.
- A build of 252e785 refuses a directory written with reuse and changes nothing in it.

This is process termination and modelled recovery. **Physical power loss was not tested.**
