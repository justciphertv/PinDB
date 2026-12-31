# PinSQL dialect: feature support and differences

This document records what PinSQL accepts, binds and executes after Phase 11.8. The grammar is in
[SQL_GRAMMAR.md](SQL_GRAMMAR.md), the semantics in [SQL_SEMANTICS.md](SQL_SEMANTICS.md), and the
execution design in [SQL_ARCHITECTURE.md](SQL_ARCHITECTURE.md).

## Column meanings

| Column | Meaning |
| --- | --- |
| Parsed | The lexer and parser accept the form. |
| Bound | The binder resolves it against a catalog, types it, and the planner plans it. |
| Executable | `pinsql::Session` runs it and returns the result. |
| Experimental | Executable, but the API or behavior may still change without notice. |
| Unsupported | Rejected with an error. Not parsed, or parsed and then refused. |

"Yes" means the form has the property. "No" means it does not. "Rejected" means the parser refuses it
with an `Unsupported` or `Syntax` error, so none of the later columns apply.

## Statements

| Form | Parsed | Bound | Executable | Experimental | Unsupported |
| --- | --- | --- | --- | --- | --- |
| `CREATE TABLE [IF NOT EXISTS] t (...)` | Yes | Yes | Yes | No | No |
| Column constraints `NOT NULL`, `NULL`, `PRIMARY KEY`, `DEFAULT literal` | Yes | Yes | Yes | No | No |
| Table constraint `PRIMARY KEY (a, b, ...)` | Yes | Yes | Yes | No | No |
| `[CONSTRAINT n] UNIQUE`, column or `UNIQUE (a, ...)` | Yes | Yes | Yes | No | No |
| `[CONSTRAINT n] CHECK (expr)`, column or table level | Yes | Yes | Yes | No | No |
| `[CONSTRAINT n] REFERENCES t [(pk cols)]`, `FOREIGN KEY (a, ...) REFERENCES ...` | Yes | Yes | Yes | No | No |
| `ON DELETE`/`ON UPDATE` `NO ACTION` or `RESTRICT`, `MATCH SIMPLE` | Yes | Yes | Yes | No | No |
| `CASCADE`, `SET NULL`, `SET DEFAULT`, `MATCH FULL`/`PARTIAL`, `DEFERRABLE`, `INITIALLY` | Yes | No | No | No | Yes |
| Foreign keys to UNIQUE columns other than the primary key | Yes | No | No | No | Yes |
| `CONSTRAINT n` on `PRIMARY KEY`, `NULL`, `NOT NULL` or `DEFAULT` | Yes | No | No | No | Yes |
| `ALTER TABLE ... ADD CONSTRAINT` | No | No | No | No | Yes |
| `DROP TABLE [IF EXISTS] t` | Yes | Yes | Yes | No | No |
| `CREATE [UNIQUE] INDEX [IF NOT EXISTS] i ON t (a [ASC], ...)` | Yes | Yes | Yes | No | No |
| `DESC` index columns, indexes on `REAL`/`DOUBLE` columns | Yes | No | No | No | Yes |
| `DROP INDEX [IF EXISTS] [s.]i` | Yes | Yes | Yes | No | No |
| `EXPLAIN [COSTS]` of `SELECT`/`INSERT`/`UPDATE`/`DELETE` | Yes | Yes | Yes | No | No |
| `EXPLAIN ANALYZE SELECT ...` | Yes | Yes | Yes | No | No |
| `EXPLAIN` of other statements, `EXPLAIN ANALYZE` of writes, `EXPLAIN QUERY PLAN` | Yes | No | No | No | Yes |
| `ANALYZE [[s.]t]` (statistics kept in memory; see STATISTICS.md) | Yes | Yes | Yes | Yes | No |
| `INSERT INTO t [(cols)] VALUES (...), ...` | Yes | Yes | Yes | No | No |
| `SELECT [DISTINCT \| ALL] list FROM t [WHERE e] [GROUP BY ...] [HAVING e] [ORDER BY ...] [LIMIT e [OFFSET e]]` | Yes | Yes | Yes | No | No |
| `FROM t [[AS] a] [[INNER] JOIN u [[AS] b] ON e \| LEFT [OUTER] JOIN u [[AS] b] ON e \| CROSS JOIN u [[AS] b]] ...` | Yes | Yes | Yes | No | No |
| `RIGHT`, `FULL` and `NATURAL` joins, `JOIN ... USING`, comma joins (`FROM t, u`) | No | No | No | No | Rejected (unsupported) |
| Aggregates `COUNT(*)`, `COUNT`, `SUM`, `AVG`, `MIN`, `MAX`, each with optional `DISTINCT` | Yes | Yes | Yes | No | No |
| `ORDER BY e [ASC \| DESC] [NULLS FIRST \| NULLS LAST], ...`; output alias or column number | Yes | Yes | Yes | No | No |
| `SELECT` list: `*`, expressions, `AS alias` | Yes | Yes | Yes | No | No |
| `SELECT` without `FROM` | Yes | No | No | No | Rejected (syntax) |
| `UPDATE t SET c = e, ... [WHERE e]` | Yes | Yes | Yes | No | No |
| `DELETE FROM t [WHERE e]` | Yes | Yes | Yes | No | No |
| `BEGIN [TRANSACTION \| WORK]` | Yes | Yes | Yes | No | No |
| `COMMIT [TRANSACTION \| WORK]` | Yes | Yes | Yes | No | No |
| `ROLLBACK [TRANSACTION \| WORK]` | Yes | Yes | Yes | No | No |
| `SAVEPOINT s` | Yes | Yes | No | No | Yes (`Unsupported` at execution) |
| `RELEASE [SAVEPOINT] s` | Yes | Yes | No | No | Yes (`Unsupported` at execution) |
| `ROLLBACK [TRANSACTION] TO [SAVEPOINT] s` | Yes | Yes | No | No | Yes (`Unsupported` at execution) |
| `Session::prepare` / `execute_prepared` | Yes | Yes | Yes | Yes | No |
| `INSERT ... SELECT`, `ALTER`, functions other than the aggregates | No | No | No | No | Rejected (unsupported) |

`SAVEPOINT`, `RELEASE` and `ROLLBACK TO` are "parsed and bound but not executable". Their
`pincore` counterpart, `WriteTransaction::with_savepoint`, is scoped to a single closure and cannot
outlive one call, so PinSQL cannot hold a named savepoint across statements. Those statements return
`ErrorKind::Unsupported` and leave the transaction untouched. This decision is recorded in
`SQL_ARCHITECTURE.md` (Transactions).

Transaction control outside its valid state is an `ErrorKind::Transaction` error: `BEGIN` inside a
transaction, and `COMMIT` or `ROLLBACK` outside one.

## Types and column definitions

| Form | Parsed | Bound | Executable | Experimental | Unsupported |
| --- | --- | --- | --- | --- | --- |
| `BOOLEAN` | Yes | Yes | Yes | No | No |
| `TINYINT`, `SMALLINT`, `INT`/`INTEGER`, `BIGINT` | Yes | Yes | Yes | No | No |
| `UBIGINT` | Yes | Yes | Yes | No | No |
| `REAL`/`FLOAT`, `DOUBLE`/`DOUBLE PRECISION` | Yes | Yes | Yes | No | No |
| `TEXT`, `VARCHAR` (no length) | Yes | Yes | Yes | No | No |
| `BLOB`, `BYTEA` | Yes | Yes | Yes | No | No |
| `VARCHAR(n)` | Yes | No | No | No | Rejected (length not enforced) |
| `DECIMAL`, `NUMERIC` | No | No | No | No | Rejected (no exact decimal type) |
| `FLOAT` or `DOUBLE` as a primary-key column | Yes | No | No | No | Rejected (floats cannot be keys) |

## Expressions

| Form | Parsed | Bound | Executable | Experimental | Unsupported |
| --- | --- | --- | --- | --- | --- |
| Integer literal | Yes | Yes | Yes | No | No |
| Decimal literal (`1.5`, `2e3`) | Yes | Yes | Yes | No | No (binary float; no decimal type) |
| String literal `'...'` | Yes | Yes | Yes | No | No |
| Blob literal `X'..'` | Yes | Yes | Yes | No | No |
| `TRUE`, `FALSE`, `NULL` | Yes | Yes | Yes | No | No |
| Parameters `?` and `$N` | Yes | Yes | Yes | No | No |
| Column reference `c`, `t.c` | Yes | Yes | Yes | No | No |
| Unary `-`, `+` | Yes | Yes | Yes | No | No |
| `NOT`, `AND`, `OR` | Yes | Yes | Yes | No | No |
| Comparisons `=`, `<>`, `!=`, `<`, `<=`, `>`, `>=` | Yes | Yes | Yes | No | No |
| Arithmetic `+ - * / %` | Yes | Yes | Yes | No | No |
| Concatenation `\|\|` (TEXT or BLOB only) | Yes | Yes | Yes | No | No |
| `IS [NOT] NULL` | Yes | Yes | Yes | No | No |
| Parentheses | Yes | Yes | Yes | No | No |
| Chained comparison `a < b < c`, `a = b IS NULL` | No | No | No | No | Rejected (syntax) |
| `BETWEEN`, `IN`, `LIKE`, `CAST`, function calls, subqueries | No | No | No | No | Rejected (unsupported) |

Access paths: comparisons of the form `key-column op value` are consumed by the access path only
for `=`, `<`, `<=`, `>`, `>=`, and only when the value is a non-NULL literal or a parameter of the
column's exact type. Everything else, including `<>`, is evaluated as a residual filter. Results
are the same either way; this affects only which rows are read.

## Transactions

| Form | Parsed | Bound | Executable | Experimental | Unsupported |
| --- | --- | --- | --- | --- | --- |
| Autocommit (no `BEGIN`) | Yes | Yes | Yes | No | No |
| Explicit `BEGIN ... COMMIT` | Yes | Yes | Yes | No | No |
| Statement atomicity inside `BEGIN` | Yes | Yes | Yes | No | No |
| Snapshot reads (`SELECT` in autocommit on a read snapshot) | Yes | Yes | Yes | No | No |
| Serializable isolation | No | No | No | No | Not provided |

## Intentional differences from SQLite

PinSQL is not SQLite-compatible. These are deliberate:

- **Strict typing, no affinity.** Every expression has one static type. `'1' = 1` is a type error,
  not `0` (false). A value is never converted between type families.
- **Integer overflow is an error.** `+ - *`, `/` (for `MIN / -1`) and unary `-` on integers are
  checked and fail with `NumericOverflow`. SQLite instead converts an overflowing sum or product to
  REAL.
- **Division by zero is an error.** Integer `/` and `%` by zero fail with `DivisionByZero`. SQLite
  returns NULL. Float division follows IEEE 754 and returns infinity or NaN.
- **Integer division truncates toward zero and `%` takes the dividend's sign.** This matches SQLite.
- **No DECIMAL or NUMERIC.** Decimal literals are binary floating point. Exact decimal arithmetic is
  not offered.
- **Floats cannot be primary keys.** SQLite allows any type as a key.
- **Booleans are a type.** `WHERE 1` is a type error. SQLite has no boolean type and accepts it.
- **`SELECT` requires `FROM`.** `SELECT 1` is rejected.
- **Savepoints are not executable.** SQLite supports them.
- **Snapshot isolation, not serializable.** Write skew is possible. Conflicting commits fail at
  `COMMIT` with `ErrorKind::Engine`, and the transaction is gone. SQLite's default is serializable.
- **`ORDER BY` sorts as SQLite does.** NULL sorts first in ascending order and last in
  descending order unless `NULLS FIRST` or `NULLS LAST` says otherwise. TEXT and BLOB sort
  byte-wise (SQLite's `BINARY` collation). An integer literal is a 1-based output column number,
  and a negative one is an error, as in SQLite. An unqualified name that is an output alias means
  that output column. Floats sort with `-0.0` equal to `0.0` and NaN after every number (SQLite
  has no NaN). Rows whose keys are equal keep the order of the access path.
- **A grouped query names only grouped values.** A column outside an aggregate must be a
  `GROUP BY` expression (or part of one's equal), as in standard SQL. SQLite accepts any column
  and returns a value from some row of the group. `GROUP BY` accepts a 1-based select item
  number or an output alias, as SQLite does. A name that is both an alias and an input column
  means the column, as in SQLite (unlike `ORDER BY`, where the alias wins). `HAVING` without `GROUP BY` makes the whole input
  one group.
- **Aggregates are typed.** `COUNT` is BIGINT. `SUM` is BIGINT for signed integers, UBIGINT for
  UBIGINT and DOUBLE for floats, and fails with `NumericOverflow` when an integer total does not
  fit (SQLite also raises an integer overflow error). `AVG` is DOUBLE. `MIN` and `MAX` keep the
  argument's type and use `ORDER BY` order. `SUM` and `AVG` of TEXT are type errors (SQLite
  converts). `COUNT(NULL)` is a bind error, because a bare NULL has no type.
- **`DISTINCT` treats NULLs as equal**, as SQLite does. With `SELECT DISTINCT`, every `ORDER BY`
  key must be an output column (SQLite allows any expression).
- **Joins name every table once.** Each table in `FROM` needs a distinct name, its own or its
  alias (an aliased table is known only by the alias), as in PostgreSQL. A column name found in
  more than one table must be qualified. `*` expands every table's columns in `FROM` order. A
  LEFT JOIN's `ON` decides which right rows match and never removes a left row; a `WHERE`
  condition on the right table filters after padding, so `WHERE b.x IS NULL` finds left rows
  with no match. Columns of a LEFT JOIN's right table are nullable. `CROSS JOIN` takes no `ON`.
- **A `SELECT` names at most 64 tables**, the `FROM` table and its joins, as in SQLite
  (`pinsql::MAX_JOINED_TABLES`). More is refused with `LimitExceeded`.
- **Join output order follows the first table joined.** Without `ORDER BY`, each row of the first
  table comes out with its matches in turn, in the order of each side's access path; a hash join
  keeps that order too. Without statistics PinSQL joins the tables in the written order. Once
  every table of an inner join has statistics (`ANALYZE`), the cost planner may join them in
  another order (COST_MODEL.md), so that order, and the rows a `LIMIT` without `ORDER BY` keeps,
  can change. A `LEFT JOIN` keeps the written order. SQLite may reorder the tables too.
- **Without `ORDER BY`, row order follows the access path.** A scan by primary key, or a
  full scan, returns rows in primary-key order. A scan through a secondary index returns them in
  index order (rows with equal index values in primary-key order). Which path is used is decided
  by the fixed rules in INDEX_QUERY_PLANNING.md, so `CREATE INDEX` or `DROP INDEX` can change the
  order, and the rows a `LIMIT` keeps, of a statement that does not pin its order. SQLite also
  gives no order guarantee without `ORDER BY`.
- **Both operands of `AND` and `OR` are always evaluated.** An error in the right operand is raised
  even when the left operand decides the result. The top-level conjuncts of `WHERE` and of an
  inner join's `ON` are separate checks: a row rejected by one is not evaluated by the others
  that run after it. Each conjunct runs at the scan or join that first has every column it reads
  (INDEX_QUERY_PLANNING.md, Joins), and there the conjuncts that cannot fail (comparisons,
  `NOT`, `IS NULL`) run before those that can (arithmetic, which can overflow or divide by zero,
  and `||`), each group in the written order. So a guard such as `u.k > 0` protects `10 / u.k`
  when it reads the same tables, whether it is written before or after it, in `WHERE` or in
  `ON`, and statistics do not change that. A guard on another table, such as `b.d <> 0`, does
  not protect an expression that reads only `a`, such as `a.x / a.d`. Until Dec 30, 2026 the
  written order decided, and in a join the order of a costed plan could put the guard last.
  SQLite does not promise an order either.
- **`UPDATE` is row-at-a-time in primary-key order, whatever the access path.** Targets read
  through a secondary index are put back into primary-key order before the first write, so an
  index never changes whether an `UPDATE` succeeds. The target rows are collected before any write
  (so no row is updated twice), and a row may move only onto a key that is free at the moment it
  moves. Moving a row onto a key that a later target row still occupies fails with `DuplicateKey`.
  A set-based engine could accept that statement.
- **`UPDATE` reports the rows it selected.** The count includes rows whose values did not change.
- **Statements are atomic inside a transaction.** A failing statement is undone, and the transaction
  continues. This matches SQLite's statement rollback and differs from PostgreSQL, which aborts the
  whole transaction.
- **Identifiers fold ASCII only.** Unquoted names fold to ASCII lowercase, and quoted names keep
  their bytes. Both must satisfy the catalog naming rule (see SQL_SEMANTICS.md).
- **Named types only.** Column types are the fixed set above. SQLite accepts any type name.
- **DDL is transactional.** `CREATE TABLE`, `DROP TABLE`, `CREATE INDEX` and `DROP INDEX` inside
  `BEGIN` are invisible to other sessions until commit and are undone by rollback.
- **`EXPLAIN` returns the plan as rows.** One TEXT column, `plan`, one row per plan line in the
  format of INDEX_QUERY_PLANNING.md. The statement is planned against the snapshot it would run
  in and never executed. Parameter values may be omitted. The format is PinDB's own, not
  SQLite's `EXPLAIN` bytecode or `EXPLAIN QUERY PLAN` output. `EXPLAIN COSTS` adds estimated
  rows and cost to each line and lists the plans the planner compared and did not choose.
  `EXPLAIN ANALYZE` runs a `SELECT` (it needs its parameters), discards its rows and adds what
  each operator did: rows, rows read, runs, time and memory. `EXPLAIN`, and `COSTS` or `ANALYZE`
  right after it, are contextual words, still usable as names.
- **`ANALYZE` statistics live in memory.** `ANALYZE t` (or `ANALYZE` for every table) reads one
  snapshot of the table and keeps row counts, NULL counts, distinct-value estimates and
  histograms in the database handle for the planner. Unlike SQLite's `sqlite_stat1`, nothing is
  written to the file: statistics are gone when the handle is dropped, and `ANALYZE` is refused
  inside `BEGIN`. Statistics only change which plan runs, never which rows a statement returns
  or changes: they can change the order of rows that no `ORDER BY` fixes, and so the rows a
  `LIMIT` without `ORDER BY` keeps. See
  [STATISTICS.md](STATISTICS.md).
- **Constraints are checked per row, immediately.** CHECK, UNIQUE and FOREIGN KEY are enforced
  by the engine as each row is written, for SQL, prepared statements and the typed API alike.
  A failed row fails the statement; inside `BEGIN` only that statement is undone. Nothing is
  deferred to `COMMIT`, so `NO ACTION` and `RESTRICT` behave identically, and a parent row
  must exist before its child is inserted (or be inserted by the same multi-row `INSERT`
  through the typed batch API). The one exception is `DELETE`: references to the rows it
  removes are checked after all of them are gone, so `DELETE FROM t` on a table that refers to
  itself succeeds whichever order the plan visits the rows in. A CHECK passes unless its
  expression is FALSE; NULL passes. CHECK expressions may use columns, literals and the
  operators of the dialect, but not parameters. Errors while evaluating a CHECK (division by zero, overflow) fail the statement.
- **Unnamed constraints get PostgreSQL-style names**: `t_a_b_key` (UNIQUE), `t_a_fkey`
  (FOREIGN KEY), `t_a_check` (column CHECK) or `t_check` (table CHECK), with a number appended
  on a repeat. UNIQUE and FOREIGN KEY constraints are backed by indexes of the same name, which
  the planner uses and `DROP INDEX` refuses to drop. A table referenced by another table's
  foreign key cannot be dropped.
- **Index names are per schema.** As in PostgreSQL, an index name is unique within its table's
  schema, and `DROP INDEX` takes the schema, not the table.
- **SQL `CREATE INDEX` outside `BEGIN` builds in bounded steps**, as
  `RelationalDatabase::create_index` does, so any table can be indexed (see
  INDEX_MAINTENANCE.md). Inside `BEGIN` it builds in the open transaction, so the whole build
  must fit the transaction write limits.

## Execution limits of this phase

- A `SELECT` runs as one fused scan: filter, projection, `OFFSET` and `LIMIT` are applied row by
  row, and the scan stops once `LIMIT` is reached. `execute`/`execute_prepared` collect the kept
  rows into a `Rows` result under `Limits::max_result_bytes` (default 256 MiB);
  `visit_prepared`/`visit_prepared_ref` deliver them one at a time without collecting
  ([query memory](QUERY_MEMORY.md)).
- Result columns are an `Arc<[ResultColumn]>` shared by every execution of a prepared
  statement ([migration notes](QUERY_MEMORY.md#result-columns-phase-135-62e6aa8)).
- A write transaction scans in pages of 512 rows, so a scan does not exceed the transaction's key
  budget (`pincore`'s `max_write_keys` default is 4096).
- `LIMIT` and `OFFSET` counts are `u64` and checked. `u64::MAX` is a valid count.

## SQLite differential scope

`crates/pinsql/examples/sqldiff.rs` generates a deterministic workload, runs it through PinSQL, and
writes one result line per statement. `benchmarks/sqldiff.py` runs the same script through Python's
`sqlite3` (SQLite 3.40.1) and diffs the lines. The check covers only the behavior both engines are
meant to share, so the generator leaves out every intentional difference listed under
"Intentional differences from SQLite" above.

What is generated:

- Tables `t1(id BIGINT PRIMARY KEY, v BIGINT, name TEXT)`, `t2(a, b, n BIGINT, c TEXT)` with a
  composite key, and `t3(k BIGINT PRIMARY KEY, s TEXT NOT NULL DEFAULT 'x')`.
- `CREATE TABLE IF NOT EXISTS`, `DROP TABLE [IF EXISTS]`, multi-row `INSERT` with optional column
  lists, `UPDATE` (non-key columns only), `DELETE`, and `SELECT` with `*`, columns, arithmetic,
  text concatenation, `AS`, `WHERE` (comparisons, `IS [NOT] NULL`, `AND`, `OR`, `NOT`), and
  `LIMIT`/`OFFSET`.
- `BEGIN`, `COMMIT` and `ROLLBACK`, mostly around blocks of statements.
- Literal parameters only, with no `?` or `$N`.

`--profile indexed` (Phase 13) uses the same generator with secondary indexes and constraints:

- `t1 (id, v BIGINT CHECK (v > -40), name TEXT UNIQUE)`, `t2 (a, b, n, c, CHECK (n IS NULL OR
  n <> 13))`, `t3` unchanged.
- `CREATE INDEX IF NOT EXISTS` on `t1 (v)`, `t1 (name, v)` (composite), `t2 (n)` and `t3 (s)`,
  issued after each table is created and at random inside transactions.
- No `LIMIT`/`OFFSET`, and `sqldiff.py --unordered` compares SELECT rows as a multiset, because an
  index range returns index order while the harness orders SQLite's rows by primary key.
- UNIQUE and CHECK violations join duplicate keys and NOT NULL in the `constraint` error class.
- Foreign keys are excluded: SQLite's `DROP TABLE` of a referenced parent performs an implicit
  DELETE, while PinDB rejects the drop. Foreign keys are compared against the typed API instead
  (`pinsql/tests/constraints.rs`).

Seeds 11-15 at 5,000 statements each: 25,000 statements, 0 mismatches against SQLite 3.40.1
(`benchmarks/raw/sql-phase-13/differential/`).

Harness adjustments on the SQLite side. None of them changes what the statement means:

| Adjustment | Reason |
| --- | --- |
| `BIGINT` written as `INTEGER`, and `STRICT` appended to CREATE TABLE | STRICT tables do not accept `BIGINT`. |
| `ORDER BY <primary key>` added to every SELECT that has no `ORDER BY`, before any `LIMIT` | PinSQL returns primary-key order. SQLite gives no order without `ORDER BY`. |

Excluded, with the reason for each:

| Excluded | PinSQL | SQLite | Why excluded |
| --- | --- | --- | --- |
| Integer overflow in `+ - *` | `NumericOverflow` error | Converts to REAL | Intentional difference. Generated values stay far below the `BIGINT` range. |
| Division or remainder by zero | `DivisionByZero` error | NULL | Intentional difference. Divisors are non-zero literals. |
| `/` and `%` with a non-zero divisor | Truncates toward zero, sign of dividend | Same | Agreed. Included. |
| NULL primary-key values | Rejected | Allowed in non-integer keys, rowid alias otherwise | Intentional difference. Generated keys are never NULL. |
| `UPDATE` that moves a row onto a key a later target still occupies | `DuplicateKey` | May succeed | Intentional difference (row-at-a-time `UPDATE`). Key columns are never assigned. |
| Repeated target in `UPDATE ... SET c = 1, c = 2` | Bind error (`column is assigned twice`) | Last value wins | Intentional difference. Generated updates assign each column at most once. |
| Literal `NULL` assigned to a NOT NULL column in `UPDATE` | Rejected at bind time, even when no row matches | Error only for rows actually updated | Intentional difference (static check). Not generated for NOT NULL columns. |
| Float, boolean, blob, unsigned and decimal columns | Typed | Dynamic typing | Only `BIGINT` and `TEXT` are generated. |
| Boolean-valued select items (`SELECT a = b`) | Boolean value | 0 or 1 | Representation differs. Comparisons appear only in `WHERE`. |
| Comparisons across types (for example `int = 'x'`) | Type error | Affinity rules | Intentional difference. Comparisons are same-type only. |
| Bare integer as a predicate (`WHERE 1`) | Type error | Truthy | Intentional difference. Not generated. |
| Savepoints (`SAVEPOINT`, `RELEASE`, `ROLLBACK TO`) | `Unsupported` | Supported | PinSQL does not execute them. Not generated. |
| Bound parameters | Supported | Supported | The generator emits SQL scripts with literal values. |
| `IN`, `BETWEEN`, `LIKE`, scalar functions | Unsupported | Supported | Outside the generated workload. |
| Joins | Written table order | May reorder tables | The `query` profile generates inner, LEFT and CROSS joins of two and three tables (self-joins included) with a total `ORDER BY`. |
| Ungrouped columns in a grouped query | Bind error | Any row's value | Intentional difference. The `query` profile selects only group columns and aggregates. |
| `ORDER BY` with a constant key | Sorts by the constant | Same, except an integer constant is a column number | The `query` profile generates column, expression, number and alias keys. |
| Concurrent sessions and isolation | Snapshot isolation | Serializable by default | One connection only. |

Error comparison is by class only: `constraint` (duplicate key, NOT NULL violation), `no_table`
(unknown table) and `other`. The message text is not compared.
