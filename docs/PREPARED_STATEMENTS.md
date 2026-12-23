# Prepared statements

A prepared statement is parsed once, bound and planned against a catalog, and then revalidated
before each execution. The implementation lives in `crates/pinsql/src/prepared.rs` and
`exec::Session`. [Execution architecture](SQL_ARCHITECTURE.md#execution)

For the pipeline see [SQL_ARCHITECTURE.md](SQL_ARCHITECTURE.md). For types, NULL and conversions see
[SQL_SEMANTICS.md](SQL_SEMANTICS.md), especially "Parameters" and "Binder decisions".

## Lifecycle

```
prepare(sql, limits, catalog)          parse once; bind; plan; record guards
    │
    ├── check_parameters(values)       count, type, integer fit, NULL      (no catalog access)
    │
    └── validated_plan(catalog)        revalidate against the executing snapshot, then the plan
            │
            ├── Unchanged              guards matched; stored plan returned
            ├── Rebound                rebound from the stored AST; stored plan replaced
            └── error                  no plan returned (see "Revalidation outcomes")
```

- `prepare` parses the SQL text with `parse` and keeps the owned `ParsedStatement`. The AST is never
  parsed again. Revalidation rebinds from that stored AST.
- `prepare` binds and plans against the given catalog. On failure nothing is kept. Parse errors,
  bind errors (unknown names, type errors, uninferable parameters) and limit errors are returned as
  they are.
- Every later call uses the stored AST. The plan is a `LogicalPlan`, which carries the parameter
  slots and the table stamps (`dependencies`) of the bound statement.

Transaction-control statements (`BEGIN`, `COMMIT`, `ROLLBACK [TO]`, `SAVEPOINT`, `RELEASE`) can be
prepared. They have no table dependencies and no parameters, so revalidation always returns
`Unchanged`.

## API

| Item | Purpose |
| --- | --- |
| `prepare(sql, &Limits, &mut dyn Catalog) -> Result<PreparedStatement>` | Parse, bind and plan once. |
| `PreparedStatement::parameter_types(&self) -> &[ParameterSlot]` | Slot `i` is parameter `i` (0-based), with its `DataType`. |
| `PreparedStatement::parameter_nullability(&self) -> &[bool]` | Whether NULL is accepted for each slot. Same order. |
| `PreparedStatement::check_parameters(&self, &[Value]) -> Result<()>` | Validates argument values against the stored slots. |
| `PreparedStatement::result_columns(&self) -> &[ResultColumn]` | Output columns of a `SELECT`; empty otherwise. |
| `PreparedStatement::dependencies(&self) -> &[SchemaStamp]` | The table versions the stored plan was bound against. |
| `PreparedStatement::revalidate(&mut self, &mut dyn Catalog) -> Result<Revalidation>` | Makes the stored plan match the catalog. |
| `PreparedStatement::validated_plan(&mut self, &mut dyn Catalog) -> Result<&LogicalPlan>` | Revalidates, then returns the plan. This is the call the executor uses. |
| `PreparedStatement::invalidate(&mut self)` | Forces a rebind on the next revalidation. |
| `PreparedStatement::plan(&self) -> &LogicalPlan` | The stored plan without revalidation. Do not execute it directly. |

`Revalidation` is `Unchanged` or `Rebound`. `ResultColumn` is `{ name, ty: SqlType, nullable }`.

## Parameter typing

Each parameter's type is fixed at prepare time by the binder: the first typed position that uses
it (SQL_SEMANTICS "Parameters" and "Binder decisions"). The slot list is ordered by parameter index.
For `?` placeholders, index `i` is the `(i+1)`-th placeholder.

`check_parameters(values)` accepts a call when all of these hold:

1. **Count.** `values.len()` equals the number of slots. Zero or extra values are an error
   (`Parameter`).
2. **Per value**, with slot type `T`:
   - A `NULL` is accepted when the slot allows NULL (rule below). Otherwise it is `Parameter`.
   - A value whose type is `T` is accepted. Text, blob, boolean and float values are accepted only at
     their exact type, including the empty text and the empty blob.
   - An integer value of another integer type (TINYINT, SMALLINT, INT, BIGINT, UBIGINT) is accepted
     when it fits `T` exactly. If it does not fit, the error is `NumericOverflow`. Negative values
     never fit UBIGINT.
   - Any other combination is `Parameter`. There is no conversion between text and numbers, between
     integers and floats, or between floats of different width.

Integer boundaries (checked by `pincore`'s `Value::cast_integer`): `i8`, `i16`, `i32`, `i64` and `u64`
minimum and maximum values are accepted at their own type. The next value outside the range is
rejected. For example an `INT` slot rejects `2147483648` (`BIGINT` value) with `NumericOverflow`.

Float values are never converted to integers. Float32 (`REAL`) is not widened to Float64 for a
parameter value: see "Decisions".

### NULL

A slot accepts NULL unless one of these occurrences of the parameter exists in the statement:

- It is the whole value written to a `NOT NULL` or primary-key column, in an `INSERT` row or an
  `UPDATE` assignment. Such a NULL is an error in SQL_SEMANTICS.
- It is a `LIMIT` or `OFFSET` count. A NULL row count is not defined by SQL_SEMANTICS.

Every other occurrence accepts NULL. In particular a NULL compared in `WHERE` matches no rows, as
SQL_SEMANTICS defines for key expressions. A parameter is refused NULL when any of its occurrences
refuses it, because all occurrences receive the same value.

The binder does not record this; `prepared/params.rs` derives it from the plan. See "Decisions".

## Revalidation

### Guards

For each table a statement binds against, the prepared statement keeps a guard: the schema and name,
and the table's `SchemaStamp` at bind time. The stamp is an exact encoding of the table's `ObjectId`
(the storage `TableId`), name, every column (name, type, nullability, default) and the primary key.
It also has an index section: the id, uniqueness and columns of every ready secondary index, in id
order. Equal stamps mean equal table versions with equal usable indexes.

- `SELECT`, `UPDATE` and `DELETE` guard the table they name, including its index section, because
  their plan may read through an index.
- `INSERT` and `CREATE INDEX` guard the table without its index section
  (`SchemaStamp::ignoring_indexes`). `pincore` maintains every index on each write whatever the
  plan, and `CREATE INDEX` checks index existence again when it executes, so index DDL does not
  invalidate them.
- `CREATE TABLE` and `DROP TABLE` guard their target name with the stamp if the table existed, or
  with "absent" if it did not. The binder does not record this existence dependency itself; see
  "Binder observations".
- Transaction control has no guards.

Schemas cannot be dropped in `pincore`, so schema existence needs no guard.

### Outcomes

`revalidate(catalog)` looks up each guard's name in `catalog` and compares the stamp. If they all
match, the result is `Unchanged` and nothing is rebound. Otherwise, or after `invalidate()`, the
statement is rebound from its stored AST against `catalog`:

| Situation | Result |
| --- | --- |
| All guards match, no forced rebind | `Ok(Unchanged)` |
| Rebind succeeds; parameter slots equal the stored ones; for a `SELECT`, result columns equal the stored ones | `Ok(Rebound)`. The stored plan, guards, nullability and result columns are replaced. |
| Rebind fails because a table used by the statement no longer resolves (dropped, or renamed away) | `Err(UnknownTable)`, the binder's own error |
| Rebind fails for another bind reason (for example `SELECT *` no longer matches, or a column the statement names is gone) | `Err(SchemaChanged)`, with the binder's message |
| Rebind succeeds but parameter slots differ (type, count or index) | `Err(SchemaChanged)` |
| Rebind succeeds but a `SELECT`'s result columns differ (name, type or nullability, or count) | `Err(SchemaChanged)` |
| Same name resolves to a replacement table, or a different persistent database is used | `Err(SchemaChanged)` for statements tied to the original table or database. |
| Storage error during lookup or rebind | `Err(Engine)`, returned unchanged |

A failed revalidation leaves the stored plan and guards untouched. The next call compares guards again,
so a statement can still run against an older snapshot that sees the original table. `validated_plan`
returns no plan on error, so an executor cannot run a plan that has not been checked against the
catalog it runs on. A forced rebind that fails stays pending: the next call rebinds again.

### What the outcomes mean for a `SELECT`

- `SELECT *` gains a column after `ADD COLUMN`: the rebound result has more columns than the stored
  shape, so it is `SchemaChanged`. The statement is not silently widened.
- `SELECT id, name` after `ADD COLUMN`: the table's stamp changes (its fingerprint includes every
  column) but the result shape does not, so it is `Rebound`.
- `DROP TABLE` then `CREATE TABLE` with the same name and definition: the `ObjectId` differs and
  the existing statement returns `SchemaChanged`. Prepare a new statement to access the replacement.
  The same rule protects prepared INSERT, UPDATE and DELETE.
- `RENAME` removes the old name: `UnknownTable`. Renaming back restores the identical stamp, so the
  guard matches again and the result is `Unchanged`.
- `CREATE INDEX`, `CREATE UNIQUE INDEX`, `DROP INDEX`, or an index build finishing on the table:
  the index section changes and the statement is replanned automatically (`Rebound`). Its
  parameters and result columns cannot change, so index DDL never makes a statement fail. Index
  ids are never reused, so dropping an index and creating another with the same name and columns
  is also a change: a plan can never run against a dropped or replaced index. Indexes still being
  built are not part of the section, because queries do not use them.

### Reusing a validated table descriptor

The native catalog caches immutable table descriptors. When the executing snapshot resolves
the same descriptor, guard validation can compare its identity directly. A cache miss falls
back to the exact schema fingerprint. Prepared plans retain their metadata without retaining
a live snapshot or worker. A plain projection over a single-column primary-key equality can
use the already opened table for a borrowed point read. Returned values and metadata still
belong to the caller.

### Forced rebind

`invalidate()` sets a flag. The next `revalidate` rebinds regardless of the guards and returns
`Rebound`, even if the new plan equals the old one. Rebinding an unchanged catalog produces a plan
equal to the stored plan (`PartialEq`), which the tests check.

## Snapshot rule

**Revalidation is always against the catalog of the snapshot the statement will execute in.** The
caller passes that snapshot's catalog (`RelationalRead` for autocommit reads, the transaction's
`RelationalWrite` inside `BEGIN`). The prepared statement never assumes which schema is current.

Consequences, with one stored plan per statement:

- An older read snapshot that still sees the old schema keeps working. Its guards match or it rebinds
  back to the old stamp. The plan it runs was bound to its own schema.
- A plan rebound to a newer schema is never run against an older snapshot without a rebind. When the
  guards do not match, the older snapshot rebinds from the AST, and that rebind fails cleanly if the
  statement names something the older schema lacks.
- A writer inside `BEGIN` sees its own uncommitted DDL. If the transaction rolls back, a later read
  snapshot rebinds back to the committed stamp.
- Statements alternating between snapshots rebind each time the guard fails. This is a cost, not a
  correctness issue. No cache of plans per schema version exists yet.

These rules are tested against a real `RelationalDatabase` in `crates/pinsql/tests/prepared_storage.rs`.

## What invalidates a prepared statement

A stored plan is kept as long as its guards match the snapshot. The following change a guard:

- `ADD COLUMN` to a table the statement uses (the stamp's fingerprint changes).
- Index DDL on a table a `SELECT`, `UPDATE` or `DELETE` uses (the index section changes). This
  replans; it is never an error. Index changes on other tables invalidate nothing.
- `DROP TABLE` (the name resolves to nothing, or to a table with a new `ObjectId`).
- `RENAME` of a used table (the old name resolves to nothing).
- `CREATE TABLE` of a name the statement created when it was absent, or `DROP TABLE` of a name it
  dropped when it did not exist.

`invalidate()` forces a rebind for any other reason.

## Error kinds

| Kind | Where it arises |
| --- | --- |
| `Syntax`, `Unsupported`, `LimitExceeded`, lexer kinds | `prepare` (parse) |
| `UnknownTable`, `UnknownColumn`, `TypeMismatch`, `Semantic`, ... | `prepare` (bind) |
| `Parameter` | `check_parameters`: count mismatch, type mismatch, NULL where refused |
| `NumericOverflow` | `check_parameters`: integer value outside the slot's range |
| `UnknownTable` | `revalidate`: a used table no longer resolves |
| `SchemaChanged` (new) | `revalidate`: the statement no longer binds for another reason, or its parameter slots or result columns would change |
| `Engine` | `revalidate`: storage error, returned unchanged |

`SchemaChanged` is new (`ErrorKind` is `#[non_exhaustive]`). No existing kind says "the prepared
statement's schema moved under it, prepare it again". `Semantic` is too general. A caller that
handles `SchemaChanged` by preparing again must not treat `UnknownTable` the same way: a dropped table
may stay dropped.

## Limitations

- One plan per statement. Revalidating against alternating snapshots rebinds each time (see
  "Snapshot rule").
- `plan()` returns the stored plan without revalidation. Only `validated_plan` and `revalidate`
  guarantee it matches the catalog.
- `check_parameters` checks against the stored slots. Call it after revalidation, so that the slots
  describe the snapshot the statement runs on.
- The NULL rule is derived in `prepared`, not by the binder. Executors should still check `NOT NULL`
  and primary-key columns when they write, as defence in depth. The prepared layer rejects such
  NULLs first.
- No parameter value is converted. A `REAL` value for a `DOUBLE` slot, or a `BIGINT` for a `REAL`
  slot, is rejected.
- Prepared statements hold no locks and no storage handles. Executing a plan is the executor's job
  and is not part of this document.
- A prepared join guards the stamp of every table it reads, so DDL on any joined table replans it
  or, when a table is gone, fails it with the table error.
- Anything the parser or binder rejects as unsupported (`RIGHT`, `FULL` and `NATURAL` joins, subqueries,
  `BETWEEN`, `IN`, `LIKE`, `CAST`, functions other than the aggregates) cannot be prepared. `SELECT` without `FROM` is a
  syntax error. See [SQL_GRAMMAR.md](SQL_GRAMMAR.md).

## Decisions

These choices fill gaps in SQL_SEMANTICS or in the binder. Each one is enforced in code and tested.

1. **Integer values of another integer type are accepted when they fit the slot.** This follows
   SQL_SEMANTICS ("Parameters"). The range check is done when the values are checked, not at
   execution. The binder's rule that `UBIGINT` never mixes with a signed type governs expressions,
   not parameter values, so a non-negative `BIGINT` value is accepted for a `UBIGINT` slot.
2. **No Float32 to Float64 widening for parameter values.** SQL_SEMANTICS says parameter values must
   have the inferred type, except for integers. The widening rule ("REAL widens losslessly to DOUBLE")
   is listed under expression, comparison, assignment and `DEFAULT`, not parameters. This is the
   strict reading. A caller that wants `REAL` values in a `DOUBLE` slot must convert them first. If
   the project wants lossless widening here, it is a one-line change in `prepared/params.rs`.
3. **NULL rule derived from the plan.** The binder does not track NULL for parameters (`ParameterSlot`
   has no nullability). The prepared layer derives it from `INSERT` rows, `UPDATE` assignments and
   `LIMIT`/`OFFSET`, as described above.
4. **LIMIT and OFFSET refuse NULL.** Not stated in SQL_SEMANTICS. A NULL row count has no meaning,
   so the prepared layer refuses it.
5. **Rebind errors are classified.** `UnknownTable` and `Engine` keep their kinds. Other bind errors
   after a schema change become `SchemaChanged`.
6. **`Rebound` also covers forced rebinds that reproduce the plan.** The outcome describes that the
   stored plan was replaced, not that the plan differs.

## Binder observations

These are behaviours of the existing binder that this layer works around. They are not changed here.

- `ParameterSlot` does not record nullability. The prepared layer derives it.
- `BoundStatement::dependencies` lists `SchemaStamp`s without names, and `SchemaStamp` does not expose
  its table name or schema. The prepared layer keeps names in its guards, taken from the bound table
  references.
- `CREATE TABLE ... IF NOT EXISTS` and `DROP TABLE ... IF EXISTS` depend on whether the table exists,
  but that existence is recorded only when the table is found. An absent table adds no dependency, so
  a later `CREATE TABLE` or `DROP TABLE` would not be noticed by stamps alone. The prepared layer adds
  an "absent" guard for these statements.
- `SQL_ARCHITECTURE.md` says a failed rebind "returns the binding error". The implementation returns
  `SchemaChanged` for bind errors other than `UnknownTable` and `Engine` (decision 5). That document
  should be updated when the executor lands.
