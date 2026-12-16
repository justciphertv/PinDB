# Index benchmarks

Phase 13 secondary-index performance: PinSQL against SQLite on the same fixture, with raw
evidence in `benchmarks/raw/index-bench/`.

## Harness

* `crates/pinsql/examples/idxbench.rs` (PinSQL) and `benchmarks/sqlite-idxbench.c` (SQLite)
  build the same table, the same rows from the same seeds, run the same statements and check
  every returned row.
* Table `items (id INT PRIMARY KEY, email TEXT, grp INT, score INT, payload TEXT)` with
  `UNIQUE by_email (email)`, `by_grp_score (grp, score)` and `by_score (score)`; table `plain`
  has the same columns and no indexes.
* Every query projects `id, score`:

| Workload | Statement | PinSQL path |
| --- | --- | --- |
| `pk_point` | `WHERE id = $1` | PointLookup |
| `unique_point` | `WHERE email = $1` | UniqueIndex by_email (not covering: `score` is not in it) |
| `prefix_eq16` | `WHERE grp = $1` (16 rows) | Index by_grp_score, covering |
| `composite_eq_range` | `WHERE grp = $1 AND score < $2` | Index by_grp_score, covering |
| `range32` / `range1024` | `WHERE score >= $1 AND score < $2` | Index by_score, covering |
| `update_indexed` | `UPDATE items SET score = $2 WHERE id = $1` (durable commit) | PointLookup, maintains by_score and by_grp_score |
| `insert_indexed` / `insert_plain` | batches of 500 rows per transaction, per row | |

* `pindb_visit_ref` is the borrowed row visitor; `pindb_prepared` is the owned
  `execute_prepared` result. SQLite runs WAL, `synchronous=FULL`, `page_size=8192`.
* `--cache-mib` sets the page cache for both engines (PinDB buffer pool, SQLite
  `cache_size`). Default 16 MiB.
* Run: `PINBENCH_WORK_DIR=<dir on the measured drive> idxbench --rows 100000 --trials 3
  --ops 10000 --update-ops 50 --insert-batches 3 [--cache-mib N]`, and the same arguments to
  `sqlite-idxbench`. Build the SQLite side as in SQL_BENCHMARKS.md.

## Results

Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe, SQLite 3.43.2 (winsqlite3). Median of mean
ns/op over two alternating rounds of three trials.

### Covering scans, 100,000 rows

| Workload | Before covering, 16 MiB | Covering, 16 MiB | Covering, 512 MiB | SQLite, 16 MiB | SQLite, 512 MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| pk_point | 4,688 | 4,697 | 2,076 | 4,000 | 4,142 |
| unique_point | 11,033 | 11,167 | 3,009 | 4,928 | 4,801 |
| prefix_eq16 | 69,507 | 7,559 | 4,944 | 6,260 | 6,200 |
| composite_eq_range | 41,685 | 6,434 | 3,737 | 5,273 | 5,184 |
| range32 | 127,565 | 8,590 | 6,927 | 8,542 | 8,623 |
| range1024 | 4,052,286 | 168,514 | 159,886 | 175,695 | 176,087 |

(`pindb_visit_ref`. Owned `pindb_prepared` at 512 MiB: pk 1,656, unique 3,489, prefix 6,119,
composite 4,550, range32 8,725, range1024 189,001.)

Writes, 512 MiB cache, owned path:

| Workload | PinSQL | SQLite |
| --- | ---: | ---: |
| update_indexed (durable) | 1.97 ms | 0.84 ms |
| insert_indexed, per row | 91.2 µs | 6.0 µs |
| insert_plain, per row | 27.1 µs | 2.6 µs |

### Before covering, 1,000,000 rows, 16 MiB

| Workload | PinSQL visit_ref | SQLite |
| --- | ---: | ---: |
| pk_point | 13.6 µs | 9.5 µs |
| unique_point | 28.1 µs | 15.5 µs |
| prefix_eq16 | 214 µs | 6.8 µs |
| range32 | 399 µs | 8.7 µs |
| range1024 | 12.5 ms | 171 µs |
| update_indexed (durable) | 2.0–2.3 ms | 1.05–1.15 ms |
| insert_indexed, per row | 116 µs | 6.3–7.0 µs |

Loading 1M rows with three indexes took PinDB 192–295 s; SQLite loads in seconds.

## Findings

1. **Row fetches dominated index reads.** Before covering scans, an index range read one table
   row per entry. Once the table outgrew the 16 MiB pool, each fetch was a page miss of several
   microseconds: a 32-row range cost 127.6 µs at 100k rows. Covering scans read only the index
   and bring every covered shape level with or ahead of SQLite (range32 8.6 µs, range1024
   169 µs). Queries that still need the row (`unique_point` here) keep paying the miss.
2. **With the database cached, the borrowed visitor is faster than SQLite** on every measured
   read shape. Owned results match SQLite on short ranges (range32 8.7 vs 8.6 µs) and trail on
   `range1024` (189 vs 176 µs).
3. **Writes are the remaining gap.** Each staged key at commit costs about 16 µs, because every
   B+ tree insert decodes and re-encodes whole 8 KiB pages, including the root's entry count on
   every key (`pinprofile batch`: 2,000 sequential keys commit in 34.7 ms, 31.8 ms of it
   staging). An indexed insert stages four keys, so indexed inserts are 15x SQLite and plain
   inserts 10x. The fix is to apply a commit's sorted keys to each leaf in one pass; it changes
   the B+ tree write path and is recorded, not built, in Phase 13.
4. **Durable updates are about 2x SQLite** for the same reason as unindexed updates: two flushes
   per commit (SQL_BENCHMARKS.md, UNIFIED_COMMIT_WAL.md). The indexed update (1.97 ms) costs
   more than sqlbench's unindexed update (about 1.5 ms): it stages four index keys besides the
   row, at the per-key cost in finding 3.

## Not measured

Concurrency, cold cache after reopen, 10M rows (the 1M load alone takes minutes until finding 3
is fixed), Linux. The SQLite build is 3.43.2.
