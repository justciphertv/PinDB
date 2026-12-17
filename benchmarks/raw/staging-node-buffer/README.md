# Phase 13.5, step 1: buffered commit staging

Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe, scratch on the NVMe. Baseline is `1bed2f1`;
"after" is the node buffer plus staging cache.

## What changed

* **Node buffer (`pincore/src/write_back.rs`).** While a batch is staged, decoded nodes of
  changed pages stay in memory. Later keys reuse them, and each changed page is encoded and
  checksummed once, at the end of the batch. Before, every key decoded its root-to-leaf path and
  re-encoded and checksummed the leaf and the root (whose entry count changes on every insert).
* **Staging cache.** A bounded (2,048 pages, about 16 MiB), direct-mapped cache of decoded
  committed nodes, owned by the file pager and used only by staging. Before, staging read every
  untouched page with a file syscall and verified its checksum, for every level of every key.
  Admission: nodes read from committed state (never staged pages), and the final nodes of
  published pages, after their images are written. Every write, free and publication
  invalidates the page first.

The on-disk format, WAL records, commit protocol and durability barriers are unchanged.

## Results

`pinprofile batch`, 100,000 preloaded keys, mean staging time per commit (µs):

| Layout, keys | Before | After |
| --- | ---: | ---: |
| sequential, 128 | 2,128-2,261 | 266-270 |
| sequential, 2,000 | 31,096-31,809 | 3,617-3,681 |
| scattered, 128 | 4,414-5,035 | 2,320-2,322 |
| scattered, 512 | 16,962-18,455 | 8,179-8,374 |

`idxbench`, 100,000 rows, 500 rows per durable transaction, per row:

| Workload | Before | After | SQLite 3.43.2 |
| --- | ---: | ---: | ---: |
| insert, three indexes | 96.5 µs | 25.1 µs | 6.0 µs |
| insert, no index | 28.0 µs | 9.1 µs | 2.6 µs |

Reads are unchanged within noise. The idxbench "after" run is a single run; the before runs are
`idx-1-base.csv` and `idx-2-base.csv`.

## Not yet done

* Scattered keys still cost about 16 µs each. A 16,384-page cache did not help, so the cost is
  per dirty page, not cache misses: each staged write re-reads the slot image to verify its
  generation, builds a zero-filled 8 KiB image and computes a table-driven CRC32C.
* WAL volume: 512 scattered keys write about 3.5 MB of full page images per commit.
* The indexed-insert target (below 15 µs per row) is **not** met yet: 25.1 µs.
