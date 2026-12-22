# Cache placement, WAL delta encoding and dirty-page staging

Base is `4ce8b74`. Windows 11, 16 logical CPUs, release builds with Rust 1.98.1 for `x86_64-pc-windows-gnu` (qualification gates use the MSVC target, so compare these only with each other), scratch on the internal NVMe drive. That drive had 20 GiB of 953 GiB free, so every durable-write number here is **provisional**. SQLite was not rerun. No on-disk format, barrier or default changed. The three experiments were rebuilt from a description of earlier work whose code was not available, so its results are not included.

## Decisions

| Experiment | Result | Decision |
|---|---|---|
| Recency in the opt-in four-way pool | Same gains when data overflows, much smaller near-capacity loss | Kept, opt-in |
| Two-way recency pool | Fewer misses on the small fixture, up to 31% slower on the large one | Removed |
| Bitwise run ends in the WAL v2 delta encoder | 5% less framing time, no end-to-end gain | Removed |
| Ordered drain and append for staged pages | No measurable change | Removed |

Direct mapping remains the default pool policy.

## Large fixture

`pinbench --relational-cache-compare --rows 1000000 --seed-batch-rows 1024 --trials 9`, with the two-way policy temporarily added as a third entry and order rotated per trial. The tree touches 6,495 pages in the 64 MiB runs. Median paired throughput change against direct mapping in the same process, and trials won of nine. `pb-*` files hold the admission-order (FIFO) four-way build and `lru-*` the recency build. The two-way column is from `pb-*`.

| Budget, keys, pass | Two-way | Four-way FIFO | Four-way recency | Misses direct / two-way / FIFO / recency |
|---|---:|---:|---:|---:|
| 16 MiB mixed first | −1.6% (2) | +12.2% (9) | +8.9% (7) | 16,756 / 16,829 / 14,689 / 14,661 |
| 16 MiB mixed replay | −3.1% (3) | +7.6% (8) | +7.4% (8) | 16,110 / 16,356 / 14,291 / 14,237 |
| 16 MiB hot/cold first | +2.0% (8) | +9.0% (8) | +10.4% (9) | 2,281 / 2,122 / 1,868 / 1,837 |
| 16 MiB hot/cold replay | +12.9% (9) | +18.9% (9) | +24.7% (9) | 1,347 / 1,068 / 878 / 811 |
| 48 MiB mixed first | −13.0% (0) | +4.2% (9) | +5.1% (7) | 7,712 / 9,357 / 7,227 / 7,225 |
| 48 MiB mixed replay | −31.3% (0) | −21.4% (0) | −4.3% (0) | 2,278 / 4,156 / 3,256 / 2,372 |
| 48 MiB hot/cold first | −4.9% (1) | +1.9% (7) | +4.6% (8) | 1,939 / 2,057 / 1,824 / 1,824 |
| 48 MiB hot/cold replay | −1.2% (4) | +27.4% (9) | +25.7% (9) | 226 / 275 / 5 / 4 |
| 64 MiB mixed replay | +0.7% (5) | +3.0% (6) | +0.6% (5) | 0 / 0 / 0 / 0 |
| 64 MiB hot/cold replay | −0.4% (4) | −0.6% (3) | +1.3% (7) | 0 / 0 / 0 / 0 |

The 64 MiB regression in [the earlier study](../relational-cache-paired) cannot show here because the denser tree now fits that budget. 48 MiB puts the working set just above capacity, where contiguous page IDs suit direct mapping. Four-way with recency still lost all nine replay trials there. Two-way evicted internal pages (1,931 internal loads against 32).

## Small fixture

`idxbench`, 100,000 rows, key 2, row 3, WAL 2, prepared path, 3,000 operations (300 for range1024), 4 MiB pool. Median of per-round trial medians in ns. `four-*` files, four alternating rounds. Misses total three trials.

| Workload | Direct | Four-way FIFO | Four-way recency | Misses direct / FIFO / recency |
|---|---:|---:|---:|---:|
| pk_point | 6,608 | 6,832 | 6,673 | 4,210 / 4,068 / 4,049 |
| unique_point | 16,536 | 16,780 | 17,334 | 10,197 / 10,380 / 10,239 |
| prefix_eq16 | 8,987 | 6,652 | 6,437 | 1,826 / 751 / 726 |
| composite_eq_range | 7,148 | 4,966 | 5,026 | 1,626 / 456 / 464 |
| range32 | 11,414 | 8,457 | 8,830 | 1,554 / 468 / 490 |
| range1024 | 180,231 | 170,948 | 169,351 | 452 / 89 / 87 |

Short ranges ran 23–30% faster than direct mapping with recency. Point lookups did not improve. `time-*` holds six paired rounds of two-way against direct mapping: at 4 MiB it won 35 of 36 read rounds. The large fixture reversed that conclusion.

At 16 MiB the reads fit and every policy misses equally. `four-*` suggested recency was 4–10% slower, but that compared separate binaries. In `fit-*`, six rounds within one binary, four-way recency against direct ranged from −4.0% to +3.2% by workload with no consistent direction. The recency build was up to 5.5% slower than the FIFO build on four-way unique lookups (one win of six), so a small hit cost is not ruled out.

## WAL encoder and staging

`pinprofile writepath` with `pincore/staging-profile`, WAL 2, 20,000 rows, 300 updates, 40 commits, six rounds covering every order. Medians, and rounds won of six against base.

| Prepared indexed insert | Base | Ordered staging | WAL encoder |
|---|---:|---:|---:|
| Staging µs/group | 1,595 | 1,601 (3) | 1,599 (3) |
| Tree mutation µs/row | 0.912 | 0.913 (3) | 0.905 (5) |
| WAL framing µs/row | 0.581 | 0.570 (3) | 0.553 (6) |
| Wall µs/row | 19.87 | 18.80 (3) | 18.55 (4) |

WAL bytes per commit were identical in every build. The `e2e-*` runs (1,200 updates and 60 insert batches each, six alternating pairs) gave the encoder median paired ratios of 0.990 on updates (4 wins), 1.014 on indexed inserts (2) and 0.998 on plain inserts (3).

WAL framing is about 3% of an indexed insert and page encoding about 2%, so neither can close the write gap. In the same profile history capture took about 3.1 µs/row, WAL sync 2.2, and tree writes and the journal 1.5 each. Version capture is the largest CPU cost left on this path.
