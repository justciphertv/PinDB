# PinSQL binder

`pinsql::bind(&parsed, &mut catalog)` turns a parsed statement into a `BoundStatement`.
Unqualified tables resolve in `public`. The `Catalog` adapters read table definitions from
a relational transaction, whose schema is visible at its own snapshot. A write transaction
also sees its pending DDL. `MemoryCatalog` lets callers bind against in-memory definitions.

The binder resolves columns to positions, checks qualifiers and expands `SELECT *` in table
column order. It validates statement shape, including INSERT row widths, duplicate assignments
and table definitions. Unresolved names carry source spans in `UnknownTable` or `UnknownColumn`
errors.

Expressions carry static types and nullability. Literal conversion uses the expected type
when the value fits its conversion rules. Typed expressions use the allowed widenings.
Arithmetic is typed before execution, so `1 + 2` cannot be assigned to a `TINYINT` column
even though the literal `3` fits.

The first typed position that binds a parameter fixes its type. For example, `WHERE id = ?`
infers `BIGINT` when `id` has that type. `SELECT` binds its predicate before the projection
and limit so later expressions can use a type inferred in the predicate. An unresolved
parameter, such as a fresh `? IS NULL`, gives a semantic error. Prepared execution checks the
supplied values against the inferred slots and the statement's nullability rules.

Each table dependency has a schema stamp made from its ID and an exact definition fingerprint
covering its name, columns, types, nullability, defaults and primary key. The planner carries
those stamps forward. A prepared statement checks the executing transaction's catalog and can
rebuild its plan from the stored AST.

[Typing and NULL rules](SQL_SEMANTICS.md) · [Prepared statement revalidation](PREPARED_STATEMENTS.md)
