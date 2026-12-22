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

### Rejected: listing records only for unpacked pages

Base `50bf58b`. A packed page never uses the sorted list of record extents, so two versions avoided allocating it: the
first rebuilt it in a second pass, the second ([patch](lazy-extents/rejected-v2.patch)) started it at the first record
that breaks the packing. All checks were kept. Ratios are the new build over the mean of two identical old builds in
the same round, with 95% bootstrap intervals; the last column is one old build over the other.

| Second version | Rounds | Unique lookup, prepared | 1,024-row visitor scan | Same scan, old / old |
|---|---:|---:|---:|---:|
| Linux, 100k rows, 4 MiB | 18 | 0.931 [0.913, 0.977] | **1.046 [1.003, 1.070]** | 1.004 [0.971, 1.036] |
| Linux, 1M rows, 16 MiB | 9 | 0.997 [0.939, 1.080] | 1.049 [0.984, 1.092] | 0.997 [0.904, 1.103] |
| Windows, 100k rows, 4 MiB (provisional) | 12 | 0.978 [0.952, 0.999] | 1.001 [0.990, 1.023] | 1.000 [0.974, 1.005] |

The rule set beforehand was to keep it only if lookups were clearly faster and nothing was clearly slower. Lookups
gained at 100,000 rows, but the long visitor scan was slower on Linux and the million-row lookup gain of the first
version (0.929 over 6 rounds) did not repeat. The code was removed. The scan result is close to the noise level, and
its cause was not found. First-version results are in the `-v1` folders; `python lazy-extents/pooled.py <folder>...`
prints every workload.

## Unexplained checksum failure

Round 4 of the million-row set stopped with `page checksum mismatch` in `decode/1000000-16-same-4.log`. That run used
the **old** decoder with default flushes and WAL reuse off, and failed before its first output, during the bulk load.
The benchmark deletes its database on error, so the bad page was not kept. **The cause is unknown and this is open.**
Review of page encoding, joined writes, positioned I/O and the publication gate found no defect, Windows logged no
disk or hardware error, and 48 repeats of the same workload on the same drive, in four concurrent lanes, were clean.
None of that rules out an engine defect.

Including those 48, 136 repeats of the load completed without a failure (128 on the NVMe drive, 8 on the hard disk),
using a build that saves a bad page. The cause is still unknown and the issue stays open.

Linux control, same engine and bad-page saver, with the eight-page joined writes that normally run only on Windows:
48 loads in three concurrent lanes, no failure and no saved page ([script](checksum/lxck2.sh)). It exercises the
joined-write code but not Windows file I/O, and one failure in well over a hundred loads is too rare for 48 clean runs
to exclude a defect.

### The Windows machine has a history of memory faults

Checked afterwards, because the Rust compiler also crashed once that day with an internal consistency error
(unstable fingerprint) while building the gate; the same configuration then built and passed.

- Windows logged "removed bad memory regions from this PC" on 2026-10-11, 2026-10-16 and 2026-11-04.
- It logged 14 blue screens between 2026-09-30 and 2026-11-24. Five were `0x1A` with first parameter `0x3F`, a
  checksum failure on memory read back from the page file. None is logged since 2026-11-24.
- The memory has no ECC, so a flipped bit would not be reported. A one-minute pattern test of 1 GiB found no error,
  which says little about the other 23 GiB.

Faulty memory is therefore a plausible cause of the checksum failure, but **nothing ties that page to it** and an
engine defect is not ruled out. The earlier statement that Windows logged no hardware error covered disk and
WHEA events only. The issue stays open and blocks a release.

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
