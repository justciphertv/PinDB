# Releasing freed memory at shutdown (ADR 0031), provisional, cloud VM

Dec 27, 2026, 4-CPU cloud VM, `concbench` at the gate's settings (`--rows 100000 --threads 1,4,8,16
--read-ops 20000 --update-ops 200 --startup-trials 9 --cache-mib 16 --key-format 2 --row-format 3 --wal 2`).
`old-r*` is `33bada6`, `fix-r*` the change, three rounds each, alternating; `sqlite-r1` the SQLite twin
(`--checkpoint-frames 8168`). How the cause was found: [investigation.md](investigation.md).

Peak resident memory, median of three, MiB:

| cell | 33bada6 | with the release | SQLite |
|---|---|---|---|
| readers, 1 thread | 43.6 | 12.3 | 9.2 |
| writers, 1 | 51.3 | 20.0 | 6.9 |
| readers, 4 | 54.2 | 23.4 | 21.2 |
| writers, 4 | 71.3 | 41.4 | 8.6 |
| readers, 8 | 77.7 | 47.5 | 22.0 |
| readers, 16 | 88.5 | 62.1 | 34.3 |
| mixed, 16 | 87.7 | 67.1 | 32.2 |
| highest cell | 91.7-93.9 | 68.0-69.5 | 35.1 |

Rates: the durable write cells vary by up to 60% between rounds here, so `ns-*` repeats them six times each
with fsync replaced by a no-op (`--threads 1,4 --update-ops 2000`). Medians, old and new: one-thread writers
19.4k and 19.4k commits/s, four-thread writers 15.7k and 15.3k, mixed writes 13.9k and 13.8k, one-thread
readers 723k and 730k, four-thread readers 1.36M and 1.37M. `malloc_trim` itself took 0.6-1.2 ms on a 35 MB
heap.
