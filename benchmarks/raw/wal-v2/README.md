# WAL v2 (rule L) measurements, Phase 13.6C

Engine `30162d4` + `c7e326c` instrumentation (idxbench `--wal`), Windows 11, i9-9900K,
Intel SSDPEKNW010T8 NVMe (C:). **Provisional:** C: had 9–13 GB free of 953 GB (about 99% full)
during every run, below the 15–20% free required for definitive write measurements
(`disk.txt`). SQLite 3.55.0 amalgamation, gcc 15.2.0 `-O2`, `benchmarks/sqlite-idxbench.c`
(journal_mode=WAL, synchronous=FULL, page_size=8192, 16 MiB cache), same fixture.

## `paired-5/`: five rounds, order rotated each round

`ab.sh` runs PinDB with `--wal 1`, PinDB with `--wal 2` (same binary) and SQLite, 100k rows,
3 trials, 5,000 read ops, 50 updates, 4 insert transactions of 500 rows per trial. `summ.py`
takes the median over rounds of each run's median (`summary.csv`).

| Workload | WAL v1 | WAL v2 | SQLite | v2 vs v1 |
|---|---:|---:|---:|---:|
| Indexed insert (3 indexes), µs/row | 24.29 | 23.86 | 6.36 | −1.8% |
| Plain insert, µs/row | 9.03 | 8.74 | 2.43 | −3.2% |
| Durable indexed update, µs | 1,815 | 1,788 | 829 | −1.5% |
| PK point read, µs | 4.52 | 4.47 | 4.18 | −1.1% |
| Unique non-covering lookup, µs | 9.73 | 9.87 | 4.97 | +1.4% |
| Covering 32-row range, µs | 10.34 | 10.26 | 8.33 | −0.8% |
| Covering 1,024-row range, µs | 213.2 | 212.5 | 161.5 | −0.3% |
| WAL bytes per 500-row indexed insert | 765–832 KB | 396–433 KB | 294 KB (35.6 frames) | −48% |
| WAL bytes per 500-row plain insert | 112 KB | 52 KB | 53 KB | −54% |
| Tree / database file after the load | 50.5 MB (6,165 pages) | same | 17.1 MB (2,082 pages) | — |

Reads use the same code path in both formats; their differences are noise (±2%).

## Where an indexed insert's time goes

`idxbench` prints, per insert workload, the median `COMMIT` time and (with
`PINBENCH_COMMIT_SAMPLES=1`) the coordinator's phase medians. WAL v1, one run:

| Phase (one 500-row transaction) | Median |
|---|---:|
| Statement execution before `COMMIT` | ≈2.5 ms |
| B+ tree staging and group record assembly | 5.8 ms |
| WAL write (buffered) | 2.1 ms |
| WAL sync | 1.65 ms |
| Tree publication | 1.36 ms |
| MVCC history capture | 0.99 ms |
| Journal sync | 0.67 ms |
| Visibility | 0.48 ms |

WAL write and sync are about 30% of the commit. Halving WAL bytes therefore saves about 2% per
row, which is what `paired-5` measures. The v2 frame encoding adds about 0.4 ms per commit
(`frames_us` 178 → 559 with `pincore/staging-profile`), which the smaller write repays.

## `paired-3/`

The first three-round comparison (indexed insert 24.93 vs 24.94 µs/row), kept for the record;
it used a build without the WAL byte counters.

## Process termination

`kill-cycles-v2*.txt`: `pinpower kill-cycles --wal v2 --checkpoint-mib 1 --writers 8`, 15 and
25 cycles on Windows NVMe. Every acknowledged commit survived and index entries matched rows
after every recovery (`verdict=PASS`). A killed `run` child left 117 revision-2 batches and no
revision-1 batch in its active WAL, so the cycles exercised v2 recovery.
