# Row Format 3 (proposed)

Status: **research and isolated prototype only (Stage C2). Nothing here is integrated; no
persistent format changed.** Prototype: `crates/pinprofile/src/compactproto/row3.rs`, run with
`pinprofile compactproto`. Raw data: [`benchmarks/raw/compact-storage/`](../../benchmarks/raw/compact-storage/).
Context: [COMPACT_STORAGE_ARCHITECTURE.md](COMPACT_STORAGE_ARCHITECTURE.md), ADR
[0016](../adr/0016-compact-storage.md). Current format: [../ROW_FORMAT.md](../ROW_FORMAT.md).

## Why

On the `idxbench` fixture (key format 2) a row value is **63 bytes**: 2 header bytes (format,
schema version), 1 NULL-bitmap byte, 16 bytes of fixed `BIGINT`s (`grp`, `score`; `id` is
elided), 4 bytes of 2-byte end offsets, and 40 text bytes. Only the 40 text bytes are
information the schema does not already know. Row format 3 stores **47.9 bytes** (−24%) and keeps
decode cheaper.

## Layout

```text
row      := header nullbits [offsets] body
header   := u8   bit 7 = field-offset table present, bits 0..6 = table-local schema version 1..=127
nullbits := ceil(N / 8) bytes, N = stored columns that are nullable; bit i = nullable column i is
            NULL (declaration order); unused high bits must be zero. NOT NULL columns have no bit,
            so a table with no nullable column has no bitmap at all.
offsets  := (S - 1) bytes, S = stored columns: start of stored column j (j >= 1) relative to the
            body. Present only when the body is at most 255 bytes (the writer clears bit 7
            otherwise); readers accept both for any row of a table.
body     := the stored columns in declaration order, one encoding per type (below). A NULL column
            occupies zero bytes. Primary-key columns are not stored.
```

| Type | Encoding |
|---|---|
| Boolean | 1 byte, `0` or `1` (anything else is corrupt) |
| Int8 | 1 byte, two's complement |
| Int16, Int32, Int64 | zigzag, then LEB128 (7 bits per byte, little-endian groups, 1–10 bytes) |
| UInt64 | LEB128 |
| Float32, Float64 | 4 / 8 bytes, little-endian IEEE-754 (bit pattern preserved) |
| Text, Blob | LEB128 length, then the bytes (Text must be UTF-8) |

LEB128 must be **canonical**: no redundant trailing zero group, at most 10 bytes, no overflow of
64 bits. Canonical varints make every value one byte string, so re-encoding a decoded row is
byte-identical (verified, below). Zigzag and LEB128 are the encodings for **values**; key
components keep the order-preserving `svar`/`uvar` of [KEY_FORMAT_V2.md](../KEY_FORMAT_V2.md),
which a row never needs.

### Primary-key columns

Row format 2 elides only a leading run of fixed-width key columns. Row format 3 stores **no**
primary-key column: the reader decodes every key component from the B+ tree key with the table
descriptor (key format 2 components are self-delimiting, text and blob components included), so a
row never duplicates its key. A primary-key column cannot be NULL, so it has no bit.

### Schema versions (`ALTER TABLE ... ADD COLUMN`)

Unchanged in meaning: the header carries the table-local schema version; the descriptor gives
the stored columns of that version; columns added later are absent from older rows and read as
their default. **Explicit limit:** bit 7 of the header is the offset-table flag, so format 3
supports **127** schema versions per table (row format 2 byte allows 255). A table that would
exceed 127 versions must be rebuilt (the verified copy of `relational::migrate` does that); the
alternative of moving the flag to the table descriptor (making offset presence a per-table
choice) restores 255 and is an open decision for the implementation phase.

### Field offsets and direct projected-column decode

Without the table a projected read walks the preceding columns: a varint column is skipped by
scanning continuation bits, a text column by reading its length. With the table the reader jumps
to `body[offsets[j-1]]`. Costs one byte per stored column after the first on rows of at most 255
body bytes: **+3.0 bytes per fixture row** (50.9 vs 47.9), +0.67 MB on the fixture file. Because
the walk over a narrow row is already about as fast as the jump (below), the table is **off by
default**; it is a per-table option for wide rows that are projected often.

## Decode rules (strict)

A full decode rejects: a version the descriptor does not know; a short or truncated header,
bitmap, offset table or body; set unused bitmap bits; a non-canonical or overlong varint; a
varint outside the column's range (`Int16`, `Int32`); an invalid Boolean; invalid UTF-8; an
offset table entry that disagrees with the walked position; an offset table on a body over 255
bytes; trailing bytes after the last column when the row has an explicit length. The fast
single-column path (`column`) bounds-checks every read but does not validate the other columns,
exactly as a page checksum already covers whole-page corruption; the engine decides at the call
site whether to validate (today `RowLayout::decode` always validates the whole row).

A row's own length is derivable from the bytes (`row_len`), which Record Framing 2's optional
schema-derived value lengths use ([RECORD_FRAMING_V2.md](RECORD_FRAMING_V2.md)).

## Measurements (fixture `idxbench`, 100,000 rows × 2 tables, key format 2)

Sizes (raw: `compactproto-100k.csv`, section `rowsize`):

| Row bytes | Current (format 2) | Format 3 | Format 3 + offset table |
|---|---:|---:|---:|
| Per row | 63.0 | 47.9 | 50.9 |
| Components | 2 header + 1 bitmap + 16 ints + 4 offsets + 40 text | 1 header + 4.9 ints + 2 length + 40 text | + 3 offsets |

Decode cost, CPU only, ns per row, median of 7 timed passes over the 100,000 `items` rows, three
runs of the whole tool (release build, i9-9900K; the values below are the median of the three
runs, which agreed within 5% except where noted). The current numbers call the engine's real
`RowLayout::decode` and `RowRef::get`; the format 3 numbers are the prototype.

| Operation | Current | Format 3 | Format 3 + offsets |
|---|---:|---:|---:|
| Full row, 5 columns (key column from the key) | 109 | **80** (−27%) | 80 |
| One column: `grp` (2nd stored) | 47 | **28** (−39%) | 16 (−66%) |
| One column: `score` (3rd stored) | 45 | **27** (−40%) | 24 (−46%) |
| One column: `note` (last) | 49 | **34** (−31%) | 25 (−49%) |
| Validate all columns, then read one | 49 (the engine always validates) | 70 | 70 |

The "validate all, then read one" row is the honest like-for-like of what `RowLayout::decode`
does today (it validates the whole row); it is **not** faster in format 3 because the prototype
also materializes every value. A validating-only pass was not written; treat the last row as an
upper bound for format 3 and the fast path as available only where the engine accepts
page-checksum-level trust for single-column projection. Timings are not taken on the HDD: they
touch no I/O.

## Verification

Every one of the **400,000** fixture rows (both tables) was decoded with the engine's
`RowLayout`, encoded as format 3, decoded again, compared column by column (the key column from
the key), re-encoded with the engine's `RowLayout::encode`, and compared **byte for byte** with
the original stored value. Unit tests (`row3.rs`) cover NULLs, every type, rows over 255 bytes,
truncation at every byte, corrupt headers, bitmaps and offsets, and the varint rules.

## Compatibility

The header byte of format 3 (`1..=127`, or `129..=255` with the offset flag) overlaps the format
byte of formats 1 and 2 (`1` and `2`): **rows are not self-identifying across formats.** Format
3 is therefore a property of the whole database, recorded in the catalog meta record
([COMPACT_STORAGE_ARCHITECTURE.md](COMPACT_STORAGE_ARCHITECTURE.md)); a database never mixes row
formats, and older builds reject it before reading a row. Conversion is the verified copy.

## Open items

- A Boolean could be packed into the bitmap; no fixture column needs it.
- `DECIMAL`, dates and other future types will define their own value encodings.
- The offset-table byte width (`u8`, 255-byte bodies) could become a `u16` form for wider rows;
  rows are capped at 2,048 bytes today.
