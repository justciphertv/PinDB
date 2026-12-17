# Developer preview readiness checklist

Status as of 2026-12-17 (repository `main` after Phase 13.5). **No release has been published,
and none is approved by this document.** PinDB is not production-ready: physical power-loss
qualification has not been run, the public API is not stable, and the SQL subset is small.

Legend: **Done** exists and is current · **Partial** exists but needs work · **Missing** not
started.

| Item | Status | What exists | What a preview still needs |
|---|---|---|---|
| Installation | Partial | Workspace builds with the pinned toolchain (`rust-toolchain.toml`, Rust 1.98.1); all crates are `publish = false` | Decide the published crate set and names (`pincore`, `pinsql`, `pindb-types`); a facade crate; a minimum supported Rust version; `cargo add` instructions |
| Quickstart | Partial | `docs/README.md` "Getting started" has storage, table and PinSQL snippets | A runnable `examples/quickstart.rs` checked by CI; open → create table → insert → query → checkpoint → shutdown, including error handling |
| Working SQL examples | Partial | `SQL_DIALECT.md` lists statements; tests contain many | A short cookbook: DDL with constraints, indexes, prepared statements, transactions, streaming visits, `EXPLAIN` |
| SQL compatibility matrix | Done | `SQL_DIALECT.md` support table and intentional differences from SQLite | Keep current as Phase 14 adds operators |
| Architecture overview | Done | `docs/README.md` Architecture, `pindb.md`, per-subsystem docs and ADRs | A one-page diagram for new readers |
| Reproducible benchmark instructions | Done | `benchmarking.md`, raw evidence under `benchmarks/raw/` with scripts, matched SQLite harnesses | A single scripted "reproduce the headline table" entry point |
| Known limitations | Partial | Phase reports and `PHASE13_5_REPORT.md` section 7 | One user-facing `LIMITATIONS.md`: SQL subset, transaction size limits, no automatic checkpoint, startup linear in file size, write gap versus SQLite |
| Durability guarantees | Partial | `PHYSICAL_DURABILITY_TESTING.md`, `WAL_ARCHITECTURE.md`, crash-matrix and process-kill qualification | Physical power-loss qualification on target hardware; a plain statement of what an acknowledged commit guarantees and on which platforms; direct journal clearly labelled experimental |
| Public API stability expectations | Missing | APIs changed between phases (for example `QueryResult::Select.columns` became `Arc<[ResultColumn]>`) | A stability policy: 0.x semver, what may change, deprecation practice, on-disk format compatibility promise |
| MPL-2.0 licensing | Done | `LICENSE`, workspace `license = "MPL-2.0"`, SPDX headers in sources | Check third-party notices if any dependency is added |
| Contribution guidelines | Partial | `pindb.md` §23 contributor rules | `CONTRIBUTING.md` at the root: build, test gate, benchmark rules, commit style, DCO/CLA decision |
| Release notes | Missing | Phase reports and `OPTIMIZATION_LOG.md` | `CHANGELOG.md` with a first preview entry |
| Security policy | Partial | README "Security" section | `SECURITY.md` with supported versions and a contact |
| CI | Partial | `.github/workflows/ci.yml` for Linux, macOS, Windows | Confirm the macOS runtime job runs (native macOS runtime qualification has not been done); add the SQLite differential and a short fuzz smoke |
| Repository instructions | Missing | — | `AGENTS.md` was referenced by the Phase 13.5 directive but does not exist in the repository |

## Preview gate

A developer preview should not be tagged until at least: the quickstart example runs in CI on
all three platforms, `LIMITATIONS.md`, `CHANGELOG.md`, `CONTRIBUTING.md` and the API stability
policy exist, and the durability statement says plainly that physical power-loss qualification
is outstanding (or reports its result).
