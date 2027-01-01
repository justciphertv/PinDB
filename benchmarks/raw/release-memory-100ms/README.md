# Releasing freed memory every 100 ms (Jan 1, 2027)

Cloud VM (4 vCPU, virtual disk), provisional. `concbench` at the gate's full settings:
`--rows 100000 --threads 1,4,8,16 --read-ops 20000 --update-ops 200 --cache-mib 16`, formats
`--key-format 2 --row-format 3 --leaf-format 2 --wal 2`. Highest per-cell `VmHWM`, six alternating runs each, KiB.

| Build | Runs (sorted) | Median |
|---|---|---|
| Release at most once a second (before) | 49196 50204 51412 52696 52868 53448 | 52054 (50.8 MiB) |
| Release at most every 100 ms (after) | 43496 43996 44020 44032 44164 46360 | 44026 (43.0 MiB) |

SQLite 3.45.1 on the same cells in the last gate run: 34.5 MiB.

Other variants tried (three or four runs each, KiB):

| Variant | Highest cell | Cost |
|---|---|---|
| `MALLOC_ARENA_MAX=1` (one glibc heap; test only) | 37408 to 37564 | reads 15% slower at 8 to 16 threads (Dec 27) |
| 100 ms plus writer cache of 256 pages (`STAGING_CACHE_PAGES`, default 2048) | 35376 to 38924 | durable updates at 100,000 rows 12 to 18% slower over 16 rounds |
| 100 ms plus writer cache of 1024 pages | 40160 to 46020 | little saved |
| WAL v2 anchors 512 or 1024 (default 2048) | 46632 to 51080 | little saved; more log bytes |
| Release every 25 ms | 44428 to 47936 | no better than 100 ms |

`idxbench` at 100,000 and 1,000,000 rows, medians of alternating rounds, 100 ms against once a second: batch
inserts 0.95 to 0.99x, durable indexed updates 0.93 to 0.97x (level within noise). `strace -c` over a full
`concbench` run: 6,491 `madvise` calls taking 63 ms against 2,035 taking 48 ms.
