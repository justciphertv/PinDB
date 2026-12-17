# Linux qualification at e0c2437 (Phase 13.5 Stage 7, 2026-12-17)

boxd VM `pindb-linux`: Ubuntu 24.04.5, kernel 6.18.0, 4 vCPU, 16 GiB, virtual disk; rustc
1.98.1. Source: `git archive e0c2437`. Script: `run-p135.sh`. Raw status: `status.txt`.
Wall time 22:35:48–23:08:26 UTC (33 min, most of it fuzzing; the test builds were warm).

| Check | Result |
|---|---|
| `cargo fmt --check`, `clippy --all-features -D warnings` | clean |
| Tests, default / `--all-features` / `--features pincore/windows-direct-journal` | 643 / 643 / 643 passed, 0 failed |
| Doctests | 6 passed |
| pincore constraint, index and crash-matrix tests, 10 repeats | 10 × 32 passed |
| pinsql constraints, index_query, index_ddl, 3 repeats | 3 × (13 + 6 + 7) passed |
| SQL differential (`sqldiff`, 3,000 statements, seeds 1–5, base and indexed profiles, system SQLite 3.45.1) | 10 of 10 runs: 0 mismatches |
| Fuzz `sql_exec`, 900 s | 207,875,818 executions, 0 panics, 0 hangs, 0 allocation failures |
| Fuzz, all 15 targets × 60 s | 0 panics, 0 hangs, 0 allocation failures (`all-targets-60s.csv`) |

Windows runs 646/647/647 tests at the same revision because three tests compile only on Windows.
Linux has no runtime coverage of the Windows direct-journal mode: the feature is a no-op there.
Native macOS runtime qualification has not been done.
