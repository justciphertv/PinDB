# Codex engine evidence: `39d9b59`

Production source: `39d9b59e447488be8a33ae32f2c92f34afd14cbe`. No source candidate was kept. These are baseline and experiment logs, not a release qualification.

| Files | Purpose |
|---|---|
| `windows-environment.txt`, `baseline-order.log`, root `r1-pindb.*` | Rejected D: USB setup attempt; no timing rows accepted. The process wrapper was stopped; the orphan runner was identified by executable path and stopped before the NVMe pairs began. |
| `nvme/` | Two opposite-order 1M SQL comparisons, three trials/process, raw stdout/stderr, start/finish records and checked summaries. All storage-sensitive C: timing is provisional. |
| `sqlite-source.txt` and `build-*.log` | SQLite 3.55.0 archive SHA3-256 and byte equality of the extracted C/header verified before build. The first build omitted the amalgamation define and failed; `build-sqlite-amalgamation.log` is the corrected build. Runtime SQLite version is in each output. |
| `miss-cost.*`, `lookup-1m.*`, `pool-w*` | Page/decoder microbenchmark, 1M SQL stage profile, and alternating-order 1/4/16/64-worker direct vs four-way policy diagnostics. `profile-order.log` preserves commands, times and exits. |
| `positioned-*.rs`, `positioned-windows.*`, `positioned-lock-windows.log`, `linux/positioned-*` | Reproducible platform comparison and exclusive-lock regression. Standalone synthetic filesystem diagnostics, not an engine read implementation. |
| `startup.*` | Three clean and dirty runs each at 10k and 1M, plus 30 open/close cycles at 1M. |
| `qualification/`, `linux/results/`, `prior-gates/` | New baseline qualification, exact-archive Linux qualification, and the older Windows launch failure plus separate historical rerun without a SHA stamp. Keep all results; do not conflate those runs. |

Build on D: in the isolated tree with `CARGO_TARGET_DIR=D:/pindb-build/codex-engine/target` and `TMP`/`TEMP` set to a dedicated directory. Run `cargo build --locked --release -p pinsql --example idxbench` and `cargo build --locked --release -p pinprofile --bin pinprofile`. Build SQLite with `gcc -O3 -DPINBENCH_SQLITE_AMALGAMATION -I<amalgamation-dir> benchmarks/sqlite-idxbench.c <amalgamation-dir>/sqlite3.c -o D:/pindb-build/codex-engine/sqlite-idxbench.exe`. The [official SQLite download page](https://www.sqlite.org/download.html) supplies the reference digest for `sqlite-amalgamation-3550000.zip`; the verified local SHA3-256 is in `sqlite-source.txt` and the extracted `.c`/`.h` were compared byte-for-byte to their zip members.

Use `baseline.sh` from the worktree root. For the NVMe configuration set `CODEX_VOLUME=/c`, `CODEX_DB_DIR` to a new writable directory on the NVMe, and `CODEX_RAW_DIR` to a new results directory. Reproduce policy and startup runs with `profile.sh`, one phase at a time. Its `CODEX_WORKERS` is a space-separated string. The standalone probes were built with `rustc --edition=2024 -O`; each takes a nonexistent scratch path on the device under test. The tools create and remove only their own files. Use a fresh evidence destination on reruns rather than overwriting prior failures.

`verify-gates.py` counts actual Rust test launch lines and result summaries and checks exit codes. It is revision-specific; it expects 21 test executables per workspace matrix row and three doctest summaries. An older unrelated revision's successful run or a cargo return code with missing binaries does not pass. Do not infer physical power-loss coverage from recovery unit tests or process-kill exercises.
