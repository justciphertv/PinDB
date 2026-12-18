# Qualification of 7e19fba (Phase 13.6A checkpoint lifecycle)

Windows gate (clean worktree, DIRTY=0 at start and end): fmt and clippy `-D warnings` clean;
tests 653 default, 654 all-features, 654 direct-journal, 0 failed; 6 doctests.

Linux, boxd VM `pindb-linux` (Ubuntu 24.04, 4 vCPU, 16 GiB, rustc 1.98.1), `run-p136.sh`:

| Check | Result |
|---|---|
| fmt, clippy `-D warnings` | clean |
| Tests: default / all-features / direct-journal | 650 / 650 / 650 passed, 0 failed |
| Doctests | 6 passed |
| Checkpoint and crash-matrix tests, 20 rounds | 20 × 35 passed |
| Constraint, index DDL and index query tests, 3 rounds | all passed |
| `sql_exec` fuzz, 900 s | 219,375,495 executions, 0 panics, 0 hangs, 0 allocation failures |
| All 15 targets, 60 s each | 0 panics, 0 hangs, 0 allocation failures |

Windows runs three more tests because they compile only on Windows.

The previous push, 6d7762e, failed two of its new tests on Linux (`failures-at-6d7762e.txt`):
the tests read `stats()` before the worker had updated its checkpoint counters, which it does
after replying to the commit. 7e19fba makes the tests wait for the counters; the engine is
unchanged. The VM was stopped after the run. Timings here are not comparable with local
NVMe or HDD numbers.
