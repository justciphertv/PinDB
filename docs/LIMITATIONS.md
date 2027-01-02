# Known limitations (pre-alpha)

PinDB is pre-alpha (`0.1.0-pre-alpha.1`) and not production-ready. This page lists what a
user should know before trying it. It is current as of Dec 31, 2026 (`main` after ADR 0034).

## Durability

- An acknowledged commit survives a process crash: the default two-flush commit, WAL v1 and v2, the opt-in
  one-flush commit and compact leaves all pass process-kill cycles that check every acknowledged row after
  reopen ([PHYSICAL_DURABILITY_TESTING.md](PHYSICAL_DURABILITY_TESTING.md), ADRs 0028, 0032 and 0033).
- **No physical power-loss test has been run.** Whether an acknowledged commit survives a power cut depends on the
  disk honouring flushes, and that has not been measured on any hardware. Do not rely on PinDB for data you cannot
  lose.
- The opt-in Windows direct journal (`windows-direct-journal`) and one flush per commit
  (`TransactionConfig::one_flush_commit`) are experimental.
- One open correctness question: a bulk load on one Windows machine failed once with `page checksum mismatch`.
  136 repeats were clean and the cause is unknown
  ([evidence](../benchmarks/raw/page-decode/README.md#unexplained-checksum-failure)).

## Files and compatibility

- PinDB cannot open SQLite files, and SQLite cannot open PinDB files.
- The file and log formats may still change before a stable release. New databases use key format 2, row format 3,
  compact leaves and WAL v2 ([ADR 0034](adr/0034-benchmarked-formats-by-default.md)). Builds older than Dec 31,
  2026 refuse such files with `UnsupportedFormat`, and an existing database opened with the default configuration
  starts writing WAL v2 ([WAL_V2.md](WAL_V2.md) has the way back). See [STABILITY.md](STABILITY.md).
- One process at a time: a database's files are locked exclusively while open. A second open fails with `Busy`.
- `pindb::Database` opens with a 1 GiB file size limit by default (`OpenOptions::max_size_bytes`). Opening reserves
  about 2 MiB of memory for each GiB of that limit, so raise it only as far as needed.
- There is no read-only open (every open runs recovery and can write) and no database held only in memory;
  `Database::temporary` uses files in a temporary directory.
- Keys are at most 1,024 bytes and stored values at most 2,048 bytes, so a row must encode to 2,048 bytes or less.

## Transactions

- Through the `pindb` API a write transaction holds at most 65,536 changed keys (each row changed counts one, plus
  one per index entry) and 8 MiB of changed data (`OpenOptions::max_transaction_rows`, `max_transaction_bytes`).
  The key count cannot go higher, and the pages one commit changes must also fit in one log batch of 1,024 pages
  (8 MiB), so 20,000 rows of about 430 bytes already fail at commit. A transaction over either limit fails with
  `LimitExceeded` and changes nothing; split the work. (The engine's own `TransactionConfig` defaults are 4,096 keys
  and 1 MiB.)
- A transaction near the largest size costs memory while it is open: about 45 MB peak for 17,000 rows of 430
  bytes on the cloud VM, against 6 MB idle.
- Savepoints exist in the native API, but PinSQL parses `SAVEPOINT`, `RELEASE` and `ROLLBACK TO` and refuses to run
  them.

## SQL

PinSQL is a subset of SQL; [SQL_DIALECT.md](SQL_DIALECT.md) lists every form. Not supported today: `RIGHT`, `FULL`
and `NATURAL` joins, `USING` and comma joins, `INSERT ... SELECT`, `ALTER`, subqueries, `IN`, `BETWEEN`, `LIKE`,
`CAST` and functions other than the aggregates. Sorts and hash joins spill to temporary files when they outgrow their
memory budget; hash aggregation and `DISTINCT` do not, so a very large `GROUP BY` or `DISTINCT` can fail with a
memory limit.

## Performance

All numbers so far come from a 4-CPU cloud VM with a virtual disk and are provisional. In the latest release-gate
runs ([gate-cloud-0610f96](../benchmarks/raw/gate-cloud-0610f96/README.md)) PinDB passed 21 to 26 of 43 workloads
against SQLite 3.45.1. Where it is still behind:

- **First read after open:** about 4x slower than SQLite (0.21 to 0.31x).
- **Peak memory:** within 3% of SQLite's in the concurrency cells (0.97 to 1.00x in three gate runs at `56cd818`,
  [gate-cloud-56cd818](../benchmarks/raw/gate-cloud-56cd818/README.md)) since committed pages are shared by the
  writer and readers (ADR 0035, Jan 1, 2027); it was 0.67 to 0.70x at `0610f96`.
- **Some index work:** indexed batch inserts 0.80 to 0.95x, unique-index lookups at 1M rows about 0.85x, and
  covering scans on small cached tables 0.85 to 0.98x.

## Platforms

- CI builds and tests on Linux, macOS and Windows (x86-64, and AArch64 on the macOS runners). Native macOS runtime
  qualification and 32-bit x86 have not been tested.
- The public Rust API is not stable; see [STABILITY.md](STABILITY.md).
