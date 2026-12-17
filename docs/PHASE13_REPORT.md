# Phase 13 report: secondary indexes and constraints

Phase 13 added native secondary indexes, index-aware planning and execution, covering scans,
`EXPLAIN`, and CHECK, UNIQUE and FOREIGN KEY constraints to PinDB. It ends at the stable
checkpoint recorded in section 9. Phase 13.5 (storage-engine write path) starts from that
checkpoint.

Hardware for every Windows number: Windows 11, Intel i9-9900K, Intel SSDPEKNW010T8 NVMe.
Linux numbers come from the boxd VM `pindb-linux` (Ubuntu 24.04.5, 4 vCPU, 16 GiB, virtual
disk) and are never compared with Windows timings. Physical power-loss testing has **not** been
run; see [PHYSICAL_DURABILITY_TESTING.md](PHYSICAL_DURABILITY_TESTING.md).

## 1. Summary

| Area | Result |
| --- | --- |
| Secondary indexes | Unique, non-unique and composite, maintained in the same transaction as the row; offline bounded build through the typed API ([INDEX_ARCHITECTURE.md](INDEX_ARCHITECTURE.md), ADR 0013) |
| SQL | `CREATE [UNIQUE] INDEX`, `DROP INDEX`, `EXPLAIN`, column and table constraints in `CREATE TABLE` |
| Planning | Deterministic rule order, no cost model ([INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md)) |
| Covering scans | SELECTs that need only index and key columns read index entries alone |
| Constraints | NOT NULL, DEFAULT, CHECK, UNIQUE, FOREIGN KEY (NO ACTION / RESTRICT, MATCH SIMPLE) ([CONSTRAINTS.md](CONSTRAINTS.md)) |
| Prepared statements | Replan automatically when a table's index set changes |
| Correctness | No open defects. Concurrent, differential, crash-recovery and fuzz qualification in section 6 |
| Performance | Covering reads match SQLite; non-covering lookups trail it about 2.3x; indexed inserts trail it about 15x (section 5) |

## 2. Commits

| Commit | Change |
| --- | --- |
| `3f34e07` | Secondary indexes in the relational layer: entry encoding, catalog format 2, transactional maintenance, unique enforcement, commit-time range checks, bounded build |
| `1aaed4e` | `CREATE [UNIQUE] INDEX`, `DROP INDEX` in PinSQL |
| `601d1fe` | Prepared statements replan when a table's index set changes |
| `9f04f7d` | Index access paths in the planner and executor |
| `662844c` | `EXPLAIN` for DML |
| `9a92bc5` | Write savepoints as an undo log (each SQL statement inside `BEGIN` was O(pending writes)) |
| `ace1bb4` | `idxbench`, `sqlite-idxbench.c`, `pinprofile batch` |
| `9904474` | Covering index scans |
| `892bdc0` | CHECK, UNIQUE and FOREIGN KEY constraints |
| `7c8feda` | Index and constraint recovery at WAL, journal and tree cuts |
| `94c8015` | Concurrent and cross-front-end constraint qualification |
| `1bed2f1` | SQLite differential with indexes and constraints |

## 3. Constraint status

| Constraint | Status |
| --- | --- |
| NOT NULL | Enforced by the engine for every write; PinSQL rejects a literal NULL at bind time and a NULL parameter before execution |
| DEFAULT | Literal constants. PinSQL fills any omitted column; the typed API fills omitted trailing columns. An explicit NULL is never replaced |
| CHECK | Typed expression stored in the descriptor, evaluated per written row; NULL passes, FALSE fails |
| UNIQUE | Constraint-flagged unique index; repeated NULLs allowed |
| FOREIGN KEY | Full primary key of the parent; NO ACTION and RESTRICT, both immediate; write skew caught at commit |

Unsupported, each rejected with `ErrorKind::Unsupported` and never silently accepted: cascading
actions, `SET NULL` / `SET DEFAULT`, deferred constraints, `ALTER TABLE` (including
`ADD/DROP CONSTRAINT`), foreign keys to non-primary UNIQUE columns, `MATCH FULL` / `PARTIAL`.
Also unsupported: indexes on REAL/DOUBLE columns (no single byte order for IEEE equality) and
`DESC` index columns.

## 4. Design decisions

* **One tree, namespaced entries.** Index entries share the B+ tree with rows, so WAL, recovery,
  MVCC, checkpoints and reclamation apply unchanged (ADR 0013).
* **Unique entries collide by key.** A unique entry with no NULL component omits the primary-key
  suffix, so two writers of the same value write the same key and first-committer-wins
  rejects the second.
* **Write skew is caught at commit.** Foreign-key children register the parent key; parent
  deletes register the referencing index range. Both are validated by the existing commit
  validator.
* **No cost model.** Access paths follow a fixed rule order; statistics and costing are Phase 14.
* **Format compatibility.** Tables without indexes or constraints are still written as
  descriptor format 1.

## 5. Performance

100,000 rows, 16 MiB cache, NVMe, borrowed-row path (`pindb_visit_ref`) against SQLite 3.43.2
([INDEX_BENCHMARKS.md](INDEX_BENCHMARKS.md)):

| Workload | PinDB | SQLite |
| --- | ---: | ---: |
| Primary-key point read | 4.7 µs | 4.0 µs |
| Unique-index point read (non-covering) | 11.2 µs | 4.9 µs |
| 16-row composite prefix (covering) | 7.6 µs | 6.3 µs |
| 32-row index range (covering) | 8.6 µs | 8.5 µs |
| 1,024-row index range (covering) | 169 µs | 176 µs |
| Insert, three indexes, per row | 91 µs | 6.0 µs |
| Durable indexed update | 1.97 ms | 0.84 ms |

Write cost is the main gap. Every key a commit stages decodes its root-to-leaf path and
re-encodes and checksums the leaf and the root, about 16 µs per key (`pinprofile batch`). That
is the Phase 13.5 target.

## 6. Qualification

| Check | Result |
| --- | --- |
| Windows, `1bed2f1` | fmt and clippy clean; 626 default, 627 all-features, 627 direct-journal tests, 0 failed; 6 doctests |
| Linux VM, `1bed2f1` | fmt and clippy clean; 624 tests per configuration, 0 failed; 6 doctests |
| Linux repeat runs | Constraint, index and crash-matrix tests 10x (pincore) and 3x (pinsql), all passing |
| Concurrent constraints | 300 rounds of 2-3 interleaved writers with savepoint and transaction rollbacks: 631 commits, 22 conflicts, no orphaned child, duplicate UNIQUE value, CHECK violation or index mismatch |
| SQL vs typed API | 800 random statements, identical outcome per statement and identical final rows |
| SQLite differential (indexed profile) | 25,000 statements, 0 mismatches (SQLite 3.40.1) |
| SQLite differential (base profile) | Phase 11 scripts regenerate byte-for-byte, 0 mismatches |
| Index differential | Indexed against unindexed PinDB on 312 queries per run, all matching |
| Crash matrix | Index create, splits, delete and re-parent recovered at every WAL, journal and tree cut; indexes match rows; constraints still enforced |
| Linux fuzzing, `1bed2f1` | `sql_exec` 900 s: 186,805,132 executions; all 15 targets at 60 s each: 615,672,223 executions; 0 panics, 0 hangs, 0 allocation failures |
| Physical power loss | Not run |

## 7. Failed and rejected experiments

* **Covering scans that change the access path.** Rejected: covering only marks a chosen path,
  so `EXPLAIN` choices stay deterministic and independent of projection.
* **A tree per index.** Rejected in ADR 0013: it would duplicate recovery and checkpoint logic.
* **Comparing differential results in primary-key order.** Index ranges return index order and
  PinSQL has no `ORDER BY`, so the indexed profile compares SELECT rows as a multiset and omits
  `LIMIT`.
* **Leaf-batched commit staging in Phase 13.** Deferred to Phase 13.5 because it changes the
  B+ tree write path.

## 8. Remaining limits

* Indexed writes about 15x slower than SQLite per row; non-covering lookups about 2.3x.
* SQL `CREATE INDEX` builds inside one transaction and can hit write limits on large tables;
  the bounded build is typed-API only.
* No `ORDER BY`, so index order is visible to queries that use index paths.
* Physical power-loss qualification pending.

## 9. Stable checkpoint

`1bed2f1` on `main`: every check in section 6 passed at that commit, except physical power loss,
which was not run.

## Raw data

[`benchmarks/raw/index-bench/`](../benchmarks/raw/index-bench/) ·
[`benchmarks/raw/sql-phase-13/differential/`](../benchmarks/raw/sql-phase-13/differential/)
