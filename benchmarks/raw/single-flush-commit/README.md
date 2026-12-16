# Phase 12H: single-flush commit qualification (2026-12-15)

Host: Windows 11 (10.0.26200), i9-9900K. NVMe = internal Intel SSDPEKNW010T8 (C:). USB HDD =
Seagate ST12000DM0007 over USB (D:). Engine revision: Phase 12G working tree on top of 1977d6c;
the commit path is unchanged from 1977d6c. Durable timings are only comparable within a device.

Binaries: `pinprofile` and `sqlbench` built twice from the same tree, once by default (buffered
journal flush) and once with `--features pincore/windows-direct-journal` (write-through journal
slot).

| File | Content |
|---|---|
| `nvme-barrier-{8192,16384,65536}.csv`, `hdd-barrier-16384.csv` | `pinprofile barrier`: plain-file persistence sequences, 2,000 ops (NVMe) / 150 ops (HDD) |
| `nvme{1,2,3}-commit-{default,direct}.csv` | `pinprofile commit`, writers 1–32, 4,000 commits per writer count, alternating rounds |
| `nvme{1,2,3}-coalesce80-{default,direct}.csv` | same, 8 writers, `PINPROFILE_COALESCE_US=80` |
| `nvme{1,2,3}-sql-{default,direct}.csv` | `sqlbench --update-ops 300 --trials 3` |
| `hdd{1,2}-commit-{default,direct}.csv` | `pinprofile commit`, writers 1,2,8,32, 300 commits |
| `hdd1-sql-{default,direct}.csv` | `sqlbench --rows 20000 --update-ops 100 --trials 1` |
| `qual-summary.txt` | medians across rounds per mode and writer count |
| `barrier-linux.csv`, `commit-linux.csv` | Linux boxd VM (Ubuntu 24.04.5, ext4 on a virtual disk), default build, one round; reference only |

Reproduce (Git Bash):

```
PINBENCH_WORK_DIR=<dir on the device> pinprofile barrier
PINPROFILE_OPS=4000 PINBENCH_WORK_DIR=<dir> pinprofile commit
PINPROFILE_OPS=4000 PINPROFILE_WRITERS=8 PINPROFILE_COALESCE_US=80 PINBENCH_WORK_DIR=<dir> pinprofile commit
```

Noise: the NVMe host showed occasional 17–60 ms stalls in both modes (see `max_us`); one
direct single-writer round measured 172 tx/s because of them. Report medians, not single runs.
Analysis: [Unified commit WAL, Phase 12H](../../../docs/research/UNIFIED_COMMIT_WAL.md#phase-12h-single-flush-qualification-2026-12-15).
