# Codex engine review

Source baseline: `39d9b59e447488be8a33ae32f2c92f34afd14cbe` (local `main`, tracking ref and live remote `main` agreed). Existing worktrees are reserved. This review does not change persistent formats, durability, or competitive requirements.

| Priority | Finding | Classification and disposition |
|---|---|---|
| P1 | 1M-row / 16 MiB prepared read gap | Reproduced in the staged SQL benchmark; see [read performance](LARGE_DATABASE_READ_PERFORMANCE.md). Keep release gate open. |
| P1 | Windows miss scaling | Historical measured bottleneck; the POSIX/Windows code and possible causes are in [buffer pool](BUFFER_POOL_OPTIMIZATION.md). Separate system-call throughput from actual device I/O, decoder work and loader-gate contention. |
| P1 | Startup full slot scan plus tree traversal | See [startup investigation](STARTUP_OPTIMIZATION.md). Preserve all current checks. |
| P1 | Persistence failure matrix and physical qualification incomplete | Independent source audit and proposed tests in [durability review](DURABILITY_INDEPENDENT_REVIEW.md). No production durability change. |
| P2 | Owned SQL point read ignores result budget | Source-confirmed; reproducer below is unexecuted. Fix separately and measure hot-path overhead. |
| P2 | Automatic maintenance can overtake a queued write | Source-confirmed scheduling mismatch; effect on latency unmeasured. Leave coordinator to the appropriate workstream. |

## Source-confirmed findings, not yet runtime-qualified

- Owned result budget: `crates/pinsql/src/exec.rs:105–121,164–177` returns from `point::select` before the generic charged executor. `crates/pinsql/src/exec/point.rs:68–88` clones projected values and builds `Rows` without the budget used by `crates/pinsql/src/exec/run.rs:28–73`. This bypasses a configured limit for one row, not an unbounded multi-row allocation. Reproducer: create `t(id BIGINT PRIMARY KEY, name TEXT)`, insert `(1,'abcd')`, use `Session::with_limits` with `max_result_bytes: 1`, and require `LimitExceeded` for both `execute` and warmed `execute_prepared` on `SELECT name FROM t WHERE id = 1`. A missing key must still return an empty result. Exercise exact-fit and over-budget TEXT/BLOB payloads, repeated columns, and explicit transaction/`LIMIT 1` parity. Charge borrowed data before cloning, without a new per-hit heap allocation. No measured performance impact yet.
- Maintenance scheduling: `crates/pincore/src/database.rs:1705–1711` only sees a maintenance barrier captured by the current drain. A new write arriving while the current group persists can wait behind automatic checkpointing. Test by pausing A at the existing pre-publication hook (`2096–2104`), enqueueing B with a threshold of one commit, then releasing A and recording the order. Define starvation and priority behavior before changing it. No evidence of lost commits.

## Separation of work

`wt-hist` has uncommitted snapshot/pager changes; `wt-page2` has uncommitted tree, page-format, file-store and allocator changes. A no-copy `SnapshotFile` reader and a format-dependent startup rewrite were not taken on here. No findings are a substitute for crash, reuse, generation, concurrent checkpoint and shutdown regression coverage.
