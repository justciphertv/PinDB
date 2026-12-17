# Startup and memory profile (Phase 13.5 Stage 5A, 2026-12-17)

Revision: `e0c2437` (`pinprofile startup`, release build). Windows 11, i9-9900K, Intel
SSDPEKNW010T8 NVMe (C:). **Provisional for storage-sensitive figures:** C: had 37 GB free of
953 GB (3.9%) during the run (`disk-*.txt`), below the 15–20% the directive asks for.

Fixture: `s(id BIGINT PRIMARY KEY, v BIGINT, name TEXT)` with index `s_v ON s (v)`, loaded in
1,000-row commits with increasing keys, checkpointed and shut down. `run.sh` is the exact
command; `summary.csv` comes from `python -I summ.py startup-1m.csv startup-10m.csv`.

- `clean`: reopen after a clean shutdown (20 trials at 10k–1M, 5 at 10M).
- `dirty`: a child process commits 50 transactions of 50 updates without a checkpoint and exits
  without shutdown; the parent reopens (WAL replay). **The WAL accumulates across dirty trials**
  because `shutdown()` does not checkpoint, so trial *k* replays 50·(*k*+1) batches. That makes the
  dirty rows a WAL-size scaling curve, not repeated identical trials.
- `cycles`: 30 open → one read → shutdown cycles on the largest size, after the dirty trials.
- memory matrix (1M rows): buffer-pool budget × workers of random prepared point reads, 1.5 s.

## Clean open

| Rows | DB size | Open p50 | p95 | p99 | Page scan | Tree validate | WAL inspect | Idle heap |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 3.0 MB | 3.9 ms | 5.6 | 7.0 | 0.7 | 1.4 | 0.7 | 0.71 MB |
| 100,000 | 31.7 MB | 35.9 ms | 41.4 | 44.2 | 9.2 | 17.0 | 7.0 | 0.78 MB |
| 1,000,000 | 320 MB | 373 ms | 397 | 403 | 103 | 188 | 75 | 1.38 MB |
| 10,000,000 | 3.2 GB | 3,443 ms | 3,848 | 3,848 (n=5) | 953 | 1,749 | 710 | 7.38 MB |

Clean open is linear in the tree file: about 0.35 ms per 1,000 rows, roughly 12× one sequential
read of the tree file through the OS cache (1M: 30 ms; 10M: 267 ms). Every open reads and checks
every page slot to rebuild the free list (`page_scan`) and walks and validates the whole B+ tree
(`tree_validate`); together they are ~78% of the open. Validation was not weakened. Schema
complexity was not varied (one table, one index); the catalog check is the small difference
between `open_ms` and `tree_open_ms`. Buffer-pool initialization is not a separate cost: pages
are loaded on demand. The first point read after open takes 55–82 µs.

## Recovery open (WAL replay)

| Rows | Batches replayed | Replay | Open | Files on disk |
|---:|---:|---:|---:|---:|
| 10,000 | 50 → 1,000 | 30 → 474 ms | 62 → 713 ms | 33 → 596 MB |
| 100,000 | 50 → 1,000 | 96 → 1,415 ms | 139 → 1,718 ms | 72 → 832 MB |
| 1,000,000 | 50 → 1,000 | 320 → 1,089 ms | 650 → 1,758 ms | 362 MB → 1.15 GB |
| 10,000,000 | 50 → 250 | 518–853 ms | 3.8–3.9 s | 3.26 → 3.43 GB |

Replay grows with WAL size (≈0.5–1 ms per 50-update batch, which logs ~0.6 MB of full page
images), on top of the clean-open passes.

**Limitation found:** `Database::shutdown()` drains the coordinator but does not checkpoint, and
nothing checkpoints automatically. Unless the application calls `checkpoint()`, the WAL keeps
growing across sessions and every later open replays it again: the 30 cycles after the dirty
trials averaged 2.68 s per cycle at 1M rows and 4.02 s at 10M.

## Open/close cycles

Live heap after the first and the 30th cycle: 15,287 / 15,287 bytes (1M), 14,227 / 14,227
bytes (10M). No growth across cycles. (Descriptor counts are Linux-only.)

## Memory matrix (1M rows, 140 MB tree)

| Budget | 1 worker | 4 | 16 | 64 | Heap during reads | Heap after shutdown |
|---:|---:|---:|---:|---:|---:|---:|
| 4 MiB | 58,927 /s | 53,465 | 52,288 | 49,471 | 5.2–5.5 MB | 24 B |
| 16 MiB | 78,371 | 71,657 | 76,411 | 72,741 | 17.7–17.9 MB | 24 B |
| 64 MiB | 143,019 | 176,805 | 161,135 | 168,111 | 67.7–67.9 MB | 24 B |
| 128 MiB | 353,943 | 906,668 | 1,254,760 | 1,301,474 | 101.7–101.9 MB | 24 B |
| 512 MiB | 414,205 | 1,046,117 | 1,511,580 | 1,470,879 | 106.7–106.9 MB | 24 B |

- Heap follows the budget: going from 1 to 64 workers adds ≤0.4 MB (about 6 KB per session).
  Everything is freed at shutdown. Windows has no RSS column here; the Linux run reports it.
- **Limitation found:** while the working set misses the buffer pool (4–64 MiB here), point-read
  throughput does not scale with workers (flat from 1 to 64). Once the working set fits
  (128–512 MiB), it scales 3.5–3.7× from 1 to 16 workers. The miss path is the scaling limit; it was
  not changed in this phase.
