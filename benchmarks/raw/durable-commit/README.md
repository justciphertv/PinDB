# Durable commit architecture prototype (Phase 13.6D research)

**Experimental.** Raw output of `pinprofile commitproto` (`crates/pinprofile/src/commitproto/`), an isolated
prototype on plain files; the engine never calls it. Analysis:
[DURABLE_COMMIT_ARCHITECTURE.md](../../../docs/research/DURABLE_COMMIT_ARCHITECTURE.md),
[SINGLE_FLUSH_COMMIT.md](../../../docs/research/SINGLE_FLUSH_COMMIT.md),
[ADR 0017](../../../docs/adr/0017-durable-commit-architecture.md) (Proposed).

Host: Windows 11 (10.0.26200), i9-9900K, NTFS, release build of the worktree at 39d9b59 plus the prototype.
NVMe = Intel SSDPEKNW010T8 on `C:`, **97% full: every NVMe number is provisional**. USB HDD = Seagate
ST12000DM0007 on `D:`. Durable timings are never compared across drives. Scratch on `C:` stayed under 100 MB
(deleted per cell, checked against free space before each run: 33 GB free). No Linux and no physical
power-loss measurement. Physical power-loss testing is **not done**.

| File | Content |
|---|---|
| `nvme-16k-run1.csv`, `nvme-16k-run2.csv` | `commitproto bench`, 16 KiB payload, 2,000 commits per single-writer cell, 2,048 per group cell, writers 1/4/16/64, 3 rounds (rows `1`,`2`,`3`) with whole-cell order reversed in even rounds, then `median` rows across rounds |
| `nvme-4k-single.csv`, `nvme-42k-single.csv` | single-writer payload sensitivity (4,096 and 43,008 bytes) |
| `hdd-16k.csv` | USB HDD, 16 KiB payload, 100 commits per single-writer cell, 256 per group cell, 3 rounds |
| `sim-results.csv` | `commitproto sim`: fault-injection suites for the single-flush format (cases, accepted exactly, rejected incomplete, detected errors, silent losses, maximum silent window) |
| `*.err` | stderr of each run (empty = no error) |

CSV columns: `round,device,mode,writers,payload,commits,flushes_per_commit,writes_per_commit,bytes_per_commit,p50_us,p99_us,p999_us,max_us,mean_us,commits_per_s`.
Flush counts include every flush by every thread (including the background anchor thread); bytes are bytes
passed to `write` including alignment padding. Warm-up commits (20) are excluded from latency. Group runs use
an immediate-drain committer (no coalescing window); latency is submit-to-acknowledge and includes queueing.
p99.9 of 100 HDD samples is the maximum; read it as such.

Modes: `cur_two_flush` (today's sequence: growing append + `sync_all`, 8 KiB slot + `sync_all`),
`cur_two_flush_data` (`sync_data`), `tuned_two_flush` (preallocated, 4 KiB aligned, `sync_data` x2),
`tuned_direct_journal` (WAL flush then a write-through slot), `single_flush`, `single_write_through`,
`single_anchor_lag16`, `single_anchor_pipelined`. Descriptions in `commitproto/bench.rs`.

Reproduce (Git Bash; `PINBENCH_WORK_DIR` must be a directory on the device under test):

```
PINBENCH_WORK_DIR=<dir> PINPROFILE_DEVICE=<label> pinprofile commitproto bench
PINBENCH_WORK_DIR=<dir> pinprofile commitproto sim
PINPROFILE_OPS=100 PINPROFILE_GROUP_OPS=256 PINBENCH_WORK_DIR=<hdd dir> pinprofile commitproto bench
PINPROFILE_WRITERS=1 PINPROFILE_PAYLOAD=4096 PINBENCH_WORK_DIR=<dir> pinprofile commitproto bench
```

Caveats: the prototype measures a log on a plain file, not the engine (no staging, history, publication);
CPU time is not separated from wall time; single host; noise: occasional 15-40 ms stalls (see `max_us`), which
is why medians of three rounds and two runs are shown.

HDD note: the two-flush p50 in `hdd-16k.csv` is about 320 ms against 66.7 ms recorded in Phase 12H on the same drive, so the drive or host was in a degraded state during this run (cause not investigated). Use ratios within the run only; repeat on a quiet drive before citing. The run had to be resumed after a session interruption; it completed (105 lines, 3 rounds).
