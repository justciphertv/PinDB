# What a plain-insert commit spends its time on

Base `c8e8fe7`, Linux VM (4 CPUs, ext4 on cloud virtio storage), Rust 1.98.1, key 2, row 3, WAL 2, 20,000 rows, 500 inserts per transaction. No engine code changed as a result of this work.

## Profile

Prepared plain insert: 2.12 µs per row, of which 0.60 is statements and 1.52 is commit (`linux-profile.csv`). Median parts of one 697 µs commit:

| Part | µs |
|---|---:|
| WAL append | 389 (359 of it the flush) |
| Staging | 110 |
| Recovery journal | 84 |
| Page writes | 33 |
| History capture | 12 |

CPU samples understate this: the commit thread sleeps during a flush. A first profile run failed with a page limit error and is not included.

## Flush cost of the file operations alone

`flush.py` repeats one commit's I/O on plain files: a 44,787-byte append, a flush, one 8 KiB journal slot, a flush. 12 rounds of 300 commits, rotated order, medians, µs.

| Variant | WAL | Journal | Mean total | Ratio | Rounds won |
|---|---:|---:|---:|---:|---:|
| Growing WAL, `fsync` (today) | 319 | 81 | 425 | 1.000 | |
| The same again (control) | 318 | 82 | 426 | 0.993 | 6/12 |
| `fdatasync` for the journal only | 317 | 76 | 403 | 0.942 | 11/12 |
| `fdatasync` for both | 321 | 79 | 411 | 1.001 | 6/12 |
| WAL overwrites written space, `fsync` | 95 | 70 | 187 | **0.441** | 12/12 |
| WAL overwrites written space, `fdatasync` | 92 | 70 | 170 | **0.391** | 12/12 |

Most of the WAL flush pays for growing the file, not for the data. Both flushes stay in every variant. This is a file-level probe on one virtual disk, not an engine result. Earlier Windows NVMe tests found [no gain from preallocation](../../../docs/research/DURABLE_COMMIT_ARCHITECTURE.md), so do not assume it carries over.

The follow-up probe and proposed design are in [wal-space-reuse](../wal-space-reuse/README.md). Overwriting would need the log to hold already-written space after its last record. That changes the file's tail and the recovery rules for it, so it needs a specification, crash tests and the owner's approval first.

## `sync_data` in the engine

WAL, journal and page-file flushes switched from `sync_all` to `sync_data` (`fds.sh`, 12 rounds, `linux-sync-data`):

| | Control | `sync_data` |
|---|---:|---:|
| Total per row | 0.989 (7/12) | 0.971 (12/12) |
| Commit per row | 0.998 (6/12) | 0.951 (12/12) |
| Journal | 0.987 (6/12) | 0.891 (12/12) |
| WAL flush | 0.989 (7/12) | 1.007 (4/12) |

A small, consistent gain, all from the journal. Not adopted: it changes a persistence call and needs the owner's decision.

## Rejected: buffering split pages

Splits encode a new page immediately and again at the end of the batch. The prototype (`buffered-split.patch`) staged an empty page and encoded once. Its 175 focused tests passed. Over nine rounds (`linux-buffered-split`), plain inserts took 1.018 of the base time (4/9) against 0.955 (7/9) for the identical control; indexed inserts took 0.973 (5/9) against 0.986 (5/9). No gain is distinguishable from noise, so it was removed.
