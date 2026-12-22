# Having WAL space ready before a commit needs it

File-level probe, not an engine result. One commit is a 44,787-byte WAL append and flush, then an 8 KiB
journal slot and flush. Both flushes stay in every variant. 12 rounds of 300 commits, rotated order
(`reuse.py`). Medians in µs; the ratio is the paired mean per commit against `grow`.

Linux: VM, 4 CPUs, ext4 on virtio, 48% full.

| Variant | WAL p50 | Commit p50 | Mean | p99 | Ratio | Rounds won |
|---|---:|---:|---:|---:|---:|---:|
| `grow` (today) | 322 | 409 | 438 | 762 | 1.000 | |
| `grow_again` (control) | 336 | 426 | 463 | 822 | 1.051 | 3/12 |
| `recycled`: overwrite old log bytes | 92 | 164 | 188 | 580 | **0.454** | 12/12 |
| `zeroed`: overwrite zeros written earlier | 88 | 157 | 179 | 586 | **0.422** | 12/12 |
| `chunk1`: zero 1 MiB ahead when needed | 89 | 159 | 222 | 1,273 | 0.509 | 12/12 |
| `chunk4`: zero 4 MiB ahead when needed | 87 | 156 | 215 | 2,670 | 0.494 | 12/12 |
| `setlen`: extend without writing | 322 | 408 | 436 | 850 | 1.006 | 6/12 |
| `fallocate` | 308 | 391 | 411 | 799 | 0.955 | 8/12 |

Windows: NVMe, NTFS, **provisional** (drive 99% full).

| Variant | WAL p50 | Commit p50 | Mean | p99 | Ratio | Rounds won |
|---|---:|---:|---:|---:|---:|---:|
| `grow` (today) | 694 | 1,360 | 1,497 | 3,174 | 1.000 | |
| `grow_again` (control) | 726 | 1,421 | 1,575 | 3,339 | 1.033 | 4/12 |
| `recycled` | 669 | 1,280 | 1,374 | 2,167 | 0.919 | 10/12 |
| `zeroed` | 671 | 1,284 | 1,400 | 2,241 | 0.934 | 10/12 |
| `chunk1` | 687 | 1,329 | 1,470 | 3,771 | 0.997 | 7/12 |
| `chunk4` | 677 | 1,303 | 1,495 | 7,797 | 1.051 | 5/12 |
| `setlen` | 747 | 1,439 | 1,589 | 3,157 | 1.102 | 4/12 |

- Linux: space must have been **written** before. Reserving it (`setlen`, `fallocate`) gains little or nothing.
- Windows: a small gain at best, not far outside the control's own spread.
- Zeroing ahead inside commits writes every log byte twice and raises p99 on both systems.
- `recycled` and `zeroed` exclude the cost of the first write of that space.

Design: [WAL_SPACE_REUSE.md](../../../docs/research/WAL_SPACE_REUSE.md).
