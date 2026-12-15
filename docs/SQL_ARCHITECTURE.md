# PinSQL architecture

PinSQL is PinDB's native SQL frontend. It is written from scratch in Rust: no parser generator, no `sqlparser` crate, and no embedded database engine.

## Placement: a dedicated `pinsql` crate

PinSQL lives in `crates/pinsql`, a workspace crate that depends on `pincore`. It is not a `pincore` module, for these reasons:

- `pincore` is the storage, transaction and relational engine. It depends only on `pindb-types` and has no text-processing concerns. Keeping SQL out preserves that boundary.
- The dependency points one way. `pinsql` uses the public relational API (`RelationalDatabase`, `RelationalRead`, `RelationalWrite`, `Table`, `TableDefinition`, `Value`, `ValueRef`). Anything SQL needs from storage must be exposed deliberately through that API, which keeps the relational API honest for non-SQL users.
- The lexer, parser and binder compile and test without storage. Fuzz targets for SQL text do not need the `pincore/fuzzing` feature.
- SQL benchmarks live in `pinsql`'s examples so `pincore`'s `pinbench` keeps measuring storage only and no dependency cycle is created.

## Pipeline

```
SQL text ─▶ Lexer ─▶ Parser (recursive descent + Pratt) ─▶ AST
        ─▶ Binder (catalog snapshot) ─▶ Bound statement ─▶ Logical plan
        ─▶ Executor (RelationalRead / RelationalWrite)
```

| Stage | Module | Input | Output | Touches storage |
| --- | --- | --- | --- | --- |
| Lexer | `lexer` | `&str` | `Vec<Token>` with kinds and source spans | No |
| Parser | `parser` | tokens | owned `ast::ParsedStatement` with spans | No |
| Binder | `binder` | AST + catalog snapshot | `binder::BoundStatement` with resolved tables, column positions, static types, parameter slots and schema stamps | Reads catalog only |
| Planner | `plan` | bound statement | `plan::LogicalPlan`: a `PlanNode` tree with an access path (point lookup, prefix range, range, full scan) | No |
| Executor | `exec` (`run`, `dml`, `eval`, `store`) | plan + parameter values + transaction | `QueryResult`: rows, affected count, DDL or transaction-control marker | Yes, through the relational API only |
| Session | `exec::Session` | SQL text | parses, prepares, checks parameters, runs statements; owns autocommit and the `BEGIN` write transaction | Yes |
| Prepared | `prepared` | SQL text once | a reusable bound plan with a schema guard | Rebinds when the guard fails |

Every stage returns `pinsql::Error`, which carries an error kind, a message, and an optional byte `Span` into the original SQL.

## Logical plans

`plan::plan(BoundStatement) -> LogicalPlan` turns a bound statement into a tree of `PlanNode`s. Rows flow from the leaves up to the root:

- `Scan { table, access }` reads a table through one `AccessPath`: `PointLookup { key }` when every primary-key column is fixed by an equality, `PrefixRange { prefix }` for an equality on a leading key prefix, `Range { lower, upper }` for bounds on the next key column (each a `KeyBound` tuple with an inclusive or exclusive flag, mapped to `pincore`'s prefix-bound semantics), and `FullScan` otherwise.
- `Filter { predicates }` applies the residual conjuncts that the access path does not enforce. `Project { columns }` produces the output, and `Limit { count, offset }` sits above it.
- `Update` and `Delete` take the row source of a scan with its filter. `Insert { rows }` holds rows in table column order. `CreateTable` and `DropTable` pass the bound definitions through. `TransactionControl` covers `Begin`, `Commit`, `Rollback`, `RollbackTo`, `Savepoint` and `Release`.

Access selection is rule-based and has no cost model. A WHERE conjunct becomes a key bound only when it has the form `column op value`, with `op` one of `=`, `<`, `<=`, `>`, `>=`. The value must be a non-NULL literal or a parameter of the column's exact type, and it may be written on either side. Everything else stays in the filter, including `<>`, `OR`, `NOT`, `IS NULL`, comparisons with NULL, column-to-column comparisons, and mismatched or widened types. A key expression that evaluates to NULL matches no rows. Each plan keeps the bound statement's `SchemaStamp`s and `ParameterSlot`s so prepared statements can revalidate it.

## Execution

`exec::Session` executes SQL against one `RelationalDatabase`. Preparation parses the statement once and binds and plans against the open write transaction or a fresh read snapshot. Execution checks parameters and revalidates catalog-dependent plans against the transaction that runs them.

- **Entry points.** `Session::execute(sql, params)` prepares and runs one statement. `Session::prepare(sql)` returns a `PreparedStatement`, and `Session::execute_prepared(&mut stmt, params)` revalidates and runs it. Both forms call `validated_plan` with the transaction the statement runs in, then `check_parameters`, before any row is read or written.
- **Projected point reads.** An autocommit SELECT of plain columns can reuse the table opened for guard validation. The single-column primary-key path lends a relational row and copies the requested output values. An unprepared autocommit SELECT binds and executes on one snapshot.
- **Plan interpretation** (`exec/run.rs`). A row source is a `Scan` with one access path, under optional `Filter`, `Project` and `Limit` nodes. `PointLookup` calls `get`. `PrefixRange` calls a prefix scan. `Range` calls a bounded scan, where an absent bound is an empty tuple and a NULL bound matches no rows. `FullScan` scans the table. Residual predicates are evaluated per row, and only TRUE passes. A SELECT fuses filter, projection, OFFSET and LIMIT into the scan (`exec/stream.rs`) and stops once LIMIT is met. UPDATE and DELETE collect their target rows before writing. Held rows are charged against `Limits::max_result_bytes`.
- **Row access** (`exec/store.rs`). The `Store` trait is implemented for `RelationalRead` (a snapshot) and for `RelationalWrite` (a transaction, which includes its own uncommitted writes). A write-transaction scan pages through `WriteTable::range` in chunks of 512 rows, resuming after the last primary key returned. Keys are always full primary-key tuples in key order.
- **Expressions** (`exec/eval.rs`). Values are owned `pincore::relational::Value`s. Integer arithmetic is checked in `i128` and then range-checked against the expression's bound type. Division and remainder use Rust's truncating operators, so the remainder keeps the dividend's sign. Float operators are IEEE. Comparisons are evaluated under three-valued logic, and every comparison with a NULL operand yields NULL. A parameter whose value is an integer of another width is converted to the slot's type. The conversion has already been checked to fit.
- **Writes** (`exec/dml.rs`). `INSERT` evaluates every row, checks NOT NULL and types, and inserts through `WriteTable::insert`. `UPDATE` and `DELETE` first collect every target row, so each target is written once and no row is revisited after it moves (the Halloween rule). Each assignment reads the old row. A changed primary key is applied through `WriteTable::update`, which removes the old key and inserts the new one, and an occupied new key fails with a duplicate-key error. Counts are the rows written, removed, or selected.
- **DDL.** `CREATE TABLE` and `DROP TABLE` call the `pincore` catalog operations in the same write transaction. `IF [NOT] EXISTS` uses the binder's `already_exists` and `existed` flags, so a no-op does nothing.

## Transactions

PinSQL has no transaction system of its own. `pincore` provides MVCC, snapshot isolation, write sets, primary-key uniqueness, constraints, commit conflict detection, atomic commit, recovery and durability, unchanged. PinSQL does not claim serializable isolation.

- **Autocommit.** A statement outside `BEGIN` runs in its own transaction. A `SELECT` uses a `RelationalRead` snapshot. A write or DDL statement uses a `RelationalWrite` and commits before the call returns. If the statement fails, its transaction is dropped and rolled back.
- **Explicit transactions.** `BEGIN` opens one `RelationalWrite` (owned, `'static`, so the session can hold it without a lifetime tie) and records its snapshot. `COMMIT` commits it. `ROLLBACK` drops it. A commit conflict is returned as an `Engine` error, and the transaction is gone. `BEGIN` inside a transaction and `COMMIT` or `ROLLBACK` outside one are `Transaction` errors.
- **Statement atomicity.** Inside a transaction, each write or DDL statement runs in a `pincore` savepoint through `with_savepoint`. A failing statement leaves no partial effects, and the transaction stays usable. The statement's own error is kept, and a placeholder storage error triggers the rollback. Reads inside a transaction run without a savepoint.
- **Savepoints are not executable.** `SAVEPOINT`, `RELEASE` and `ROLLBACK TO` are parsed and bound. Execution returns `ErrorKind::Unsupported`. The reason is that `pincore`'s savepoint is a scoped closure (`WriteSavepoint` borrows its transaction and is released or rolled back when dropped), so a named savepoint cannot survive across separate statements. Adding such a mark would mean changing `pincore`'s overlay, which Phase 11.8 did not do. The support status is recorded in [SQL_DIALECT.md](SQL_DIALECT.md).
- **Snapshot rule.** A transaction reads the snapshot taken at its `BEGIN`, plus its own writes. A read that started before a commit does not see it.

## Identity and schema stamps

A bound statement records, for each table it reads or writes, a `SchemaStamp`: the table's id plus a fingerprint of its name, columns, types, nullability, defaults and primary key. pincore tables carry no schema-version counter, so the fingerprint stands in for one. A prepared statement also keeps the schema and name it resolved, and `CREATE`/`DROP TABLE ... IF [NOT] EXISTS` keep an "absent" guard. Before execution, `PreparedStatement::validated_plan` looks each name up in the executing transaction's snapshot and compares stamps. If any differ, the statement is rebound from its stored AST. Rebinding checks parameter slots and result columns. A replacement table or a different persistent database returns `SchemaChanged`. A dropped or renamed-away table returns `UnknownTable`. Bound statements are never executed against a schema they were not bound to. See PREPARED_STATEMENTS.md.

## Resource limits

The lexer and parser enforce the configured fields of `pinsql::Limits`. A configured bound violation returns `ErrorKind::LimitExceeded`. The binder checks identifiers separately against the catalog naming rules.

| Limit | Default |
| --- | --- |
| SQL text length | 1 MiB |
| Tokens per source text | 65,536 |
| Expression nesting depth | 128 |
| Parameters per statement | 1,024 |
| Identifier length | 63 bytes (catalog rule) |
| Items in a list (columns, values, assignments) | 4,096 |
| Rows per `INSERT ... VALUES` | 4,096 |

The Pratt expression parser uses an explicit stack. The expression limit bounds parser nesting and the height of the output tree that the binder and evaluator walk recursively. The parser accepts `&str`. The lexer's `tokenize_bytes` validates UTF-8 for byte inputs.

## Documents

- [SQL_GRAMMAR.md](SQL_GRAMMAR.md): the accepted grammar.
- [SQL_SEMANTICS.md](SQL_SEMANTICS.md): types, NULL, conversions, overflow, comparison, transactions.
- [SQL_DIALECT.md](SQL_DIALECT.md): feature-support matrix and intentional differences from SQLite.
- [Parser implementation](SQL_PARSER.md)
- [Binder implementation](SQL_BINDER.md)
- [Prepared statements](PREPARED_STATEMENTS.md)
- [Benchmark methods and results](SQL_BENCHMARKS.md)
- [Phase 11 report](PHASE11_REPORT.md)
