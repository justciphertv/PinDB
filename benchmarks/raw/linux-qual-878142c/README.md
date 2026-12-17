# Linux qualification at 878142c

boxd VM `pindb-linux` (Ubuntu 24.04, 4 vCPU, 16 GiB), rustc 1.98.1, source shipped as
`git archive 878142c`.

- fmt, clippy `-D warnings`: clean.
- `cargo test --workspace --all-targets`: 639 passed, 0 failed in default, `--all-features`
  and `--features pincore/windows-direct-journal` (the last is a no-op on Linux). Windows
  runs 642/643/643 because three tests are Windows-only.
- Doctests: 6 passed.
- Stress: constraint, index, and crash-matrix suites repeated (10 and 3 rounds), all passed.
- Fuzz: `sql_exec` 900 s, 226,129,246 executions; all 15 targets 60 s each. 0 panics,
  0 hangs, 0 allocation failures.

VM timings are not comparable to local NVMe or HDD numbers.
