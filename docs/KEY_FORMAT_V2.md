# Key format 2

Status: **implemented, the default for new databases since Dec 31, 2026** ([ADR 0034](adr/0034-benchmarked-formats-by-default.md)).
Format 1 is still created by `RelationalDatabase::create_with_key_format(.., KeyFormat::V1)`. Approved in
[ADR 0015](adr/0015-compact-key-format.md); the design and its measurements are in
[research/COMPACT_INDEX_LAYOUT.md](research/COMPACT_INDEX_LAYOUT.md). Converting a database
between formats is a verified copy ([KEY_FORMAT_MIGRATION.md](KEY_FORMAT_MIGRATION.md)).

Format 2 changes **key bytes only**: row keys, secondary-index entry keys and the primary key
stored in unique-index values. Page layout, slotted area, B+ tree node layout, row encoding of
non-key columns, the WAL (v1 and v2) and the recovery journal are unchanged.

## Version identification

- The key format is recorded once per database, as the version of the catalog META record:
  `1` for format 1, `2` for format 2. Every table and index in a database uses that one format.
- `RelationalDatabase::key_format()` reports it. A database's format never changes in place.
- A build that predates format 2 fails to open a format-2 database with
  `UnsupportedFormat(2)` while reading META, before it reads any row or index entry. This build
  rejects any other version the same way (`UnsupportedFormat(n)`).
- This build reads and writes both formats.

## Encodings

### Unsigned varint (`uvar`)

One length byte `n` (0–8), then the `n` minimal big-endian bytes of the value. Zero is `00`.
Longer means larger, so byte order equals numeric order. A body whose first byte is `00`, or a
length above 8, is rejected as non-canonical.

### Signed varint (`svar`)

- `v ≥ 0`: length byte `0x80 + n`, then the `n` minimal big-endian bytes. Zero is `80`.
- `v < 0`: length byte `0x80 − n`, then the low `n` two's-complement bytes, where `n` is the
  smallest length whose sign extension reproduces `v`. `−1` is `7F FF`; `−256` is `7E FF 00`.

Length bytes `0x78`–`0x88` cover every `i64`. The decoder re-encodes the value and rejects any
input that is not the unique shortest form, or whose sign disagrees with its length byte.

### Values

| Type | Format 1 | Format 2 |
|---|---|---|
| `BOOLEAN` | 1 byte, `00`/`01` | unchanged |
| `TINYINT` (`Int8`) | 1 byte, sign bit flipped | unchanged |
| `SMALLINT`, `INT`, `BIGINT` | 2, 4, 8 bytes big-endian, sign bit flipped | `svar`; decoding rejects values outside the column type |
| `UBIGINT` | 8 bytes big-endian | `uvar` |
| `TEXT`, `BLOB` | `00` escaped as `00 FF`, terminated by `00 00` | unchanged, except the unterminated case below |
| `REAL`, `DOUBLE` | not keyable | not keyable |

### Namespaces

```text
row namespace    := 0x20 uvar(table id)      (format 1: 0x20 + 8-byte big-endian id)
index namespace  := 0x21 uvar(index id)      (format 1: 0x21 + 8-byte big-endian id)
```

Ids below 256 take 3 bytes instead of 9. The exclusive end of a namespace is the namespace of
`id + 1`, which sorts after every key of `id` because a longer `uvar` is always larger.

### Row keys

```text
row key := row namespace  pk-component{n}
```

Primary-key components never carry a NULL tag (primary-key columns are NOT NULL) and text and
blob components are always terminated.

### Index entries

```text
entry key   := index namespace  component{n}  [pk-suffix]
component   := value                          (NOT NULL column: no tag)
             | 00 | 01 value                  (nullable column: NULL / present tag)
pk-suffix   := pk-component{n}                (non-unique index, or a NULL in a unique key)
entry value := pk-component{n}                (unique index, no NULL component)
             | empty
```

- **NOT NULL components** omit the tag. Encoding a NULL into one fails with `NullRequired`;
  the decoder never produces one.
- **Unterminated last component.** In a unique entry with no NULL component, nothing follows
  the last component (the primary key is the value), so a last `TEXT` or `BLOB` component is
  written without its `00 00` terminator and ends at the end of the key. Escaping still applies,
  so a key cannot end in a lone `00`; the decoder rejects one.
- A unique entry that contains a NULL is written in the non-unique form, with the primary-key
  suffix in the key, exactly as in format 1.

### Range bounds

Bounds are built from the same component encodings. For an unterminated last component the
smallest key strictly after value `x` and all its extensions is `x` followed by `00`, which no
valid key equals; `INDEX_KEY_ENCODING.md` § Bounds is unchanged in meaning.

### Row encoding

Row format 2 elides leading fixed-type primary-key columns from the stored row. In key format 1
their offsets in the key are static. In key format 2 their widths vary, so the reader rebuilds
each elided column by walking the row key's leading components with the descriptor's types.

## Worked example

`idxbench` row id 50,000 (`grp` 0, `score` 50,000), table id 1:

| Bytes | Format 1 | Format 2 |
|---|---|---|
| Row key | `20 00..01 80 00 00 00 00 00 C3 50` (17) | `20 01 01 82 C3 50` (6) |
| `by_score` key (NOT NULL, non-unique) | 32 bytes in leaf | `21 01 04 82 C3 50 82 C3 50` |

Measured per-row leaf bytes for the three-index `idxbench` table: 201 in format 1 and 134 in
format 2 (research estimate; [STORAGE_DENSITY_REPORT.md](STORAGE_DENSITY_REPORT.md) has the
measured footprint).

## Properties and how they are tested

| Property | Test |
|---|---|
| `uvar`/`svar` byte order equals numeric order at every length boundary ±1; non-canonical forms rejected | `relational::index::tests_v2::varints_order_round_trip_and_reject_non_canonical_forms` |
| Entry byte order equals relational order for 14 shapes (every keyable type nullable and NOT NULL, a 4-column composite), unique and non-unique | `encoded_order_matches_relational_order_unique_and_not` |
| Components round-trip and the primary key is recovered | `components_round_trip_and_recover_the_primary_key` |
| Bounds select exactly the matching entries, including unterminated components and prefixes | `bounds_select_exactly_the_matching_entries` |
| Truncated, non-canonical and lone-`00` entries are rejected; NULL into NOT NULL fails | `compact_entries_are_smaller_and_corruption_is_rejected` |
| Every accepted entry re-encodes byte-for-byte; accepted varints are canonical and ordered | fuzz target `compact_key` (`pinfuzz --target compact_key`, `tests/decoder_corruption.rs`) |
| The whole relational and SQL suite (unique and foreign-key constraints, prepared statements, snapshots, recovery) on format 2 | every test in the default build (ADR 0034); format 1 with `--features pincore/test-legacy-formats` |

`test-legacy-formats` is a qualification-only feature: it makes `RelationalDatabase::create`
choose format 1 (it replaced `test-key-format-2` when format 2 became the default). Because
`--all-features` enables it, the qualification gate runs the suite once on each format.

## Limitations

- Format 2 became the default for new databases on Dec 31, 2026 (ADR 0034).
- Earlier builds cannot read format 2. Downgrading is a verified copy into a format-1 database.
- Record framing (1-byte key lengths, 2-byte slots) and prefix compression are not part of
  format 2; they change the page format and need separate approval.
