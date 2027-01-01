<div align="center">
  <img src="branding/banner.svg" alt="PinDB logo" width="880">

  <h1>Embedded database infrastructure in Rust</h1>
  <p>PinDB runs in-process. It provides transactional, typed tables over the PinCore storage engine by Hive Foundry LLC.</p>

  <a href="../rust-toolchain.toml"><img src="branding/rust.svg" alt="Pinned Rust 1.101.0"></a>
  <a href="../LICENSE"><img src="branding/license.svg" alt="Mozilla Public License 2.0"></a>
  <a href="#development-status"><img src="branding/stage.svg" alt="Development status: in development"></a>

  <p>
    <a href="#getting-started">Quick start</a> ·
    <a href="#documentation">Documentation</a> ·
    <a href="#performance-at-a-glance">Benchmarks</a> ·
    <a href="#architecture">Architecture</a> ·
    <a href="#roadmap">Roadmap</a> ·
    <a href="#license-and-ownership">License</a>
  </p>
</div>

## Overview

PinDB is pre-alpha (`0.1.0-pre-alpha.1`): usable for evaluation and not production-ready. [Known limitations](LIMITATIONS.md) · [Stability](STABILITY.md) · [Changelog](../CHANGELOG.md)

PinDB's public API is the `pindb` crate: one path opens a database, and connections run SQL, prepared statements and transactions. Underneath, PinCore is a Rust library for local data with two small dependencies: `getrandom` for random log identities and, on Linux with glibc, `libc` for one call that returns freed memory ([ADR 0031](adr/0031-release-freed-memory-on-shutdown.md)). It combines an 8 KiB page format, a B+ tree, a bounded cache for validated nodes, and owned or borrowed reads. Writers can submit transactions concurrently to a single owner that groups persistence work while preserving transaction boundaries. Recovery validates the write-ahead log and its independently recorded commit boundary before replaying pages. The native relational API provides a durable catalog, typed tables, binary rows, composite primary keys, and snapshot-consistent reads. PinSQL adds SQL (joins, aggregates and ORDER BY included) and prepared statements over that API. [Relational API](RELATIONAL_API.md) · [SQL dialect](SQL_DIALECT.md)

## Getting started

From a checkout, use [rustup](https://rustup.rs/) and a platform linker. The [toolchain file](../rust-toolchain.toml) pins Rust 1.101.0. Build the workspace and run a small in-memory workload from the repository root.

```sh
cargo build --workspace --locked --offline
cargo run --release -p pincore --example pinbench --locked --offline -- --smoke
```

For a first program, [the quickstart](../crates/pindb/examples/quickstart.rs) opens a database from one path,
creates a table and an index, writes rows in one transaction, queries them with a prepared statement, closes, reopens
and reads them back. CI runs it on Linux, macOS and Windows. Before relying on PinDB, read the [known limitations](LIMITATIONS.md)
and the [stability policy](STABILITY.md).

```sh
cargo run -p pindb --example quickstart --locked --offline
```

### Use the pindb crate

The `pindb` crate is the supported API. The other crates are the engine underneath and change without notice.

```rust
use pindb::{Database, params};

fn main() -> pindb::Result<()> {
    let db = Database::open("app.pindb")?; // creates the files if missing
    let conn = db.connect()?;
    conn.execute_batch("CREATE TABLE IF NOT EXISTS notes (id BIGINT PRIMARY KEY, body TEXT NOT NULL)")?;

    let tx = conn.transaction()?;
    tx.execute("INSERT INTO notes VALUES (?, ?)", params![1, "first"])?;
    tx.commit()?; // dropping `tx` instead rolls back

    let body: String = conn.query_one("SELECT body FROM notes WHERE id = ?", params![1])?;
    assert_eq!(body, "first");
    drop(conn);
    db.close()
}
```

A `Database` is `Send + Sync` and cheap to clone; give each thread its own `Connection`. Errors carry an
`ErrorKind` (`Constraint`, `Conflict`, `Busy`, `CommitUnknown` and so on) that says what the caller can do.

### Use the Rust storage API

This example runs against the workspace’s `pincore` crate with an in-memory pager. To run it in this checkout, save it as `crates/pincore/examples/quickstart.rs` and run `cargo run -p pincore --example quickstart --locked --offline`.

```rust
use pincore::{btree::BTree, pager::MemoryPager};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut pager = MemoryPager::new(32)?;
    let tree = BTree::create(&mut pager)?;

    tree.insert(&mut pager, b"ledger/001", b"posted")?;
    let value = tree.get(&pager, b"ledger/001")?;

    assert_eq!(value.as_deref(), Some(b"posted".as_slice()));
    Ok(())
}
```

### Use native tables

Create and query typed tables using the [native Rust API example](RELATIONAL_API.md). The same shared transaction owns schema and row changes.

### Use PinSQL

Given a `RelationalDatabase` opened through the [native API](RELATIONAL_API.md), create a
session and prepare a query. Keep the session and statement to reuse the plan with new values.

```rust
use pincore::relational::{RelationalDatabase, Value};
use pinsql::{QueryResult, Session};

fn read_account(db: &RelationalDatabase, id: i64) -> pinsql::Result<QueryResult> {
    let mut sql = Session::new(db);
    sql.execute(
        "CREATE TABLE IF NOT EXISTS accounts (id BIGINT PRIMARY KEY, name TEXT)",
        &[],
    )?;
    let mut select = sql.prepare("SELECT name FROM accounts WHERE id = ?")?;
    sql.execute_prepared(&mut select, &[Value::Int64(id)])
}
```

An absent key gives an empty result. [Prepared statements](PREPARED_STATEMENTS.md)

### Run PinBench

```sh
# Borrowed reads from a WAL-backed tree
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only

# Native table smoke test
cargo run --release -p pincore --example pinbench --locked --offline -- --relational --smoke

# Commit queue with 1, 2, and 8 producers
cargo run --release -p pincore --example pinbench --locked --offline -- --queue --smoke
```

On Windows, add `--features windows-direct-journal` before the argument separator to enable the journal experiment.

```sh
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue --smoke
```

## Performance at a glance

### Against SQLite today (Dec 31, 2026, provisional)

Three release-gate runs at `0610f96` on a 4-CPU cloud VM with a virtual disk, against SQLite 3.45.1, with the formats
new databases now get ([ADR 0034](adr/0034-benchmarked-formats-by-default.md)). PinDB passed 24, 21 and 26 of 43
workloads; the rest were too close to call or behind. Each figure is PinDB's advantage, the range across the three
runs: above 1 means PinDB was faster or smaller. These runs do not qualify a status in
[COMPETITIVE_PERFORMANCE_REQUIREMENTS.md](COMPETITIVE_PERFORMANCE_REQUIREMENTS.md). [Raw results](../benchmarks/raw/gate-cloud-0610f96/README.md)

| Workload | PinDB vs SQLite |
| --- | ---: |
| Concurrent durable writers, 4 / 8 / 16 threads | 2.09-2.34x / 2.98-3.29x / 3.58-4.49x |
| Concurrent readers, 4 / 8 / 16 threads | 2.59-2.72x / 1.74-1.94x / 1.61-1.73x |
| Durable single-row updates, 100k / 1M rows | 1.11-1.46x / 1.03-1.12x |
| Prepared point reads, 100k / 1M rows | 1.50-1.62x / 0.79-1.00x |
| Covering range scan of 1,024 rows, 1M rows | 0.97-1.72x |
| File size, 1M rows | 1.10x (157.8 MB against 174.0 MB) |
| Log bytes per indexed insert commit, 1M rows | 2.12x |
| Indexed batch inserts, 1M rows | 0.80-0.95x |
| Unique-index lookups, 1M rows | 0.67-0.86x |
| Peak memory over the concurrency cells | 0.67-0.70x (49.5 against 34.5 MiB) |
| First read after open | 0.21-0.31x |

No result here has been measured on physical hardware yet. [Known limitations](LIMITATIONS.md#performance)

### Earlier updates

- **Phase 13.5 complete.** Review fixes (including a Windows positioned-write bug and a false `HistoryFull`), cheaper commit staging (512 scattered keys 9.0 → ~4.5 ms), commits that no longer wait for snapshot readers doing I/O (lock wait p99 up to 25 ms → under 1 µs), prepared point reads **1.47 µs** against SQLite 3.55.0's 4.17 µs. Indexed inserts (25.0 vs 6.5 µs/row) and durable updates (1.59 vs 0.76 ms) still trail SQLite. `shutdown()` does not checkpoint. Storage figures are provisional (drive 97% full). [Phase 13.5 report](PHASE13_5_REPORT.md) · [Phase 14 proposal](PHASE14_PROPOSAL.md) · [Developer preview checklist](DEVELOPER_PREVIEW_CHECKLIST.md)
- **Phase 12 complete.** Prepared point reads went from 3.26 to **1.62 µs** (SQLite 3.95 µs) and prepared 32-row ranges from 19.7 to **8.30 µs** on Windows NVMe. A bounded result-chunk cache recovered the Phase 12G Linux large-result regression, and a `pinpower` harness prepares physical power-loss qualification, which has not been run yet. [Phase 12 report](PHASE12_PERFORMANCE_REPORT.md) · [Physical durability testing](PHYSICAL_DURABILITY_TESTING.md)
- **Phase 13 complete.** Secondary indexes (unique, composite, covering scans), `EXPLAIN`, and CHECK, UNIQUE and FOREIGN KEY constraints. Covering index ranges match SQLite; indexed writes remain the main gap. Physical power-loss testing has not been run. [Phase 13 report](PHASE13_REPORT.md) · [Constraints](CONSTRAINTS.md)
- **One-flush commits qualified (Phase 12H).** The opt-in Windows direct journal cut NVMe durable updates from **1.54 to 0.90 ms** and raised 32-writer throughput from 5,941 to **9,273 tx/s**, without a format change. The USB hard drive was found to acknowledge write-through writes before persisting them, which narrows lost-tail detection in that mode. The two-flush default is unchanged. [Analysis](research/UNIFIED_COMMIT_WAL.md#phase-12h-single-flush-qualification-2026-12-15)
- **Contiguous SQL results (Phase 12G).** Materialized `SELECT` rows are now packed into contiguous chunks instead of one vector per row. Prepared 32-row ranges fell from **10.60 to 9.04 µs** on Windows NVMe and from 8.38 to 7.97 µs on Linux; a 1,024-row result makes **17 allocations instead of 1,040**. On Linux with default glibc settings, results of roughly 10,000 rows or more on some table shapes are slower; see [query memory](QUERY_MEMORY.md#result-layout-phase-12g).
- **Faster small-table lookups.** Tables with a single INT64 primary key now encode borrowed lookup keys in a stack buffer. Typed lookups at 16,384 rows rose **15.9%**, from 1.94 million/s to **2.25 million/s**. The one-million-row change (+2.1%) was within run-to-run noise.
- **Projection costs little.** On one shared snapshot, decoded owner projections matched raw point reads: **791,249/s** versus **789,437/s** at one million rows with a 128 MiB pool. Shrinking the pool to 16 MiB cut throughput 8.7× through cache misses, so cache residency rather than row decoding limits large-table reads.
- **Cache policy comparison.** The new `--relational-cache-compare` mode alternates the direct-mapped and four-way caches within each trial. Four-way was **3–11% faster** when the working set overflowed the pool, but **14.7% slower** on the 64 MiB mixed replay with 37.5% more misses. Direct mapping stayed the default then; four-way has been the default since Dec 27, 2026 ([ADR 0030](adr/0030-four-way-page-cache-by-default.md)).
- **Typed product and event fixtures.** Products reached **525,621 typed projections/s** and **14.3 million scanned rows/s** at one million rows. Events with composite keys and BLOBs of up to 512 bytes reached **64,586 projections/s**.
- **Main-file byte attribution.** The one-million-account tree used 70.7 MB across 8,630 pages with 89.25% leaf occupancy. Encoded rows took 39.0 MB, table prefixes 9.0 MB and key fields 8.0 MB. Future layout work should target payload and key size before the split policy.
- **Row format 2.** Leading fixed-width primary-key columns are no longer stored in the row and are rebuilt from the key. The account row shrank from 39 to 31 bytes and the one-million-row file from 70.7 MB to 61.3 MB (−13.3%). Point projections were about 2% faster, with 6.1% fewer pool misses at 16 MiB. Format 1 rows remain readable. [Details](RELATIONAL_PROFILE.md#row-format-2-primary-key-elision)
- **Table descriptor cache.** Validated, immutable table descriptors are now reused across opens, keyed by table id and checked against the exact stored catalog bytes, so older snapshots still see their own schema. `open_table` fell from **2,032 ns to 1,084 ns (−46.6%)** with 100,000 rows on NVMe, recovering the row format 2 open cost. No persisted format changed. [Details](RELATIONAL_PROFILE.md)
- **Durable commit latency depends on the device.** Durable updates measured about **1.5 ms p50** on the internal NVMe SSD and **67–75 ms p50** on the USB hard drive, because each commit issues two flushes. Compare durable timings only on the same device. [Benchmarking rules](benchmarking.md)

[Projection and cache profile](RELATIONAL_PROFILE.md) · [Product and event fixtures](RELATIONAL_PERFORMANCE.md#product-and-event-fixtures) · [Paired cache timings](../benchmarks/raw/relational-cache-paired)

### Phase results

Phase 11 warm point reads on the 100,000-row USB HDD fixture took **2.26 µs** through the typed API, **4.77 µs** through prepared SQL, and **10.27 µs** through unprepared SQL. These are medians of trial means. [SQL benchmark report](SQL_BENCHMARKS.md)

Phase 10 measured **1.79 million native account projections/s** and **395,257 32-row ranges/s** at 16,384 rows with a 16 MiB cache budget. SQLite 3.55.0 prepared SQL reached **2.90 million projections/s** and **279,139 ranges/s** on the same fixture. At ten million rows with a 128 MiB budget, PinDB achieved **94,469 projections/s** versus SQLite's **192,279/s**. [Phase 10 benchmark report](RELATIONAL_PERFORMANCE.md)

Phase 9 shared snapshots measured **2.69 million point lookups/s** at 16,384 rows on one reader and **1.26 million/s** at one million rows with a 128 MiB pool in the final repeat. The same report records earlier slower runs, the cache settings, and the storage API versus prepared SQL distinction. [Phase 9 benchmark results](BENCHMARK_RESULTS.md#phase-9-transactional-storage)

Phase 7–8 measured **1.07 million borrowed lookups/s** at one million rows with a 128 MiB pool and **105,974/s** at ten million rows on the USB test volume. The opt-in hybrid WAL averaged **180.72 log bytes** per hot-page replacement including its full anchor. [Phase 7–8 benchmark report](BENCHMARK_RESULTS.md#phase-78-storage-infrastructure-results) · [Buffer pool](BUFFER_POOL_ARCHITECTURE.md) · [Experimental WAL](WAL_ARCHITECTURE.md)

The scorecard below describes the previous optimization round.

| PinCore workload | Measured result |
| --- | ---: |
| Cached mixed point lookups, one reader | **2.78 million/s** |
| Cached mixed point lookups, four readers | **6.74 million/s** |
| Borrowed 32-row range scans, one reader | **913,403/s** |
| Cached mixed point lookup latency, one reader | **0.30 µs p50** |
| Durable single-key transactions, eight producers, default journal | **2,408/s** |
| Durable single-key transactions, eight producers, experimental Windows direct journal | **3,719/s** |
| Average leaf occupancy, ordered inserts | **88.79%** |
| Checkpointed file set, ordered inserts | **97.7% of SQLite** |

These measurements use engine revision `ac5abb2` on a Core i9-9900K with 23.94 GiB visible RAM, Windows build 10.0.26200 x86-64, and an NTFS NVMe volume. PinCore used Rust 1.98.1 in release mode. The 16,384-row fixture has 4-byte keys and 64-byte values. The warm read fixture fits in PinCore’s node cache, and lookups are split evenly between hits and misses. Each writer trial issues 104 single-key transactions. The footprint comparison includes sidecar files. PinCore numbers are storage API measurements. SQLite 3.55.0 uses prepared SQL with comparable borrowed-result handling for read comparisons.

| Warm mixed lookup fixture | PinCore lookups/s | SQLite 3.55.0 lookups/s |
| --- | ---: | ---: |
| 100,000 rows, NVMe | 130,158 | 108,848 |
| 1 million rows, NVMe | 63,058 | 79,932 |
| 10 million rows, USB volume | 39,899 | 59,218 |

In the historical runs above, SQLite led point lookup throughput at one million and ten million rows. PinCore’s measured node-cache hit rate fell to 57.5% at ten million rows. [Full benchmark report](BENCHMARK_RESULTS.md) · [Reproduce the runs](benchmarking.md)

## Engineering principles

| Principle | Design practice |
| --- | --- |
| Correctness | Validate page identity, generations, key ordering, and commit boundaries. Check tree behavior against a reference map. |
| Performance | Reuse validated nodes, lend rows from the active leaf, and share persistence work across ordered commits. |
| Durability | Sync the WAL, record the recovery boundary, and publish staged images in that order. Exercise recovery with modeled torn writes. |
| Efficiency | Bound the cache, reuse page slots, pack ordered leaves, and skip writes that leave a value unchanged. |
| Transparency | Publish raw benchmark results, architectural decisions, and the limits of each verification run. |

## Architecture

<p align="center">
  <img src="branding/architecture.svg" width="640" alt="Implemented PinCore paths. Writes enter a bounded queue and group commit stages B+ tree pages. Committed readers use a validated node cache. Both use slotted pages and generation-aware allocation. Commit syncs the WAL, records the journal boundary, then publishes pages. Checkpoint syncs the tree before WAL retirement.">
</p>

The relational layer stores table definitions and ordered row namespaces in one B+ tree. It validates schema dependencies before commit and resolves historical descriptors through MVCC. [Relational architecture](RELATIONAL_ARCHITECTURE.md)

The shared database handle provides repeatable snapshots and private write transactions over PinCore. Concurrent readers resolve committed page versions while one writer stages and publishes durable groups. A snapshot can remain active through checkpointing and WAL rotation. PinSQL compiles statements and selects primary-key access paths before executing against that same transaction layer. [SQL architecture](SQL_ARCHITECTURE.md) [Architecture specification](pindb.md#4-system-architecture) · [Committed read cache decision](adr/0003-committed-read-cache.md)

## Capabilities

| Area | Status | Current scope |
| --- | --- | --- |
| Storage engine | Implemented | Memory and file pagers, slotted B+ tree pages, ordered scans, and generation-aware reuse. |
| Transactions | Implemented | Atomic write batches, write overlays, savepoints, rollback and first-committer-wins conflict detection. |
| Concurrency | Implemented | Shared handles, versioned snapshots, one durable commit worker, and bounded history. |
| Durability and recovery | Implemented | WAL, independent recovery journal, checkpointing, WAL rotation, and validated replay. |
| Data integrity | Implemented | CRC32C, page identity and generation checks, and structural tree validation. |
| Performance | Implemented | Bounded node cache, borrowed reads, group commit, and PinBench. |
| Windows direct journal | Experimental | Opt-in aligned, unbuffered journal writes on Windows. |
| Native relational API | Implemented | Catalog, typed tables, transactional DDL, binary rows, composite primary keys and range scans. |
| SQL and query execution | Implemented subset | CREATE/DROP, INSERT, SELECT, UPDATE and DELETE. Primary-key point, prefix and range reads and full scans. ORDER BY with top-k and sort elision. Aggregates, GROUP BY, HAVING and DISTINCT. Inner, LEFT and CROSS joins. |
| SQL sessions | Implemented subset | Autocommit, BEGIN/COMMIT/ROLLBACK, and reusable prepared statements with snapshot-aware schema checks. |
| Broader SQL operators | Implemented subset (Phase 14) | ORDER BY, aggregation, joins, statistics (`ANALYZE`), cost-based planning, `EXPLAIN COSTS` and `EXPLAIN ANALYZE`, and sorts and hash joins that spill to disk. Subqueries, set operations and executable named savepoints are open. |
| Platform support | Partly verified | CI runs the full test suite and the quickstart on Linux, macOS and Windows. Benchmarks and process-kill cycles have run on Linux and Windows only, and 32-bit x86 is untested. |

## Reliability and validation

Run the test suites, formatting check, and linter from the repository root. The pinned toolchain includes Clippy and `rustfmt`.

```sh
cargo test --workspace --all-targets --locked --offline
cargo test --workspace --doc --locked --offline
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

The Phase 10 Windows run passed **182 default tests**, **183 direct-journal tests**, **183 all-features tests**, and **five compile-fail doctests**. Modeled recovery tests cut across catalog bootstrap, WAL append, journal writes, and tree publication. Formatting and Clippy with warnings denied passed. [Validation evidence](RELATIONAL_PERFORMANCE.md#qualification) At revision `83a7213`, the default Windows suite passed **185 tests**, and formatting and warnings-denied Clippy passed.

After the Phase 10 audit, the default Windows suite passed **228 tests**: 204 core library, 5 B+ tree model, 11 decoder corruption, 3 in other crates and 5 doctests. The all-features suite passed **229**. Formatting and warnings-denied Clippy passed.

Phase 11 passed **532 default tests** and **533 all-features tests**. Five SQL stages were fuzzed for ten minutes, and 15,000 generated statements matched SQLite within the shared subset. [Phase 11 report](PHASE11_REPORT.md) · [Fuzzing](FUZZING.md)

Phase 12 passed **562 default**, **563 all-features** and **563 direct-journal** tests and six doctests on Windows, and **560** tests in each configuration on a Linux VM. Fifteen fuzz targets ran on Linux with no findings, 15,000 generated statements matched SQLite, and `pinpower` process-kill cycles recovered every acknowledged commit (Windows 14 cycles, Linux 20). [Phase 12 report](PHASE12_PERFORMANCE_REPORT.md#10-verification)

On Dec 31, 2026 the workspace passed **1,013 tests** with the default formats and **1,015** with all features, which also runs the suite on the original formats, plus 12 SQLite differential runs and 120 process-kill cycles on a Linux VM.

The [CI workflow](../.github/workflows/ci.yml) runs formatting, Clippy, the tests with default and all features, the doc tests and the quickstart on Linux, macOS and Windows. Physical power-loss testing and production qualification remain open.

## Development status

PinDB is pre-alpha. The storage, native relational and SQL APIs are available for evaluation, and they may change without notice ([stability](STABILITY.md)). Production use should wait for physical durability qualification, a stable compatibility contract and SQL conformance testing. Read the [known limitations](LIMITATIONS.md) and the [changelog](../CHANGELOG.md) first.

## Documentation

- [Relational architecture and catalog](RELATIONAL_ARCHITECTURE.md)
- [Typed table API and examples](RELATIONAL_API.md)
- [Phase 10 performance and validation](RELATIONAL_PERFORMANCE.md)
- [Relational projection, cache policy and storage profile](RELATIONAL_PROFILE.md)

| Resource | Coverage |
| --- | --- |
| [PinSQL architecture](SQL_ARCHITECTURE.md) · [SQL dialect](SQL_DIALECT.md) · [Phase 11 report](PHASE11_REPORT.md) | Supported SQL, implementation, performance and validation. |
| [Transaction API](TRANSACTION_API.md) · [Transaction isolation](TRANSACTION_ISOLATION.md) | Shared handles, versioned snapshots, write semantics and recovery outcomes. |
| [Engineering specification](pindb.md) | Architecture, transaction design, release scope, and contributor standards. |
| [Storage format](STORAGE_FORMAT.md) | Page encoding, WAL frames, recovery boundaries, and compatibility. |
| [Benchmark report](BENCHMARK_RESULTS.md) · [Reproduction guide](benchmarking.md) | Measured results, reference workloads, caveats, and links to raw data. |
| [Read performance analysis](READ_PERFORMANCE_ANALYSIS.md) | Read-path profiling, cache behavior, and concurrent and large-fixture results. |
| [Storage efficiency analysis](STORAGE_EFFICIENCY_ANALYSIS.md) | Page occupancy, logical footprint, write amplification, and page-size experiments. |
| [Buffer pool architecture](BUFFER_POOL_ARCHITECTURE.md) · [Hybrid WAL architecture](WAL_ARCHITECTURE.md) | Cache accounting, page loading, compact replay records, and compatibility. |
| [Optimization history](OPTIMIZATION_LOG.md) · [Architecture decisions](adr) | Implementation changes, trade-offs, and verification. |
| [Phase 12 report](PHASE12_PERFORMANCE_REPORT.md) · [Physical durability testing](PHYSICAL_DURABILITY_TESTING.md) | Phase 12 results, Phase 13 readiness, and the power-loss qualification procedure. |
| [Phase 13 report](PHASE13_REPORT.md) · [Phase 13.5 report](PHASE13_5_REPORT.md) · [Phase 14 proposal](PHASE14_PROPOSAL.md) | Indexes and constraints; storage hardening, qualification and the Phase 14 readiness decision; the next phase's plan. |
| [Known limitations](LIMITATIONS.md) · [Stability](STABILITY.md) · [Changelog](../CHANGELOG.md) | What pre-alpha users should know, what may change, and what is in the first pre-alpha. |
| [Developer preview checklist](DEVELOPER_PREVIEW_CHECKLIST.md) · [Storage roadmap](research/STORAGE_ROADMAP.md) | What a public preview still needs; deferred storage work. |
| [WAL v2](WAL_V2.md) · [Phase 13.6C–D report](PHASE13_6CD_REPORT.md) | WAL v2 (rule L) format, compatibility, migration and recovery failure matrix; the default since Dec 31, 2026 (ADR 0034). |
| [Compact index research](research/COMPACT_INDEX_FORMAT.md) · [Key format 2](KEY_FORMAT_V2.md) · [ADR 0015](adr/0015-compact-key-format.md) · [ADR 0033](adr/0033-compact-leaves.md) | Compact keys and compact leaves (one shared key prefix per index page); both implemented and the default for new databases since Dec 31, 2026 (ADR 0034). |
| [Hybrid WAL research](research/HYBRID_WAL_ARCHITECTURE.md) · [WAL v2 proposal](research/WAL_FORMAT_V2.md) · [Background checkpointing](research/BACKGROUND_CHECKPOINTING.md) · [ADR 0014](adr/0014-hybrid-wal-direction.md) | Phase 13.6B write-amplification prototype and proposals, rule L since implemented (see WAL v2); rule K and background checkpointing not implemented. |
| [Development roadmap](pindb.md#20-implementation-roadmap-and-acceptance-gates) · [Contributor guidance](pindb.md#23-agent-and-contributor-execution-rules) | Milestones, acceptance gates, and engineering practices. |
| [Security disclosure](#security) | How to report a suspected vulnerability privately. |

## Roadmap

| Development area | Status and next work |
| --- | --- |
| Storage engine foundation | **Implemented.** Extend storage limits and preserve format compatibility. |
| Scalable buffer pool | **In development.** A four-way cache is the default (ADR 0030), and compact leaves let large indexes fit it. Next, peak memory, about 1.4x SQLite's. |
| Write amplification | **In development.** Measure random batches and checkpoint traffic. |
| Concurrent read/write architecture | **Implemented.** Extend sustained read/write and snapshot retention qualification. |
| Transaction isolation | **Implemented for key-value, relational and SQL transactions.** Qualify snapshot isolation under sustained histories. |
| Relational foundation | **Implemented and audited.** Native tables, typed data, and snapshot-visible schema changes. The [Phase 10 audit](PHASE10_AUDIT.md) found no critical issue; composite-key prefix scans, the raw-API catalog guard and recovery of an interrupted `create` (`open_completing_bootstrap`) are now in place. |
| SQL execution and query optimization | **Implemented with secondary indexes, constraints, `EXPLAIN`, `ORDER BY`, aggregates and inner and left joins.** Access paths, join order and join strategies are chosen by a cost model fed by `ANALYZE` statistics ([Phase 14](PHASE14_PROPOSAL.md)). |
| Production qualification | **Unverified.** Physical power-loss testing (procedure and `pinpower` harness ready, not yet run) and a macOS runtime suite remain open; the Linux suite and fuzzing run on a VM. A developer preview also needs the items in the [checklist](DEVELOPER_PREVIEW_CHECKLIST.md). Decoders and the SQL front end are fuzzed, and one flush per commit is available as an opt-in mode ([ADR 0028](adr/0028-one-flush-commit-with-lagged-journal.md)). |
| Developer ecosystem | **Planned.** Stabilize the native API and develop tooling and language bindings. |

## Security

Report a suspected vulnerability privately as [SECURITY.md](../SECURITY.md) describes, through the [repository’s Security tab](https://github.com/justciphertv/PinDB/security). Keep vulnerability details, credentials, and sensitive data out of public issues. To contribute, see [CONTRIBUTING.md](../CONTRIBUTING.md).

## License and ownership

PinDB is developed and maintained by **Hive Foundry LLC**. The core is distributed under the [Mozilla Public License 2.0](../LICENSE).

<p align="center"><sub>PinDB · Hive Foundry LLC</sub></p>
