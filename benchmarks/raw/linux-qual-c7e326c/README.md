# Linux qualification of `c7e326c` (WAL v2), boxd `pindb-linux`

Ubuntu 24.04, 4 vCPU, 16 GiB, rustc 1.98.1. Source: `git archive c7e326c`. Script:
`run-p136c.sh`. VM timings are not comparable with local NVMe or HDD numbers.

| Check | Result |
|---|---|
| fmt, Clippy `-D warnings` | clean |
| Tests default / all-features / direct journal | 678 / 678 / 678 passed, 0 failed |
| Doctests | 6 passed |
| Checkpoint, crash-matrix, WAL v2 and disk-full tests, 20 rounds | 55 passed each round, 0 failed |
| pinsql constraints / index tests, 3 rounds | clean |
| Historical v1 fixtures, 3 rounds | 2 passed each |
| `sql_exec` fuzz, 900 s | 202.1M executions, 0 panics, 0 hangs, 0 allocation failures |
| All 17 targets, 900 s total | 0 panics, 0 hangs, 0 allocation failures (`wal_v2` 16.8M) |
| `wal_v2` fuzz, 300 s | 83.9M executions, 0 panics, 0 hangs |
| `pinpower kill-cycles --wal v2`, 40 cycles, 8 writers, checkpoint every 1 MiB | PASS; 121,949 acknowledged commits, all present; index entries equal rows after every recovery |

Windows runs three more tests than Linux (Windows-only file-handle tests). Windows gate logs for
`c7e326c` and `2561ece` (681 / 682 / 682, 0 failed, 6 doctests) are included.
