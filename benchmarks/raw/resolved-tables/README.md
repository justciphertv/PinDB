# Keeping tables resolved inside a write transaction

Every prepared `INSERT` resolved its table twice: once to check that the plan still matches the catalog, once to open the table for writing. Each time cost two name hashes, a transaction overlay lookup, a B+ tree descent in the snapshot and a byte comparison of the stored descriptor. In a sampling profile of plain inserts this was 26% of all CPU samples and about 44% of statement execution ([base](linux-perf/base.txt), `table_cached`).

The change (`memo`) lets `RelationalWrite` keep up to four resolved tables. Base is `753e89b`.

## Why it is safe

A write transaction reads one fixed snapshot plus its own overlay, so only its own catalog writes can change what a name means. `WriteTransaction` counts every catalog record it sets or removes, in the two functions all overlay changes go through. That includes savepoint rollback. An entry is used only at the count it was resolved at.

- Each write still registers the table's catalog record as a commit-time dependency, so a concurrent schema change still conflicts.
- A new test compares every open with an uncached catalog lookup across create, add column, rename, name reuse and drop, inside nested savepoints, after rollback and after commit. With the counter disabled, it fails.
- File formats, both durable flushes and read transactions are unchanged.

## Results

Release builds, Rust 1.98.1, key 2, row 3, WAL 2, 100,000 rows, 16 MiB cache, 500 inserts per transaction, prepared path. Windows 11 (`x86_64-pc-windows-gnu`, NVMe with 2% free, so durable timings are **provisional**) and the Linux VM (4 CPUs, cloud overlay storage). Order alternated by round. Ratios are medians of paired per-round ratios, with rounds won.

| Workload | Linux, 8 rounds (`linux`) | Linux, 8 rounds, 1,500 updates (`linux-updates`) | Windows, 6 rounds (`windows`) |
|---|---:|---:|---:|
| insert_plain mean | 0.718 (7) | 0.677 (8) | 0.853 (6) |
| insert_plain p99 | 0.665 (7) | 0.686 (8) | 0.878 (6) |
| insert_indexed mean | 0.922 (6) | 0.846 (8) | 0.928 (6) |
| insert_indexed p99 | 0.852 (6) | 0.811 (8) | 0.958 (4) |
| update_indexed mean | 1.053 (3) | 0.965 (6) | 1.013 (3) |
| update_indexed p99 | 1.089 (3) | 0.979 (5) | 0.999 (3) |

Without phase instrumentation, plain insert statement time went from 2.31 to 1.27 µs/row (one run each, `linux-perf`). Single-row autocommit updates resolve a table once or twice per transaction and pay two small allocations for the memo; no consistent change.

`windows-stalled` is the first Windows run. WAL sync rose from about 0.7 ms to 3–12 ms during the last candidate run of round 5 and the first of round 6, which ran back to back. Its insert means still improved (plain 0.861 with 4 of 6, indexed 0.949 with 4 of 6), but indexed insert p99 was 1.347 and update p99 1.266. The repeat did not reproduce either.

## Reads

The read path has no code change. Eight Linux rounds with 3,000 operations (`linux-reads`) gave prepared mean ratios from 0.932 (primary point, 6 wins) to 1.046 (32-row covering scan, 1 win). The slower 32-row scan is consistent in this pair of binaries. Code placement is a likely cause but was not established.

## Against SQLite

SQLite 3.55.0 amalgamation, `gcc -O3`, WAL, `synchronous=FULL`, 8,168 checkpoint frames, same VM and fixture. Six rounds with all six orders. Median of per-round medians, µs.

| Workload | Base | Memo | SQLite |
|---|---:|---:|---:|
| insert_plain | 3.624 | 2.727 | 1.326 |
| insert_indexed | 8.598 | 7.020 | 3.308 |
| update_indexed | 578.2 | 581.6 | 357.7 |

**SQLite still won every workload in every round, reads included.** Plain inserts went from 2.7 to 2.1 times SQLite's time.

## What remains in a plain insert

From the [profile after the change](linux-perf/memo.txt), as shares of all samples: duplicate check 15%, overlay insertion with its undo copy 10%, row and key encoding 7%, and the commit thread 37%, of which 8% is `fsync`.
