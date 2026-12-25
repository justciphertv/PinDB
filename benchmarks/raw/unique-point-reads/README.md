# Unique-index equality by two point reads

Cloud VM, provisional. A `WHERE email = $1` on the unique index `by_email` used to open an index
cursor over the range the value selects, read the entry and its row, then step the cursor once more
to find the range's end. It now reads the entry by its exact key, then the row by the primary key
the entry stores: two point reads, no cursor. Same rows (a unit test compares both ways in both key
formats, with NULL, prefix and extension values and a two-column unique index); no format change.

Exact counts under callgrind, instructions per `unique_point` operation (`callgrind-*.log`, 100k
rows, `uq-` is e9144cb, `uq14-` this change; `pk_point` for comparison):

| cache | pk_point | unique_point before | after |
| --- | ---: | ---: | ---: |
| 64 MiB | 6,652 | 14,309 | 11,765 (-18%) |
| 1 MiB | 20,131 | 47,794 | 44,342 (-7%) |

Timing, idxbench gate flags (`--ops 3000 --trials 3 --cache-mib 16`, PinDB `--key-format 2
--row-format 3 --wal 2`), prepared path, p50 ns:

| run | before | after | after/before | rounds faster | SQLite |
| --- | ---: | ---: | ---: | ---: | ---: |
| 100k rows, 20 paired rounds of this workload alone (`100k-paired/`) | 4,144 | 2,700 | 0.84 (median of paired ratios) | 17/20 | about 3,000 |
| 100k rows, all workloads, 8 rounds (`100k/summary.txt`) | 3,466 | 2,685 | 0.77 | 5/8 | 3,014 |
| 1M rows, all workloads, 6 rounds (`1m/summary.txt`) | 9,678 | 9,534 | 0.99 | 4/6 | 6,981 |

The VM is noisy at 100k rows; the paired run is the steadier figure. At 1M rows the lookup misses
the 16 MiB cache on about 1.7 pages per operation (pk_point about 0.8), and a perf profile of
`unique_point` there spends about 37% of its time in the kernel page read, 7% in page checksums and
about 14% copying interior pages into each thread's 32-page copy cache. A 64- or 128-page copy
cache was tried and was no faster (not kept). The callgrind and paired runs used a local
workload filter in idxbench that is not committed.
