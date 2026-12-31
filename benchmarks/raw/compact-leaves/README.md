# Compact leaves (ADR 0033): paired runs against layout 0 and SQLite (provisional, cloud VM)

`run.sh`: 6 rounds, alternating order, `idxbench` at 1M and 100k rows with `--key-format 2 --row-format 3
--wal 2` and `--leaf-format 1` (layout 0) or `--leaf-format 2` (compact leaves), and the SQLite twin, all with
the device flush replaced by a no-op (`nosync.so`, as in `write-profile-b84ea0c`), 16 MiB cache. Dec 31, 2026,
2.10 GHz cloud VM, system SQLite 3.45.1. Means per operation (insert rows: per row); every number provisional.

| 1M rows | layout 0 | compact | compact / layout 0 (faster) | SQLite | compact against SQLite |
|---|---:|---:|---:|---:|---:|
| pk_point | 5,190 ns | 4,426 | 0.85 (3/6) | 4,963 | 1.12x |
| unique_point | 10,954 | 10,059 | 0.92 (3/6) | 7,921 | 0.79x |
| prefix_eq16 | 9,467 | 7,284 | 0.77 (6/6) | 7,207 | 0.99x |
| composite_eq_range | 7,435 | 6,099 | 0.82 (5/6) | 5,573 | 0.91x |
| range32 | 12,912 | 12,146 | 0.94 (5/6) | 10,580 | 0.87x |
| range1024 | 210,746 | 217,515 | 1.03 (2/6) | 248,700 | 1.14x |
| update_indexed | 111,975 | 105,266 | 0.94 (4/6) | 43,429 | 0.41x |
| insert_indexed | 6,086 | 5,863 | 0.96 (4/6) | 4,206 | 0.72x |
| insert_plain | 1,525 | 1,518 | 1.00 (4/6) | 1,310 | 0.86x |

100k rows (everything cached): within the noise for most rows; range1024 1.09 and composite 1.09 of
layout 0's time (each 1/6 faster), unique 0.95, prefix 0.90.

| File after load | layout 0 | compact | SQLite |
|---|---:|---:|---:|
| 1M rows | 203.3 MB (24,821 pages) | 157.8 MB (19,262) | 174.0 MB (21,240) |
| 100k rows | 19.8 MB | 15.4 MB | 17.1 MB |

WAL bytes per commit, 1M rows: indexed batch 228,746 to 142,805 (SQLite 302,349), plain batch 40,846 to
35,555, durable update 18,195 to 16,046.

Index leaves at 1M rows (temporary `pinprofile` probe and `sqlite-index-pages.py` with SQLite's `dbstat`):
`by_grp_score` 2,977 leaves in layout 0, modelled 1,794 compact, SQLite 2,062; `by_score` 2,499, 1,327,
1,586. Page misses per operation in the earlier 2-round runs: prefix_eq16 0.43 to 0.19,
composite_eq_range 0.39 to 0.16, range32 0.36 to 0.10; point reads about unchanged.

Where compact leaves cost: every key a scan hands out is rebuilt from the prefix (range1024 3 to 9% slower
per row), and full page checks parse each record's header.
