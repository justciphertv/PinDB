# Relational constraints

Every constraint is enforced by `pincore` as rows are written, so the typed API
(`RelationalWrite`, `WriteTable`), PinSQL statements and prepared statements share one
implementation. Constraints are declared with the table (`RelationalWrite::create_table_with`
or SQL `CREATE TABLE`); there is no `ALTER TABLE ... ADD CONSTRAINT`.

| Constraint | Enforcement |
| --- | --- |
| Primary-key shape and type | Full, typed, ordered key components |
| Primary-key uniqueness | One physical key per logical row; duplicate inserts fail locally and concurrent same-key writes conflict |
| NOT NULL | Validation before staging, checked in row framing |
| Type and column count | Exact declared types; excess fields rejected |
| Defaults | Constant literal defaults. PinSQL fills any omitted column, in any position; the typed API fills omitted trailing columns. An omitted nullable column without a default becomes NULL; an explicit NULL is never replaced |
| UNIQUE | A unique constraint index; see [UNIQUE_CONSTRAINTS.md](UNIQUE_CONSTRAINTS.md) |
| CHECK | A stored typed expression evaluated against every written row |
| FOREIGN KEY | Referenced row required on child writes; referencing rows block parent deletes and key changes |
| Size | PinCore limits apply to the encoded key, row, and catalog record |
| DDL versus DML | Commit-time validation of the descriptor dependency |

Upsert replaces the full row or inserts it if absent. Update requires the old row. A primary-key
move stages old-key deletion and new-key insertion atomically and rejects an occupied
destination. Batch insertion and same-key batch update validate the complete batch before
staging changes. Duplicate input keys fail even for batch update.

Errors: `CheckViolation(name)`, `UniqueViolation(index)`, `ForeignKeyViolation(name)`,
`NullRequired`, `DuplicateKey`, and, from CHECK evaluation, `DivisionByZero` and
`IntegerOverflow`. PinSQL reports them as `ErrorKind::Engine` (division by zero as
`ErrorKind::DivisionByZero`) with the engine error available from `Error::engine_error`.

## Order of checks

For each written row: types and NOT NULL (while encoding), CHECK, primary-key uniqueness, UNIQUE
indexes, then foreign keys (child side, then parent side). A failure leaves the transaction's
overlay untouched; inside a savepoint (every SQL statement in `BEGIN`) the whole statement is
undone, including the commit-time dependencies it registered.

## CHECK

A `CheckExpr` is a typed expression tree over the row: literals, columns, `NOT`, negation,
lossless widening, `IS [NOT] NULL` and the binary operators of the dialect (`AND OR = <> < <=
> >= || + - * / %`). It is type-checked when the table is created and again when a descriptor
is decoded, so evaluation cannot meet an operand of the wrong type. Depth is bounded by
`MAX_CHECK_DEPTH` (64) and the encoded size by the 2 KiB descriptor limit.

Semantics match PinSQL's evaluator exactly (checked integer arithmetic, IEEE floats,
three-valued logic, both operands of `AND`/`OR` evaluated). A row passes unless the expression
is FALSE: NULL passes, as in the SQL standard. An evaluation error fails the write.

Parity is tested by `engine_check_evaluation_matches_pinsql`
(`crates/pinsql/tests/constraints.rs`): 150 random expressions over INT, BIGINT and TEXT
columns, each applied to 35 rows, must accept, reject or fail exactly as PinSQL's `SELECT expr`
evaluates them. PinSQL lowers its bound expression to a `CheckExpr`; parameters are rejected.

## FOREIGN KEY

A foreign key lists child columns matched positionally to the parent's **full primary key**,
with identical types. Referencing other UNIQUE columns is not supported. The child gets a
non-unique constraint index over the referencing columns, named after the constraint; the
parent's descriptor records the reference (`Table::referenced_by`), so the parent side finds
referencing rows through that index without scanning the catalog.

* **MATCH SIMPLE.** A referencing row with any NULL component references nothing and is not
  checked.
* **Child side.** On insert, upsert, update (when the referencing values change) and batches,
  the referenced row must be visible to the transaction, including its own uncommitted writes
  and rows staged by the same batch (so a batch may insert a parent and its child, and a row
  may reference itself).
* **Parent side.** Deleting a referenced row, or changing its primary key, fails while a
  referencing row is visible. Changing non-key columns is unrestricted. A multi-row `DELETE`
  (SQL, or `WriteTable::delete_batch`) checks references after all of its rows are removed,
  so rows that refer to each other can be deleted together in any order.
* **Actions.** `NO ACTION` and `RESTRICT` are accepted and behave the same, because checks are
  immediate. `CASCADE`, `SET NULL`, `SET DEFAULT` and deferred checking are rejected.
* **DDL.** A table referenced by another table cannot be dropped; dropping the child removes
  the reference from the parent's descriptor. Constraint indexes cannot be dropped on their
  own.

### Write skew

Snapshot isolation alone would let a child insert and a parent delete both commit, each having
checked a snapshot without the other's change. Both sides register commit-time dependencies
that the first-committer-wins validator already enforces:

| Writer | Registers | Conflicts with a later-committed... |
| --- | --- | --- |
| Child insert/update | The referenced parent row's key (`check_key`) | delete or re-key of that parent row |
| Parent delete/re-key | The referencing index range for the old key (`check_range`) | insert or update of any row referencing that key |

Whichever commits second fails with `Conflict`.
`concurrent_parent_delete_and_child_insert_cannot_both_commit` tests both orders.

## Storage

Constraints live in the table descriptor as format-2 sections
([CATALOG_ARCHITECTURE.md](CATALOG_ARCHITECTURE.md)): `2` CHECK constraints, `3` foreign keys,
`4` references from other tables. A table without indexes or constraints is still written as
format 1. A reader that predates a section rejects the descriptor with `UnsupportedFormat`
instead of ignoring the constraint.

## Unsupported functionality

Nothing here is silently accepted. PinSQL rejects each form with `ErrorKind::Unsupported` and a
source span; the typed API has no way to express it.

| Feature | PinSQL | Typed API |
| --- | --- | --- |
| `ON DELETE` / `ON UPDATE CASCADE` | Unsupported | `ReferentialAction` has only `NoAction` and `Restrict` |
| `SET NULL`, `SET DEFAULT` actions | Unsupported | Not representable |
| `DEFERRABLE`, `INITIALLY DEFERRED` | Unsupported | Not representable; every check is immediate |
| `ALTER TABLE ... ADD/DROP CONSTRAINT` (any `ALTER TABLE`) | Unsupported | No API; constraints are fixed at `create_table_with`. `add_column` adds a column without constraints |
| Foreign key to a non-primary UNIQUE column | Unsupported | `ForeignKeyDefinition` names a parent table only and always references its full primary key |
| `MATCH FULL` / `MATCH PARTIAL` | Unsupported | MATCH SIMPLE only |
| `DROP INDEX` of a constraint index | `InvalidDefinition` | `InvalidDefinition` |
| `DROP TABLE` of a referenced table | `ForeignKeyViolation` | `ForeignKeyViolation` |

Snapshot isolation still permits write skew for application invariants that span rows without
a declared constraint.

## Verification

* `relational::constraint_integration` (engine): CHECK NULL/FALSE semantics, UNIQUE, both sides
  of a foreign key, savepoint rollback, both commit orders of a child insert against a parent
  delete, self and composite references, reopen, descriptor corruption, and
  `randomized_concurrent_writers_preserve_constraints`: 300 rounds of 2-3 interleaved writers
  inserting, updating, re-keying and deleting parents and children, with savepoints rolled back
  on purpose, whole transactions rolled back, and commits in random order. After every round,
  every committed state has no orphaned child, no duplicate UNIQUE value, no CHECK violation, and
  indexes that match their rows; the same holds after reopening.
* `pinsql/tests/constraints.rs`: SQL syntax, SQL enforcement, prepared re-execution,
  `engine_check_evaluation_matches_pinsql` (150 random CHECK expressions against PinSQL's
  evaluator), `sql_and_typed_api_enforce_identical_constraints` (800 random statements through
  PinSQL and the typed API on two databases: identical outcome per statement and identical final
  rows), `concurrent_sql_sessions_cannot_orphan_children`, and
  `defaults_and_not_null_through_sql_and_typed_api`.
* `wal_tree::crash_matrix::indexes_and_constraints_recover_at_wal_journal_and_tree_cuts`.

One intended front-end difference: PinSQL types parameters statically, so a NULL parameter
assigned to a NOT NULL column fails with `ErrorKind::Parameter` even when the UPDATE matches no
rows. The typed API validates only rows it writes.
