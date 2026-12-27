# Reusing evicted page buffers for the next read (provisional, cloud VM)

The owner picked "Faster cached lookups" (Dec 27, 2026, US Central morning). New build `f6ea654` (same engine code as the measured build) ("new",
files `*n-*`), old build `cd2e95d` ("old", `*o-*`, four-way cache already the default), SQLite 3.45.1
(`fsq-*`). Same shared 4-CPU cloud VM; every number is provisional. PinDB runs use `--key-format 2
--row-format 3 --wal 2`, two flushes per commit (the default).

## What the profile showed

Under callgrind at 100k rows with a 64 MiB cache (every page cached), a prepared primary-key lookup costs
PinDB about 6,500 instructions inside the timed call against SQLite's 5,600 for `sqlite3_step` and friends:
on cached pages the two are close, and at 100k rows PinDB's point lookups are faster than SQLite's. At 1M
rows the extra time is in reading pages from the file. Each read allocated a zeroed 8 KiB buffer and each
eviction freed one. Now an evicted node that nothing else holds hands its buffer to its thread's next read,
which overwrites every byte; each thread keeps at most four. Page checks are unchanged.

## 1M rows, 16 MiB cache

Reads only (`m*`, 6 rounds, `--ops 3000 --trials 3 --update-ops 1 --insert-batches 1`), median p50 ns:

| workload | old | new | paired new/old | new faster |
|---|---:|---:|---:|---:|
| pk_point | 4,483 | 3,228 | 0.73 | 6/6 |
| unique_point | 8,745 | 6,284 | 0.77 | 6/6 |
| prefix_eq16 | 5,202 | 3,867 | 0.88 | 4/6 |
| composite_eq_range | 3,078 | 2,654 | 0.84 | 5/6 |
| range32 | 7,784 | 5,588 | 0.85 | 4/6 |
| range1024 | 174,962 | 124,616 | 0.75 | 5/6 |

With writes and SQLite in the same run (`f*`, 6 rounds, `--update-ops 100 --insert-batches 10`):

| workload | old | new | paired | faster | SQLite | new vs SQLite |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 4,570 | 3,969 | 0.87 | 5/6 | 3,484 | 0.88x |
| unique_point | 8,270 | 7,356 | 0.82 | 5/6 | 5,639 | 0.77x |
| prefix_eq16 | 4,732 | 4,372 | 0.88 | 5/6 | 3,844 | 0.88x |
| composite_eq_range | 3,238 | 3,407 | 0.94 | 3/6 | 2,904 | 0.85x |
| range32 | 5,962 | 6,209 | 1.01 | 2/6 | 5,565 | 0.90x |
| range1024 | 125,078 | 123,014 | 0.98 | 3/6 | 134,138 | 1.09x |
| update_indexed | 312,892 | 254,654 | 0.96 | 3/6 | 238,213 | 0.94x |
| insert_indexed | 5,624 | 5,308 | 1.01 | 3/6 | 3,762 | 0.71x |
| insert_plain | 2,200 | 1,997 | 0.93 | 5/6 | 1,377 | 0.69x |

The VM ran slower and noisier in the second run (composite and range32 swung the other way), so the two
runs bracket the gain.

## 100k rows and concurrency

100k rows, everything cached (`k*`, 6 rounds): reads within 0.90 to 1.04 of old; writes there swung to
1.15-1.19 in 2 of 6, so they were rerun with fsync replaced by a no-op (`w*`, 8 rounds,
`--ops 1 --update-ops 300 --insert-batches 20`): update 0.98, indexed insert 0.98, plain insert 1.00.
concbench (`c*` 4 rounds and `d*` 6 rounds, `--read-ops 20000`): readers 0.92-1.17, writers 0.79-1.03
with real flushes, no consistent direction.
