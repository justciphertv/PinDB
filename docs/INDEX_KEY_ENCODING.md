# Index key encoding

```text
entry key   := 0x21  index id:u64 BE  component{n}  [primary-key suffix]
component   := 0x00                          NULL
             | 0x01  ordered value           non-null
entry value := primary-key suffix            unique index, every component non-null
             | empty                         otherwise
```

The ordered value is the primary-key encoding ([KEY_ENCODING.md](KEY_ENCODING.md)):

| Type | Encoding | Order |
| --- | --- | --- |
| BOOLEAN | one byte, 0 or 1 | false < true |
| TINYINT … BIGINT | big-endian two's complement with the sign bit flipped | numeric |
| UBIGINT | big-endian | numeric |
| TEXT | UTF-8 bytes, each 0x00 written 0x00 0xFF, terminated 0x00 0x00 | byte-wise (binary collation) |
| BLOB | as TEXT | byte-wise |
| REAL, DOUBLE | not indexable | — |

Properties, each covered by the property tests in `crates/pincore/src/relational/index/tests.rs`:

* **Order.** Comparing two entry keys byte-wise gives the same result as comparing their
  values component by component with `ValueRef::compare`, with NULL before every value. The
  test draws boundary-heavy values (extremes, zero, empty strings, embedded NUL bytes, 0xFF
  bytes) for every indexable type and a four-column composite.
* **Self-delimiting.** A component's end is found without knowing the next one, so a
  composite key never confuses `("a", "bc")` with `("ab", "c")`, and a prefix of components
  is a key prefix.
* **Round trip.** Every component decodes to its value. A TEXT or BLOB value containing a NUL
  byte decodes as `Escaped`; readers that need the value read it from the row.

## Text collation and NULLs

Text compares by UTF-8 bytes, the same as SQL comparison in PinSQL. NULL sorts first in an
index but never satisfies a comparison, so equality and range bounds always start after the
NULL entries of the bounded column. A unique index admits any number of rows with a NULL in an
indexed column; the SQL standard and SQLite behave the same way.

## Why floats are excluded

PinSQL compares floats with IEEE semantics: `NaN = NaN` is false and `-0.0 = 0.0` is true. A
byte order must either separate `-0.0` from `0.0` (wrong equality) or canonicalize them, and it
must place NaN somewhere, after which a range predicate would include or exclude it
incorrectly. Primary keys exclude floats for the same reason.

## Bounds

For an equality prefix `p` and an optional bound on the next column:

| Bound | Encoded |
| --- | --- |
| none | `[p, succ(p))` |
| `>= v` | lower `p 0x01 v` |
| `> v` | lower `succ(p 0x01 v)` |
| `<= v` | upper `succ(p 0x01 v)` exclusive |
| `< v` | upper `p 0x01 v` exclusive |
| one side only | the open side is `p 0x01` (excluding NULL) or `succ(p)` |

`succ(x)` is the shortest key greater than every key starting with `x`. A NULL bound value
selects nothing.
