# Each loaded page copied once

Cloud VM, provisional. Release-gate idxbench flags at 1M rows (`--ops 3000 --trials 3 --update-ops 30
--insert-batches 4 --cache-mib 16`, PinDB `--key-format 2 --row-format 3 --wal 2`), twelve rounds alternating which
build ran first, 792ebea (`before-*`) against this change (`after-*`), and three SQLite 3.45.1 rounds in the same
session. Prepared path, median of per-round p50 ns (`summary.txt`):

| 1M rows | Before | After | After/before | Rounds faster | SQLite | Speed vs SQLite before | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pk_point | 4,664 | 4,170 | 0.89 | 9/12 | 3,612 | 0.77 | 0.87 |
| unique_point | 9,976 | 8,917 | 0.89 | 9/12 | 5,608 | 0.56 | 0.63 |
| prefix_eq16 | 7,095 | 6,730 | 0.95 | 7/12 | 4,232 | 0.60 | 0.63 |
| composite_eq_range | 4,270 | 4,333 | 1.01 | 4/12 | 3,191 | 0.75 | 0.74 |
| range32 | 8,396 | 8,298 | 0.99 | 7/12 | 6,311 | 0.75 | 0.76 |
| range1024 | 130,758 | 130,110 | 1.00 | 7/12 | 166,992 | 1.28 | 1.28 |
| update_indexed | 330,504 | 299,664 | 0.91 | 8/12 | 165,592 | 0.50 | 0.55 |
| insert_indexed | 6,228 | 6,216 | 1.00 | 5/12 | 3,759 | 0.60 | 0.60 |
| insert_plain | 1,957 | 1,990 | 1.02 | 6/12 | 1,357 | 0.69 | 0.68 |

What changed: a read snapshot loading a page zeroed a stack buffer, read the page into it, and copied the node's area
into a new buffer. It now reads the page into a heap buffer that the node keeps (the area starts after the page and
node headers), so the page is copied once, from the file.

Exact counts under callgrind (`callgrind-*.log`, 7 is 792ebea, 11 this change): the 100k-row, 1 MiB-cache read loop
339,185 to 326,215 instructions per operation; the commit thread 8,012 to 7,954 instructions per inserted row and
281,451 to 285,259 per durable update. A first build of the change cost inserts about 18% more commit-thread work,
because small page helpers stopped being inlined once they added the area's offset; marking them inline removed it.
