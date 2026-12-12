# PinDB Product Ecosystem

> **Small footprint. Massive performance.**  
> A next-generation embedded database ecosystem by **Hive Foundry LLC**.

| Property | Details |
| --- | --- |
| Project | PinDB |
| Organization | Hive Foundry LLC |
| Primary language | Rust |
| Architecture | Embedded-first, modular, cross-platform |
| Distribution | Open source (PinDB core: MPL-2.0) |
| Document status | Product vision and proposed ecosystem |

## 1. Product vision

PinDB is a from-scratch relational database engine intended to advance beyond the limitations of traditional embedded databases while preserving the simplicity, portability, and reliability that make SQLite attractive.

The PinDB ecosystem provides a unified foundation for local data storage, secure transactions, efficient SQL execution, database administration, synchronization, and performance engineering. Applications should be able to embed PinDB without operating a separate database server or depending on a cloud service.

### Core objectives

- **Performance:** Optimize latency, throughput, memory consumption, and storage I/O for modern hardware.
- **Security:** Design for memory safety, authenticated encryption, strict input validation, and controlled resource consumption.
- **Reliability:** Provide ACID transactions, durable commits, corruption detection, and crash-safe recovery.
- **Concurrency:** Support concurrent readers and independent writers with explicit transaction isolation guarantees.
- **Simplicity:** Preserve an easy-to-integrate, local-first database experience.
- **Modularity:** Maintain clear ownership and interfaces between storage, execution, security, and tooling.
- **Compatibility:** Support familiar SQL and practical SQLite migration paths without requiring identical database file formats.
- **Independence:** Build the engine from scratch in Rust rather than forking SQLite.

## 2. Ecosystem overview

| Product | Category | Primary purpose | Proposed delivery priority |
| --- | --- | --- | --- |
| **PinDB** | Database engine | Public embedded SQL database and application API | Foundation |
| **PinCore** | Storage engine | Durable storage, indexing, transactions, and recovery | Foundation |
| **PinQuery** | Query engine | SQL compilation, optimization, and execution | Foundation |
| **PinGuard** | Security subsystem | Encryption, key management, validation, and security controls | Foundation |
| **PinSync** | Synchronization | Replication, change streams, and database synchronization | Future expansion |
| **PinStudio** | Desktop application | Visual database management, inspection, and diagnostics | Developer tooling |
| **PinBench** | Engineering toolkit | Reproducible performance benchmarks and regression detection | Foundation |
| **PinCLI** | Command-line interface | Database administration, SQL execution, and migration | Developer tooling |
| **PinCloud** | Managed service | Optional hosted database and synchronization infrastructure | Long-term exploration |

All products are planned or proposed. The names describe logical product boundaries, not necessarily separate repositories, binaries, or independently distributed packages.

## 3. Product definitions

### 3.1 PinDB — Embedded database engine

**Purpose:** Provide developers with a fast, secure, reliable, and easy-to-embed SQL database that serves as the primary alternative to SQLite within the ecosystem.

**Target users:** Application developers, game developers, systems engineers, AI application developers, and teams building local-first software.

**Responsibilities and planned capabilities:**

- Provide the public database, connection, prepared statement, and transaction APIs.
- Coordinate PinCore, PinQuery, and PinGuard behind a consistent interface.
- Support familiar relational SQL, CRUD operations, indexes, joins, constraints, and transactions.
- Offer file-backed and in-memory database modes.
- Provide configuration for memory budgets, durability, concurrency, and encryption.
- Expose diagnostics and structured errors without leaking sensitive data.
- Support practical migration from SQLite through explicit import/export tools.
- Provide native Rust integration and, over time, a stable C ABI and bindings for other languages.

**Non-goals:** Requiring a network service for local use, exposing unstable internal storage details through the public API, or promising full SQLite compatibility before it is tested.

**Success measures:** Correct SQL results, predictable resource usage, reliable recovery, competitive embedded workload performance, and straightforward application integration.

### 3.2 PinCore — Storage engine

**Purpose:** Serve as the durable, high-performance storage and transaction foundation of PinDB.

**Target users:** Primarily PinDB engine developers; potentially other systems developers if a stable standalone storage API is introduced later.

**Responsibilities and planned capabilities:**

- Own the versioned on-disk format, page allocation, record encoding, and storage metadata.
- Implement cache-aware B+ tree indexes, page caching, and efficient range scans.
- Manage database file I/O, buffering, read-ahead, and platform-specific asynchronous I/O where beneficial.
- Implement the write-ahead log, checkpoints, atomic commits, rollback, and crash recovery.
- Manage MVCC version visibility, transaction conflicts, and obsolete version reclamation.
- Provide integrity verification, consistent snapshots, and backup primitives.
- Evaluate page compression and optimized bulk loading through benchmarks.

**Product boundary:** PinCore owns physical storage and transaction durability. It does not parse SQL or define application-facing SQL semantics. It integrates with PinGuard for authenticated storage protection.

**Success measures:** No loss of acknowledged durable commits under the documented failure model, verified isolation guarantees, low I/O amplification, and competitive read/write latency and throughput.

### 3.3 PinQuery — SQL and query execution engine

**Purpose:** Transform SQL into correct, efficient execution plans and execute those plans against PinCore.

**Target users:** PinDB engine developers and developers who need transparent query performance diagnostics.

**Responsibilities and planned capabilities:**

- Implement SQL parsing, semantic binding, type checking, and planning.
- Maintain logical schema/catalog interfaces and validate SQL constraints.
- Build a cost-based optimizer using statistics and cardinality estimates.
- Support index selection, predicate pushdown, projection pruning, and join optimization.
- Use lightweight scalar execution for small queries and indexed lookups.
- Introduce vectorized, SIMD, and parallel execution when workloads benefit.
- Cache prepared plans with correct schema and configuration invalidation.
- Provide `EXPLAIN`, execution metrics, cancellation, and bounded resource usage.

**Product boundary:** PinQuery owns logical SQL execution. Physical persistence, durability, and transaction visibility remain PinCore responsibilities. PinQuery must respect PinGuard policy and resource controls.

**Success measures:** SQL correctness, plan quality, low point-query overhead, high scan and aggregation throughput, and reproducible performance across representative workloads.

### 3.4 PinGuard — Security subsystem

**Purpose:** Establish security-by-design controls throughout the database lifecycle.

**Target users:** Developers embedding PinDB in applications that require secure local storage and predictable handling of untrusted data.

**Responsibilities and planned capabilities:**

- Define authenticated encryption for database pages, WAL records, and protected temporary storage and backups.
- Manage key derivation, key identifiers, rotation, and crash-safe encryption metadata.
- Use vetted cryptographic libraries and algorithms rather than custom cryptographic primitives.
- Enforce safe file-format validation and resource limits for untrusted database files and queries.
- Provide optional connection-level capability controls and audit hooks.
- Disable untrusted native extensions by default; evaluate sandboxed extension execution separately.
- Reduce accidental exposure of credentials, encryption keys, and sensitive query data in logs and diagnostics.

**Product boundary:** PinGuard defines and implements security primitives and policies; PinDB, PinCore, and PinQuery enforce them at their respective boundaries. Security is not an optional final development phase.

**Security limitation:** An embedded database cannot fully defend decrypted data against a compromised host process or operating system. Encryption does not by itself prevent deletion or rollback of database files by an attacker with filesystem access.

**Success measures:** Validated threat model, correct cryptographic integration, safe handling of malformed files, security regression tests, and independent review before production security claims.

### 3.5 PinSync — Replication and synchronization

**Purpose:** Extend PinDB from a local embedded database into a local-first data platform that can synchronize across devices and services when needed.

**Target users:** Teams building offline-capable applications, collaborative software, multi-device experiences, and distributed services.

**Responsibilities and planned capabilities:**

- Expose durable change streams and consistent snapshot transfer.
- Support incremental synchronization rather than repeatedly copying entire database files.
- Provide authenticated and encrypted transport for replication.
- Track synchronization progress, retries, and resumable transfers.
- Define explicit replication topologies, ordering guarantees, and conflict policies.
- Provide an observable synchronization state, including lag and unresolved conflicts.
- Evaluate offline-first or multi-writer synchronization only after its consistency semantics are specified and tested.

**Product boundary:** PinSync is optional. Local PinDB transactions must not depend on network connectivity. PinSync must not silently weaken local transaction guarantees or claim distributed ACID semantics without a defined protocol.

**Success measures:** Correct convergence under supported policies, resumable synchronization, bounded overhead, and no silent data loss under tested network failures.

### 3.6 PinStudio — Visual database management application

**Purpose:** Provide a first-party graphical interface for developing, administering, inspecting, and troubleshooting PinDB databases.

**Target users:** Developers, database administrators, technical support teams, and users who prefer a graphical interface over the terminal.

**Responsibilities and planned capabilities:**

- Create, open, inspect, and manage PinDB files.
- Browse tables, indexes, schema definitions, and database metadata.
- Provide a SQL editor, query results grid, and transaction-aware data editing.
- Visualize execution plans and performance metrics.
- Expose backup, restore, migration, and integrity-check workflows.
- Support secure database unlocking and safe handling of encryption keys.
- Inspect storage utilization and, where available, synchronization health.
- Provide read-only inspection mode and confirmation for destructive operations.

**Product boundary:** PinStudio uses public PinDB APIs and supported administrative interfaces rather than directly editing database pages. It is not required to run the embedded engine.

**Success measures:** Safe and intuitive database administration, useful diagnostics, responsive interaction, and consistent results with PinCLI.

### 3.7 PinBench — Benchmarking and performance engineering suite

**Purpose:** Measure PinDB's performance objectively and prevent regressions while validating its design decisions.

**Target users:** PinDB maintainers, contributors, systems engineers, and users evaluating database performance.

**Responsibilities and planned capabilities:**

- Benchmark point lookups, range scans, inserts, updates, deletes, joins, and aggregations.
- Measure concurrent read/write workloads and transaction contention.
- Measure throughput, p50/p95/p99 latency, memory, CPU time, I/O, startup time, and storage footprint.
- Test both cold-cache and warm-cache workloads.
- Compare against SQLite and other relevant engines using equivalent operations and guarantees.
- Record hardware, OS, versions, dataset characteristics, configuration, and durability settings.
- Publish reproducible benchmark commands, raw results, and regression reports.
- Integrate appropriate benchmark subsets into continuous integration.

**Product boundary:** PinBench measures performance; it does not replace correctness, crash-recovery, isolation, fuzzing, or security testing. Those remain independent release gates.

**Success measures:** Reproducible results, useful regression detection, fair competitor comparisons, and clear identification of bottlenecks.

### 3.8 PinCLI — Command-line database toolkit

**Purpose:** Give developers and automation systems direct, scriptable access to PinDB administration and development workflows.

**Target users:** Developers, CI/CD systems, administrators, and support engineers.

**Responsibilities and planned capabilities:**

- Create and open databases and execute interactive or batch SQL.
- Display schemas, tables, indexes, configuration, and query plans.
- Run integrity checks and supported diagnostics.
- Create and restore consistent backups.
- Import and export supported data formats, including migration from SQLite.
- Support documented machine-readable output, structured errors, and reliable exit codes.
- Provide secure key input without exposing secrets in command-line arguments or shell history.
- Expose synchronization commands when PinSync becomes available.

**Proposed executable:** `pindb`

Illustrative command surface (not yet implemented):

```bash
pindb init app.pindb
pindb shell app.pindb
pindb check app.pindb
pindb backup app.pindb app-backup.pindb
pindb import --from sqlite app.sqlite --to app.pindb
```

**Product boundary:** PinCLI uses the supported engine and administrative APIs. It must not implement a second, divergent storage or SQL engine.

**Success measures:** Reliable scripting, predictable behavior, safe administrative operations, and consistent results with the public API.

### 3.9 PinCloud — Optional managed database service

**Purpose:** Explore a hosted service that makes PinDB backups, synchronization, and remote database workflows easier to operate without compromising the embedded-first identity of the project.

**Target users:** Teams that want managed infrastructure for multi-device applications or remote database access without operating their own synchronization services.

**Potential responsibilities and capabilities:**

- Managed PinSync endpoints and database lifecycle management.
- Hosted backup, retention, and restore workflows.
- Authentication, authorization, tenant isolation, and operational monitoring.
- Usage metering, quotas, and service-level policies.
- Optional remote query access through a documented service API if justified by customer needs.

**Product boundary:** PinCloud is a future commercial-service concept, not a requirement for the open-source database engine. Hosting architecture, pricing, service guarantees, licensing, and compliance requirements are not yet decided.

**Success measures:** Reliable operation, validated tenant isolation, measurable service objectives, straightforward data export, and a sustainable operating model.

## 4. How the products work together

```text
Application developers       PinCLI           PinStudio
          |                     |                 |
          +---------------------+-----------------+
                                |
                         PinDB public API
                                |
                            PinQuery
                                |
                             PinCore
                                |
                       Local database files

PinGuard: cross-cutting security controls for API, query, storage, and tooling
PinBench: benchmarks the engine and its relevant component boundaries
PinSync:  optional change streams and synchronization via supported APIs
PinCloud: optional hosted infrastructure built on supported PinDB/PinSync APIs
```

### Integration rules

- PinDB is the primary application-facing product; callers should not need to coordinate internal subsystems themselves.
- PinCore and PinQuery have explicit interfaces and must avoid circular dependencies.
- PinGuard provides security primitives and policies shared across the engine and tooling.
- PinStudio and PinCLI must use the same supported APIs and administrative semantics.
- PinSync and PinCloud must remain optional and must not introduce network dependencies into the embedded core.
- PinBench must remain usable independently of any hosted service.
- Public interfaces, on-disk formats, and network protocols must have explicit versioning and compatibility policies before being declared stable.

## 5. Proposed delivery roadmap

| Stage | Products | Exit criteria |
| --- | --- | --- |
| 1. Engineering foundation | PinCore, PinGuard, PinBench | Storage format and threat model documented; initial storage primitives, deterministic tests, and benchmark harness available |
| 2. Durable database foundation | PinCore, PinGuard, PinDB | Atomic commits, recovery, integrity validation, and documented isolation behavior tested |
| 3. Embedded SQL MVP | PinQuery, PinDB, PinCLI, PinBench | Basic relational SQL, prepared statements, indexes, and end-to-end workloads pass correctness and recovery tests |
| 4. Performance and tooling | PinDB, PinCore, PinQuery, PinGuard, PinBench, PinCLI, PinStudio | Measured optimization, administration tools, migration workflows, and security reviews advance toward release readiness |
| 5. Ecosystem expansion | PinSync | Change capture and synchronization semantics specified, implemented, and tested under network failures |
| 6. Managed services exploration | PinCloud | Product demand, architecture, security, cost model, and operational readiness validated before launch |

The roadmap is dependency-driven, not a release-date commitment. Correctness, security, and durability take precedence over benchmark targets. PinSync and PinCloud must not delay the initial embedded engine release.

## 6. Naming and distribution conventions

| Item | Proposed identifier |
| --- | --- |
| Main project and brand | PinDB |
| Organization | Hive Foundry LLC |
| Main repository | `HiveFoundry/PinDB` |
| Public Rust crate | `pindb` |
| CLI executable | `pindb` |
| Database file extension | `.pindb` |
| Website | `pindb.hivefoundry.dev` |
| Core license | Mozilla Public License 2.0 (MPL-2.0; approved for PinDB core) |

These identifiers are naming proposals, not confirmation that repositories, domains, packages, or trademarks have been registered or reserved. Licensing and distribution for separately released ecosystem components and name clearance remain open.

## 7. Shared engineering standards

Every product in the ecosystem should adhere to the following standards where applicable:

- Documented ownership, interfaces, invariants, and error behavior.
- Memory-safe Rust by default, with narrowly scoped and reviewed `unsafe` code where necessary.
- Automated unit, integration, property-based, and differential tests.
- Deterministic fault injection and crash-recovery testing for persistence paths.
- Threat modeling, fuzz testing, dependency review, and secure release practices.
- Measured performance changes with reproducible benchmark evidence.
- Cross-platform behavior validated against documented support targets.
- Clear distinction between implemented, experimental, planned, and deprecated features.

## 8. Official positioning

**PinDB — The next generation of embedded databases.**

Built from scratch in Rust. Engineered for speed, secured by design, and optimized for modern hardware.

The initial focus is a dependable, high-performance embedded database. The wider product ecosystem builds on that foundation without sacrificing its simplicity or independence.

---

**Hive Foundry LLC**  
PinDB Product Ecosystem · Planning document
