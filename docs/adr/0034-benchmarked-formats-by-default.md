# ADR 0034. New databases use the benchmarked formats by default

**Status: Accepted.** The owner chose it on Dec 31, 2026 ("Benchmarked formats by default"), ahead of a
pre-alpha release. It changes the defaults of [ADR 0033](0033-compact-leaves.md), `KEY_FORMAT_V2.md`,
`research/ROW_FORMAT_V3.md` and `WAL_V2.md`, which each kept their format opt-in.

## Context

Every release-gate and scoreboard run since Dec 22 creates its databases with key format 2, row format 3,
WAL v2 and, since `0610f96`, compact leaves (`benchmarks/gate/run.sh`). A database created with
`RelationalDatabase::create` and `TransactionConfig::default()` got key format 1, row formats 1-2, leaf
format 1 and WAL v1, so a user with default settings got formats that the published numbers do not
describe. Compact leaves alone took the gate's 1M-row file from 203 MB to 158 MB (SQLite 174 MB), and the
older key and row formats are larger still.

## Decision

1. `KeyFormat::DEFAULT_NEW` is format 2, `RowFormat::DEFAULT_NEW` row format 3, `LeafFormat::DEFAULT_NEW`
   compact leaves (catalog meta version 4), so `RelationalDatabase::create` records them. `create_with_key_format(V1)` still gets row format 1-2, and the explicit constructors still create
   every older combination.
2. `TransactionConfig::default().wal_format` is `WalFormat::DEFAULT_NEW`, WAL v2 with the default anchor
   budget, and `WalFormat::default()` returns it. `WalFormat::V1` stays available.
3. The raw key-value API (`Database::create`, `BTree::create`, `WalTree::create`) keeps layout 0 leaves;
   only its WAL default changes.
4. The qualification features `test-key-format-2`, `test-row-format-3` and `test-leaf-format-2` are
   replaced by one, `test-legacy-formats`, which restores the old defaults. `--all-features` enables it,
   so the gate still runs the whole suite once with the new defaults and once with the old ones.
5. `pinpower`'s `--wal` defaults to the new WAL default.

## Consequences

- (+) A default database is what the scoreboard measures.
- (−) Builds that predate these formats cannot open a database created with the defaults: key format 2
  needs Phase 13.6, row format 3 and compact leaves need their own builds (`UnsupportedFormat(3)` and
  `(4)`), WAL v2 `UnsupportedFormat(2)`.
- (−) An existing database opened by this build with the default configuration starts writing WAL v2
  records, so an older build refuses it (`UnsupportedFormat(2)`, never corruption) until it is opened once
  with `WalFormat::V1` and the WAL rotated, as `WAL_V2.md` describes. Its key, row and leaf formats never
  change in place.
- No PinDB release has been published, so no released build is affected.
- Checked with the workspace tests under both defaults, 12 SQLite differential seeds and 120 process-kill
  cycles (60 with two flushes and 4 writers, 60 with one flush) on default-created databases.
