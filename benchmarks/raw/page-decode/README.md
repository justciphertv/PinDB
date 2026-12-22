# Cheaper page decode and cache placement against SQLite

Engine `7108541`, Windows 11, MSVC release builds, NVMe drive 98% full, so timings are **provisional**. Prepared
statements, key format 2, row format 3, 5,000 operations (500 for range1024), three trials per run. Ratios are
medians of paired per-round means, with rounds won in brackets. SQLite is 3.55.0 built from the amalgamation with
MinGW GCC, WAL mode, `synchronous=FULL` and the same page-cache budget.

## Page decode

A node read from storage is fully validated before use. Two steps got cheaper; no check was removed:

- Records written in slot order tile the heap exactly. That is now recognised while the directory is read, which
  proves there is no overlap or gap, so the sort and the per-gap scans are skipped.
- The key-order check uses the same eight-byte comparison as searches.

Node decode fell from about 2.15 to 1.53 µs per page in `miss_cost_breakdown`. A randomized test compares the decoder
with a byte-by-byte statement of the layout rules on 20,000 intact and damaged areas; accepting gaps makes it fail.

100,000 rows, 4 MiB cache, 12 rounds. `same` is an identical copy of the old build, so its ratio is noise.

| Prepared read | Old, µs | New, µs | New / old | Same / old |
|---|---:|---:|---:|---:|
| Primary key lookup | 6.52 | 6.11 | 0.943 (11/12) | 0.975 (10/12) |
| Unique index lookup | 16.48 | 15.24 | 0.925 (12/12) | 1.005 (5/12) |
| Prefix, 16 rows | 8.64 | 8.37 | 0.964 (10/12) | 1.015 (3/12) |
| Composite range | 7.14 | 6.85 | 0.959 (11/12) | 1.010 (3/12) |
| 32-row range | 10.95 | 10.61 | 0.967 (11/12) | 1.004 (6/12) |
| 1,024-row range | 180.61 | 180.27 | 0.994 (8/12) | 1.003 (4/12) |

At 1,000,000 rows and 16 MiB only three rounds completed: ratios were 0.917 to 0.997, too few rounds to confirm a gain.

## Unexplained checksum failure

Round 4 of the million-row set stopped with `page checksum mismatch` in `decode/1000000-16-same-4.log`. That run used
the **old** decoder with default flushes and WAL reuse off, and failed before its first output, during the bulk load.
The benchmark deletes its database on error, so the bad page was not kept. **The cause is unknown and this is open.**
Review of page encoding, joined writes, positioned I/O and the publication gate found no defect, Windows logged no
disk or hardware error, and 48 repeats of the same workload on the same drive, in four concurrent lanes, were clean.
None of that rules out an engine defect.

Including those 48, 136 repeats of the load completed without a failure (128 on the NVMe drive, 8 on the hard disk),
using a build that saves a bad page. The cause is still unknown and the issue stays open.

## Cache placement

Direct mapping, the opt-in four-way pool and SQLite in rotated order, old decoder. Six rounds at 100,000 rows, four at
1,000,000.

| Prepared read | Four-way / direct, 100k 4 MiB | Direct / SQLite | Four-way / SQLite | Four-way / direct, 1M 16 MiB | Direct / SQLite | Four-way / SQLite |
|---|---:|---:|---:|---:|---:|---:|
| Primary key lookup | 0.980 (4/6) | 1.07 | 1.07 | 0.951 (3/4) | 1.10 | 1.08 |
| Unique index lookup | 1.008 (2/6) | 1.55 | 1.55 | 0.985 (2/4) | 1.56 | 1.47 |
| Prefix, 16 rows | 0.745 (6/6) | 1.48 | 1.09 | 0.848 (4/4) | 2.32 | 1.93 |
| Composite range | 0.694 (6/6) | 1.43 | 0.98 | 0.874 (4/4) | 2.36 | 2.06 |
| 32-row range | 0.809 (6/6) | 1.35 | 1.09 | 0.859 (4/4) | 2.17 | 1.83 |
| 1,024-row range | 0.970 (6/6) | 1.11 | 1.07 | 0.965 (4/4) | 1.28 | 1.22 |

With 100,000 rows and 16 MiB everything fits: PinDB took 0.43 of SQLite's time for primary key lookups, 0.76 for
unique lookups and 0.81 for composite ranges, was level on short ranges, and lost range1024 (1.06). Direct mapping
stays the default because four-way placement lost an
[earlier test](../windows-cache-ways/README.md) with a working set just above the pool size.

Tables: `python decsum.py decode` and `python wsum.py placement`.
