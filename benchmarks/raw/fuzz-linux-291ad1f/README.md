# Linux fuzz campaign at 291ad1f (2026-12-15)

boxd machine `pindb-linux`: Ubuntu 24.04.5, 4 vCPU, 16 GiB, rustc 1.100.1, release build of
`pinfuzz` from `git archive 291ad1f`.

```sh
pinfuzz --target sql_exec --seconds 900 --seed 20261215 --out ~/fuzz-out/sql
pinfuzz --target all --seconds 900 --seed 20261216 --out ~/fuzz-out/all   # 60 s per target
```

- `sql_exec-900s.csv`: 168,720,198 executions, 0 panics, 0 hangs, 0 allocation failures.
- `all-targets-60s.csv`: 15 targets, 0 panics, 0 hangs, 0 allocation failures on every target.

The same tree passed `cargo test --workspace --all-targets` on this machine in the default,
`--all-features` and `--features pincore/windows-direct-journal` configurations (547 passed, 0
failed each), doctests (6), `cargo fmt --check` and clippy with `-D warnings`.

Throughput is a cloud VM figure; do not compare it with local Windows campaigns.
