# Developer preview readiness checklist

Status as of 2026-12-17 (repository `main` after Phase 13.5). **No release has been published,
and none is approved by this document.** PinDB is not production-ready: physical power-loss
qualification has not been run, the public API is not stable, and the SQL subset is small.

Legend: **Done** exists and is current · **Partial** exists but needs work · **Missing** not
started.

| Item | Status | What exists | What a preview still needs |
|---|---|---|---|
| Installation | Partial | Workspace builds with the pinned toolchain (`rust-toolchain.toml`, Rust 1.101.0); all crates are `publish = false` | Decide the published crate set and names (`pincore`, `pinsql`, `pindb-types`); a facade crate; a minimum supported Rust version; `cargo add` instructions |
| Quickstart | Partial | `docs/README.md` "Getting started" has storage, table and PinSQL snippets | A runnable `examples/quickstart.rs` checked by CI; open → create table → insert → query → checkpoint → shutdown, including error handling |
| Working SQL examples | Partial | `SQL_DIALECT.md` lists statements; tests contain many | A short cookbook: DDL with constraints, indexes, prepared statements, transactions, streaming visits, `EXPLAIN` |
| SQL compatibility matrix | Done | `SQL_DIALECT.md` support table and intentional differences from SQLite | Keep current as Phase 14 adds operators |
| Architecture overview | Done | `docs/README.md` Architecture, `pindb.md`, per-subsystem docs and ADRs | A one-page diagram for new readers |
| Reproducible benchmark instructions | Done | `benchmarking.md`, raw evidence under `benchmarks/raw/` with scripts, matched SQLite harnesses | A single scripted "reproduce the headline table" entry point |
| Known limitations | Partial | Phase reports and `PHASE13_5_REPORT.md` section 7 | One user-facing `LIMITATIONS.md`: SQL subset, transaction size limits, no automatic checkpoint, startup linear in file size, write gap versus SQLite |
| Durability guarantees | Partial | `PHYSICAL_DURABILITY_TESTING.md`, `WAL_ARCHITECTURE.md`, `WAL_V2.md` (recovery failure matrix), crash-matrix and process-kill qualification for WAL v1 and v2 | Physical power-loss qualification on target hardware (v1 and v2); a plain statement of what an acknowledged commit guarantees and on which platforms; direct journal and WAL v2 clearly labelled opt-in |
| Public API stability expectations | Missing | APIs changed between phases (for example `QueryResult::Select.columns` became `Arc<[ResultColumn]>`; Phase 13.6C added the public field `TransactionConfig::wal_format`) | A stability policy: 0.x semver, what may change, deprecation practice, on-disk format compatibility promise (now three WAL record kinds; a pending key-format proposal) |
| MPL-2.0 licensing | Partial | `LICENSE`, workspace `license = "MPL-2.0"`, SPDX headers in sources | Include the notices of the linked dependencies (`getrandom`, `cfg-if`, `libc`, all MIT or Apache-2.0) in release packages; add license and advisory checks to CI |
| Contribution guidelines | Partial | `pindb.md` §23 contributor rules | `CONTRIBUTING.md` at the root: build, test gate, benchmark rules, commit style, DCO/CLA decision |
| Release notes | Missing | Phase reports and `OPTIMIZATION_LOG.md` | `CHANGELOG.md` with a first preview entry |
| Security policy | Partial | README "Security" section | `SECURITY.md` with supported versions and a contact |
| CI | Partial | `.github/workflows/ci.yml` for Linux, macOS, Windows | Confirm the macOS runtime job runs (native macOS runtime qualification has not been done); add the SQLite differential and a short fuzz smoke |
| Repository instructions | Done | `AGENTS.md` (Phase 13.6) | Keep current |

## Preview gate

A developer preview should not be tagged until at least: the quickstart example runs in CI on
all three platforms, `LIMITATIONS.md`, `CHANGELOG.md`, `CONTRIBUTING.md` and the API stability
policy exist, and the durability statement says plainly that physical power-loss qualification
is outstanding (or reports its result).

**Open correctness blocker (2026-12-22):** one bulk load on the Windows machine failed with `page checksum mismatch`
and has not been reproduced or explained. That machine has a history of memory faults, which may or may not be the
cause. Evidence: [page-decode](../benchmarks/raw/page-decode/README.md#unexplained-checksum-failure).

## Phase 13.6C–D update (2026-12-18)

- WAL v2 is opt-in and documented with a compatibility and migration guide (`WAL_V2.md`).
  Historical v1 fixtures written by the pre-v2 build are checked by `wal_v1_fixtures.rs`.
- A preview release is still blocked by the competitive gate: 8 of 15 requirements are behind
  SQLite, including footprint (about 3× larger) and both insert workloads.
