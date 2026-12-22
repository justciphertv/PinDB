# Decoding replaced pages on first historical read

Before a commit overwrites a page, it saves the old version for snapshots. Base (`h0`, `6ce983d`) read each old image, verified its checksum and header, then decoded and validated every record before the WAL append. Usually no snapshot needs the version and it is discarded at publication. The change (`lazy`) keeps the verified payload and decodes it when a snapshot first resolves it. The decoded node then replaces the payload, so a version holds one form at a time and its history charge is unchanged. Retention rules, reservations, both flushes and the file formats are unchanged.

This differs from the rejected [committed node reuse](../linux-reuse/README.md), which shared nodes with the writer's staging cache.

Release builds, Rust 1.98.1, key 2, row 3, WAL 2. Windows 11 (`x86_64-pc-windows-gnu`, NVMe with 2% free, so durable timings are **provisional**) and the Linux VM (4 CPUs, cloud overlay storage). Order alternated by round. SQLite was not rerun. Ratios are medians of paired per-round ratios.

## Write profiler

`pinprofile writepath` with `pincore/staging-profile`, 20,000 rows, 300 updates, 40 commits, six rounds. Medians, and rounds won.

| Workload | Windows capture µs/row | Windows wall µs/row | Linux capture µs/row | Linux wall µs/row |
|---|---:|---:|---:|---:|
| Prepared indexed insert | 3.01 → 1.62 (6) | 17.82 → 16.59 (6) | 2.70 → 1.54 (6) | 12.41 → 11.21 (5) |
| Native indexed insert | 1.50 → 0.84 (6) | 12.89 → 12.13 (6) | 1.33 → 0.67 (6) | 9.21 → 7.42 (5) |
| Prepared plain insert | 0.06 → 0.05 (6) | 7.74 → 7.67 (4) | 0.06 → 0.05 (6) | 4.28 → 4.09 (5) |
| Indexed update | 81.6 → 42.7 (6) | 1,824 → 1,752 (4) | 62.9 → 31.9 (6) | 700 → 624 (6) |

## End to end

`idxbench`, 100,000 rows, 16 MiB cache, three trials of 20 batches of 500 inserts. Updates per trial: 400 on Windows, 1,000 on Linux. Prepared path, paired ratio and rounds won.

| Workload | Windows, six rounds | Linux, eight rounds |
|---|---:|---:|
| insert_indexed mean | 0.931 (6) | 0.931 (6) |
| insert_indexed p99 | 0.906 (4) | 0.912 (5) |
| update_indexed mean | 0.981 (5) | 0.911 (6) |
| update_indexed p99 | 0.902 (3) | 0.957 (6) |
| insert_plain mean | 1.002 (3) | 0.989 (5) |
| insert_plain p99 | 0.986 (3) | 1.018 (4) |

Plain inserts replace few pages and did not change. Update gains are mostly flush time, which varies more than the capture saving.

## Concurrent snapshots

`pinprofile snapio` on Windows, 100,000 keys, 4 and 16 workers, 2 s per cell, four rounds (`snap-*`). Read throughput moved by +0.4% to +1.6% and read p99 by −0.9% to −3.7%. Commit p99 with four workers in the read mix rose 23%, losing three of four rounds. Six rounds of 6 s (`snaplong-*`) gave 0.999 with three wins, so that rise did not reproduce. Reads there were 0.6% lower, with two wins of six. This mix opens short snapshots. Long scans of old versions were not timed: the first reader of each version now pays the decode that every commit paid before, while holding the shared history lock.

## Behavior change

A replaced page with a valid checksum but malformed records used to fail the commit before the WAL append. It now fails the snapshot that reads that version. Staging still validates each page it decodes, and checksum or header damage still stops the commit.
