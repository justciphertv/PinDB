# Commit on the calling thread (ADR 0029), cloud VM, provisional

Dec 26, 2026, about 4:30-5:00 PM US Central, on the same 4-CPU cloud VM as
[write-profile-b84ea0c](../write-profile-b84ea0c/README.md). Old build `55054a7`, new build `55bac53` (the
CSV headers say `commit=unknown` where the binaries ran outside the repository). System SQLite 3.45.1, virtual
disk: every number is provisional. The owner asked for this change ("Commit on calling thread").

## idxbench, 100k rows, 8 alternating rounds

Files `o2`/`n2` (old/new, two flushes), `o1`/`n1` (old/new, `--commit-flushes 1`), `sq` (SQLite). `--ops 300
--trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16`, PinDB `--key-format 2 --row-format 3 --wal 2`.
Medians of the per-round means; rounds the new build won.

| Workload | Two flushes, old → new | One flush, old → new | SQLite | PinDB advantage, one flush, new |
|---|---|---|---:|---:|
| update_indexed | 301 → 250 µs (0.83x, 8/8) | 262 → 223 µs (0.85x, 8/8) | 184 µs | 0.83x |
| insert_plain (per row) | 1.55 → 1.43 µs (0.92x, 5/8) | 1.48 → 1.42 µs (0.96x, 5/8) | 0.98 µs | 0.69x |
| insert_indexed (per row) | 4.81 → 4.34 µs (0.90x, 7/8) | 4.50 → 4.26 µs (0.95x, 7/8) | 2.76 µs | 0.65x |

The reads in the same runs (`pk_point`, `unique_point`) also came out 20-25% faster, 8/8. Their code did not
change; with `--ops 300` they are short, and they run on the thread that now also ran the load's commits, so its
caches are warmer. Treat them as an artifact of this harness.

## concbench, 100k rows, 6 alternating rounds

Files `co-*`/`cn-*`, `--threads 1,4,8,16 --read-ops 5000 --update-ops 200`, two flushes. Medians, per second:

| Cell | Old | New | New / old | Rounds new won |
|---|---:|---:|---:|---|
| writers, 1 thread | 2,553 | 3,226 | 1.26 | 6/6 |
| writers, 4 threads | 5,032 | 5,383 | 1.07 | 5/6 |
| writers, 8 threads | 8,099 | 8,660 | 1.07 | 5/6 |
| writers, 16 threads | 10,989 | 11,119 | 1.01 | 3/6 |
| mixed_writes, 4 / 8 / 16 threads | 3,880 / 5,972 / 7,648 | 4,347 / 6,526 / 8,529 | 1.12 / 1.09 / 1.12 | 5 / 4 / 5 of 6 |

The read cells of that run were short (5,000 reads per thread) and moved both ways, 16 readers 0.73x with 2 of
6 rounds. A rerun with 40,000 reads per thread (files `ro-*`/`rn-*`) put them level: readers at 1 thread 1.01x
(5/6), at 16 threads 1.02x (5/6), mixed reads at 16 threads 1.01x (3/6).
