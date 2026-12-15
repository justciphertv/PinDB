# Phase 10 relational foundation audit

Date: 2026-12-13. Revision audited: `65ed75d` plus the descriptor cache, decoder fuzzing and audit follow-up tests committed together with this document.

The audit was a code read of `crates/pincore/src/relational/*`, `database.rs` and `wal_tree/crash_matrix.rs`, followed by new regression tests for each test gap it found. The code read does not replace physical power-loss testing or runtime validation on Linux and macOS.

## Verdict

**No critical correctness issue was found.** The audit found no data loss, silent corruption, wrong query results or silent loss of acknowledged commits. One minor bug was fixed: write-limit accounting counted a key twice. Three major gaps remain. None of them returns wrong data, but each needs a decision before or early in SQL work (see [Open major items](#open-major-items)).

Phase 10 is **accepted for engineering use** as the base for the Phase 11 SQL frontend, with the conditions listed below.

## Status by area

| Area | Status | Evidence |
| --- | --- | --- |
| Persistent catalog (create, open, META, identity, ID sequence) | Implemented | `catalog_bootstrap_reopens_and_does_not_reinitialize_raw_storage`, crash matrix bootstrap cuts |
| Native types | Implemented. Floats are rejected as keys, integer casts are checked, identifiers are validated | `type_and_row_contract`, `malformed_rows_and_native_values` |
| Binary row encoding (formats 1 and 2) | Implemented. Size, format, version, reserved-bit, NULL and offset checks; whole payload must be consumed | Row tests in `relational/tests.rs`, `row` fuzz target |
| Borrowed row access | Implemented. Compile-fail doctests prevent borrows from escaping | `inline_i64_lookup_matches_prepared_keys_at_signed_boundaries`, doctests |
| Typed CRUD | Implemented | Integration tests plus the new DuplicateKey and NotFound tests |
| Composite primary keys | Encoding is order-preserving and prefix-free. **Leading-prefix scan bounds are missing** | `composite_keys_preserve_tuple_order_and_namespace_boundaries`, `primary_key` fuzz target |
| Transactional DDL and savepoints | Implemented | `savepoints_and_failed_batches_leave_no_partial_changes`, DDL tests |
| Schema versioning | Implemented (add column only) | `packed_rows_follow_schema_evolution` |
| Concurrent DDL/DML conflict detection | Implemented. DML records the table descriptor as a commit-time dependency; DDL writes it | `concurrent_ddl_and_dml_preserve_historical_schema` plus new DDL-vs-DDL and DML-before-DDL tests |
| Constraint enforcement | NOT NULL, primary key uniqueness, types, defaults and size limits implemented. UNIQUE, CHECK and foreign keys are future work, as documented | `CONSTRAINTS.md` |
| Historical schema visibility | Implemented. Each snapshot decodes its own catalog; the descriptor cache is validated by exact bytes | `concurrent_ddl_and_dml_preserve_historical_schema`, descriptor cache tests |
| Crash recovery | Implemented through the shared WAL, with modeled cuts | `relational_catalog_and_rows_recover_at_wal_and_publication_cuts` |
| Storage-format compatibility | META, descriptor and row format bytes are checked; format 1 rows are always readable | `damaged_catalog_records_are_reported_on_open` plus new unknown-format tests |

## Fixed during the audit

- **Write-limit double count.** `WriteTransaction::apply` counted a table's descriptor key twice when the same transaction both changed and used that table (for example `add_column` followed by `insert`). The transaction could hit `WriteLimit` one key early. Conflict detection was unaffected. A regression test now covers it.
- **Test gaps closed:** update onto an occupied key, update of a missing row, single-row insert of a duplicate key, DDL-vs-DDL on one table, DML committed before a concurrent DDL, unknown row format byte, unknown descriptor format byte, and both database identity mismatch paths.

## Open major items

1. **Composite-key prefix scans.** Scan bounds must be complete key tuples; a partial tuple returns `FieldCount`. A SQL planner can't serve `WHERE a = ?` on the leading column of a composite key with a range scan. This is the first Phase 11 task, ahead of the planner.
2. **Resolved: interrupted bootstrap is completed by `RelationalDatabase::open_completing_bootstrap`.** A crash inside `RelationalDatabase::create` leaves a tree with no keys. The new entry point repairs the torn tail, then commits the same bootstrap as `create`. It never converts a non-empty raw database, and plain `open` stays strict. Covered by `interrupted_relational_bootstrap_completes_at_every_wal_cut` and the `open_completing_bootstrap` integration tests.
3. **Resolved: the raw key-value API cannot write relational keys.** On a relational database, raw `put`/`delete` return `DatabaseError::ReservedKey` for catalog tags 0-4 and row tag 0x20, and the META key is refused on every database; raw reads remain allowed. Covered by `raw_api_cannot_overwrite_catalog_records` and `reserved_keys_are_rejected_on_every_raw_write_method`.

## Minor items

- `verify()` checks the META record and the `public` schema only; it doesn't scan table descriptors.
- Identity mismatches are reported two ways. A WAL whose `WalStart` identity differs from the tree is rejected by storage first, as `Storage(Corruption("tree and WAL binding mismatch"))`. A stored META identity that disagrees with a matching WAL binding is reported as `Corrupt("catalog database identity")`. Two new tests pin both paths; a dedicated error variant would be clearer.
- Read-only dependencies are not validated (no serializable snapshot isolation). Write skew is possible and documented in ADR 0011 and `CONSTRAINTS.md`.
- `KEY_ENCODING.md` says keys are scoped to the database identity. The identity is carried by the `PrimaryKey` wrapper and checked on use, not stored in the key bytes.
- Savepoints clone the whole write overlay, which is O(n) per savepoint.
- Crash coverage has no add-column-only cut and no cut partway through `purge_dropped`.

## Not covered by this audit

- Physical power-loss testing on real devices.
- Runtime test suites on Linux and macOS. Only cross-target Clippy has run there.
- Fuzzing beyond the campaign recorded in [FUZZING.md](FUZZING.md).
