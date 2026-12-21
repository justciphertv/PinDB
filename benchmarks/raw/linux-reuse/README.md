# Reusing committed nodes for history

Staged is the [previous build](../linux-wal-stage/README.md). Reuse checks the old page checksum and slot before looking up the page ID and generation in the writer's committed cache. A hit shares the immutable node with snapshot history. Misses still decode the payload. Publication invalidates cache entries before writing changed pages. Readers can still join during persistence. History charges and both syncs remain in place.

## Write profiler

Four alternating pairs starting with Staged. Release pinprofile writepath with PINPROFILE_WAL=2, PINPROFILE_ROWS=20000, PINPROFILE_UPDATES=300 and PINPROFILE_COMMITS=40. Medians across runs. History capture is the median group time within each run. Inserts use 500 rows per group.

| Workload | Capture µs/group before → after | Allocated bytes/row before → after | Wall µs/row before → after |
|---|---:|---:|---:|
| Prepared indexed insert | 918 → 233 | 11,203 → 9,248 | 11.43 → 9.94 |
| Native indexed insert | 404 → 100 | 6,568 → 5,688 | 6.68 → 6.13 |
| Prepared plain insert | 17 → 9 | 1,994 → 1,943 | 3.74 → 3.52 |
| Indexed update | 37 → 12 | 255,718 → 206,652 | 658 → 607 |

## Matched comparison

Same [Linux procedure](../../../docs/LINUX_SQLITE_COMPARISON.md) and settings as Staged. PinDB latency profile, key 2, row 3, WAL 2. SQLite 3.46.1 FULL with 8,168 checkpoint frames. 100,000 rows, 16 MiB cache, 3,000 read operations, 300 updates and 20 insert batches of 500. SQL/Staged/Reuse, reversed, Staged/SQL/Reuse, reversed. Median of 12 prepared trial means in µs per operation or inserted row. The p99 row uses the median of trial p99s. Wins count rounds with lower Reuse median than Staged.

| Workload | Staged | Reuse | SQLite | Wins of 4 |
|---|---:|---:|---:|---:|
| pk_point | 1.619 | 1.720 | 1.634 | 2 |
| unique_point | 3.014 | 3.061 | 2.191 | 2 |
| prefix_eq16 | 5.187 | 4.766 | 3.463 | 3 |
| composite_eq_range | 3.419 | 3.348 | 2.451 | 3 |
| range32 | 7.502 | 7.474 | 5.744 | 2 |
| range1024 | 167.695 | 157.616 | 160.100 | 4 |
| update_indexed | 621.681 | 569.836 | 297.502 | 3 |
| update_indexed p99 | 915.561 | 1585.380 | 512.061 | 0 |
| insert_indexed | 8.082 | 8.722 | 3.583 | 2 |
| insert_plain | 3.660 | 3.735 | 1.348 | 2 |

## Decision

Rejected for now. The profiler showed much less capture work, but indexed update p99 rose in every matched round and insert timing was mixed. The profiler's slowest three update groups per run averaged 53 → 12 µs in capture, 943 → 891 µs in WAL sync and 295 → 636 µs in the journal. Those separate runs cannot establish the cause of the matched regression.

The long files repeat four alternating pairs starting with Reuse, 500 read operations, 1,000 updates per trial, ten insert batches and otherwise identical PinDB settings. Median trial update p99 was closer at 1,217 → 1,223 µs, with a Reuse round at 3,451 µs. Median trial mean update time rose from 571 to 585 µs. Indexed inserts rose from 8.27 to 9.98 µs per row and plain inserts from 3.54 to 4.02, losing all four rounds for both. The raw results include all losses. Revisit with per-phase timings in idxbench itself before adopting this change.
