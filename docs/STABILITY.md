# Stability (pre-alpha)

PinDB is pre-alpha: version `0.1.0-pre-alpha.1` in the workspace, and every crate is marked `publish = false`,
so nothing is on crates.io. Expect breaking changes.

## Rust API

- The `pindb` crate is the supported surface: `Database`, `Connection`, `Transaction`, `Statement`, `Rows`,
  `Error` and the rest of its root. `pincore`, `pinsql` and `pindb-types` are internal engine crates: they stay
  public for tests, benchmarks and tools, but their APIs change without notice, even after `pindb` settles.
- Any public type, function or field may change or disappear between commits, without a deprecation period.
  Enums and error types may gain variants.
- Once releases begin they follow 0.x semver: a minor release (0.y) may break the API, a patch release (0.y.z) does
  not.
- Which crates are published, and under which names, is not decided yet. `pindb` is the proposed name for the
  public crate; whether it is free on crates.io has not been checked.

## On-disk formats

- Every database records its formats, and a build refuses a format it does not know with
  `UnsupportedFormat(n)` rather than misreading it.
- A build reads every format it has written before: key formats 1 and 2, row formats 1 to 3, leaf formats 1 and 2
  (catalog meta versions up to 4), and WAL v1 and v2 records. `crates/pincore/tests/wal_v1_fixtures.rs` and the
  format tests check this.
- Key, row and leaf formats never change in place. Converting a database is a verified copy
  (`relational::migrate`, [KEY_FORMAT_MIGRATION.md](KEY_FORMAT_MIGRATION.md)). The WAL format of later commits
  follows `TransactionConfig::wal_format`; [WAL_V2.md](WAL_V2.md) describes upgrade and downgrade.
- Before a stable release a format may still be replaced. If that happens, the release notes will say which files a
  new build can still open and how to copy the rest.

## Benchmarks

Published numbers are provisional until the qualifying runs in
[COMPETITIVE_PERFORMANCE_REQUIREMENTS.md](COMPETITIVE_PERFORMANCE_REQUIREMENTS.md) are done on real hardware.
