# Linux qualification of 46db18e (Phase 13.6D)

boxd VM `pindb-linux` (Ubuntu 24.04, 4 vCPU, 16 GiB), rustc 1.98.1, source `git archive 46db18e`,
script `run-p136d.sh`. Timings are not comparable to local NVMe or HDD numbers.

| Check | Result |
|---|---|
| fmt, clippy `--all-features -D warnings` | clean |
| Tests, key format 1 (default) | 690 passed, 0 failed |
| Tests, key format 1 with every other feature | 690 passed, 0 failed |
| Tests, key format 2 (`test-key-format-2`) | 690 passed, 0 failed |
| Tests, `--all-features` (key format 2) | 690 passed, 0 failed |
| Doctests | 6 passed |
| B+ tree, write-back, migration, cross-format and crash-matrix tests, 10 rounds per format | all passed |
| pinsql constraints, index_query, index_ddl on key format 2, 3 rounds | all passed |
| Fuzz `sql_exec`, 900 s | 222,324,482 executions, 0 panics, 0 hangs, 0 allocation failures |
| Fuzz `compact_key` (new), 900 s | 415,387,326 executions, 0 panics, 0 hangs, 0 allocation failures |
| Fuzz all targets, 900 s total | 690,202,358 executions, 0 panics, 0 hangs, 0 allocation failures |
| `pinpower kill-cycles`, 20 cycles, 8 writers, 1 MiB checkpoints | PASS: every acknowledged commit and its index entries recovered |

Windows runs four more tests that only compile on Windows. `2beb02e` (allocation fix) and later
commits were qualified on Windows only.
