# PinSQL grammar

This is the grammar PinSQL accepts in Phase 11. Anything not listed is rejected with an explicit "unsupported" error that names the construct; PinSQL never accepts a prefix of a statement and silently ignores the rest.

Notation: `UPPER` words are keywords, `[x]` is optional, `{x}` is zero or more, `a | b` is a choice, `'('` is a literal token.

## Lexical structure

| Token | Rule |
| --- | --- |
| Whitespace | space, tab, CR, LF, form feed. Separates tokens; otherwise ignored |
| Line comment | `--` to end of line or end of input |
| Block comment | `/*` … `*/`. Not nested. Unterminated is an error |
| Keyword | a reserved word below, matched ASCII case-insensitively |
| Identifier | `[A-Za-z_][A-Za-z0-9_]*` that is not a reserved word. Folded to ASCII lowercase |
| Quoted identifier | `"…"`, with `""` for one `"`. Case preserved exactly. Must not be empty |
| String | `'…'`, with `''` for one `'`. No backslash escapes. May span lines |
| Blob | `X'…'` or `x'…'`, an even number of hex digits |
| Integer | `[0-9]+`. Value must fit in u64, else a literal error |
| Decimal | `[0-9]+ '.' [0-9]* [exp]`, `'.' [0-9]+ [exp]`, or `[0-9]+ exp`, where `exp = (e|E) [+|-] [0-9]+` |
| Parameter | `?` (next position) or `$N` with `N` in 1..=1024. A statement uses one style, not both |
| Operators | `=` `<>` `!=` `<` `<=` `>` `>=` `+` `-` `*` `/` `%` `||` |
| Punctuation | `(` `)` `,` `;` `.` |

A digit run followed directly by an identifier character (`12abc`) is a malformed-literal error. Any other character is an invalid-character error.

Reserved words: `ADD ALL ALTER AND AS ASC BEGIN BETWEEN BIGINT BLOB BOOLEAN BY BYTEA CAST COLUMN COMMIT CREATE DEFAULT DELETE DESC DISTINCT DOUBLE DROP EXISTS FALSE FLOAT FROM GROUP HAVING IF IN INSERT INT INTEGER INTO IS JOIN KEY LIKE LIMIT NOT NULL OFFSET ON OR ORDER PRECISION PRIMARY REAL RELEASE ROLLBACK SAVEPOINT SELECT SET SMALLINT TABLE TEXT TINYINT TO TRANSACTION TRUE UBIGINT UNIQUE UPDATE VALUES VARCHAR WHERE WORK`.

Some reserved words (`JOIN`, `GROUP`, `LIKE`, …) exist only so the parser can report "unsupported" precisely instead of a generic syntax error.

## Statements

```
script        = statement { ';' statement } [';']
statement     = create_table | drop_table | create_index | drop_index
              | insert | select | update | delete
              | begin | commit | rollback | savepoint | release
              | analyze | explain

analyze       = ANALYZE [table_name]      (ANALYZE is a contextual word)
explain       = EXPLAIN [COSTS] ( select | insert | update | delete )
              | EXPLAIN ANALYZE select
                (EXPLAIN, COSTS and ANALYZE here are contextual words)

create_table  = CREATE TABLE [IF NOT EXISTS] table_name
                '(' table_element { ',' table_element } ')'
table_element = column_def | PRIMARY KEY '(' ident { ',' ident } ')' | table_constraint
column_def    = ident type_name { column_constraint }
column_constraint = NOT NULL | NULL | PRIMARY KEY | DEFAULT literal_expr
              | [CONSTRAINT ident] ( UNIQUE | CHECK '(' expr ')' | references )
table_constraint = [CONSTRAINT ident]
                ( UNIQUE '(' ident { ',' ident } ')'
                | CHECK '(' expr ')'
                | FOREIGN KEY '(' ident { ',' ident } ')' references )
references    = REFERENCES table_name [ '(' ident { ',' ident } ')' ] [MATCH SIMPLE]
                { ON (DELETE | UPDATE) (NO ACTION | RESTRICT) }
                -- CONSTRAINT, CHECK, FOREIGN, REFERENCES, MATCH, SIMPLE, NO, ACTION and
                -- RESTRICT are contextual words, not reserved: they remain valid names.
                -- CASCADE, SET NULL, SET DEFAULT, MATCH FULL/PARTIAL and DEFERRABLE are
                -- recognized and rejected as Unsupported.

drop_table    = DROP TABLE [IF EXISTS] table_name

create_index  = CREATE [UNIQUE] INDEX [IF NOT EXISTS] ident ON table_name
                '(' ident [ASC] { ',' ident [ASC] } ')'
drop_index    = DROP INDEX [IF EXISTS] [ident '.'] ident

insert        = INSERT INTO table_name [ '(' ident { ',' ident } ')' ]
                VALUES row { ',' row }
row           = '(' expr { ',' expr } ')'

select        = SELECT select_list FROM table_name
                [WHERE expr] [LIMIT expr [OFFSET expr]]
select_list   = '*' | select_item { ',' select_item }
select_item   = expr [[AS] ident]

update        = UPDATE table_name SET assignment { ',' assignment } [WHERE expr]
assignment    = ident '=' expr

delete        = DELETE FROM table_name [WHERE expr]

begin         = BEGIN [TRANSACTION | WORK]
commit        = COMMIT [TRANSACTION | WORK]
rollback      = ROLLBACK [TRANSACTION | WORK] [TO [SAVEPOINT] ident]
savepoint     = SAVEPOINT ident
release       = RELEASE [SAVEPOINT] ident

table_name    = ident [ '.' ident ]          -- [schema '.'] table; default schema is public
ident         = identifier | quoted_identifier
```

A table may declare its key either with column-level `PRIMARY KEY` on exactly one column or with one table-level `PRIMARY KEY (...)`, not both. Every table needs a primary key.

## Type names

| SQL | PinDB type |
| --- | --- |
| `BOOLEAN` | Boolean |
| `TINYINT` | Int8 |
| `SMALLINT` | Int16 |
| `INT`, `INTEGER` | Int32 |
| `BIGINT` | Int64 |
| `UBIGINT` | UInt64 |
| `REAL`, `FLOAT` | Float32 |
| `DOUBLE`, `DOUBLE PRECISION` | Float64 |
| `TEXT`, `VARCHAR`, `VARCHAR(n)` | Text (the length is parsed and rejected unless it is omitted; length limits are not yet enforced) |
| `BLOB`, `BYTEA` | Blob |

`DECIMAL`/`NUMERIC` are not supported: PinDB has no exact decimal storage type yet.

## Expressions

Precedence, lowest first. All binary operators are left-associative except comparisons, which are non-associative (`a < b < c` is a syntax error).

| Level | Operators |
| --- | --- |
| 1 | `OR` |
| 2 | `AND` |
| 3 | `NOT` (prefix) |
| 4 | `IS [NOT] NULL` (postfix), `=` `<>` `!=` `<` `<=` `>` `>=` |
| 5 | `||` |
| 6 | `+` `-` |
| 7 | `*` `/` `%` |
| 8 | unary `-` `+` |
| 9 | primary |

```
primary = literal | parameter | column_ref | '(' expr ')'
literal = integer | decimal | string | blob | TRUE | FALSE | NULL
column_ref = ident [ '.' ident ]           -- [table '.'] column
literal_expr = ['-' | '+'] literal         -- DEFAULT accepts only a constant
```

Level 4 is non-associative as a whole: `a = b = c`, `a = b IS NULL` and `a IS NULL IS NULL` are syntax errors; parenthesize instead.

Expression size is bounded by tree height, not only by parenthesis nesting. Every node's height must be at most `Limits::max_expression_depth` (default 128), so a flat chain such as `1+1+…+1` is capped at 128 terms and longer chains return `LimitExceeded`. This keeps every later recursive walk (binder, planner, `Drop`) within a fixed stack budget. The parser itself uses an explicit heap stack, so hitting the limit never overflows the thread stack. `SELECT` without `FROM` is a syntax error.

`LIMIT` and `OFFSET` take an integer literal or a parameter. `ORDER BY` (Phase 14B) comes after `WHERE` and before `LIMIT`:

```
order_by   = ORDER BY order_item { ',' order_item }
order_item = expr [ ASC | DESC ] [ NULLS ( FIRST | LAST ) ]
```

Phase 14C adds `DISTINCT`, `GROUP BY`, `HAVING` and function calls:

```
select     = SELECT [ DISTINCT | ALL ] items FROM table [ WHERE expr ]
             [ GROUP BY expr { ',' expr } ] [ HAVING expr ] [ order_by ] [ LIMIT ... ]
call       = ident '(' ( '*' | [ DISTINCT ] [ expr { ',' expr } ] ) ')'
```

A call is a primary. Its arguments are expressions parsed under the same depth limit. The
parser accepts any name; the binder accepts only the aggregates `COUNT`, `SUM`, `AVG`, `MIN` and
`MAX` and reports any other name as unsupported. `BETWEEN`, `IN`, `LIKE`, `CAST` and subqueries
are recognized and rejected as unsupported.

Phase 14D adds joins. `table` above becomes a FROM clause:

```
from       = table_name [ [ AS ] ident ] { join }
join       = [ INNER ] JOIN table_name [ [ AS ] ident ] ON expr
           | LEFT [ OUTER ] JOIN table_name [ [ AS ] ident ] ON expr
           | CROSS JOIN table_name [ [ AS ] ident ]
```

A table alias is an identifier. Written without `AS`, it cannot be one of the words that start
a join or an unsupported clause (`left`, `right`, `inner`, `outer`, `cross`, `natural`, `full`,
`using`, `union`, `intersect`, `except`, `with`, `returning` and the like); with `AS` it can.
`RIGHT`, `FULL` and `NATURAL` joins, `USING` and comma joins (`FROM t, u`) are recognized and
rejected as unsupported. A column reference may be qualified as `table.column` or
`alias.column` anywhere in the statement.
