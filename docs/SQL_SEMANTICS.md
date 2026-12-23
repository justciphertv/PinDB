# PinSQL semantics

PinSQL is statically and strictly typed. Every column has one PinDB type, every expression has one type determined at bind time, and values are never silently converted to a different type family. This is deliberately unlike SQLite's dynamic typing and type affinity. Where PinSQL follows a standard, it is PostgreSQL-style SQL behavior.

## Identifiers

- Unquoted identifiers are folded to ASCII lowercase: `Accounts`, `ACCOUNTS` and `accounts` name the same table.
- Quoted identifiers keep their exact bytes: `"accounts"` equals `accounts`, but `"Accounts"` is a different name.
- Every stored name must satisfy the catalog rule: 1–63 bytes, ASCII lowercase letters, digits and `_`, starting with a letter or `_`, not starting with `pin_`. A quoted identifier that breaks the rule (`"Accounts"`, `"my table"`) is rejected when it would be stored or resolved, with the catalog's invalid-name error. Quoting is therefore useful mainly for names that collide with reserved words (`"select"`).
- `t` resolves in the `public` schema; `s.t` resolves in schema `s`.

## Types and literals

Column types are the PinDB types listed in [SQL_GRAMMAR.md](SQL_GRAMMAR.md#type-names).

Literals start untyped and take their type from context:

| Literal | May become | Otherwise |
| --- | --- | --- |
| Integer (`42`) | any integer type if the value fits; Float32/Float64 if exactly representable | Int64 if it fits, else UInt64 |
| Decimal (`1.5`, `2e3`) | Float32 or Float64 | Float64 |
| String (`'x'`) | Text | Text |
| Blob (`X'00ff'`) | Blob | Blob |
| `TRUE`/`FALSE` | Boolean | Boolean |
| `NULL` | any type | a typeless NULL; an expression that is only `NULL` with no context is an error |

A decimal literal never becomes an integer: `INSERT INTO t (int_col) VALUES (1.0)` is a type error, not a silent truncation. A value that does not fit its target (`300` into `TINYINT`) is a numeric-overflow error at bind time.

There is no exact decimal type yet. `DECIMAL`/`NUMERIC` are rejected. Decimal literals are binary floating point and are only accepted where a float is expected.

## Parameters

A parameter's type is inferred from its context, exactly like a literal: `id = ?` takes `id`'s type; a `VALUES` position takes the target column's type; `LIMIT ?`/`OFFSET ?` are UInt64. A parameter whose type cannot be inferred (`SELECT ? FROM t`, `? = ?`) is a bind error. Executing a statement requires exactly as many values as parameters; each value must be NULL or have the inferred type, except that integer values of another integer type are accepted when they fit (range-checked at execution). Anything else is a parameter error. Floats are never converted to integers. A REAL value is not accepted for a DOUBLE parameter (no widening of parameter values). NULL is refused before execution for a parameter written directly to a NOT NULL or primary-key column, and for a `LIMIT`/`OFFSET` parameter.

## Arithmetic

- `+ - * / %` apply to two operands of the same numeric family. Integer operands of different integer types are widened to the wider type when the conversion is lossless (signed to wider signed). Mixing `UBIGINT` with a signed column, or integer with float, is a type error.
- Integer arithmetic is checked. Overflow is a numeric-overflow error, not wrap-around or a switch to floating point.
- Integer `/` truncates toward zero; `%` takes the sign of the dividend. Division or remainder by zero is an error for integers. For floats it follows IEEE 754 (`1.0/0.0` is infinity).
- `||` concatenates two Text values (or two Blob values).
- Any arithmetic or concatenation with a NULL operand yields NULL.

## Comparison and text

- Comparison operands must have the same type family (integers with integers, floats with floats, Text with Text, Blob with Blob, Boolean with Boolean). Integers of different widths compare by value.
- Text compares by UTF-8 bytes, which equals Unicode code point order. It is case-sensitive and accent-sensitive, and there are no collations. This matches SQLite's default `BINARY` collation.
- Blob compares bytewise; a shorter prefix sorts first.
- Floats compare with IEEE semantics in expressions, so `NaN = NaN` is false. (Keys cannot be floats.)
- `FALSE < TRUE`.

## NULL and three-valued logic

- Comparisons and arithmetic with NULL yield NULL (unknown). `x = NULL` is NULL, never TRUE; use `x IS NULL`.
- `IS NULL` / `IS NOT NULL` always yield TRUE or FALSE.
- `AND`, `OR` and `NOT` use SQL three-valued logic: `FALSE AND NULL` is FALSE, `TRUE OR NULL` is TRUE, `NOT NULL` is NULL.
- `WHERE` keeps a row only when its predicate is TRUE; FALSE and NULL both discard it.
- `WHERE` and boolean operators require Boolean operands. Integers are not truthy: `WHERE 1` is a type error.
- Inserting NULL into a `NOT NULL` column, or into a primary-key column, is an error. Omitted columns take their `DEFAULT` or, if nullable, NULL; an omitted `NOT NULL` column without a default is an error.

## Statements and transactions

- Outside `BEGIN`, each statement runs in its own transaction and commits durably before returning (autocommit). Read-only statements run on a snapshot.
- `BEGIN` starts one PinDB write transaction. Every statement until `COMMIT` or `ROLLBACK` reads that transaction's snapshot plus its own writes. Isolation is PinDB snapshot isolation; it is not serializable, and write skew is possible. Conflicting concurrent commits fail at `COMMIT` with a conflict error; the transaction is then rolled back.
- Statement atomicity: a statement that fails inside a transaction leaves no partial effects (it runs in a savepoint), and the transaction stays usable. This differs from PostgreSQL, which aborts the whole transaction.
- `BEGIN` inside a transaction, or `COMMIT`/`ROLLBACK` outside one, is a transaction-state error.
- DDL is transactional: `CREATE TABLE` and `DROP TABLE` inside a transaction are invisible to others until commit and are undone by rollback.
- An `UPDATE` that changes primary-key columns moves the row; it fails if the new key already exists.
- Joins combine the tables of `FROM` left to right. An inner join keeps each pair of rows whose `ON` condition is TRUE (NULL and FALSE both drop the pair); `CROSS JOIN` keeps every pair. A LEFT JOIN keeps every left row: with each right row whose `ON` is TRUE, or once with NULL in every right column when none is. `WHERE` applies to the joined rows, after LEFT JOIN padding, so it can remove padded rows. `=` between join keys follows the comparison rules above: NULL matches nothing, and NaN equals nothing, even under a hash join. Every column a statement names resolves to exactly one table; an unqualified name found in two tables is an error.
- `ORDER BY` sorts the rows that pass `WHERE` before `LIMIT` and `OFFSET` apply. Keys are evaluated against the input row, so they need not be in the select list; an output alias or a 1-based column number names an output column. NULL sorts first in ascending and last in descending order unless `NULLS FIRST`/`NULLS LAST` is given. Rows with equal keys keep the access path's order. See SQL_DIALECT.md.
- Aggregation runs after `WHERE`. `GROUP BY` groups rows whose group values are equal, NULL equal to NULL; without `GROUP BY`, an aggregate in the select list, `HAVING` or `ORDER BY` makes the whole input one group, which yields one row even when the input is empty. `HAVING` then filters groups, and `ORDER BY`, `DISTINCT` and `LIMIT` apply to the grouped rows. In a grouped query, a column reference outside an aggregate must match a `GROUP BY` expression.
- Aggregates ignore NULL arguments. `COUNT(*)` counts rows and `COUNT(e)` non-NULL values; both are BIGINT and never NULL. `SUM`, `AVG`, `MIN` and `MAX` are NULL when no non-NULL value exists. Integer `SUM` is exact and fails with `NumericOverflow` only when the final total does not fit BIGINT (UBIGINT for UBIGINT arguments). Float `SUM` uses compensated summation. `AVG` divides the exact sum by the count in DOUBLE. `MIN` and `MAX` use `ORDER BY` order. `DISTINCT` inside an aggregate counts each distinct value once, `-0.0` equal to `0.0` and NaN equal to NaN. Aggregates are not allowed in `WHERE`, `GROUP BY`, another aggregate's argument, or DML.
- `SELECT DISTINCT` drops output rows equal to an earlier one (NULL equal to NULL) and keeps the first; it applies before `ORDER BY` and `LIMIT`.
- Without `ORDER BY`, `SELECT` returns rows in the access path's order: primary-key order for key paths, index order for index paths. This is not a promise; SQL does not guarantee order without `ORDER BY`.
- `LIMIT n OFFSET m` skips `m` qualifying rows and returns at most `n`.

## Binder decisions

These choices fill gaps the sections above leave open. The binder implements them.

- `REAL` widens losslessly to `DOUBLE` in arithmetic, comparison, assignment and `DEFAULT`; narrowing (`DOUBLE` to `REAL`) and any integer-to-float conversion of a typed value are type errors.
- A signed integer widens losslessly to a wider signed integer in the same places; `UBIGINT` never widens and never mixes with a signed type.
- Unary `-` applies to signed integer and float expressions and is checked (`-` of the minimum value overflows). Negating a literal folds into the literal, so `-9223372036854775808` is `BIGINT`. Unary `-` on `UBIGINT` is a type error.
- A column is nullable unless it is `NOT NULL` or part of the primary key. Every column of a LEFT JOIN's right table is nullable, whatever its definition.
- A table in `FROM` is named by its alias when it has one and by its own name otherwise; two tables with the same name are a bind error. A qualifier names that table only (an aliased table cannot be named by its own name). `ON` may read the tables joined so far and its own table, not later ones, and may not contain an aggregate.
- A parameter compared with an untyped integer literal takes the literal's default type (`BIGINT`, or `UBIGINT` when the literal does not fit). `? = NULL` and `? = ?` are uninferable.
- Arithmetic on literals is typed, not folded: `1 + 2` is `BIGINT`, so it cannot be inserted into a narrower column. Write the literal instead.
- A decimal literal assigned to `REAL` rounds to nearest. Only a value outside the `REAL` range is an error.
- A parameter's type is fixed by the first typed position that binds it. A `SELECT`'s `WHERE` is bound before its select list and `LIMIT`/`OFFSET`; every other statement is bound in statement order. Once fixed, the type holds for every other occurrence of that parameter.
