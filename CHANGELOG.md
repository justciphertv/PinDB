# Changelog

## 0.1.0-pre-alpha.1 (2027-01-01)

The first pre-alpha of PinDB, an embedded transactional database in Rust. Not production-ready; see
[docs/LIMITATIONS.md](docs/LIMITATIONS.md) and [docs/STABILITY.md](docs/STABILITY.md).

### What it is

- **`pindb` crate:** the public API. `Database::open("app.pindb")` creates or opens a database from one path,
  `connect` gives a connection, and connections run SQL, prepared statements and transactions that roll back unless
  committed. Rows convert to Rust types, and every failure is one `Error` with a stable `ErrorKind`. A row's
  values are borrowed from its result (`Row::value` gives a `ValueRef`; ADR 0036). The engine
  crates underneath stay public but are internal ([STABILITY.md](docs/STABILITY.md)).
- **PinCore storage engine:** 8 KiB checksummed pages, a B+ tree, a validated page cache, a write-ahead log with
  checkpoints and recovery, snapshot reads and concurrent writers grouped by one commit owner.
- **Native relational API:** a durable catalog, typed tables, composite primary keys, secondary and unique indexes,
  foreign keys and constraints, all in one transaction with the rows.
- **PinSQL:** SQL over that API with prepared statements, inner and left joins, `GROUP BY` and aggregates,
  `ORDER BY` and `LIMIT`, statistics with `ANALYZE`, `EXPLAIN`, `EXPLAIN COSTS` and `EXPLAIN ANALYZE`, and sorts and
  hash joins that spill to disk ([SQL_DIALECT.md](docs/SQL_DIALECT.md)).
- **Quickstart:** `cargo run -p pindb --example quickstart --locked --offline`, run by CI on Linux, macOS and
  Windows.

### Formats in this release

New databases use key format 2, row format 3, compact leaves (one shared key prefix per index page) and WAL v2
([ADR 0034](docs/adr/0034-benchmarked-formats-by-default.md)). Builds from before Dec 31, 2026 cannot open them.
Older formats stay readable.

### Testing

- Workspace tests on three operating systems, once with the default formats and once with the original ones.
- SQLite differential runs on generated workloads, fuzz targets for the decoders, crash matrices and process-kill
  cycles. No physical power-loss test has been run.
- Two code reviews' findings fixed; findings 15 and 53 were not reproduced and wait on the reviewer's tests.
- The two places that use `unsafe` (hardware CRC32C and one `malloc_trim` call on Linux glibc) were reviewed on
  Dec 31, 2026 by the assistant that wrote them.

### Performance

Provisional cloud-VM numbers against SQLite 3.45.1: 21 to 26 of 43 release-gate workloads pass. PinDB is ahead on
concurrent reads and writes, durable updates, write volume and file size, and behind on the first read after open,
peak memory and some index work ([gate-cloud-0610f96](benchmarks/raw/gate-cloud-0610f96/README.md)).

### Known issues

- An unexplained `page checksum mismatch` seen once in a Windows bulk load
  ([evidence](benchmarks/raw/page-decode/README.md#unexplained-checksum-failure)).
- An existing database opened with the default configuration starts writing WAL v2, which older builds refuse
  until it is downgraded ([WAL_V2.md](docs/WAL_V2.md)).
