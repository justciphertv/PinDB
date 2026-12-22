# Direct decoding of integer index entries

Base `684a703` (engine as on `3abbe72`). A covering scan re-derived each index entry's layout from the table
descriptor for every row; on Linux that was the largest part of a 1,024-row scan. When every index and primary-key
column is an integer and the key format is 2, the layout is now resolved once per scan. Any entry the direct decoder
does not accept, valid or damaged, still goes to the general decoder, which alone reports errors. No file format
changes. Text, key format 1, NULLs and entries of more than eight components keep the old path.

100,000 rows, 16 MiB cache, everything cached. `ibase` and `isame` are identical binaries. Ratios are medians of paired
rounds, new / old, prepared path, with rounds won. Windows timings are provisional: the drive is 98% full.

| Workload | Linux, 12 rounds | Linux identical | Windows, 12 rounds | Windows identical |
|---|---|---|---|---|
| 1,024-row range | 0.698 (12) | 1.021 | 0.721 (12) | 1.004 |
| 32-row range | 0.800 (12) | 1.060 | 0.826 (12) | 1.010 |
| Prefix, 16 rows | 0.854 (11) | 1.065 | 0.862 (12) | 1.006 |
| Composite range | 0.858 (11) | 0.998 | 0.930 (11) | 1.007 |
| Primary key lookup | 0.994 (6) | 1.145 | 1.003 (6) | 1.034 |
| Unique index lookup | 1.019 (4) | 1.103 | 1.055 (2) | 1.067 |

Six longer rounds (`long`) repeated the range gains. Primary key lookups were 1.166 on Linux, with the identical build
at 1.155, and 1.001 on Windows; they do not use this code. Unique lookups were 0.996 and 1.004 prepared, but 1.093 and
1.034 with borrowed rows (won 2 and 1 of 6; identical build 1.008 and 0.985), so a slowdown of a few percent there is
not ruled out.

## Against SQLite 3.55.0 on Linux

PinDB / SQLite. "Before" is 8 rounds on `7108541`, "after" 12 separate rounds with this change, so compare each column
with 1, not with each other.

| Workload | Before | After | After, borrowed rows |
|---|---|---|---|
| 1,024-row range | 1.36 (0/8) | 0.92 (9/12) | 0.72 (12/12) |
| 32-row range | 1.30 (0/8) | 1.08 (4/12) | 0.85 (11/12) |
| Prefix, 16 rows | 1.30 (0/8) | 1.01 (4/12) | 0.84 (10/12) |
| Composite range | 1.15 (1/8) | 0.99 (6/12) | 0.83 (11/12) |
| Primary key lookup | 0.66 (8/8) | 0.71 (12/12) | 0.77 (12/12) |
| Unique index lookup | 0.97 (6/8) | 0.96 (7/12) | 0.95 (7/12) |

With 1,000,000 rows and 16 MiB the data does not fit, and before this change SQLite won every read in all 6 rounds
(PinDB took 1.59 to 2.58 times its time, prepared). That case was not rerun; its cost is mostly cache misses. The release gate stays
open.

Tables: `python intsum.py linux/short`, `python rdsum.py linux/sqlite`.
