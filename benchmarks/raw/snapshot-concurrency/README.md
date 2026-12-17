# Snapshot concurrency qualification (Phase 13.5 Stage 5B, 2026-12-17)

Paired comparison of `95768ac` (snapshot loads that miss the buffer pool read the tree file
while holding the history lock) against head (`e0c2437`, where they read without it,
introduced in `acbbe53`). Both binaries use the same `pinprofile snapio` harness (this
directory's `summ.py` input). The 95768ac copy has the three snapshot-load counters stubbed to
zero because that revision has no such fields (`patch5b.py` adds the `writeheavy` mix and the
checkpoint timer to both copies).

Host: Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:), 36–37 GB free of 953 GB (3.9%,
`disk.txt`). **Durable-write figures are provisional** for that reason.

Fixture: 200,000 keys with 400-byte values, 16 MiB buffer pool (random reads miss). Mixes:
`read` (n readers + 1 writer), `mixed` (n/2 + n/2), `writeheavy` (n/4 readers, rest writers),
`write` (n writers); 1, 4, 8, 16, 32, 64 workers; 2 s per cell; each writer transaction commits
16 random updates. Every cell ends with a checkpoint outside the timed window
(`PINPROFILE_CHECKPOINT=1`, timed as `checkpoint_ms`). 8 rounds, build order alternated
(`ab.sh`). `summary.csv` holds medians over the 8 rounds (`python -I summ.py`).

## Results (medians of 8 rounds)

| Measure | 95768ac | head |
|---|---|---|
| Writer wait for the history lock at publication, p99 | 212–25,378 µs (read mix: 607 µs at 1 worker, 25,378 µs at 64) | 0.3–0.9 µs in every cell |
| Reads/s, read mix 1 → 64 workers | 67,424 → 66,176 | 74,528 → 78,336 (+9% to +18% per cell) |
| Reads/s, mixed and write-heavy mixes | — | +3.6% to +20.4% over 95768ac in every cell |
| Read p99.9, read mix 4 / 8 / 16 / 64 workers | 1,398 / 2,100 / 2,743 / 7,519 µs | 597 / 1,060 / 1,997 / 7,056 µs |
| Read p99, read mix 4 / 32 / 64 workers | 246 / 1,870 / 3,753 µs | 255 / 2,093 / 4,392 µs (higher) |
| Write-only commits/s, 1 / 4 / 16 / 64 workers | 431 / 1,613 / 2,481 / 2,497 | 409 / 1,843 / 2,681 / 2,604 |
| Optimistic load retries per cell | — | 190–3,522 |
| Fallbacks to the locked load | — | 0 in every cell |
| Checkpoint after a cell | 53–479 ms | 59–480 ms |

Head removes publication's wait on readers entirely and raises read throughput. Two costs:
read p99 is higher in the read mix at 4, 32 and 64 workers, because readers now queue on the device
instead of on the lock, and **WAL flush p99 is higher in the mixed and write-heavy mixes**
(for example mixed at 4 workers: 4.7 → 17.8 ms; write-heavy at 1 worker: 3.3 → 18.4 ms), which
raises commit p99 there (mixed at 1 worker: 6.4 → 13.3 ms). The likely cause is more concurrent
read I/O competing with the WAL flush on the same device; it was not isolated further.

`wal_bytes` is the WAL files' length at the end of a cell, before its checkpoint. It stays at
2–3 GB: the checkpoints between cells did not shrink the files, so it is not live log content.

CPU utilization and peak memory were not recorded by this harness (see
[startup-memory](../startup-memory/) for memory).

## Write-only throughput collapse

Reproduced in **both** builds: 95768ac in rounds 1–2, head in rounds 4, 7 and 8 (for example
head round 8: 36 commits/s at 1 writer, 430 at 64, against ~480 and ~3,000 normally). In every
collapsed cell the measured WAL flush p50 rose from 0.8–1.3 ms to 15–75 ms, and the episodes
lasted several consecutive cells (tens of seconds) before recovering. Checkpoints after every
cell did not prevent it, so it is not caused by WAL growth between cells, and it is not caused
by unlocked snapshot loads.

It is attributed to device flush latency. A plausible explanation is the drive itself (a QLC
NVMe drive at 97% capacity, whose write cache shrinks as it fills), but that was **not**
verified, so the device-level root cause remains **unresolved**. The medians above include the
collapsed rounds of both builds.
