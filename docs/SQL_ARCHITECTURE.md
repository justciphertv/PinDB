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
| Lexer | `lexer` | `&str` | `Token { kind, span }` stream, borrowing the source | No |
| Parser | `parser` | tokens | `ast::Statement` with spans | No |
| Binder | `binder` | AST + catalog snapshot | `bound::Statement`: resolved table id, column positions, types, parameter types, schema version | Reads catalog only |
| Planner | `plan` | bound statement | `plan::LogicalPlan`: a `PlanNode` tree with an access path (point lookup, prefix range, range, full scan) | No |
| Executor | `exec` | plan + parameter values + transaction | rows / affected count | Yes, through the relational API only |
| Session | `session` | SQL text | executes statements; owns autocommit and `BEGIN`/`COMMIT` state | Yes |
| Prepared | `prepared` | SQL text once | a reusable bound plan with a schema guard | Rebinds when the guard fails |

Every stage returns `pinsql::Error`, which carries an error kind, a message, and an optional byte `Span` into the original SQL.

## Logical plans

`plan::plan(BoundStatement) -> LogicalPlan` turns a bound statement into a tree of `PlanNode`s. Rows flow from the leaves up to the root:

- `Scan { table, access }` reads a table through one `AccessPath`: `PointLookup { key }` when every primary-key column is fixed by an equality, `PrefixRange { prefix }` for an equality on a leading key prefix, `Range { lower, upper }` for bounds on the next key column (each a `KeyBound` tuple with an inclusive or exclusive flag, mapped to `pincore`'s prefix-bound semantics), and `FullScan` otherwise.
- `Filter { predicates }` applies the residual conjuncts that the access path does not enforce. `Project { columns }` produces the output, and `Limit { count, offset }` sits above it.
- `Update` and `Delete` take the row source of a scan with its filter. `Insert { rows }` holds rows in table column order. `CreateTable` and `DropTable` pass the bound definitions through. `TransactionControl` covers `Begin`, `Commit`, `Rollback`, `RollbackTo`, `Savepoint` and `Release`.

Access selection is rule-based and has no cost model. A WHERE conjunct becomes a key bound only when it has the form `column op value`, with `op` one of `=`, `<`, `<=`, `>`, `>=`. The value must be a non-NULL literal or a parameter of the column's exact type, and it may be written on either side. Everything else stays in the filter, including `<>`, `OR`, `NOT`, `IS NULL`, comparisons with NULL, column-to-column comparisons, and mismatched or widened types. A key expression that evaluates to NULL matches no rows. Each plan keeps the bound statement's `SchemaStamp`s and `ParameterSlot`s so prepared statements can revalidate it.

## Transactions

PinSQL has no transaction system of its own. A session either runs each statement in its own `RelationalWrite` (autocommit) or holds one `RelationalWrite` between `BEGIN` and `COMMIT`/`ROLLBACK`. Read-only statements in autocommit use a `RelationalRead` snapshot. MVCC, snapshot isolation, transaction-local write sets, primary-key uniqueness, constraints, atomic commit, crash recovery and durability all come from `pincore` unchanged. PinSQL does not claim serializable isolation.

Each statement inside an explicit transaction runs inside a `pincore` savepoint, so a failing statement leaves no partial effects and the transaction remains usable (statement-level atomicity). SQL `SAVEPOINT` / `RELEASE` / `ROLLBACK TO` need named savepoints that outlive one call; the current `pincore` savepoint API is scoped to a borrow. Phase 11.8 decides whether to add a non-scoped overlay mark to `pincore` or keep those statements parsed and bound but not executable. The support matrix in [SQL_DIALECT.md](SQL_DIALECT.md) records which.

## Identity and schema versions

A bound statement records, for each table it reads or writes, a `SchemaStamp`: the table's id plus a fingerprint of its name, columns, types, nullability, defaults and primary key. pincore tables carry no schema-version counter, so the fingerprint stands in for one. A prepared statement also keeps the schema and name it resolved, and `CREATE`/`DROP TABLE ... IF [NOT] EXISTS` keep an "absent" guard. Before execution, `PreparedStatement::validated_plan` looks each name up in the executing transaction's snapshot and compares stamps. If any differ, the statement is rebound from its stored AST. The rebind is accepted only if parameter types and result columns are unchanged; otherwise it returns `SchemaChanged`. A dropped or renamed-away table returns `UnknownTable`. Bound statements are never executed against a schema they were not bound to. See PREPARED_STATEMENTS.md.

## Resource limits

All limits are fields of `pinsql::Limits` with documented defaults; exceeding one returns `ErrorKind::LimitExceeded` and never panics.

| Limit | Default |
| --- | --- |
| SQL text length | 1 MiB |
| Tokens per statement batch | 65,536 |
| Expression nesting depth | 128 |
| Parameters per statement | 1,024 |
| Identifier length | 63 bytes (catalog rule) |
| Items in a list (columns, values, assignments) | 4,096 |
| Rows per `INSERT ... VALUES` | 4,096 |

Recursion in the parser is bounded by the depth limit, so malicious nesting cannot exhaust the stack. Every parser loop consumes a token or exits, so the parser cannot loop forever. Input is `&str`, so malformed UTF-8 is rejected by the caller's conversion; the `&[u8]` entry point validates UTF-8 first.

## Documents

- [SQL_GRAMMAR.md](SQL_GRAMMAR.md): the accepted grammar.
- [SQL_SEMANTICS.md](SQL_SEMANTICS.md): types, NULL, conversions, overflow, comparison, transactions.
- [SQL_DIALECT.md](SQL_DIALECT.md): feature-support matrix and differences from SQLite and PostgreSQL.
- [SQL_PARSER.md](SQL_PARSER.md), [SQL_BINDER.md](SQL_BINDER.md), [PREPARED_STATEMENTS.md](PREPARED_STATEMENTS.md), [SQL_BENCHMARKS.md](SQL_BENCHMARKS.md).
