# Index catalog

Index metadata is part of its table's descriptor (`TABLE_TAG` record). A descriptor that
carries no index is still written as format 1, which earlier releases read. A descriptor with
indexes or constraints is format 2: the format 1 body followed by sections.

```text
section := tag:u8  length:u16 LE  payload[length]
```

Sections appear at most once, in increasing tag order, and a format 2 descriptor has at least
one. An unknown tag is reported as `UnsupportedFormat`, never skipped.

## Section 1 — indexes

```text
count:u8 (1..=16)
repeat count:
    index id:u64 LE        allocated from the catalog object sequence, never reused
    name:u8 length + bytes identifier rules as tables (1-63 bytes, no pin_ prefix)
    flags:u8               1 unique, 2 building, 4 owned by a table constraint
    encoding:u8            entry encoding version (1)
    column count:u8 (1..=16)
    column positions:u8[]  zero-based table column positions, in comparison order
```

Decoding validates every field: positions exist, are not repeated and are indexable; ids are
at least 2 and unique within the table; names are unique within the table; unknown flags and
encodings are rejected.

## Section 2 — CHECK constraints

```text
count:u8 (>= 1)
repeat count:
    name:u8 length + bytes
    expression length:u16 LE
    expression             preorder tree, see below
```

Expression nodes (`crates/pincore/src/relational/check.rs`), at most 64 deep:

| Tag | Node | Payload |
| --- | --- | --- |
| 1 | literal | type tag (0 = NULL), then for non-NULL a u16 length and the row-format value bytes |
| 2 | column | position:u8 |
| 3 | NOT | operand |
| 4 | negate | operand |
| 5 | widen | target type tag, operand |
| 6 | IS NULL | negated:u8 (0 or 1), operand |
| 7 | binary | operator:u8 (1 OR … 14 %), left, right |

Decoding type-checks the whole tree against the table definition; an ill-typed or truncated
expression is `Corrupt`.

## Section 3 — foreign keys

```text
count:u8 (>= 1)
repeat count:
    name:u8 length + bytes
    column count:u8, column positions:u8[]   child columns, in parent primary-key order
    parent table id:u64 LE
    index id:u64 LE        the child's constraint index over exactly these columns
    on delete:u8, on update:u8                1 NO ACTION, 2 RESTRICT
```

## Section 4 — references

```text
count:u8 (>= 1)
repeat count:
    child table id:u64 LE  may be this table (self-reference)
    foreign key name:u8 length + bytes
```

The parent records every foreign key that references it, so deletes and key changes find the
referencing indexes without scanning the catalog, and `DROP TABLE` can refuse a referenced
parent. See [CONSTRAINTS.md](CONSTRAINTS.md).

## Other catalog records

| Tag | Key suffix | Value |
| --- | --- | --- |
| 0x05 | Big-endian schema ID, then index name | Little-endian table ID, then index ID |
| 0x06 | Big-endian retired index ID | Empty tombstone until the entries are purged |

Index names are unique per schema, in a namespace separate from table names. `DROP TABLE`
removes the table's index name records and writes a retirement marker for each index, in the
same transaction as the table's own retirement.

## Lifecycle states

| State | Writers maintain entries | Queries use it | How it ends |
| --- | --- | --- | --- |
| `Building` | Yes | No | Last build step marks it `Ready`, or it is dropped |
| `Ready` | Yes | Yes | `DROP INDEX`, `DROP TABLE` |

Every state change rewrites the descriptor, so writers holding the previous descriptor
conflict at commit (ADR 0011).
