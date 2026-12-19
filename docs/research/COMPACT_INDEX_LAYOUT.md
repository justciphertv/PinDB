# Proposed compact key and index-entry layout (database format 2)

Status: **Stage 1 approved (ADR 0015) and implemented as key format 2; the as-built
specification is [../KEY_FORMAT_V2.md](../KEY_FORMAT_V2.md).** Original proposal follows. Evidence:
[COMPACT_INDEX_FORMAT.md](COMPACT_INDEX_FORMAT.md). Integrating it changes the persistent key
format, so tree pages written with it cannot be read by earlier builds.

## Scope

Stage 1 (this proposal) changes **key bytes only**: row keys, secondary-index entry keys and
the primary-key references in index values. Page layout, slotted area, B+ tree node layout,
row format, WAL and journal formats are unchanged. Stage 2 (record framing, prefix compression,
split and merge policy) is listed at the end and needs its own approval, because it changes the
page format.

## Encodings

### Namespace and object ids

`namespace:u8` followed by the table or index id as an order-preserving unsigned varint
(`uvar`, below). Ids under 256 take 3 bytes (namespace, length, id) instead of 9.

### Order-preserving unsigned integer (`uvar`)

One length byte `n` (0–8) followed by the `n` minimal big-endian bytes of the value (`0` is
`0x00`). A longer encoding always means a larger value, so byte order equals numeric order.

### Order-preserving signed integer (`svar`)

Negative and non-negative values must order correctly and stay self-delimiting:

- `v ≥ 0`: length byte `0x80 + n`, then the `n` minimal big-endian bytes of `v`
  (`0` is `0x80`).
- `v < 0`: length byte `0x80 − n`, then the `n` minimal big-endian bytes of `v` in **two's
  complement with the leading 0xFF bytes removed**, which for a fixed `n` orders numerically.
  `n` is the smallest length such that the value sign-extends correctly (`−1` is `0x7F 0xFF`,
  `−256` is `0x7E 0xFF 0x00`).

Length bytes 0x78–0x88 therefore cover every `i64`; 0x80 is zero. Booleans keep one byte.
`UBIGINT` uses `uvar`.

### Components

- **NOT NULL column:** the ordered value alone. The NULL / non-NULL tag is omitted because the
  index definition guarantees a value.
- **Nullable column:** unchanged: `0x00` NULL or `0x01` + value.
- **TEXT and BLOB:** unchanged escaping (`0x00` → `0x00 0xFF`, terminator `0x00 0x00`), except
  that the **last component of a unique-index key** carries no terminator: nothing follows it
  (the primary key is the entry value), so the end of the key delimits it.

### Entry and row keys

```text
row key     := 0x20 uvar(table id) pk-component{n}
entry key   := 0x21 uvar(index id) component{n} [pk-suffix]
pk-suffix   := pk-component{n}            (non-unique entries, or a NULL in a unique key)
entry value := pk-component{n}            (unique entries with no NULL component)
             | empty
```

Primary-key components use the same per-type encodings. Row format 2's elision of leading
fixed-width primary-key columns must change, because their key widths are no longer fixed: the
reader rebuilds them by decoding the key with the descriptor (it already knows the types).

## Worked examples (`idxbench` row id 50,000: grp 0, score 50,000)

`svar(50000)` is `82 C3 50`; `svar(0)` is `80`; `uvar(1)` is `01 01`.

| Record (leaf bytes include the 2-byte key length and 4-byte slot) | Current | Proposed |
|---|---:|---:|
| Row key `20 01 01 82 C3 50` | 17 | 6 |
| Row record | 86 | 75 |
| `by_email` key `21 01 02` + 16 text bytes (no terminator), value `82 C3 50` | 42 | 28 |
| `by_grp_score` key `21 01 03 80 82 C3 50 82 C3 50` | 41 | 16 |
| `by_score` key `21 01 04 82 C3 50 82 C3 50` | 32 | 15 |
| **Bytes per row** | **201** | **134** |

The prototype's C3 measured 130 bytes per row because it stored ids as a raw byte; `uvar` costs
one more byte per record so ids above 255 need no second format.

## Version identification and compatibility

- The database descriptor gains **key format version 2**, recorded in the catalog meta record
  that `catalog::next_id` already validates. Every page, table and index of one database uses
  one key format; there is no per-table mix.
- Builds before format 2 reject such a database when opening the catalog with
  `UnsupportedFormat(2)`, before reading any row or index entry.
- Format-1 databases keep working unchanged; this build reads and writes both formats.
- **Migration** is a rewrite, never an in-place edit: copy every row into a new database (a
  `pindb migrate` command built on the bounded index build), verify row and index counts and
  `verify_indexes`, then swap the files. An interrupted migration leaves the original intact.
  Downgrade is the same rewrite in the other direction.

## Ordering properties to prove before integration

The existing index property tests (`relational/index/tests.rs`) extended to both formats:
byte order equals `ValueRef::compare` for every indexable type including `i64::MIN`, `-1`, `0`,
`1`, `i64::MAX` and every length boundary (±2^8k); composite keys never confuse component
boundaries; prefixes of components stay key prefixes; round trips; bounds encoding
(`INDEX_KEY_ENCODING.md` § Bounds) unchanged in meaning.

## Stage 2 (separate approval, page-format change)

Measured or estimated in the research:

1. **Split and merge policy** for small records: the current `Split::RunEnd` prefix heuristic
   dropped leaf fill to 54% with compact keys. Replace with an explicit append/sequential
   detector (last-insert position) and sibling redistribution before splitting. Needed to keep
   leaves above about 85% full.
2. **Record framing:** 1-byte key length below 128 bytes and 2-byte slot offsets (estimated
   −12 bytes per row).
3. **In-leaf prefix compression** against the previous record (estimated −21 bytes per row),
   which changes how a leaf is searched (binary search over restart points).

Only stage 1 plus stage 2 items 1–2 are estimated to bring the footprint near SQLite's; none of
them alone reaches it.
