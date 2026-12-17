# Non-covering index lookup profile (Stage 2)

`pinprofile lookup` loads the `idxbench` `items` fixture (100,000 rows, unique index on `email`,
indexes on `(grp, score)` and `score`) and times one stage per step of a non-covering lookup.
Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe; scratch on the NVMe drive.

Reproduce: `PINBENCH_WORK_DIR=<dir> PINPROFILE_TRIALS=3 [PINPROFILE_CACHE_MIB=512] pinprofile lookup`.
The counting allocator adds a few ns per allocation, so compare rows with each other.

## Where the time goes at 878142c

| Stage | 16 MiB cache | 512 MiB cache |
|---|---:|---:|
| `sql_pk` (prepared PK lookup) | 5.5 µs, 0.31 misses | 2.2 µs, 0 misses |
| `sql_unique` (prepared, non-covering) | 11.8 µs, 0.76 misses | 3.4 µs, 0 misses |
| typed `idx_row` (index entry + row) | 10.7 µs, 0.75 misses | 2.6 µs |

With everything cached the SQL unique lookup is 3.4 µs, below SQLite's 5.1 µs at 16 MiB. At
16 MiB the 29+ MiB database does not fit, and each buffer-pool miss costs about 10 µs on
Windows (about 5 µs on the Linux VM: `linux-vm-*.csv`). Encoded primary keys are already used
directly (index entry suffix → row key, no decode/re-encode), so the lookup logic itself was not
the gap; misses were.

Miss breakdown (`cargo test --release -p pincore --lib miss_cost -- --ignored --nocapture`,
warm OS cache, ns per page): file read + CRC + header 3,140 (CRC alone 620), slotted-area
validation 1,610 → 820 after the change below, record validation 850, `read_node` 6,100 → 5,350.

## Changes

1. Slotted-area validation keeps one allocation (packed extents, sort skipped when already in
   order) and no per-gap list. Same checks, same error order.
2. Leaf splits for key runs inside the shared tree. A table or index appended in key order is
   followed by other namespaces, so its inserts never pass the tree's last key and leaves split
   50/50. An insert past a leaf's last key, or one sharing a longer prefix with its predecessor
   than with its successor (the end of a run), now splits to keep the left leaf ≥ 7/8 full.
   Sequential inserts in the middle of a tree: 657 → 334 leaves; random inserts 512 → 518.
   Here the sequentially loaded `email` index benefits; the `items` table was already at the
   tree's right edge.

## Paired A/B, 16 MiB cache (median of 3 rounds, alternating order; µs, misses/op, allocs/op)

| Stage | 878142c | after |
|---|---:|---:|
| `sql_unique` | 12.68, 0.76, 15.2 | 10.32 (−19%), 0.59, 9.8 |
| `sql_unique_owned` | 13.23, 0.75, 20.1 | 10.83 (−18%), 0.59, 14.8 |
| `idx_row` | 11.67, 0.76, 13.2 | 9.15 (−22%), 0.59, 7.8 |
| `sql_pk` | 5.82, 0.31, 7.8 | 5.51 (−5%), 0.29, 5.9 |
| `pk_row` | 5.00, 0.32, 2.9 | 4.13 (−17%), 0.30, 0.9 |
| `sql_range_nc` (32 rows) | 148.8, 10.3, 101 | 137.0 (−8%), 10.2, 38 |

Tree file after load: 4,427 → 4,030 pages. The ≤ 8 µs target for the non-covering lookup is not
met: the remaining cost is misses on a database larger than the cache, each a file read,
checksum, full validation and decode. Cheaper misses (no second copy of the page, lazy record
validation) or a denser row format are the remaining levers; see the Phase 13.5 report.
