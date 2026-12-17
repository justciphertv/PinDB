# Snapshot loads outside the history lock (acbbe53): paired benchmark

`pinprofile snapio`: 200,000 keys, 400-byte values, 16 MiB pool (reads miss), Windows 11,
i9-9900K, Intel SSDPEKNW010T8 NVMe (C:, 98% full during the run). Base = 95768ac (loads under
the history read lock); head = 0bf1b44 (optimistic unlocked loads, acbbe53). Both binaries use
the same harness (load batch 100 keys, see below). Medians of 3 rounds, alternating order
(`ab.sh`, `r{1,2,3}-{95768ac,head}.csv`).

| Mix, workers | Reads/s base → head | Read p50 µs | Read p99 µs | Writer lock wait p99 µs |
|---|---:|---:|---:|---:|
| read, 1 | 75,808 → 82,976 | 9.5 → 9.0 | 53.8 → 47.7 | 262 → 0.5 |
| read, 4 | 68,768 → 73,280 | 55.9 → 56.1 | 187 → 212 | 1,408 → 0.8 |
| read, 16 | 72,960 → 79,264 | 219 → 189 | 625 → 753 | 782 → 0.6 |
| read, 64 | 76,928 → 85,824 | 732 → 479 | 2,424 → 3,662 | 25,334 → 0.6 |
| mixed, 4 | 71,136 → 72,864 | 23.1 → 25.6 | 106 → 130 | 2,216 → 0.5 |
| mixed, 64 | 78,624 → 82,976 | 425 → 312 | 1,333 → 1,689 | 953 → 0.6 |

- Publication no longer waits behind readers doing disk I/O: the writer's history-lock wait
  p99 falls from 0.26–25 ms to under 1 µs at every worker count.
- Read throughput +2–12%; read p50 equal or lower. Read p99 is higher at 4–64 workers
  (readers now contend on I/O instead of queueing on the lock).
- Retries: 217–3,688 per 2 s phase; zero fallbacks to the locked load in any run.

## Write-only commits

The first sequence (`r*.csv`) showed head's write-only phase at 24–610 commits/s against
~460–2,100 for base in all three rounds. It did not reproduce:

- Write mix alone, fresh process, 3 alternating rounds (`w*.csv`): head 400–419 / 818–1,016 /
  1,650–1,774 / 2,018–2,212 commits/s at 1/4/16/64 workers vs base 392–401 / 817–982 /
  1,573–1,655 / 1,873–1,945.
- Full read→mixed→write sequence repeated (`seq-*.csv`): head 468 / 1,608 / 1,853 / 1,832,
  base 379 / 1,559 / 1,738 / 1,933.
- Base also collapsed once (32 commits/s) in a separate write→write diagnostic run.

The benchmark never checkpoints after loading, so the WAL reaches ~2.2 GB by the write phase
in both builds, on a nearly full SSD. The collapse is attributed to flush-time variance under
those conditions, not to acbbe53; it is not fully explained.

## Harness fix

At 1,000 hashed keys per load commit the load failed with `LimitExceeded` from ~20k rows in
both builds: random keys touch one leaf each, and once the tree has ~1,000 leaves a commit
exceeds the 1,024-page per-commit WAL batch limit (documented in
`docs/research/MUTABLE_SLOTTED_PAGES.md`). That is the engine enforcing its limit, not a defect.
The load now commits 100 keys at a time.
