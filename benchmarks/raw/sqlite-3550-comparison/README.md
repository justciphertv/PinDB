# PinDB vs SQLite 3.55.0 (Phase 13.5 Stage 6, 2026-12-17)

PinDB revision `e0c2437` (`sqlbench` and `idxbench` release builds) against
`benchmarks/sqlite-sqlbench.c` and `benchmarks/sqlite-idxbench.c` built with
`-DPINBENCH_SQLITE_AMALGAMATION` against the SQLite 3.55.0 amalgamation
(source id `2026-12-07 14:18:39 c63252be…`, SHA3-256 checked against sqlite.org), gcc 15.2.0 `-O2`.

Host: Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:). **Provisional for durable writes:** C:
had 37 GB free of 953 GB (3.9%, `disk.txt`).

Same fixtures, seeds, operation counts and row checks on both sides; 100,000 rows; 16 MiB cache
on both sides (`--cache-mib 16`, SQLite `cache_size=-16384`); SQLite WAL mode,
`synchronous=FULL`, 8 KiB pages. 3 rounds, run order rotated every round (`run.sh`); the tables
give the median of the 3 per-round values (`summary.csv`, from `python -I summ.py`).

Builds, never mixed in one row:
- `pindb`: default two-flush durable commits.
- `direct`: the experimental opt-in `pincore/windows-direct-journal` feature (one WAL flush plus
  a write-through journal slot). Not power-loss qualified; see `docs/PHYSICAL_DURABILITY_TESTING.md`.
- Commit coalescing was not run: neither harness exposes a coalescing window.

## Reads (default build)

The direct build does not change the read path. Its SQL-level reads measured within ±8% of the
default build; its raw storage reads measured up to 26% slower (`summary.csv`). That spread is
between two separately compiled binaries and is not attributed to the journal. A ratio above 1
means PinDB is faster.

| Workload | PinDB | SQLite 3.55.0 | Ratio (SQLite / PinDB) |
|---|---:|---:|---:|
| Prepared PK point read (`sqlbench`) | 1.47 µs | 4.17 µs | 2.84× |
| Unprepared PK point read | 5.86 µs | 7.10 µs | 1.21× |
| Typed API point read (no SQL; not comparable to SQLite) | 1.38 µs | — | — |
| Prepared 32-row PK range | 9.33 µs | 8.60 µs | 0.92× |
| Streamed 32-row PK range (`visit_prepared_ref`) | 5.97 µs | 8.60 µs | 1.44× |
| Unprepared 32-row PK range | 14.3 µs | 12.8 µs | 0.89× |
| PK point read (`idxbench`, wider row) | 4.57 µs | 4.15 µs | 0.91× |
| Unique-index lookup, non-covering | 10.3 µs | 5.29 µs | 0.51× |
| Covering prefix (16 rows) | 8.12 µs | 6.06 µs | 0.75× |
| Covering composite equality + range | 6.01 µs | 5.17 µs | 0.86× |
| Covering 32-row index range | 10.8 µs | 8.29 µs | 0.77× |
| Covering 1,024-row index range | 218 µs | 167 µs | 0.77× |

## Writes

| Workload | PinDB default | PinDB direct (experimental) | SQLite 3.55.0 |
|---|---:|---:|---:|
| Durable single-row update, prepared (`sqlbench`) | 1.59 ms | 0.93 ms | 0.76 ms |
| Durable indexed update (`idxbench`) | 1.89 ms | 1.31 ms | 0.87 ms |
| Plain batch insert, per row (500-row batches) | 8.85 µs | 7.91 µs | 2.41 µs |
| Indexed batch insert (3 indexes), per row | 25.0 µs | 24.6 µs | 6.51 µs |

## Compared with the 3.43.2 runs

SQLite 3.55.0 measured within a few percent of the earlier winsqlite3 3.43.2 numbers on this
fixture (for example prepared point read 4.17 vs 3.95 µs, durable update 0.76 vs 0.77 ms), so
the PinDB/SQLite ratios in earlier reports still hold.

## Not measured in this comparison

Concurrent readers, concurrent submitting writers and mixed concurrent workloads (neither SQLite
harness is multi-threaded), startup time, database footprint, WAL growth and peak memory on the
SQLite side. PinDB's own figures for those are in [startup-memory](../startup-memory/) and
[snapshot-concurrency](../snapshot-concurrency/).
