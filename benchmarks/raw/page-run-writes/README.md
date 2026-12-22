# Joining consecutive pages into one tree-file write

After a commit is durable, publication writes its new page images to the tree file. The images are sorted by page
number, yet each took its own system call. On Windows, up to eight consecutive pages now share one 64 KiB
request. **Linux keeps one request per page**, because joining gained nothing there end to end.

Nothing else changes: the two flushes still come first, the file bytes are the same, and a failed write still
requires a reopen, which replays the log. After a failure or crash any subset of the unsynced pages may have reached
the file, as before. If memory for the run buffer cannot be reserved, pages are written one by one.

| Requests per commit (`windows-first/write-counts.csv`) | Pages written | Requests |
|---|---:|---:|
| Prepared indexed insert, 500 rows | 110.7 | 51.1 |
| Prepared plain insert, 500 rows | 7.8 | 3.0 |
| Plain insert, scattered keys | 76.3 | 18.4 |
| Indexed update, one row | 5.3 | 5.3 |

`base` is `42af1fa` (engine identical to `006bf90`); `same` is a copy of the same binary, so its ratio is noise;
`defer` is the change. Key format 2, row format 3, WAL record revision 2, Rust 1.98.1, all six orders in turn.
Ratios are medians of paired per-round ratios with rounds won in brackets. Tables: `python summary.py <dir>` and,
end to end, `python pooled.py <dir>...`, which compares against the mean of the two identical builds and gives
95% bootstrap intervals. Windows timings are **provisional**: that NVMe drive is 97-98% full.

## Windows

Two runs. `windows-first` (12 rounds) used an earlier form of the loop that failed publication when the buffer
could not be reserved; `windows` (6 profile and 12 end-to-end rounds) has the committed loop. The committed code
then only added the per-platform limit, which leaves Windows at eight pages.

`pinprofile writepath`, 500-row commits:

| Workload | Page writing, first | Page writing, second | Wall time, first | Wall time, second | Same / base, wall |
|---|---:|---:|---:|---:|---:|
| Prepared indexed insert | 0.772 (12/12) | 0.740 (6/6) | 0.955 (12/12) | 0.940 (6/6) | 0.998, 0.978 |
| Native indexed insert | 0.727 (12/12) | 0.718 (6/6) | 1.002 (6/12) | 0.957 (6/6) | 1.014, 0.988 |
| Prepared plain insert | 0.690 (12/12) | 0.680 (6/6) | 0.980 (7/12) | 0.971 (5/6) | 1.014, 0.962 |
| Plain insert, scattered keys | 0.740 (12/12) | 0.735 (6/6) | 0.944 (9/12) | 0.954 (6/6) | 1.015, 0.996 |
| Indexed update, one row | 0.998 (6/12) | 1.008 (0/6) | 1.010 (5/12) | 1.084 (2/6) | 0.947, 1.044 |

Writing the pages of a prepared indexed commit fell from about 1.4 ms to 1.05 ms.

`idxbench` end to end, prepared statements, new / mean of the identical builds:

| Workload, mean | First run | Second run | Both, 24 rounds | Same / base |
|---|---:|---:|---:|---:|
| Indexed insert | 0.947 (10/12) | 0.987 (7/12) | 0.977 (17/24) [0.958, 0.993] | 1.006 [0.977, 1.038] |
| Plain insert | 0.993 (6/12) | 0.992 (6/12) | 0.992 (12/24) [0.950, 1.018] | 1.025 [0.976, 1.131] |
| Indexed update | 0.987 (8/12) | 0.987 (8/12) | 0.987 (16/24) [0.977, 1.000] | 0.985 [0.969, 1.023] |

So indexed inserts gain about 2% end to end, and the second run alone does not resolve it. No p99 change was
resolved.

## Linux: measured with joining on, then left off

Writing pages took 0.863 (10/12) of base for prepared plain inserts and 0.950 (7/12) for indexed ones; the cost
there is mostly per page, not per call. End to end over 24 rounds nothing moved: indexed insert 1.006
[0.900, 1.063], plain insert 0.998 [0.952, 1.032], indexed update 0.994 [0.948, 1.082].

Half readers, half writers (`pinprofile snapio`), joining on:

| Run | Workers | Reads per second | Commit p99 |
|---|---:|---:|---:|
| `e2e/snap-*`, 2 rounds | 16 | 0.655 (0/2) | 2.789 (0/2) |
| `mixed-4-16`, 12 rounds | 16 | 0.979 (6/12) | 1.080 (5/12) |
| `mixed-4-16`, 12 rounds | 4 | 0.921 (3/12) | 1.445 (4/12) |
| `mixed-4`, 24 rounds | 4 | 0.939 (8/24) | 1.147 (9/24) |

Against the mean of the identical builds, the 36 four-worker rounds give 0.969 [0.929, 1.010] for reads and 1.065
[0.894, 1.431] for commit p99. The two-round result did not repeat and the rest is within noise, but it leans the
wrong way with no gain to set against it. Concurrent readers were not measured on Windows.

SQLite was not rerun and still led every write workload in the last comparison. The release gate stays open.
