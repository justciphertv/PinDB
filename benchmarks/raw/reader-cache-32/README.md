# Per-thread reader cache default: 256 to 32 pages

Cloud VM, provisional. Commit 1f79cac against 889dbf6 (base binaries from the Dec 24 gate run), SQLite 3.45.1.

`run.sh`: four alternating rounds of the release-gate concurrency cells (100k rows, 16 MiB shared cache, 1/4/8/16
threads, WAL v2, key format 2, row format 3) for base, new and SQLite, then idxbench at 100k and 1M rows, two rounds.
Medians of four rounds:

| Cell | Base/s | New/s | New/base | SQLite/s | New/SQLite | Peak MiB base / new / SQLite |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| readers 1 | 599,593 | 643,980 | 1.07 | 485,968 | 1.33 | 14.6 / 12.1 / 9.3 |
| readers 4 | 1,474,277 | 1,373,342 | 0.93 | 592,205 | 2.32 | 31.1 / 24.0 / 21.2 |
| mixed reads 4 | 668,624 | 734,795 | 1.10 | 511,507 | 1.44 | 41.9 / 35.0 / 10.4 |
| readers 8 | 1,437,869 | 1,396,718 | 0.97 | 737,062 | 1.89 | 52.3 / 38.2 / 22.4 |
| mixed reads 8 | 1,019,044 | 1,145,357 | 1.12 | 594,593 | 1.93 | 57.5 / 45.6 / 22.1 |
| readers 16 | 1,372,376 | 1,450,986 | 1.06 | 852,172 | 1.70 | 78.2 / 51.4 / 34.4 |
| writers 16 | 7,033 | 6,966 | 0.99 | 2,194 | 3.17 | 78.1 / 51.1 / 30.0 |
| mixed reads 16 | 1,181,262 | 1,227,287 | 1.04 | 605,671 | 2.03 | 80.5 / 54.2 / 32.4 |

Highest peak over all cells: base 83.8 MiB, new 55.3 MiB, SQLite 34.5 MiB.

Single-thread index reads (`idx-summary.txt`) came out 5–14% slower in that two-round run. A three-round rerun at
100k rows of 256, 64 and 32 pages from one build (`sweep/`, selected by an environment variable in a throwaway copy of
the harness) put 32 pages level with or faster than 256 on every read workload, so the first difference is read as VM
noise. 64 pages kept a higher peak (60 vs 57 MiB in that sweep) for no read gain.

Most of the remaining gap to SQLite at 16 threads is memory the allocator keeps for writer threads after they free it
(a `MALLOC_ARENA_MAX=1` probe lowered the 16-thread peak to about 35 MiB but cost mixed reads about 20%); it is not
changed here.
