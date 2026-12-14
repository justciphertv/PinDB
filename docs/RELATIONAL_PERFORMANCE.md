# Phase 10 relational performance and validation

The relational foundation is implemented over PinCore's shared transaction manager and B+ tree. The starting revision was `1b0f803`. The codec checkpoint is `c46556e`, the relational engine checkpoint is `5590208`, and the benchmark and recovery checkpoint is `c80a779`. The commits remain on the local `pincore-phase-10` branch.

The engine supports persistent typed catalogs, schemas, stable table IDs, transactional create/drop/rename and append-column DDL, snapshot-visible catalog metadata, typed CRUD, composite primary keys, owned and borrowed rows, and bounded cleanup after a table drop. It uses the existing durable commit protocol. The storage page and WAL formats remain at their previous revisions. Catalog and row payloads have separate format markers. [Architecture](RELATIONAL_ARCHITECTURE.md) · [Catalog](CATALOG_ARCHITECTURE.md) · [Storage format](STORAGE_FORMAT.md)

## Method

The benchmarks ran on Windows x86-64 build 26200, a Core i9-9900K with 16 logical CPUs and 23.94 GiB visible RAM, and the C: NTFS volume on an Intel SSDPEKNW010T8 NVMe device. PinDB used Rust 1.98.1 release builds with the default buffered recovery journal. The SQLite reference used an optimized MSVC build and the standalone SQLite 3.55.0 library. Each engine used 8 KiB physical pages, durable WAL commits and explicit checkpointing. The PinCore cache budget and SQLite page-cache limit were both set to 16 MiB through 100K rows and 128 MiB at larger sizes. The two budgets account for different structures.

The ordered account fixture has even signed integer IDs, 16-byte UTF-8 owner text, an exact balance in integer cents, and a small integer status. Each row occupies 39 PinDB bytes before the separately stored 17-byte key and page metadata. Both benchmarks use seed 91731, 20,000 half-hit point queries, and 2,000 ranges of 32 rows per trial. PinDB lends immutable row data. SQLite returns borrowed text from a prepared statement inside a read transaction. The same-fixture PinCore column reopens the PinDB database through the raw transaction API and consumes the encoded row at a prepared key without projection. The preallocation, preparation, snapshot lifetime, and cache warming follow the individual harness paths.

The summary uses the median of per-trial throughputs and percentiles. The process logs sample peak working set and process CPU time across whole runs, including seed and verification. Relative performance depends on filesystem behavior, page-cache state, cache policy, the distribution of keys and rows, and read ownership. Native relational API versus prepared SQL is the comparison boundary. The SQLite integer rowid aliases the SQL primary key and is encoded differently from PinDB's namespaced primary key. SQLite only updates the balance expression while PinDB validates and supplies the whole replacement row.


## Point projections

| Rows | PinDB per second | SQLite per second | PinDB p50 / p99 | SQLite p50 / p99 |
| ---: | ---: | ---: | ---: | ---: |
| 16,384 | 1,788,157 | 2,902,421 | 0.50 / 1.00 µs | 0.30 / 0.60 µs |
| 100,000 | 1,324,459 | 2,104,731 | 0.70 / 1.40 µs | 0.40 / 1.20 µs |
| 1,000,000 | 620,086 | 1,357,368 | 1.40 / 4.30 µs | 0.70 / 1.50 µs |
| 10,000,000 | 94,469 | 192,279 | 12.10 / 33.70 µs | 6.10 / 19.70 µs |

## 32-row ranges

| Rows | PinDB per second | SQLite per second | PinDB p50 / p99 | SQLite p50 / p99 |
| ---: | ---: | ---: | ---: | ---: |
| 16,384 | 395,257 | 279,139 | 2.30 / 4.00 µs | 3.10 / 8.50 µs |
| 100,000 | 273,725 | 285,063 | 3.40 / 6.10 µs | 3.10 / 8.50 µs |
| 1,000,000 | 224,739 | 268,114 | 4.20 / 8.50 µs | 3.50 / 6.60 µs |
| 10,000,000 | 65,263 | 120,129 | 14.80 / 41.70 µs | 8.70 / 24.70 µs |

## Durable single-row updates

| Rows | PinDB per second | SQLite per second | PinDB p50 / p99 | SQLite p50 / p99 |
| ---: | ---: | ---: | ---: | ---: |
| 16,384 | 664 | 1,312 | 1.44 / 2.28 ms | 0.70 / 1.48 ms |
| 100,000 | 586 | 1,288 | 1.56 / 2.73 ms | 0.74 / 1.22 ms |
| 1,000,000 | 621 | 1,321 | 1.50 / 2.65 ms | 0.71 / 1.11 ms |
| 10,000,000 | 636 | 1,265 | 1.52 / 2.27 ms | 0.71 / 1.40 ms |

## Cost of relational access

| Rows | Raw shared snapshot, same fixture | Typed borrowed | Prepared borrowed | Owned row | Open table p50 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 16,384 | 2,197,199/s | 1,788,157/s (81.4%) | 2,074,108/s (94.4%) | 1,566,846/s | 1.60 µs |
| 100,000 | 1,345,216/s | 1,324,459/s (98.5%) | 1,329,063/s (98.8%) | 1,083,864/s | 1.80 µs |
| 1,000,000 | 832,380/s | 620,086/s (74.5%) | 606,169/s (72.8%) | 603,604/s | 1.90 µs |
| 10,000,000 | 95,249/s | 94,469/s (99.2%) | 89,127/s (93.6%) | 95,844/s | 2.10 µs |

The one-million-row borrowed result missed the 80% target. Prepared keys helped at 16,384 rows, where the tree was warm. They offered no consistent speedup at the larger sizes. The raw comparison warms keys separately after reopening, so these ratios include cache and ordering effects. The equal-sized owner strings exercise typed text projection. They leave variable-width data distributions, wider records, and nullable projection performance open.

## Existing storage and transaction paths

| Workload | Phase 9 | Phase 10 | Change |
| --- | ---: | ---: | ---: |
| Raw point lookups | 2,762,584/s | 2,791,736/s | +1.1% |
| Raw 32-row ranges | 972,006/s | 1,024,275/s | +5.4% |
| Snapshot point lookups | 2,660,070/s | 2,586,385/s | -2.8% |
| Snapshot 32-row ranges | 946,253/s | 913,492/s | -3.5% |
| Eight-producer buffered commits | 2,532/s | 2,636/s | +4.1% |

These repeat runs used the original 16,384-row, 4-byte key and 64-byte value dataset. The five existing-path throughput targets sampled here were met in this repeat. Eight-producer commit p99 increased from 4.14 ms to 4.25 ms. Snapshot point-lookup p99 increased from 0.50 µs to 0.70 µs. The older and newer binaries ran sequentially on one host, and the original Phase 9 baseline CSVs show run-to-run variation. The experiment does not isolate the cause of the tail changes. Experimental direct-journal and commit-coalescing throughput were not remeasured.

## Storage, checkpointing, and memory

| Rows | PinDB tree | SQLite database | PinDB / SQLite | PinDB peak working set | SQLite peak working set | PinDB / SQLite checkpoint time |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 16,384 | 1,163,264 B | 491,520 B | 2.37× | 11.7 MiB | 6.5 MiB | 9.18 / 6.84 ms |
| 100,000 | 7,086,080 B | 2,916,352 B | 2.43× | 29.5 MiB | 8.3 MiB | 5.98 / 1.44 ms |
| 1,000,000 | 70,696,960 B | 29,106,176 B | 2.43× | 123.6 MiB | 35.0 MiB | 19.11 / 4.74 ms |
| 10,000,000 | 706,912,256 B | 300,482,560 B | 2.35× | 207.1 MiB | 140.0 MiB | 45.86 / 1.90 ms |

All PinDB updates in these trials appended 8,272 WAL bytes per changed 8-byte balance. This is 1,034× WAL amplification for the measured logical field, before tree writes and journal persistence. SQLite WAL lengths after the update trials are in the process logs. A WAL size is a logical file measure. Device write amplification, per-operation allocation counts, and per-stage CPU timings were not measured. The PinDB checkpoint interval includes WAL rotation. SQLite uses a truncating checkpoint. The storage sizes exclude journal sidecars and account for main files only. The SQLite rowid and varint representation gave it a material footprint advantage.

## Concurrent accounts

| 16,384-row workload | Throughput | p99 | p99.9 |
| --- | ---: | ---: | ---: |
| Eight readers | 8,045,255/s | 1.50 µs | 2.80 µs |
| Eight readers with eight producers | 7,554,511/s | 1.60 µs | 19.80 µs |
| Eight producers during the mixed run | 2,397/s | 3.89 ms | 3.89 ms |

Each reader executes the same 20,000-query point sequence in one snapshot. Producers collectively update 100 distinct balances. Read and write completion windows differ. These numbers describe an overlapping burst and do not represent a sustained fixed-ratio workload. SQLite concurrency was not repeated for this typed fixture.

## Product and event fixtures

Products combine an integer key, nullable variable-length name, integer price in cents, quantity and boolean status. Events use a composite `(event_type, id)` key, integer milliseconds and a BLOB of up to 512 bytes. Each fixture verifies stored fields before read timing. Batch setup uses up to 1,024 records per durable transaction. The CSV contains schema lookup, duplicate rejection, full scans, durable insert/update/delete, and table creation and rename.

| Fixture | Rows | Typed projections/s | Full scan rows/s | Seed rows/s | Mean encoded row bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Products | 16,384 | 2,016,373 | 20,330,066 | 51,104 | 37.8 |
| Events | 16,384 | 1,389,777 | 12,040,861 | 39,253 | 279.0 |
| Products | 100,000 | 1,266,167 | 15,719,563 | 42,004 | 37.8 |
| Events | 100,000 | 108,694 | 1,502,119 | 33,883 | 279.0 |
| Products | 1,000,000 | 525,621 | 14,343,313 | 40,204 | 37.8 |
| Events | 1,000,000 | 64,586 | 1,111,124 | 26,845 | 279.0 |

The timed seed totals exclude data generation and checkpoints. Projection mixes hits and misses. Full scans report rows traversed per second from three complete scans. Creation has one sample per fixture and each trial supplies two rename samples, so those timings are best read as observations. SQLite was compared on accounts only.

## Qualification

The native Windows runs passed 182 default tests, 183 direct-journal tests, 183 all-features tests, and five compile-fail lifetime doctests. Formatting and warnings-denied Clippy passed. Linux x86-64, Linux ARM64, and macOS ARM64 cross-target Clippy passed. WSL2 failed to start because its hypervisor was unavailable. Native Linux and macOS runs and physical power-loss qualification remain outstanding.

The crash matrix now restarts relational databases from cuts in bootstrap, partial WAL append, journal writes, and publication of a multi-table commit spanning several tree pages. It checks both sides of the durability boundary and checks that complete recovered transactions expose all their rows and metadata. Other tests cover the existing compact-WAL recovery, catalog and row corruption, deterministic composite-key ordering, historical schema visibility under checkpointing and purge, failed batches and savepoints, exact schema dependencies inside commit groups, and a scoped randomized reference model. No dedicated fuzz campaign ran.

No alternative row layout or separate-tree implementation was measured. The prepared-key experiment provided a small-fixture speedup without consistent large-fixture gains. Account benchmarks completed through ten million rows. The 100-million run was deferred because its ascending fixture would exceed available local disk capacity at the measured density. Relational performance under sustained mixed traffic, detailed allocation profiles, and SQLite concurrency remain unmeasured. A later same-snapshot profile attributes main-file bytes and measures ordered leaf occupancy. [Relational profile](RELATIONAL_PROFILE.md)

## Next development phase

Use the typed API as the boundary for a future SQL binder and executor. Prioritize sustained mixed traffic, targeted profiling of large-database projection and cache misses, compact catalog-aware key and row encodings, and native platform validation. Secondary indexes and stronger constraints should carry their own transactional invariant and crash-recovery tests.

[Reproduction commands](benchmarking.md#phase-10-typed-table-workload) · [Raw timings, resource samples and test logs](../benchmarks/raw/phase-10)
