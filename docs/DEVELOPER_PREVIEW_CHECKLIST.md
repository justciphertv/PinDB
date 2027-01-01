# Developer preview readiness checklist

Status as of 2026-12-31 (repository `main` at `982f28b`, after Phase 14 and the Dec 26-31 speed work).
**No release has been published, and none is approved by this document.** PinDB is not production-ready:
physical power-loss qualification has not been run, the public API is not stable, and every performance
number is from a cloud VM and provisional.

Legend: **Done** exists and is current · **Partial** exists but needs work · **Missing** not
started · **Decision** waits on the owner.

| Item | Status | What exists | What a preview still needs |
|---|---|---|---|
| Default formats for new databases | Done | Since ADR 0034 (Dec 31) `RelationalDatabase::create` records key format 2, row format 3 and compact leaves, and `TransactionConfig::default()` writes WAL v2: the formats every gate and scoreboard run uses | A compatibility line per format in the release notes |
| Installation | Partial | Workspace builds with the pinned toolchain (`rust-toolchain.toml`, Rust 1.101.0; `rust-version = "1.101"`); all crates are `publish = false`. External dependencies: `getrandom` (with `cfg-if`, and `r-efi` on UEFI targets) and, on Linux with glibc, `libc` (ADR 0031) | Decide the published crate set and names (`pincore`, `pinsql`, `pindb-types`); a facade crate; `cargo add` instructions |
| Quickstart | Done | `crates/pindb/examples/quickstart.rs` (Jan 1, 2027, through the `pindb` API): open from one path, create a table and index, insert in one transaction, prepared query, a refused duplicate, close, reopen; CI runs it on all three platforms. The README's `pindb` snippet matches the crate's compiled doc example; the other snippets are not compiled | Keep it current |
| Public API | Done for pre-alpha | `pindb` crate (Jan 1, 2027): `Database`, `OpenOptions`, `Connection`, `Transaction`, `Statement`, `Rows` and one `Error` with `ErrorKind`, built from the reviewed design; API, process-kill and doc tests. Engine crates stay public and internal (`STABILITY.md`) | A C API and other languages later |
| Working SQL examples | Partial | `SQL_DIALECT.md` lists statements (current at `6de63ca`, including Phase 14 joins, grouping, statistics, `EXPLAIN COSTS`, `EXPLAIN ANALYZE`, spilling sorts and hash joins); tests contain many | A short cookbook: DDL with constraints, indexes, prepared statements, transactions, streaming visits, `EXPLAIN` |
| SQL compatibility matrix | Done | `SQL_DIALECT.md` support table and intentional differences from SQLite | Keep current |
| Architecture overview | Done | `docs/README.md` Architecture, `pindb.md`, per-subsystem docs and ADRs 0001-0033 | A one-page diagram for new readers |
| Reproducible benchmark instructions | Done | `benchmarks/gate/run.sh` (Linux) and `run.ps1` (Windows) run every matched pair and write one scoreboard; latest raw evidence `benchmarks/raw/gate-cloud-0610f96` | Refresh the remaining stale summaries: `BENCHMARK_RESULTS.md` (Dec 16) and the status table in `COMPETITIVE_PERFORMANCE_REQUIREMENTS.md` (Dec 19); the README summary was refreshed on Dec 31 |
| Known limitations | Done | `docs/LIMITATIONS.md` (Dec 31), drawn from the phase reports and `PHASE13_5_REPORT.md` section 7. Since then automatic checkpoint and rotation thresholds exist, and a clean close makes the next open fast (clean-close record, `937e1bf`), so those two Phase 13.5 limits no longer hold | Keep it current |
| Durability guarantees | Partial | `LIMITATIONS.md` states what an acknowledged commit survives and that no power-loss test has been run. Also `PHYSICAL_DURABILITY_TESTING.md`, `WAL_ARCHITECTURE.md`, `WAL_V2.md` (recovery failure matrix), crash matrix and process-kill qualification for WAL v1 and v2, the opt-in one-flush commit (ADR 0028), the zero-filled WAL ahead of the log (ADR 0032) and compact leaves (ADR 0033, 160 kill cycles) | Physical power-loss qualification on target hardware; a plain statement of what an acknowledged commit guarantees and on which platforms; opt-in modes (direct journal, one flush per commit) clearly labelled |
| Public API stability expectations | Done for pre-alpha | `docs/STABILITY.md` (Dec 31): no API promise before releases, 0.x semver after, every written format stays readable, formats never change in place | A deprecation practice before a stable release |
| MPL-2.0 licensing | Partial | `LICENSE`, workspace `license = "MPL-2.0"`, SPDX headers in sources | Include the notices of the linked dependencies (`getrandom`, `cfg-if`, `libc`, `r-efi`) in release packages; add license and advisory checks to CI |
| Unsafe code | Partial | `pincore` denies unsafe code except two narrow allowances: the `malloc_trim` call on Linux glibc (ADR 0031) and the hardware CRC32C rounds (`format/accelerated.rs`). The `pinfuzz` and `pinprofile` tools have counting allocators | The `malloc_trim` call was reviewed on Dec 31 by the assistant that wrote it (ADR 0031): the owner decides whether that counts as independent. The CRC32C module was reviewed on Dec 31 too (`HARDWARE_ACCELERATION.md`), also by Claude, which wrote it. 32-bit x86 is not tested anywhere |
| Contribution guidelines | Done for pre-alpha | `CONTRIBUTING.md` (Dec 31): build and test commands, what a change needs, commit style; `pindb.md` §23; `AGENTS.md` | The DCO or contributor agreement decision |
| Release notes | Done | `CHANGELOG.md` with a first pre-alpha entry (Dec 31), plus phase reports, ADRs and `OPTIMIZATION_LOG.md` | Version `0.1.0-pre-alpha.1`, dated Jan 1, 2027, set in the workspace and the changelog; the tag is the owner's |
| Security policy | Done for pre-alpha | `SECURITY.md` (Dec 31): supported versions, private reporting through the Security tab, scope | Private vulnerability reporting has to be turned on in the repository's settings for the Security tab to offer it |
| CI | Partial | `.github/workflows/ci.yml` on Linux, macOS and Windows: fmt, Clippy, tests with default and all features (all features include the compact-leaf, key-2 and row-3 test defaults), doc tests, the Windows direct journal, PinBench smoke tests | macOS jobs were cancelled twice waiting for a runner (Dec 27), so confirm macOS runs; add the SQLite differential (`benchmarks/sqldiff.py`) and a short fuzz smoke |
| Open correctness questions | Partial | Fixes for both code reviews are on `main` | The unexplained Windows checksum failure below; review findings 15 (first review) and 53 (second review), not reproduced, wait on the reviewer's tests |
| Repository instructions | Done | `AGENTS.md` | Keep current |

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

## Update (2026-12-31)

- The competitive gate has moved since the Phase 13.6 note above: three cloud runs at `0610f96`
  (`benchmarks/raw/gate-cloud-0610f96`, provisional) passed 24, 21 and 26 of 43 workloads, with 11, 18 and 14
  unresolved and 8, 4 and 3 failed. File size now passes (157.8 MB against SQLite's 174.0 MB at 1M rows). Peak memory
  (0.67-0.70x) and first read after open (0.21-0.31x) still fail. These runs use the formats that ADR 0034 made the
  default.

### Proposed pre-alpha minimum (not approved)

A pre-alpha tag is the owner's decision. A smaller bar than the preview gate above, offered for that decision:

1. ~~Decide the default formats for new databases.~~ Done (ADR 0034).
2. The independent review of the unsafe code: the ADR 0031 call and the CRC32C module were both reviewed on Dec 31,
   by the same assistant that wrote them; the owner decides whether that is enough.
3. ~~A runnable quickstart checked by CI on all three platforms.~~ Done (Dec 31).
4. ~~`LIMITATIONS.md`, a `CHANGELOG.md` first entry and a short API and on-disk stability note marked pre-alpha.~~
   Done (Dec 31).
5. ~~A durability statement that says physical power-loss qualification is outstanding.~~ Done, in `LIMITATIONS.md`.
6. ~~The Windows checksum failure listed as a known open issue in the release notes.~~ Done, in `CHANGELOG.md`.
