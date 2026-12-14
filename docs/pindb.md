# PinDB — Master Product & Engineering Specification

> **Small footprint. Massive performance.**  
> A from-scratch, embedded SQL database engine by **Hive Foundry LLC**.

| Field | Value |
| --- | --- |
| Product | PinDB |
| Owner / developer | Hive Foundry LLC |
| Document | `pindb.md` — master specification |
| Revision | 0.2 — architecture baseline; MPL-2.0 licensing decision recorded |
| Primary language | Rust (stable toolchain, pinned MSRV policy) |
| Product category | Embedded relational database management system |
| Primary comparison | SQLite; not a fork or a binary-file-compatible replacement |
| Companion document | [`product-eco.md`](product-eco.md) |
| Proposed repository / crate / executable | `HiveFoundry/PinDB` / `pindb` / `pindb` |
| Proposed database extension | `.pindb` |
| Approved core engine license | Mozilla Public License 2.0 (SPDX: `MPL-2.0`) |
| Copyright notice for company-owned code | Copyright © 2026 Hive Foundry LLC |
| Status | Design and implementation requirements; no completed functionality or measured speed is asserted |

## Contents

1. [Mission and product scope](#1-mission-and-product-scope)
2. [Engineering principles and requirements](#2-engineering-principles-and-requirements)
3. [Release scope and compatibility](#3-release-scope-and-compatibility)
4. [System architecture](#4-system-architecture)
5. [Repository and module ownership](#5-repository-and-module-ownership)
6. [Database file format](#6-database-file-format)
7. [Storage engine and indexes](#7-storage-engine-and-indexes)
8. [Memory, caching and I/O](#8-memory-caching-and-io)
9. [Transactions, MVCC and concurrency](#9-transactions-mvcc-and-concurrency)
10. [WAL, commit, checkpoint and recovery](#10-wal-commit-checkpoint-and-recovery)
11. [SQL language and catalog](#11-sql-language-and-catalog)
12. [Query compiler and optimizer](#12-query-compiler-and-optimizer)
13. [Execution engine and advanced optimization](#13-execution-engine-and-advanced-optimization)
14. [Security architecture](#14-security-architecture)
15. [Public APIs, errors and configuration](#15-public-apis-errors-and-configuration)
16. [Tools, ecosystem and interoperability](#16-tools-ecosystem-and-interoperability)
17. [Performance strategy and benchmarks](#17-performance-strategy-and-benchmarks)
18. [Correctness, testing and verification](#18-correctness-testing-and-verification)
19. [Platform, build and release engineering](#19-platform-build-and-release-engineering)
20. [Implementation roadmap and acceptance gates](#20-implementation-roadmap-and-acceptance-gates)
21. [Future capabilities and boundaries](#21-future-capabilities-and-boundaries)
22. [Decisions, risks and open questions](#22-decisions-risks-and-open-questions)
23. [Agent and contributor execution rules](#23-agent-and-contributor-execution-rules)
24. [Definition of done and glossary](#24-definition-of-done-and-glossary)

---

## 1. Mission and product scope

PinDB is an independent, lightweight database designed to embed directly into an application without requiring a database daemon, network connection, cloud account, or external service. It will preserve the convenience of a local database while taking advantage of modern CPU architectures, concurrency, memory management, storage devices, and security practices.

The objective is not to translate SQLite's C code into Rust. The objective is to design, implement, and validate a new database engine from first principles, using established database algorithms and original implementation work. External libraries may provide vetted cryptography, platform bindings, test infrastructure, and other narrowly defined capabilities; they must not replace the PinDB storage, transaction, SQL planning, or execution engines.

### 1.1 Target users and workloads

| Audience | Representative workloads | Design implications |
| --- | --- | --- |
| Desktop and mobile developers | Settings, local application state, offline data, local caches | Low startup latency, low idle cost, predictable memory, easy deployment |
| Game and tool developers | Asset metadata, save data, inventory, editor state | Fast point operations, batched writes, no forced background contention |
| AI application developers | Chat history, agent state, tool results, document metadata | High write/read concurrency, bounded resource usage; vector search later |
| Local-first software | Offline updates, durable local state, synchronization | Local transaction independence; change capture later |
| Systems and edge developers | Telemetry, embedded application storage, local services | Compact binaries, limited dependencies, configurable budgets |
| Backend developers | Single-host state, caches, application-specific SQL | Concurrent independent transactions, observable tail latency |

### 1.2 Product differentiation

PinDB will compete on the combination of:

- Embedded-first operation and a simple native API.
- A safe-by-default Rust implementation with clear module boundaries.
- Native authenticated encryption as a supported production feature, without requiring a proprietary extension.
- Multi-version concurrency and independent writer transactions within an owning process.
- Low-overhead point-query execution, with adaptive vectorized and parallel execution for larger queries.
- Modern, versioned physical storage and explicit durability guarantees.
- Reproducible benchmarks, deterministic crash testing, and measurable resource limits.
- Practical SQL compatibility and SQLite migration, without inheriting the SQLite file format as an architectural constraint.

Performance and security superiority are engineering goals, not claims. A workload on which SQLite is faster or simpler must be reported rather than concealed.

### 1.3 Product boundaries

PinDB is not initially a distributed database, general-purpose cloud service, analytics warehouse, vector-only search system, ORM, key-value wrapper around another database, or SQLite binary drop-in. It must work entirely offline. A stable native library and a documented local file format take priority over a network protocol or GUI.

## 2. Engineering principles and requirements

The following requirements apply to all production paths. **MUST** denotes an acceptance condition, **SHOULD** a preferred approach that can be changed with a documented rationale, and **MAY** an optional capability. These terms describe the intended contract, not the current implementation.

| ID | Requirement | Verification |
| --- | --- | --- |
| R-01 | MUST implement core engine functionality independently in Rust | Architecture and dependency review |
| R-02 | MUST provide atomic, consistent, isolated and durable transactions under documented modes | Transaction histories, model tests, crash simulation |
| R-03 | MUST never silently lose an acknowledged durable commit within the supported failure model | Fault injection and real-filesystem crash tests |
| R-04 | MUST reject malformed or incompatible database files safely | Fuzzing and compatibility fixtures |
| R-05 | MUST enforce snapshot visibility and first-committer-wins on conflicting writes for the baseline isolation mode | Model checking and concurrent history verification |
| R-06 | MUST provide bounded resource usage for hostile or expensive SQL and malformed storage | Limit, cancellation and allocation failure tests |
| R-07 | MUST protect encrypted database content across the main file, WAL and temporary persistence paths | Cryptographic integration tests, review |
| R-08 | MUST provide parameterized statements and typed value binding | Public API integration tests |
| R-09 | MUST run without a service, network connection or mandatory telemetry | Offline build/runtime integration tests |
| R-10 | MUST document SQL semantics, errors, isolation, durability and file compatibility | Documentation and conformance tests |
| R-11 | MUST provide repeatable benchmarks against equivalent configurations | PinBench workloads and raw results |
| R-12 | MUST avoid silent corruption, fake success, hidden stubs and unsupported semantic approximations | Code review, negative tests and release gates |
| R-13 | MUST expose consistent backup, integrity check and migration operations before stable release | End-to-end tooling tests |
| R-14 | SHOULD keep core startup and point-query overhead minimal | Cold startup and prepared lookup benchmarks |
| R-15 | SHOULD isolate platform-specific I/O and optional CPU features | Cross-platform CI and fallback tests |
| R-16 | MUST version externally visible formats and provide explicit upgrade behavior | Golden format fixtures and upgrade tests |

Priority order: **correctness and safety → durability and isolation → predictable performance → additional functionality**. An optimization may not weaken a guarantee without creating an explicitly selected, separately documented mode.

## 3. Release scope and compatibility

### 3.1 Release tiers

| Capability | Storage prototype | SQL MVP (alpha) | Production 1.0 target | Post-1.0 |
| --- | --- | --- | --- | --- |
| File-backed, memory-backed storage | Yes | Yes | Yes | Improve |
| B+ tree, page cache, overflow values | Yes | Yes | Yes | Optimize |
| WAL and crash recovery | Required before durable claims | Yes | Yes | Improve |
| Transactions and snapshots | Basic reference implementation | Snapshot isolation | Verified SI, explicit conflict handling | Serializable option, if validated |
| In-process concurrent writers | Experimental | Supported when validated | Required | Scale further |
| Cross-process access | Exclusive ownership | Exclusive ownership | Exclusive ownership documented | Shared multiprocess access |
| SQL CRUD, basic indexes | No | Yes | Yes | Improve |
| Joins, grouping, subqueries, constraints | No | Selected subset | Documented core relational subset | Expand dialect |
| Prepared statements and parameter binding | No | Yes | Yes | Improve |
| Native authenticated encryption | Format design | Experimental | Required, reviewed | Online rotation, advanced policies |
| Scalar execution | No | Yes | Yes | Improve |
| SIMD/vectorized and parallel execution | No | Experimental | Benchmark-gated selected operators | Expand |
| CLI / migration / backup | Internal tools | Basic CLI | Supported CLI and migration workflows | Expand |
| Rust API | Internal | Preview | Stable supported subset | Expand |
| C ABI | No | Preview optional | Target stable minimal ABI, if verified | Additional bindings |
| Vector search, FTS, columnar storage | No | No | Not release blockers | Separate specifications |
| Replication and hosted services | No | No | Not required | PinSync / PinCloud |

### 3.2 SQLite relationship

PinDB prioritizes familiar relational SQL and migration compatibility. SQLite database files cannot be opened by PinDB directly. The file format, transaction model, data typing, query plans, errors and extension APIs may differ. Compatibility claims must specify which SQL statements, functions and public API behaviors are covered by conformance tests.

A SQLite C API adapter MAY be developed as a separate compatibility layer. It must not claim ABI compatibility until signatures, lifetime rules, error behavior, and relevant semantics have been tested. Migration tooling may use an upstream SQLite library in an isolated optional tool or adapter, never as the PinDB core storage engine.

### 3.3 Initial deployment contract

The baseline supports one owning process per database file set, many connections within that process, and thread-safe engine coordination. A second independent process opening the same database receives a busy/locked error. Cross-process shared readers and writers, network filesystems, and unsafe externally copied live files are not supported initially. This is a deliberate limitation relative to SQLite and should be prominently documented. Read-only mode still honors ownership and recovery requirements.

## 4. System architecture

Phase 10 implements the native relational API over PinCore's shared tree and transaction manager. Typed rows, catalog records, and primary keys have explicit relational formats. The diagrams below also describe future SQL and product layers. [Relational architecture](RELATIONAL_ARCHITECTURE.md) · [Native API](RELATIONAL_API.md)

```text
Applications (Rust / C ABI / optional language bindings)
PinCLI                              PinStudio
      +-----------------------+--------+
                              |
                    PinDB public API / handles
                              |
                     Connection / session layer
                              |
                  PinQuery: SQL -> bound IR -> plan
                              |
                Executor: scalar / batched / parallel
                              |
             Logical storage & transaction interfaces
                              |
       PinCore: catalog persistence / MVCC / indexes / pager
                  |                         |
          Cache / memory manager       WAL / checkpoint / recovery
                  +------------+------------+
                               |
                        PinGuard codecs
                               |
                       Platform I/O + locks
                               |
                       Local filesystem / RAM

PinGuard also provides input limits, key lifecycle and policy controls.
PinBench tests each layer and the complete engine.
PinSync later consumes committed changes; PinCloud remains external.
```

### 4.1 Layer contracts

The public API handles ownership, sessions, transaction lifetimes, configuration, error translation and resource accounting. PinQuery owns SQL semantics and logical plans; it depends only on a bounded logical storage interface. PinCore owns physical data, catalog persistence, transaction visibility, index integrity, WAL and recovery. PinGuard supplies security mechanisms and policy types without depending on the higher-level engine. Core shared types must remain free of cyclic dependencies and SQL-specific implementation details where practical.

Storage operations accept a transaction or snapshot token. No query operator may bypass visibility, constraints, or resource checks by reading arbitrary pages. Administrative tools use supported engine interfaces rather than writing raw database pages.

### 4.2 Data flow

A read prepares SQL, binds typed values, validates the schema epoch, obtains a snapshot, chooses an execution plan, reads visible records through storage cursors, and returns bounded result batches. A write builds a private logical write set, checks constraints, submits to the commit coordinator, validates conflicts and current constraints, prepares a consistent physical change set, logs the change set and durable commit marker, publishes visibility, then acknowledges success.

### 4.3 Threading model

Start with a synchronous public API and a bounded internal worker model. A single-threaded configuration must be possible. A commit coordinator serializes publication and WAL ordering, not the entire transaction lifetime. Readers and writers may perform independent work concurrently. Optional parallel execution and asynchronous I/O use bounded pools or completion queues; the database must not create an unbounded thread per connection or query. Async Rust wrappers must not block an async application's executor threads inadvertently.

## 5. Repository and module ownership

Use a Cargo workspace and a single primary repository initially. Logical modules do not all need independent crates. Split crates only when dependencies, build cost, public interfaces or independent testing justify the split.

```text
pindb/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE                     # complete, unmodified MPL-2.0 license text
├── SECURITY.md
├── CONTRIBUTING.md
├── AGENTS.md
├── product-eco.md
├── pindb.md
├── crates/
│   ├── pindb/                  # public engine, database/session/statement handles
│   ├── pindb-types/            # identifiers, values, errors, traits, limits
│   ├── pincore/                # physical storage and transaction interfaces
│   │   └── src/
│   │       ├── format/         # bootstrap, page and record codecs
│   │       ├── pager/          # allocation, pins, dirty pages
│   │       ├── btree/          # node, cursor, split, merge, bulk load
│   │       ├── cache/          # page residency, eviction
│   │       ├── io/             # file, locks, memory, fault injection
│   │       ├── txn/            # snapshots, writes, validation, MVCC, GC
│   │       ├── wal/            # append, frames, checks, commit markers
│   │       ├── recovery/       # replay, checkpoint, bootstrap
│   │       └── catalog/        # durable schema records
│   ├── pinquery/               # lexer, parser, binder, IR, planner, execution
│   │   └── src/
│   │       ├── sql/
│   │       ├── bind/
│   │       ├── plan/
│   │       ├── optimize/
│   │       ├── exec/
│   │       ├── functions/
│   │       └── stats/
│   ├── pinguard/               # crypto providers, secret types, policy primitives
│   ├── pindb-ffi/              # optional C ABI, isolated unsafe boundary
│   └── pincli/                 # shell and administrative commands
├── bindings/                  # supported foreign language wrappers as needed
├── tools/
│   ├── pinbench/               # workloads, runner, result reporting
│   ├── inspector/             # offline read-only format diagnostics
│   └── migration/             # optional SQLite adapter / import-export
├── tests/
│   ├── sql/
│   ├── storage/
│   ├── transactions/
│   ├── recovery/
│   ├── compatibility/
│   └── security/
├── fuzz/
├── sim/                       # deterministic I/O, clock and scheduler
├── benches/
├── specs/                     # normative versioned format and semantics docs
├── docs/adr/                  # architectural decision records
├── examples/
└── scripts/                   # reproducible local/CI commands
```

### 5.1 Dependency graph

```text
pindb-types <- pinguard <- pincore <- pinquery
     ^            ^          ^           ^
     +------------+----------+-----------+--- pindb
                                               ^
                                    pincli / ffi / pinbench
```

Arrows point toward dependencies (read from right to left where shown). PinQuery may consume PinCore logical interfaces; PinCore never depends on PinQuery. PinGuard does not import storage or query implementation. PinBench may use internal test-only APIs in addition to the public API but cannot introduce a runtime dependency from the engine. The diagram is illustrative; the actual `cargo metadata` graph is the enforcement source.

### 5.2 Ownership and coding conventions

- Use newtypes for `PageId`, `Lsn`, `CommitTs`, `TxnId`, `TableId`, `IndexId`, and `SchemaEpoch`; avoid accidental interchange of raw integers.
- Use explicit checked arithmetic for file offsets, lengths, counts and identifiers; no unchecked casts for untrusted input.
- Encode data manually through versioned codecs; never persist Rust struct layout or pointer values.
- Prefer borrowed slices and explicit guards where lifetimes permit, but do not expose mutable page references beyond their ownership scope.
- No blanket `unsafe`; isolate FFI, platform I/O and measured SIMD implementations. Each unsafe block must state safety invariants and test coverage.
- Do not use panic for recoverable errors, corrupt input, SQL mistakes or resource exhaustion. Define panic/poisoning behavior at the database boundary.
- Prefer small, testable functions and explicit state transitions. Document lock ordering and error paths next to their invariants.

## 6. Database file format

### 6.1 Format strategy

PinDB will use its own little-endian, page-oriented, versioned binary format. The initial supported physical page size should be 8 KiB as a provisional engineering baseline; 4 KiB and 16 KiB variants must be benchmarked before the 1.0 default is finalized. Page size is immutable for a file after creation except through an explicit rewrite. Start with one implemented size to avoid multiplying recovery and testing complexity.

Do not freeze the external binary format during the alpha. A separate normative `specs/file-format-v1.md` must define byte offsets, encodings, checksum coverage, valid ranges, reserved fields, and golden fixtures before compatibility is promised.

### 6.2 File set and bootstrap

| File | Purpose |
| --- | --- |
| `app.pindb` | Main database, bootstrap slots and fixed-size page images |
| `app.pindb-wal` | Ordered WAL frames for committed and potentially incomplete transactions |
| `app.pindb-lock` | Ownership coordination, if the platform implementation requires a sidecar |
| Private temporary files | Bounded spill or maintenance files; protected for encrypted databases |

A database is one logical file set, not necessarily one physical file at all times. A live WAL must not be deleted, copied independently or treated as disposable. A clean checkpoint and supported close operation may consolidate committed data into the main file. Backups must use engine-managed snapshots.

Reserve two independently validated bootstrap/superblock slots at fixed offsets. A small bounded bootstrap envelope exposes only data required to identify the format and, if encrypted, derive or locate keys. The protected payload includes database identity, generation, page geometry, root pointers, durable checkpoint position, feature flags, and allocation/catalog metadata. Bootstrap updates use alternating slots and an explicit flush protocol. Recovery must validate each candidate and its relationship to the available WAL; never select the largest generation blindly if its dependencies are missing.

Initial file creation should be crash safe: initialize a valid file set, sync required data and directory entries where applicable, and only publish a usable database after validation. Never truncate an existing database as an implicit fallback.

### 6.3 Logical page layout

| Field | Purpose |
| --- | --- |
| Page identity and type | Validate expected location and page kind |
| Format version / flags | Decode and validate page-specific structures |
| Page LSN | Recovery ordering and idempotent replay |
| Allocation generation | Distinguish reused page identities and detect stale references |
| Slot count / free-space boundaries | Slotted-page record management |
| Page payload | B+ tree entries, catalog, overflow, freelist or other typed data |
| Integrity envelope | Noncryptographic checksum when plain; authenticated tag/nonce when encrypted |

This is a logical schema, not a fixed byte-layout declaration. Every protected field is either inside authenticated ciphertext or covered by associated data. Free space is initialized or scrubbed on serialization according to the format rules. Page images include deterministic padding in unencrypted mode where appropriate; encrypted pages must use fresh nonces.

Suggested page types: table internal/leaf, secondary index internal/leaf, overflow, allocation bitmap, catalog, version storage, and metadata. Start with only the types necessary for the chosen record layout. A file offset is derived with checked arithmetic from a validated page number and the fixed data-area offset.

### 6.4 Records and values

Use a versioned record codec containing null bitmap, type/length information, and payload. Fixed-width numeric values use defined portable encodings. Variable-size fields use bounded lengths or validated overflow references. Large BLOB/TEXT values must not require allocating their entire declared length during validation. Integer key encoding must preserve signed sort order; composite keys must preserve SQL comparison and collation rules. Do not reuse on-disk numeric encoding as an ordered-key encoding without proving ordering.

### 6.5 Integrity and compatibility

Unencrypted pages use a fast checksum such as CRC32C for accidental corruption detection, not security. Encrypted pages use AEAD authentication; optional checksums may support diagnostics but cannot substitute for the tag. Unknown required feature bits, invalid page geometry or unsupported major versions return explicit errors. Unknown optional features may only be skipped under written rules. Upgrade and downgrade policy must be tested before stable release; destructive format changes require an explicit backup and rewrite.

## 7. Storage engine and indexes

### 7.1 B+ tree baseline

Use a paged B+ tree as the primary row and index storage structure. Internal pages store separator keys and child references, leaves store ordered records or version references. The design must support point lookups, forward/reverse range scans, insert, delete, split, merge or redistribution, root growth/shrink, and consistent tree validation.

Use slotted pages to avoid moving entire large records for every insert. Begin with simple, correct binary search within nodes and a deterministic split policy. Benchmark linear search for small nodes, branchless search, prefix compression, adaptive splitting and interpolation only after a stable baseline. Leaf sibling links support scans but must be maintained atomically with tree updates and validated or safely re-seeked during concurrent structural changes.

Use bounded page latches (or an initial tree-wide structural latch for correctness), with a documented upgrade path to latch coupling and optimistic readers. Pinning prevents eviction, not concurrent mutation. A cursor may not retain an invalid raw pointer across a latch release, page reuse, or split. Store a resume key and re-seek when structural generation changes. MVCC visibility and physical page latching are separate mechanisms.

### 7.2 Row storage and indexes

The proposed baseline is a row-oriented table keyed by a stable internal row identifier, with a primary/unique index for declared keys. An internal row identifier is monotonic or otherwise safely allocated; reuse policy must be explicit. A clustered integer primary key optimization may be added after benchmarks; it must preserve defined identity semantics. No initial hidden assumption that every table has a user-provided primary key.

Secondary indexes map ordered encoded keys plus stable row IDs to MVCC-visible index entries. Unique constraints check logical keys, including documented NULL and collation semantics, not only the physical index tuple. Covering indexes may store projected values if update and visibility semantics are maintained. Every table and index change occurs in the same transaction.

### 7.3 Versioned records

PinCore maintains multiple logical row versions, including tombstones and versioned index entries, with visibility intervals tied to commit timestamps. A possible layout is a latest-version entry plus links to older committed versions in dedicated version storage; the final physical representation is decided by an ADR and validated with model tests. Readers never traverse unbounded corrupt chains; limit and validate references. The retention floor derives from the oldest active snapshot and any explicitly supported backup/change consumers. GC cannot remove a version a valid snapshot still needs.

An update that changes an indexed key closes the old index version and inserts the new one in the same atomic commit. Reads through an index revalidate row visibility where needed. GC, index rebuild and allocation changes are ordinary logged maintenance transactions, not untracked in-place mutations.

### 7.4 Allocation and large values

Use allocation metadata (bitmap or extent map) with logged state changes, reserved bootstrap pages, and validated free lists. A physical page cannot be reused while a pin, relevant physical reference or unreclaimed version can reach it. Allocation generations detect stale references but do not replace reclamation correctness. Initial free space management should favor simple deterministic allocation. Later add locality-aware extent reservation and bulk allocation if measurements justify them.

Overflow pages store large values with bounded chains, size checks, cycle detection and atomic lifecycle management. Provide streaming APIs later for values that exceed typical query memory limits. Releasing a row version must release its owned overflow data exactly once, respecting snapshots.

### 7.5 Storage interface (illustrative)

```rust
// Design sketch only; not a stable Rust API.
trait ReadView {
    fn get(&self, table: TableId, row: RowId) -> Result<Option<Row>>;
    fn scan(&self, index: IndexId, range: KeyRange) -> Result<Cursor>;
}
trait WriteView: ReadView {
    fn insert(&mut self, table: TableId, row: Row) -> Result<RowId>;
    fn update(&mut self, table: TableId, row: RowId, value: Row) -> Result<()>;
    fn delete(&mut self, table: TableId, row: RowId) -> Result<()>;
}
```

Logical operations must route through constraint and index maintenance code; internal maintenance APIs must be separately scoped. Physical page formats must not leak into PinQuery.

### 7.6 Current PinCore prototype

The implemented file format uses revision-1 8 KiB pages and generation-bearing references. Ordered appends that overflow the rightmost leaf can pack the completed left leaf near 90% occupancy. Other splits remain byte-balanced. Identical-value upserts leave the page and WAL revision untouched when they are the only mutation. [Storage format](STORAGE_FORMAT.md) · [Storage efficiency measurements](STORAGE_EFFICIENCY_ANALYSIS.md)

## 8. Memory, caching and I/O

### 8.1 Memory architecture

Establish accounting from the start: per-database budget, per-connection limits, per-query workspace, transaction write-set limits, cache residency, pinned pages, WAL staging, worker buffers and temporary allocations. Shared cache charges must not be double-counted; account for actual retained allocations and ownership. A memory limit is an engine-controlled budget, not a guarantee of total process RSS. Document allocator/runtime overhead and measure RSS separately.

Use query arenas or resettable buffers for short-lived parsing/execution state; reuse bounded page buffers; choose compact value representations and avoid per-row heap allocations in hot paths. Do not introduce a custom general-purpose allocator until measured allocation pressure justifies the complexity. Where feasible reserve memory before entering a commit critical section so allocation failures cannot leave a partially published state.

### 8.2 Page cache

Start with sharded cache metadata and a simple CLOCK or LRU baseline, whichever is easiest to validate. Separate logical page identity, physical frame lifetime, pin count, generation, and dirty/LSN state. Clean unpinned frames can be evicted; dirty committed frames may be flushed only under WAL ordering rules. Uncommitted modifications must never be flushed to main storage. Track hits, misses, evictions, pinned memory, dirty bytes, writeback latency and scan pollution.

If all candidate pages are pinned or dirty, apply bounded backpressure or return a documented resource error. Do not exceed the memory budget silently. Evaluate scan-resistant eviction and read-ahead using mixed workloads, not just sequential scans.

### 8.3 I/O abstraction

Implement a portable synchronous positioned-I/O baseline, a memory backend, and a deterministic fault-injection backend before platform acceleration. Required semantics include positioned reads/writes, short I/O handling, file sizing, durable sync, creation/rename/directory durability as applicable, file identity and exclusive locking. Abstract completions and cancellation separately from persistence guarantees.

Candidate platform paths (not requirements for MVP): Linux `io_uring`, Windows overlapped I/O/IOCP, and macOS positioned I/O with bounded worker-backed async. Each backend must pass the same ordering, short-write, failure and cancellation tests. OS page cache is the default baseline; direct I/O and memory mapping are optional experiments. Mapping untrusted or truncated files has safety implications and must not be the default. Do not assume asynchronous I/O is automatically faster for a tiny cache-resident query.

### 8.4 Write and read optimization

Batch adjacent reads, prefetch predictable scans, group commit flushes, coalesce committed page writes and control checkpoint scheduling. Avoid unnecessary data copies but preserve page ownership and cryptographic verification. No use of volatile drive cache or disabled flushes for the default durable mode. Expose I/O statistics and test write amplification across write-heavy and mixed workloads.

### 8.5 Current committed read path

The WAL tree caches validated nodes by page ID and generation. It reserves one root entry and 512 sharded data slots. A committed update invalidates its changed IDs. A point callback and leaf cursor provide borrowed access alongside the owned API. Concurrent readers can share an immutable WalTree borrow. Publication requires an exclusive borrow, and snapshots continue to own their data. [Read cache ADR](adr/0003-committed-read-cache.md) · [Read performance measurements](READ_PERFORMANCE_ANALYSIS.md)

## 9. Transactions, MVCC and concurrency

Phase 9 implements the shared PinCore key-value transaction foundation. The manager publishes one coherent group boundary, tracks active snapshots, resolves historical B+ tree pages, rebases logical writes, and validates committed write intents. Current implementation details and limits are specified in the linked documents below. The remainder of this section describes the broader relational design target.

[Transaction architecture](TRANSACTION_ARCHITECTURE.md) · [Snapshot isolation contract](TRANSACTION_ISOLATION.md) · [Public transaction API](TRANSACTION_API.md)

### 9.1 ACID contract and isolation

Default production isolation target is **snapshot isolation (SI)**, with first-committer-wins for conflicting updates. Each transaction sees a consistent committed snapshot plus its own writes; other transactions cannot see uncommitted state. SI prevents dirty reads and non-repeatable reads within the snapshot, but allows write skew across disjoint writes based on overlapping predicates. It is not serializability. A serializable mode requires a separate validated protocol, such as conservative read-set/range validation or SSI; until implemented, reject unsupported isolation requests.

Atomicity covers tables, indexes, catalog changes and allocation metadata. Consistency includes all supported constraints. Durability depends on explicit modes and the storage failure assumptions below.

### 9.2 Transaction state machine

```text
ACTIVE -> VALIDATING -> COMMITTING -> COMMITTED
   |          |            |
   |          |            +-> IN_DOUBT / database requires recovery
   |          +-> ABORTED (conflict, constraint or pre-commit failure)
   +-> ABORTED (rollback, cancel, resource error)
```

A transaction records its read snapshot, private write set, schema epoch, savepoint boundaries and required conflict/constraint metadata. Read-only transactions do not allocate write structures or WAL frames unnecessarily. New snapshots capture the latest published commit sequence. Visibility is based on committed sequence numbers rather than wall-clock timestamps. Identifiers cannot wrap silently; exhaustion is a controlled error.

Proposed visibility rule: a version is visible at snapshot `s` if `begin <= s < end`, with an infinite end for current versions. A tombstone is a visible deletion; private writes overlay committed snapshot values. Commit timestamps are assigned in publication order. Incomplete writes have no committed visibility interval. The exact representation of interval endpoints may be optimized only if semantics are preserved.

### 9.3 Writer concurrency and commit validation

Allow multiple connections to build logical write sets simultaneously. A single commit coordinator is the correctness-first mechanism for validation, physical page changes, WAL ordering and atomic publication. It is not a database-wide lock held for the duration of each transaction. Disjoint transactions may execute concurrently and can be grouped for durability; conflicting writes must abort or follow documented retry semantics.

At commit, validate expected row versions against latest committed state, revalidate unique-key reservations and foreign-key checks against the candidate commit view, and reject schema-epoch changes that invalidate the transaction. Validation includes writes accepted earlier in the same commit group. SQL statements may use private undo/savepoint records so a statement failure does not silently leave half a statement applied. Commit application replays logical write operations on the current committed physical tree rather than installing stale page copies derived from an old snapshot.

Use a conservative table/schema barrier for DDL, with a documented lock order. The coordinator serializes any remaining constraint race checks; deferred constraints are enabled only after defined semantics and tests exist. Do not automatically retry a user transaction with external side effects. The API may provide a retry helper only if the caller opts into replay of a safe closure.

### 9.4 Publication, readers and reclamation

Initial implementation may use a short global publication/read-access latch to make new physical state and the published commit sequence coherent. Readers release the latch between bounded storage operations and continue at their fixed snapshot. Later reduce contention with page-level latching and carefully validated version publication. Readers must not observe partially installed tree links or index changes as an inconsistent snapshot. No unbounded work under the publication latch.

Maintain an active snapshot registry. GC and checkpoint workers honor pinned generations and snapshots, and must be cancellable or budgeted. A long-lived snapshot can prevent version reclamation; expose oldest snapshot age, version retention, and WAL growth. Apply explicit limits/backpressure rather than deleting needed history. Baseline GC is cooperative or bounded background maintenance, not a wall-clock-based deletion policy.

### 9.5 Failure, deadlocks and cross-process semantics

Use a documented total order for acquired structural and metadata locks, avoid holding latches across slow I/O where practical, and detect or time out operations that cannot progress. Distinguish write conflict, database busy, cancellation, and I/O failure. Use OS file locks that cover the whole file set, with same-process registry protection against opening the same file twice through aliases. Validate canonical file identity and lock behavior on supported platforms. A stale sidecar file is not proof of an active lock. Forked handles are unsupported unless specifically implemented and tested.

## 10. WAL, commit, checkpoint and recovery

### 10.1 Design and failure model

Baseline: redo-only, physical full-page after-image WAL with **no-steal for uncommitted modifications**. Transactions buffer private logical changes; the coordinator stages physical after-images of affected pages. Only committed changes enter main-file writeback. This simplifies recovery at the expense of write amplification and memory. Logical/delta WAL, ARIES-style undo and more advanced page-level logging are future experiments, not mixed into the first persistence design.

Assumptions: a supported local filesystem and storage stack honor successful durability primitives and report failures; partial writes, torn writes, crashes, power loss before sync, and interrupted file operations are modeled. Hardware or OS that lies about flush completion, undetectable hardware damage, adversarial file deletion, and unsupported network filesystems are outside the durable commit guarantee. Corruption must be detected where possible and reported, not silently repaired by inventing data.

### 10.2 WAL frame protocol

Frames carry version, database ID, WAL epoch, monotonic LSN, transaction ID, bounded frame length, kind, and integrity protection. Page-image frames carry page ID, allocation generation, page LSN and after-image. A commit marker binds the transaction's complete ordered frame set (count, range, digest or authenticated equivalent) and commit sequence. A WAL generation header binds it to the correct database and starting LSN. Partial trailing frames may be ignored only when they cannot represent an acknowledged committed transaction and the recovery rules identify them as incomplete; corruption inside committed history is an error.

Plain mode checks framing and checksums. Encrypted mode authenticates frame payload and relevant headers, including binding transaction identity and order. An invalid authenticated frame is not blindly treated as a harmless tail. If the exact durable boundary cannot be established, fail closed or require explicit salvage. The normative WAL spec must define how a confirmed checkpoint and WAL truncation establish trusted replay boundaries.

### 10.3 Durable commit algorithm

```text
1. Collect eligible transactions in a bounded commit group.
2. Validate writes, schema and constraints in proposed serialization order.
3. Reserve memory, assign commit sequences and build staged physical after-images.
4. Append page-image frames and matching commit markers in WAL order.
5. Sync WAL using the selected durability mode; check the result.
6. Publish accepted changes and committed sequence atomically to new snapshots.
7. Acknowledge durable success only after required sync and publication succeed.
8. Queue committed dirty pages for checkpoint/writeback.
```

Publication after durable logging is designed to be infallible given reserved resources; if it cannot finish, mark the database as requiring recovery and treat the result as ambiguous, not a definitive rollback. A sync error or disconnect after writing a commit marker may mean the transaction committed. Return `CommitUnknown` where appropriate and require reopening/reconciliation. Acknowledgment lost after commit cannot guarantee exactly-once application behavior; applications need their own idempotency keys where required.

Commit groups process validation and page staging in order, including changes from earlier accepted transactions. If a page is touched by several transactions, WAL after-images must preserve that sequence. A transaction's commit marker must never imply durability of missing or invalid frames. Bounded group size/delay is tunable; no fixed millisecond delay should be imposed on isolated single-transaction writes without evidence.

### 10.4 Checkpoint and WAL recycling

Checkpoint selects a committed LSN cutoff under coordinator control, captures a consistent set of page images representing that cutoff (initially a conservative writer barrier is acceptable), and writes them to the main file only after corresponding WAL data is durable. Sync the main file and any required metadata. Then publish the alternate bootstrap slot with the new checkpoint LSN and sync it. Only after successful publication may WAL history no longer needed for recovery, backups or future supported consumers be recycled. WAL generation replacement/rename must obey a separately documented crash-safe protocol, including directory sync where supported. A generation must not disappear before the bootstrap referencing its successor is durably usable.

For the initial implementation, favor a simple checkpoint with a writer barrier and a complete consistent dirty-page snapshot. Never mark a checkpoint complete if a page belonging to its cutoff was overwritten or omitted without an equivalent durable image. If implementing fuzzy checkpoints later, define dirty-page recLSNs and replay start independently. Page-level LSN comparison enables idempotent redo but is not by itself proof of checkpoint consistency.

### 10.5 Recovery procedure

1. Acquire exclusive ownership and validate the bootstrap candidates and file-set identity.
2. Open or validate WAL epoch and replay start; authenticate records or verify plain checksums.
3. Identify complete transactions with valid commit markers; reject malformed committed sequences.
4. Replay committed page images in order, replacing torn or older images where valid WAL permits; skip already applied images only after validating identity, integrity and LSN.
5. Reconstruct durable catalog, allocation roots, commit counters and version metadata; verify required structures.
6. Complete a safe checkpoint if necessary, sync required files, then expose the recovered database.

Replay itself must be restartable after another crash. If a required page is corrupt with no valid recovery image, fail with corruption diagnostics and preserve the source. The read-only opener must not perform implicit writes; if recovery is required, return `RecoveryRequired` unless an explicitly supported read-only replay view exists.

### 10.6 Durability modes

| Mode | Contract | Default |
| --- | --- | --- |
| `Full` | WAL sync before successful commit acknowledgment; documented checkpoint ordering | Yes |
| `Relaxed` (future/optional) | May acknowledge commits before stable media; explicitly bounded or documented loss window | No |
| `Memory` | In-memory database; process loss discards data | Explicit only |

No `unsafe fast` flag disguised as normal operation. Benchmarks must identify mode, group commit size, transaction size and sync behavior. Unsupported modes return explicit errors.

## 11. SQL language and catalog

### 11.1 SQL compatibility profile

Define a named, versioned PinDB SQL profile. Implement a documented subset first; expand using differential tests against SQLite where semantics are deliberately shared. Reject unsupported grammar or semantics explicitly with an error and source span. Do not accept syntax that the executor silently ignores.

| Area | MVP target | Production target / later |
| --- | --- | --- |
| DDL | CREATE/DROP TABLE, CREATE/DROP INDEX | ALTER TABLE subset, views; triggers later if tested |
| DML | INSERT, SELECT, UPDATE, DELETE | Multi-row writes, UPSERT, RETURNING, INSERT FROM SELECT |
| Predicates | Comparisons, AND/OR/NOT, IS NULL, IN lists | LIKE, BETWEEN, EXISTS, subqueries, documented collations |
| Query clauses | WHERE, ORDER BY, LIMIT/OFFSET | DISTINCT, GROUP BY/HAVING, UNION/UNION ALL, CTEs |
| Joins | INNER, CROSS | LEFT, additional joins and algorithms as supported |
| Aggregation | COUNT, SUM, MIN, MAX, AVG | Expanded functions, window functions later |
| Constraints | NOT NULL, PRIMARY KEY, UNIQUE | CHECK, foreign keys with defined action subset |
| Transactions | BEGIN, COMMIT, ROLLBACK | SAVEPOINT, RELEASE, ROLLBACK TO |
| Expressions | Arithmetic, literals, casts, NULL semantics | CASE, scalar functions, datetime and JSON as separately tested |
| Diagnostics | EXPLAIN | EXPLAIN ANALYZE with safe semantics |

### 11.2 Data types and semantics

Choose explicit, predictable typing as the initial default rather than attempting to copy all SQLite affinity behavior. The proposed core runtime types are NULL, signed 64-bit INTEGER, IEEE 754 64-bit REAL, UTF-8 TEXT and arbitrary BLOB. BOOLEAN can be an explicitly defined logical type or checked integer alias; decide in the type-system ADR. DECIMAL, date/time types and unsigned/wider integers require separately defined encodings, coercions, ordering and overflow semantics. SQLite-style flexible affinity is a potential compatibility profile, not an implicit default.

Document three-valued logic, NULL comparison and ordering, NULL handling for aggregates and unique indexes, integer overflow, divide-by-zero, numeric promotion, text encoding, binary collation, identifier case handling, NaN/infinity treatment and deterministic casting. Default text collation is a versioned binary ordering; locale-aware collations require explicit semantics and index rebuild rules. A comparator used by indexes must agree with equality and ordering used by query execution.

Use parameter binding for untrusted values. Identifiers cannot be bound as values; provide safe identifier quoting or structured APIs. Bind result column metadata and types without assuming a stable output ordering unless SQL requires it. Stable results for nondeterministic operations must not be promised.

### 11.3 Catalog and schema

Maintain durable catalog tables for database metadata, tables, columns, indexes, constraints and schema versions. Use stable internal object IDs, validate name uniqueness, and track dependencies between tables, views and indexes as supported. DDL participates in transactions. Initial DDL may require a conservative schema lock; existing prepared statements must either rebind safely against the new schema epoch or return `SchemaChanged`. Never execute a plan against a stale incompatible schema.

Provide catalog inspection through supported system views or administrative APIs rather than raw internal pages. System object namespace is reserved and protected from arbitrary user modifications. `ANALYZE` or equivalent gathers bounded statistics through logged maintenance operations; optimizer stats must never affect query correctness.

### 11.4 Constraints and statement atomicity

Validate type and row constraints consistently for INSERT/UPDATE, including defaults and generated expressions only when supported. Enforce uniqueness and references with commit-time revalidation under concurrency. Foreign-key actions (restrict/no action, cascade, set null) are enabled individually after tested; recursive actions need depth/work limits and atomic rollback. Statement atomicity applies to multi-row statements. Explicit transactions remain active or abort according to a documented error-class policy; a partial failed statement must never be presented as success.

## 12. Query compiler and optimizer

### 12.1 Compilation pipeline

```text
SQL source + parameter metadata
  -> tokenizer (bounded tokens and source spans)
  -> parser (AST with bounded recursion)
  -> binder (names, scopes, parameters, types, catalog)
  -> logical relational plan
  -> semantic rewrites and cost-based alternatives
  -> physical plan (operators, access paths, resource estimates)
  -> prepared executable plan
  -> execution with snapshot and bound values
```

Build the SQL parser independently. A hand-written recursive-descent statement parser plus Pratt expression parser is the proposed baseline; limit nesting, token count and AST size. Separate syntax from name resolution and execution. The binder resolves ambiguity, aliases, correlated scopes as supported, and column references into stable IDs. Logical and physical IRs should be inspectable and testable independently. Never let parser-side code perform durable writes.

### 12.2 Optimization rules

Start with sound, easily tested rewrites: constant folding only when errors and volatility allow it, predicate pushdown respecting outer joins/NULLs, projection pruning, indexable range extraction, and simple limit pushdown where legal. Use a small cost model with estimated row counts, selectivity, page access, CPU work, memory and sorting cost. Prefer covering indexes, ordered index scans, and point seeks when they avoid materializing or sorting data.

Collect table row counts, index cardinality and optional bounded histograms. Stats may be stale; poor estimates may slow a query but cannot change results. Add bounded join order enumeration for small inner-join sets and a fallback heuristic for larger plans. Do not reorder outer joins without a proven semantic rule. Explicitly cap optimization time and plan search size to avoid denial of service.

### 12.3 Plan and statement caching

Prepared statements are the primary fast path. Cache compiled plans with bounded memory; key on SQL or a proven canonical representation, parameter signature, database/schema epoch, session semantics, relevant policy and function/collation versions. Recheck authorization and schema compatibility on execution. Never cache user data or result sets across transactions by default. Stats updates may trigger reoptimization for performance, not correctness. Use observable cache hit, invalidation and compile-time metrics.

### 12.4 Diagnostics

`EXPLAIN` returns a stable human-readable plan with access path, filters, join type, estimated rows and cost. Machine-readable explain output is versioned independently. `EXPLAIN ANALYZE` actually executes the query; default to read-only analysis and require explicit consent or a documented rollback-safe mode for writes. Include actual rows, timings, memory/spill and page I/O where available. Avoid exposing secrets or raw bound values by default.

## 13. Execution engine and advanced optimization

### 13.1 Hybrid executor

Use a simple scalar pull-based execution interface first: open operator, fetch next row or bounded batch, close/cancel. Operators must have explicit schema, state and memory ownership. Avoid a virtual call or heap allocation per value in proven hot paths; use specialized prepared kernels for primary-key lookup and small CRUD workloads. Vectorized operators use bounded batches, validity masks, selection vectors and contiguous typed columns. Batch size is tuned via PinBench, not a universal constant.

| Operator | Initial strategy | Candidate improvement |
| --- | --- | --- |
| Table/index scan | Cursor over snapshot-visible rows | Prefetch, fused filter/projection, batched decoding |
| Point lookup | Specialized scalar path | Cache-aware traversal, covering index |
| Filter/project | Typed scalar expressions | SIMD comparisons, selection masks, expression fusion |
| Join | Nested loop / indexed nested loop | Hash join, merge join, parallel partitioning |
| Sort | Bounded in-memory sort | External merge runs, top-k optimization |
| Aggregate | Scalar grouped hash / streaming | Vectorized kernels, partitioned partial aggregation |
| Mutation | Private logical write set | Batching, optimized bulk load |

Operators that exceed the query memory budget must spill via an approved bounded temp API or return a resource error; no unbounded hash maps or hidden temp files. Before external sorting/hash spill is implemented, reject workloads exceeding the limit. Spill format must preserve values, ordering and encryption policy. Temporary file cleanup after crashes must use ownership markers and safe path checks.

### 13.2 SIMD and CPU dispatch

Use portable scalar kernels as the reference. Evaluate AVX2, AVX-512 and ARM NEON for numeric comparisons, null-mask processing, aggregation, hashing, record validation and scans. Detect features at runtime or use explicitly targeted builds; unsupported CPUs must never execute unavailable instructions. Validate SIMD against scalar for boundary lengths, alignment, integer overflow, NaN and NULL cases. AVX-512 is optional; wider instructions are not automatically faster. Keep `unsafe` and architecture intrinsics confined to reviewed kernels.

### 13.3 Parallel execution

Use a bounded shared worker pool and a cost threshold to decide whether a query should run in parallel. Partition large scans or hash tables, use local aggregation and combine with deterministic semantics where required. All workers use the same snapshot, cancellation token and accounting budget. Preserve SQL ordering where specified; do not rely on worker completion order. Limit parallelism across concurrent connections to avoid oversubscription. A worker failure cancels siblings and releases all pins, allocations and temp resources. Single-thread and single-core behavior remain first-class.

### 13.4 Optimization backlog, ordered by evidence

1. Measure and remove avoidable allocations, copies, schema lookups and mutex acquisition in prepared point operations.
2. Improve cache hit rate, record encoding, index search and batched writes.
3. Reduce sync amplification through fair group commit without weakening durability.
4. Optimize large scans via batch decoding, vectorized predicates and streaming aggregation.
5. Add cost-gated joins, spill and parallelism.
6. Evaluate page compression (LZ4 and Zstandard are candidates) with explicit codec/version metadata, bounded decompression, and compression before encryption.
7. Evaluate advanced memory allocators, direct I/O, compiled expression kernels/JIT and columnar segments only if baseline profiles justify complexity.

A new fast path must preserve errors, visibility, NULL/type semantics, limits and cancellation. It must have an independent reference path for correctness comparisons.

## 14. Security architecture

### 14.1 Threat model and limits

| Threat | Required mitigation | Boundary / limitation |
| --- | --- | --- |
| Stolen database files or backups | Authenticated encryption for protected file sets | Requires encryption enabled and keys unavailable to attacker |
| Malicious or malformed file | Bounded parser, checked offsets, integrity validation, fuzzing | Plain checksums are not adversarial authentication |
| SQL injection | Parameterized interfaces, safe identifier handling | Application must not concatenate untrusted SQL |
| Resource exhaustion | Memory, SQL depth, statement, temp, worker and execution limits | OS-level limits still needed for total process isolation |
| Untrusted extensions | Disable native loading; later sandboxed extensions | A trusted native extension shares host privileges |
| Key or secret leakage | Secret wrappers, redacted logging, scoped key lifetime | Cannot guarantee protection from hostile OS/process or all memory copies |
| Tampering, replay, truncation | AEAD binding, sequence/identity checks, validated recovery | Whole-file rollback/deletion cannot be prevented locally without external trusted state |
| Concurrent access misuse | OS ownership lock, safe connection API | Unsupported filesystems or bypassed locks invalidate guarantees |
| Supply chain compromise | Dependency audits, pinned builds, signed artifacts when available | Continuous risk; review is required |

Security is a cross-cutting requirement from the first file-format prototype. PinGuard is not a final-phase wrapper. The production encrypted mode requires an explicit threat model, nonce/key lifecycle review and independent security assessment before strong claims are made.

### 14.2 Cryptographic baseline proposal

Use vetted Rust implementations of established primitives, not custom cryptography. The initial candidate is XChaCha20-Poly1305 authenticated encryption with a fresh random 192-bit nonce for every independent encryption operation, generated by the OS cryptographic RNG. RNG failure is a hard error. AES-256-GCM is a potential hardware-accelerated alternative, but only with a separately proven nonce uniqueness strategy and reviewed format. Never reuse an AEAD nonce with the same key, even across page rewrites, crashes, WAL copies, or backup restoration. Reusing an already encrypted byte image without modification is not a new encryption operation; a newly encrypted image must use a fresh nonce under the selected scheme.

Generate a random per-database data encryption key. Wrap it with a key-encryption key derived from a password (Argon2id, bounded recorded parameters and random salt) or supplied via an application key provider. Use domain-separated subkeys via a vetted KDF for distinct contexts such as main pages, WAL and protected metadata. Bind database ID, format/version, object kind, page ID or WAL position, generation and key epoch as appropriate in AEAD associated data. Bootstrap slots authenticate critical geometry and metadata after key acquisition; pre-authentication parsing is tightly bounded.

The exact cryptographic construction, nonce storage, key hierarchy, authentication coverage and error semantics require a normative `specs/encryption-v1.md` and review. Do not invent a custom MAC or use CRC as encryption authentication. Fast hashes such as BLAKE3 may be evaluated for non-AEAD integrity/digests, using a correct domain and cryptographic design.

### 14.3 Encrypted content and key lifecycle

For an encrypted database, protect all table/index data, catalog and relevant metadata, WAL frames, temporary spills, backups and diagnostic exports containing data. Necessary bootstrap framing, file sizes, timing and access patterns may remain visible; document these metadata leaks. In-memory data is necessarily available to trusted engine code. Avoid writing plaintext to swap or crash dumps where application/OS policy allows mitigation, but do not claim complete protection.

Wrong key, authentication failure or malformed crypto metadata must fail closed. Do not fall back to plaintext or attempt destructive repair. Support password rewrapping separately from data-key rotation. Initial data-key rotation may be an explicit offline copy/re-encrypt operation with a fresh key, backup and verified atomic replacement; online rotation is deferred until mixed-key recovery is specified. Keep old keys only for data generations that still require them. Use best-effort zeroization of owned secret buffers and never log keys, passwords or raw secrets.

### 14.4 Access control and execution limits

The application owns user identity and authorization. PinDB may expose connection capabilities (read-only, schema changes, writes, backup, attach, extension use), and an authorizer callback for embedding applications. Enforce capabilities at prepare and execution boundaries, including cached statements, triggers or functions where supported. They are not an OS sandbox or a multi-tenant security boundary inside a hostile host process.

Provide configurable bounds on SQL bytes, tokens, nesting, parameters, expressions, columns, row/value size, page count, open cursors, connection count, query memory, transaction write set, temp storage, worker count and snapshot lifetime where practical. Use checked arithmetic before allocation and enforce limits throughout execution. Cancellation is cooperative with documented commit-point behavior; it must not report a definite rollback after durable commit. Time budgets rely on monotonic clocks and cannot guarantee hard real-time deadlines.

### 14.5 Extensions, privacy and security operations

No dynamic native extension loading by default. Future WebAssembly extensions require a separately reviewed capability model, fuel/time/memory limits, no ambient filesystem/network access, versioned host ABI and deterministic function semantics where needed. Custom trusted Rust functions should have explicit registration, volatility and error contracts.

Default telemetry is off; local metrics must redact SQL literals, parameters, paths and secrets according to configuration. Audit logging is opt-in and can itself contain sensitive data; define retention and failure behavior. Add `SECURITY.md`, responsible disclosure policy, dependency advisories, reproducible release checks and security regression tests. Never describe PinDB as certified, audited or compliant without actual supporting evidence.

## 15. Public APIs, errors and configuration

### 15.1 Rust API design

Prefer a small, idiomatic typed API with explicit lifetimes and fallible operations. Database owns shared state; connections own session settings and transaction state; statements own plans and bindings; cursors hold snapshot and resource guards. Define `Send`/`Sync` guarantees per handle rather than making all objects universally shareable. Suggested baseline: database handle shareable across threads; individual connection/transaction/cursor used by one caller at a time. Explicit commit/rollback; dropping an active transaction aborts private writes, never silently commits.

```rust
// Proposed API shape only; these methods are not implemented yet.
use pindb::{Database, Durability, OpenOptions, Value};

fn example() -> pindb::Result<()> {
    let db = Database::open_with(
        "app.pindb",
        OpenOptions::new()
            .create_if_missing(true)
            .durability(Durability::Full)
            .memory_budget_bytes(128 * 1024 * 1024),
    )?;
    let mut conn = db.connect()?;
    conn.execute("CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, name TEXT NOT NULL)", &[])?;
    let mut tx = conn.begin()?;
    tx.execute("INSERT INTO items (id, name) VALUES (?, ?)", &[Value::Integer(1), Value::Text("example".into())])?;
    tx.commit()?;
    let mut stmt = conn.prepare("SELECT name FROM items WHERE id = ?")?;
    let mut rows = stmt.query(&[Value::Integer(1)])?;
    while let Some(row) = rows.next_row()? {
        println!("{:?}", row.get(0)?);
    }
    Ok(())
}
```

Support file and memory databases, open/create/read-only options, typed bindings, affected-row counts, result column metadata, explicit transactions/savepoints, cursor cancellation, backup and diagnostics. No implicit file creation when read-only. Plaintext vs encrypted creation/open is explicit; encrypted files require credentials and cannot be silently downgraded. Stable API naming will be finalized separately.

### 15.2 Error taxonomy

| Error class | Typical behavior |
| --- | --- |
| `SqlSyntax`, `SqlUnsupported`, `BindError`, `TypeError` | Correct query/parameters; no unintended changes |
| `ConstraintViolation` | Statement rollback or transaction abort under documented policy |
| `WriteConflict`, `Busy` | Caller may retry appropriately |
| `SchemaChanged` | Reprepare or restart transaction |
| `LimitExceeded`, `Cancelled` | Release resources; documented transaction/commit state |
| `PermissionDenied`, `InvalidKey`, `AuthenticationFailed` | Fail closed; redact secret context |
| `Corruption`, `UnsupportedFormat`, `RecoveryRequired` | Stop unsafe operation; preserve data |
| `Io`, `DiskFull` | Propagate failure; pre-commit abort or ambiguous commit depending on phase |
| `CommitUnknown` | Reopen/reconcile, do not assume abort |
| `Internal` | Report bug; poison or recover handle if invariants are uncertain |

Return stable structured error categories and optional source spans, context and retry classification. FFI maps errors to stable numeric codes and explicit ownership for messages. Avoid exposing detailed cryptographic oracle information to untrusted remote consumers. No panic may unwind across a C ABI boundary.

### 15.3 Proposed configuration baseline

| Setting | Initial default / policy |
| --- | --- |
| Durability | Full |
| Isolation | Snapshot isolation after validation; unsupported modes rejected |
| Page size | 8 KiB prototype, benchmark before freezing |
| Memory budget | 128 MiB provisional engine allocation budget; configurable |
| Query parallelism | Bounded by shared worker budget; scalar-first |
| Max SQL size / nesting | Provisional 1 MiB / 128; validate resource impact |
| Max value size | Provisional 16 MiB for materialized MVP values; larger via explicit future streaming |
| Busy timeout | Configurable, finite; initial 5 s candidate |
| WAL/checkpoint | Bounded adaptive thresholds; explicit manual checkpoint supported |
| Encryption | Available at production target; explicit creation policy and required key for encrypted opens |
| Native extensions | Disabled |
| Network / telemetry | No network required; telemetry off |
| Logging | Local structured diagnostics, secret values redacted |

These are suggested starting settings, not established defaults. Define which settings persist in format metadata, which are per-database runtime controls, and which are per connection. Reject contradictory or unsupported combinations. Tune values on low-memory and desktop/server workloads before stable release.

## 16. Tools, ecosystem and interoperability

PinCLI is the first supported operational tool; PinStudio can be developed once administrative APIs stabilize. Both must use the public engine and avoid raw page mutation. PinBench begins alongside storage engineering. PinSync and PinCloud must not become core dependencies.

```bash
# Proposed commands, not currently runnable.
pindb init app.pindb
pindb shell app.pindb
pindb exec app.pindb --sql 'SELECT COUNT(*) FROM items;'
pindb schema app.pindb
pindb check app.pindb --deep
pindb checkpoint app.pindb
pindb backup app.pindb app-backup.pindb
pindb restore app-backup.pindb restored.pindb
pindb import --from sqlite app.sqlite --to app.pindb
pindb export --from pindb app.pindb --to sqlite exported.sqlite
pindb info app.pindb --json
```

CLI exit codes and machine-readable output must be versioned; keys supplied via protected prompt or approved key-provider mechanism, not raw command-line arguments. Destructive operations require explicit options and validate target paths. Integrity checking has a fast structural mode and deep graph/index/catalog/version validation mode; it must distinguish corruption from unsupported features. Repair/salvage is a separate explicit workflow, never an automatic destructive action. Preserve source files and report every skipped object or row.

### 16.1 Backup and restore

Initial online backup can hold a bounded consistency barrier or use a pinned logical snapshot, copy a verified committed image to a new file, and validate before publication. Do not just copy the live main file while a WAL exists. Define whether backup preserves file identity, key identity and nonce state; restore or clone must avoid cryptographic nonce reuse and file-set mix-ups. Logical backups must include schema, rows, indexes/constraints definitions and supported metadata. Restore to a new destination by default; replace only through an explicit validated procedure.

### 16.2 SQLite migration

Inspect source schema and features, map supported types and constraints, copy rows in bounded transactional batches, rebuild indexes, validate counts and representative values, and report unsupported functions, triggers, collations, extensions and affinity mismatches. Never silently discard unsupported objects or coerce data lossy without explicit policy. Keep source read-only by default. Provide dry-run and migration report. Import/export compatibility is tested with fixtures, not inferred from SQL similarity.

### 16.3 Bindings and observability

Native Rust first; stable minimal C ABI next, then optional C++, Python, JavaScript/Node, .NET and other bindings. Define ABI version, opaque handles, memory ownership, thread safety, error codes, cancellation and string/binary lengths. Binding-specific packages must use supported API versions. WebAssembly and mobile are platform milestones, not initial support claims.

Expose local metrics for query compile/execute latency, cache hits/misses, allocations, page I/O, WAL bytes, sync time, checkpoint progress, commits/conflicts, oldest snapshot and version retention. Instrumentation should be low-overhead and optionally sampled. PinStudio and PinBench consume structured metrics rather than parsing human log output.

## 17. Performance strategy and benchmarks

The implemented prototype's measurements and reproducible PinBench workloads are tracked with the engine revisions. [Benchmark results](BENCHMARK_RESULTS.md) · [Optimization log](OPTIMIZATION_LOG.md)

### 17.1 Measurement rules

A claim that PinDB is faster than SQLite is only valid for a named workload and equivalent guarantees. Use a pinned competitor release, equivalent schema/indexes, identical dataset/seed, prepared statement use, transaction size, durability and comparable cache state. Compare in-process native APIs without adding unnecessary process/IPC overhead to the competitor. Record compiler and optimization settings, CPU, RAM, OS, filesystem, storage device, power state, encryption, worker count and database configuration. Publish raw machine-readable results and reproducible commands. Repeat trials and report median, variation and tail latency; label warm/cold cache accurately.

Primary competitor: SQLite. Additional comparisons: Turso for embedded SQL/concurrency, DuckDB for analytics, and redb/LMDB/RocksDB for storage-only workloads where semantics match. Do not compare a transactional SQL operation to a raw key-value operation and call it a database-wide win. Encryption-on comparisons must use comparable security guarantees or be explicitly separated.

### 17.2 Performance targets (aspirational; not measured)

Ratios below mean SQLite elapsed time divided by PinDB elapsed time for latency or PinDB throughput divided by SQLite throughput, whichever metric is specified. Aim for parity first. All stretch goals depend on validated correctness and equivalent durability.

| Workload | Baseline gate | Stretch target | Conditions |
| --- | --- | --- | --- |
| Prepared primary-key lookup | Within 10% of SQLite latency | 1.2–2x | Warm cache, same schema/index coverage |
| Small read-only transaction | Within 10% of SQLite latency | 1.2–2x | Same result and snapshot behavior |
| Single-row durable write | Competitive p95, document gap | 1–2x | Real sync, no hidden batching advantage |
| Batched inserts | At least parity target | 2–5x | Same transaction and index configuration |
| Independent concurrent writes | Correctness first, then parity | 3–10x throughput | Report conflicts, retries and completed commits |
| Range scan | At least parity target | 1.5–3x | Same projection, result materialization |
| Full scan/filter | At least parity target | 3–8x | Large dataset, vectorized path |
| Aggregation | At least parity target | 3–10x | Equivalent SQL and numeric semantics |
| Mixed read/write | Competitive throughput and p99 | 2–5x | Fixed read/write ratio and concurrency |
| Startup, memory, file size | Establish baseline and budget | At or below SQLite where practical | Report engine versus process metrics separately |

A missed stretch target is not a reason to change durability or hide results. A release performance exception must be documented with measurements and approval. Set absolute latency/throughput targets only after profiling on agreed reference hardware.

### 17.3 Benchmark matrix

- Datasets: empty/small, 100K rows, 1M rows, 10M+ rows and larger-than-RAM; seeded uniform and skewed distributions.
- Cache: warm, cold with documented cache-control procedure, constrained memory, scan pollution.
- Concurrency: 1, 2, 4, 8, 16, 32 threads or connections; independent vs hot-key contention; read-only and mixed ratios.
- Transactions: single statements, 10/100/1,000-row batches; durable and explicitly non-durable modes separated.
- Storage: NVMe, slower local storage where available, and memory backend; encrypted vs plain; index count variation.
- Metrics: ops/s, p50/p95/p99/max latency, CPU cycles/time, allocations, peak RSS, page-cache residency, bytes read/written, sync counts, WAL/checkpoint cost, file footprint, recovery time, abort and retry rate.

PinBench tracks baseline commits and uses controlled runners for performance regression checks. A provisional regression alert is >5% median throughput loss or >10% p99 increase across repeated comparable trials; investigate noise before enforcing gates. CI smoke benchmarks are not substitutes for dedicated hardware. Profiling tools may include platform profilers, flame graphs, hardware counters and allocation tracing. Do not optimize purely from microbenchmarks without end-to-end evidence.

## 18. Correctness, testing and verification

### 18.1 Testing pyramid

| Test family | Coverage |
| --- | --- |
| Unit | Codecs, checked offsets, key comparison, parser, expression logic, state transitions |
| Property | Random B+ tree operations vs reference ordered map; encode/decode; index/order equivalence |
| Integration | SQL through public API, bindings, CLI, migration, backup, constraints |
| Differential | Shared SQL subset compared with SQLite and an internal reference interpreter |
| Model/history | Snapshot isolation, conflict checks, visibility, reclamation, commit publication |
| Fault injection | Short reads/writes, sync failure, disk full, failed allocation, interrupted file creation |
| Crash simulation | Crash at each persistence boundary, repeated recovery, WAL recycle, checkpoints |
| Fuzzing | SQL parser/binder, page/WAL/bootstrap decoders, encrypted envelopes, FFI inputs |
| Concurrency stress | Long readers, hot keys, disjoint writers, schema change, cancellation, deadlocks |
| Security | Wrong keys, tampered headers/pages/WAL, nonce lifecycle, spill leakage, resource limits |
| Compatibility | Golden files, supported upgrades, unsupported flags, binding/API conformance |
| Performance | PinBench, regressions, profiling, resource ceilings |

### 18.2 Deterministic simulation

Build an injectable I/O abstraction with a virtual durable/volatile file model, scheduler hooks, reproducible seeded randomness and monotonic test clock. Model writes becoming durable only at permitted points; allow reordering, torn writes, lost unsynced data, short writes and interrupted sync within the defined filesystem contract. Crash at each relevant persistence boundary and reopen from the durable state. Use a reference committed-state oracle; acknowledged full-durable commits must always survive, aborted transactions must not become visible, ambiguous commits may survive or not but never partially. Minimize failing seeds and preserve them as regression fixtures.

Model the allowed snapshot isolation histories, including a write-skew example that is legal under SI and must not be advertised as serializable. Test uniqueness and referential constraints under concurrent commits, row and index visibility equivalence, old snapshots across splits and GC, and transaction states around cancellation. Use a concurrency model checker or controlled scheduler for reduced cases, plus native stress tests for the real locking implementation.

### 18.3 Required invariants

- Every reachable page has a valid type, identity, generation and integrity envelope; references are in bounds and acyclic where required.
- Allocated and free page sets do not overlap; no reachable page is freed or reused prematurely.
- B+ tree keys follow the comparator, separators bound children, and every reachable row/index entry belongs to the correct object.
- Each committed snapshot sees at most one visible current version of a logical row, and index visibility matches row visibility.
- Constraints hold in each committed view, within documented semantics.
- Every published durable commit has a valid durable WAL or a valid checkpoint covering it.
- Recovery is idempotent and never returns a silently partial transaction.
- Authenticated data is verified before interpretation; malformed untrusted input does not panic, overrun or cause unbounded allocation.
- Cancellation, errors and rollback release pins, reservations, locks and accounted memory.

### 18.4 Test release gates

Run deterministic simulations, native crash/reopen tests on supported filesystems, randomized transaction histories, fuzz corpora and all conformance suites before stable release. Require no known unresolved critical/high-severity data-loss, isolation or security defects. Record coverage and known limitations instead of relying on an arbitrary percentage. Use Miri where appropriate, sanitizers for native/FFI paths, and audited unsafe reviews. Independent storage/recovery and cryptographic review are required for production claims. No amount of testing proves all failures impossible; publish the supported failure model.

## 19. Platform, build and release engineering

### 19.1 Platform targets

| Platform | Priority | Initial scope |
| --- | --- | --- |
| Linux x86-64 | Tier 1 target | Local filesystem, Rust and CLI |
| Windows x86-64 | Tier 1 target | Native file I/O, durable sync and lock tests |
| macOS ARM64 | Tier 1 target | Native I/O, ARM kernels where proven |
| Linux ARM64 / macOS x86-64 | Tier 2 target | Portable baseline and CI as available |
| iOS / Android | Future | Packaging, sandbox paths, lifecycle and durability tests |
| WebAssembly | Future | Separate virtual storage and concurrency/durability contract |

Actual support is based on passing CI and documented filesystem tests, not compilation alone. Support local filesystems first; reject or document unsupported file storage environments. Do not assume platform flush/locking semantics are identical.

### 19.2 Build and dependency policy

Use Cargo workspace, stable Rust, pinned toolchain and lockfile for application/CI builds. Establish MSRV before stable release. Default features should be small and portable; optional crypto providers, compression, SIMD, platform I/O, FFI and migration dependencies need documented feature combinations. Core production paths must not link another SQL/storage engine. Evaluate license, maintenance, transitive dependencies, unsafe exposure and performance before adopting crates. Crypto and OS bindings are exceptions to the from-scratch engine rule, not reasons to implement unsafe equivalents ourselves.

CI stages: format/lint, dependency/license/advisory checks, unit/integration tests, feature matrix, cross-platform builds and tests, simulation seeds, fuzz smoke tests, documentation and benchmark smoke runs. Dedicated runners handle long fuzzing, real crash tests and benchmark comparisons. Build signed or verifiable releases, checksums, SBOM and provenance when release infrastructure supports them. Document security update and release support policy.

### 19.3 Versioning and compatibility

Use semantic versioning for supported public APIs after stability commitment. SQL profile, binary file format, WAL format and FFI ABI have independent explicit versioning. Experimental formats may break before 1.0 with migration warnings. Once stable, open older supported files via tested migration paths or reject without modifying them. Newer unsupported required features must not trigger implicit downgrade. Release notes include compatibility, security, migration and performance changes. The core engine license is approved as MPL-2.0. Distribution names and trademark/package/domain clearance remain subject to final verification.

### 19.4 Licensing, ownership and distribution

**Decision:** Hive Foundry LLC has selected the Mozilla Public License 2.0 (`MPL-2.0`) for the PinDB core engine, including its first-party storage, query and security engine source (PinCore, PinQuery and PinGuard) as integrated into PinDB. The objective is to permit commercial adoption and proprietary application embedding while preserving file-level openness for distributed covered code. Licensing of separately released ecosystem tools, services, SDKs and commercial products remains to be decided individually; this specification does not relicense third-party code or other products.

MPL-2.0 permits commercial use, modification and distribution, including as part of a larger proprietary application. When covered source is distributed, it must be available under MPL-2.0; when covered executable code is distributed, recipients must be informed how to obtain the corresponding covered source. Separate proprietary files may remain under other terms, subject to the license. Private internal modifications and hosted-only operation generally do not trigger source distribution obligations. The license includes a defined patent grant and termination provisions, but does not grant general rights to the PinDB brand. The official license controls in all cases.

Repository and release requirements:

- Place the complete, unmodified MPL-2.0 text in the root `LICENSE` file. Use the official Exhibit A notice, or an appropriate SPDX notice as described by Mozilla, on first-party covered source files. Preserve existing third-party notices and license boundaries.
- Set the workspace package license to `MPL-2.0` and inherit it in first-party core crates. Review any crate with different terms separately instead of overriding its license metadata.
- Identify Hive Foundry LLC as the copyright holder of code it owns; retain other contributors' copyright notices and obtain sufficient rights before accepting or relicensing contributions. A CLA and any alternative commercial license are separate policy decisions, not automatic consequences of MPL-2.0.
- CI must check dependency licenses, required notices and package metadata. Release packaging must include applicable licenses and provide a documented way for recipients to obtain the covered source for the distributed version.
- Do not assume that a new license can revoke rights already granted on previously distributed versions. Obtain legal review before commercial dual licensing or changing the licensing policy.

```toml
[workspace.package]
authors = ["Hive Foundry LLC"]
license = "MPL-2.0"

# In each first-party core crate's Cargo.toml:
[package]
license.workspace = true
```

References: [Official MPL-2.0 license](https://www.mozilla.org/en-US/MPL/2.0/) and [Mozilla MPL-2.0 FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). This section is an engineering compliance policy, not a substitute for the license text or legal review.

## 20. Implementation roadmap and acceptance gates

Progress is dependency-driven, not a calendar promise. Each stage must leave a runnable, testable system. Do not work on advanced ecosystem components at the expense of storage correctness.

| Stage | Deliverables | Exit gate |
| --- | --- | --- |
| 0 — Specification | Workspace skeleton; MPL-2.0 license and crate metadata; ADRs for format, storage, MVCC, WAL, SQL profile, crypto, I/O and test model | Explicit invariants, dependency graph and supported failure model reviewed; license notices and dependency policy in place |
| 1 — Storage primitives | Checked codecs, page manager, memory/file/simulated I/O, allocation, B+ tree, reference oracle | Random insert/delete/scan/split/merge and corrupt-input tests pass; storage-only benchmark baseline |
| 2 — Durable storage | WAL, commit markers, checkpoint, recovery, exclusive file ownership | No acknowledged durable commit loss in defined simulation matrix; restartable recovery; no uncommitted main-file writes |
| 3 — Transactions | Private write sets, snapshots, versioned indexes, conflict validation, GC, savepoints as planned | SI model/history tests, constraint races, old snapshots, disjoint/hot-key workloads pass |
| 4 — SQL MVP | Parser, binder, catalog, typed values, CRUD, prepared statements, scalar executor, basic CLI | End-to-end SQL tests, supported SQLite differential subset and migration smoke test pass |
| 5 — Security and administration | Reviewed encrypted storage/WAL/temp, limits, key lifecycle, integrity checks, backup/restore | Crypto vectors, tamper/nonce/rotation tests, resource fuzzing, backup restore and review gates pass |
| 6 — Performance and SQL expansion | PinBench full matrix, profiling, optimizer, joins/aggregation, targeted SIMD/parallel paths | Reproducible benchmark report, reference equivalence and no hidden durability trade-offs |
| 7 — Beta / stable release | Compatibility fixtures, API docs, stable file/ABI subset, cross-platform CI, security review | All release gates, explicit limitations, versioning and migration policy approved |
| 8 — Expansion | PinStudio, additional bindings, PinSync, optional vector/FTS/columnar work | Separate product specifications, no regressions to embedded engine |

Security, fault injection and resource accounting begin at stage 0/1 even though full encrypted storage and admin features are delivered later. If storage architecture cannot satisfy encryption/recovery simultaneously, resolve that before stabilizing the format.

### 20.1 First engineering sprint (implementation order)

1. Initialize workspace and crate boundaries; add `README.md`, CI skeleton and `specs/` directory.
2. Write ADRs: page geometry/identity, record encoding, I/O semantics, ownership lock, transaction model, WAL/checkpoint protocol, security model, SQL typing and limits.
3. Implement typed IDs, structured errors, checked codec utilities and deterministic virtual I/O model.
4. Implement fixed-size page codec and validation; add golden bytes and malformed-page property tests.
5. Implement memory-backed allocator/pager, slotted leaf pages and reference ordered-map tests.
6. Extend B+ tree with internal nodes, root splits, deletion, ordered cursors and tree validator.
7. Add file backend with exclusive locking and fault tests; do not market it as durable until WAL/recovery passes.
8. Introduce WAL/commit/recovery and snapshot model in separate, reviewable increments.
9. Establish PinBench baseline for point/range operations and document measured bottlenecks.

The first milestone is a correct storage foundation, not a GUI, a parser demo, or an unverified benchmark claim.

## 21. Future capabilities and boundaries

| Capability | Proposed direction | Prerequisite / non-goal |
| --- | --- | --- |
| Serializable isolation | Conservative validation or SSI | Separate model and history tests; SI is not enough |
| Cross-process concurrency | Shared locking/recovery architecture | Platform protocols; not simply removing exclusive lock |
| Native vector search | Exact search then ANN index (e.g. HNSW candidate) | Distance semantics, transactional visibility, memory/recall benchmarks |
| Full-text search | Transactional inverted index | Tokenizer/versioning, index maintenance, ranking semantics |
| Columnar tables | Opt-in analytical layout | Format, mutation and snapshot semantics; no blanket replacement of row store |
| Compression | Optional per-page/segment codecs | Bounded decompression and measured space/CPU trade-offs |
| Time travel | Retention-aware historical reads | Explicit retention guarantees beyond active snapshots |
| Branching / snapshots | Copy-on-write or logical branch strategy | Ownership, storage and key lifecycle; no implicit zero-copy promise |
| Live queries / CDC | Committed change feeds | Durable ordering, lag and retention policies |
| PinSync | Optional replication and local-first synchronization | Defined topology, conflicts, ordering and network failure tests |
| PinStudio | Visual management, plans and integrity inspection | Stable supported administrative APIs |
| PinCloud | Optional managed backup/sync/remote service | Separate service/security/cost model, never required for local use |
| Wasm extensions / embedded wasm | Sandboxed plugins or alternate target | Distinct threat model and platform persistence guarantees |

A feature is not a priority just because another database has it. Require a workload, design proposal, correctness tests and performance/maintenance budget. See `product-eco.md` for product-level ownership and purpose.

## 22. Decisions, risks and open questions

### 22.1 Proposed architecture decisions requiring ADR approval

| ID | Decision / provisional baseline | Rationale / trade-off |
| --- | --- | --- |
| ADR-001 | Rust workspace, independent engine, embedded-first | Clear ownership; avoids inheriting existing engine architecture |
| ADR-002 | New binary format, SQLite migration rather than binary compatibility | Freedom to redesign; migration friction |
| ADR-003 | 8 KiB prototype pages, row B+ tree | Simple storage baseline; must benchmark alternate sizes |
| ADR-004 | Redo-only full-page WAL, no-steal uncommitted data | Simpler recovery; potentially higher write amplification |
| ADR-005 | SI, private write sets, serialized commit coordinator | Concurrent work with ordered publication; coordinator may bottleneck |
| ADR-006 | One owning process initially | Reduces crash/locking complexity; less flexible than SQLite |
| ADR-007 | Strict, documented typing profile | Predictable semantics; SQLite affinity compatibility needs migration handling |
| ADR-008 | Scalar-first executor, batch/SIMD/parallel on evidence | Low overhead for embedded queries; analytical gains arrive incrementally |
| ADR-009 | XChaCha20-Poly1305 candidate, vetted crypto, explicit encrypted mode | Security-focused; exact construction requires review |
| ADR-010 | Synchronous I/O baseline, optional platform accelerators | Portability and testability; async benefits must be measured |
| ADR-011 | MPL-2.0 for core engine (approved); native Rust API first (proposed) | File-level copyleft with commercial embedding; licensing compliance and brand clearance remain required |

### 22.2 Risk register

| Risk | Consequence | Mitigation |
| --- | --- | --- |
| Crash recovery protocol ambiguity | Silent data loss or false success | Normative WAL/checkpoint spec, fault model, exhaustive small-state simulation, review |
| MVCC complexity and index visibility errors | Incorrect SQL results / isolation violations | Reference model, versioned indexes, conservative latching, history tests |
| Global commit coordinator bottleneck | Poor independent-writer scaling | Measure grouping, stage cost and latch contention; redesign only with validated protocol |
| Full-page WAL write amplification | Increased latency and storage wear | Measure, coalesce checkpoints, evaluate delta logging later |
| Long snapshots | Unbounded version retention | Active registry, limits, observability, backpressure |
| Encryption nonce/key management errors | Confidentiality/integrity failure | Vetted construction, fresh randomness, independent review, failure tests |
| SQLite compatibility gaps | Adoption friction | Explicit SQL matrix, migration reports, adapter only when tested |
| Overengineering before baseline | Slow progress, fragile code | Stage gates, minimal components, reject unmeasured complexity |
| Unsupported filesystems/platforms | Lock or flush semantics invalid | Strict support policy, platform tests, clear errors |
| Benchmark bias | Misleading product claims | Equal guarantees, reproducible raw results, disclose all regressions |
| Naming / licensing compliance incomplete | Distribution or legal risk | Final trademark, package and domain review; verify MPL-2.0 notices, dependency terms and distribution compliance before launch |

### 22.3 Open technical questions

The exact on-disk byte offsets, root metadata placement, version chain representation, free-page lifecycle, WAL generation transition protocol and durable boundary validation remain to be specified. The chosen checkpoint and commit design must be proven coherent under torn writes and ambiguous sync failures. Strict SQL typing, primary-key clustering, collation/NaN semantics and constraint scope need formal profiles. Crypto library selection, encryption default policy, KDF parameters, key provider interface and rotation workflow require review. Memory defaults, page size, commit grouping and worker counts are benchmark inputs, not final decisions. Whether 1.0 requires a stable C ABI or only Rust API remains a release decision. Final brand clearance, repo/domain/package registration, contributor agreement policy, other ecosystem product licenses and supported OS/filesystem matrix remain open. The PinDB core engine license is settled as MPL-2.0; implementation and compliance review remain outstanding.

## 23. Agent and contributor execution rules

This specification is the master direction for implementation agents and maintainers. Subsystem specs and accepted ADRs refine it; if they conflict, surface the conflict and update the relevant document rather than silently selecting a different architecture.

- Preserve MPL-2.0 licensing, source notices and third-party license boundaries. Do not introduce incompatible dependencies or change license terms without explicit approval.
- Inspect the repository and existing tests before creating new implementations. Reuse appropriate internal abstractions; do not duplicate the storage, SQL or transaction engine.
- Implement one coherent milestone at a time. Start with the simplest correct path and define invariants before optimization.
- Never wrap SQLite, DuckDB or another existing database as the hidden PinDB core. Optional migration/reference tools are isolated and explicitly labeled.
- Do not introduce placeholder success, mock durability, ignored SQL clauses, disabled constraints, silent error swallowing, fake benchmark output or unimplemented features presented as working.
- Do not bypass fsync, authentication, validation, isolation, or memory accounting to improve benchmark scores. Experimental modes must be explicit and documented.
- Add tests alongside each change, including negative and failure paths. Persistence changes require deterministic crash tests; unsafe and crypto changes require extra review.
- Record architecture changes as ADRs with alternatives, rationale, invariants, test plan and rollback/migration implications.
- Profile first. Include before/after results and equivalent settings for performance changes; preserve scalar/reference implementations where useful.
- Keep code modular, documented and portable. Platform acceleration must have a tested fallback.
- End each milestone with actual command results, passing/failing tests, known limitations and the next dependency. Never fabricate completed work or claim a feature is production-ready without evidence.

Suggested future specifications: `specs/file-format-v1.md`, `specs/wal-recovery.md`, `specs/mvcc.md`, `specs/btree.md`, `specs/sql-profile.md`, `specs/encryption-v1.md`, `specs/io-contract.md`, `specs/public-api.md`, `specs/benchmark-protocol.md`. Each should be independently reviewable and linked to the relevant requirements in this document.

## 24. Definition of done and glossary

### 24.1 Stable embedded engine definition of done

PinDB 1.0 may be declared production-ready only after the agreed SQL subset, public API, storage format, transaction isolation and durability behavior are documented and tested; the supported platform/filesystem matrix passes; encryption and recovery receive appropriate review; migration, backup and integrity tools are operational; benchmark results are reproducible; critical known defects are resolved; and release artifacts, MPL-2.0 compliance, name clearance and support policy are approved. Future features remain explicitly labeled as such.

| Term | Definition |
| --- | --- |
| ACID | Atomicity, consistency, isolation and durability under the documented transaction contract |
| AEAD | Authenticated encryption with associated data |
| B+ tree | Ordered paged tree with records or references at leaves |
| MVCC | Multi-version concurrency control; snapshot-visible logical versions |
| SI | Snapshot isolation; permits write skew and is not full serializability |
| WAL | Write-ahead log, persisted before dependent main-file changes |
| LSN | Log sequence number identifying recovery order |
| Checkpoint | Durable publication of main-file state covering a defined WAL prefix |
| No-steal | Uncommitted transaction modifications cannot be written to main storage |
| GC | Garbage collection of obsolete versions/pages after safe reclamation |
| FFI / ABI | Foreign function interface / application binary interface |
| SIMD | Single instruction, multiple data; optional vector computation acceleration |
| ADR | Architecture decision record |
| CommitUnknown | A transaction outcome that cannot be reported as definitively aborted or committed to the caller without reconciliation |

---

**PinDB — Small footprint. Massive performance.**  
**Hive Foundry LLC** · Master product and engineering specification · Proposed baseline

## Appendix. Phase 7–8 implementation checkpoint

PinCore now supports an explicit committed-node pool budget, per-set single-flight loads, positional page reads and portable or hardware CRC32C. The experimental WAL writer uses bounded patches anchored to complete images in the replay suffix. The existing page layout and default WAL encoding remain the compatibility baseline. [Buffer pool](BUFFER_POOL_ARCHITECTURE.md) · [Hardware acceleration](HARDWARE_ACCELERATION.md) · [WAL architecture](WAL_ARCHITECTURE.md)

The next storage increment should measure scan admission under mixed access, isolate per-group tail phases, and validate bounded dirty-page retention or random multipage compaction before changing checkpoint publication. [Phase benchmarks](BENCHMARK_RESULTS.md#phase-78-storage-infrastructure-results)
