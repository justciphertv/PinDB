# Compact index and row-key encodings: research (Phase 13.6D)

Status: **research and isolated prototype only; no format change is integrated.** The proposed
byte layout is in [COMPACT_INDEX_LAYOUT.md](COMPACT_INDEX_LAYOUT.md) and needs owner approval
before any page, key or index format changes. Raw data:
[benchmarks/raw/compact-index/](../../benchmarks/raw/compact-index/).

## Question

Why does PinDB change more pages than SQLite for the same indexed inserts, and how much of the
gap can denser index entries and row keys close?

## Two workloads, not one

The Phase 13.6B figure of **386 pages per 500-row commit** comes from the `pinprofile walproto`
`sql_indexed` workload (1,000 groups). The timed `idxbench` insert uses 6,250 groups
(`rows / 16`), so consecutive ids spread over fewer `by_grp_score` leaves and it changes about
**80 pages** per commit. Both insert phases use `score = id` (sequential). Both are reported
below; the targets in the requirements refer to the first.

| 500-row, three-index insert, 100k rows | PinDB (engine) | Prototype C0 | SQLite 3.55.0 |
|---|---:|---:|---:|
| `walproto sql_indexed` pages per commit | 386 | 405 | 125 (3.40.1, Phase 13.6B) |
| `idxbench` pages per commit | 75–86 | 93 | 35.6 |

The prototype runs the real `pincore` B+ tree over a counting memory pager and differs from the
engine only in the load batching, so it lands within 5–15% of the engine's measured WAL frames.

## Byte-level breakdown (current encoding, `idxbench` schema)

Table `items(id BIGINT PK, email TEXT, grp BIGINT, score BIGINT, note TEXT)`, all NOT NULL,
email 16 bytes, note 24 bytes. Every byte of each record as stored in a leaf:

| Field | Row | `by_email` (unique) | `by_grp_score` | `by_score` |
|---|---:|---:|---:|---:|
| Slot directory entry | 4 | 4 | 4 | 4 |
| Key length prefix | 2 | 2 | 2 | 2 |
| Namespace byte (`0x20` / `0x21`) | 1 | 1 | 1 | 1 |
| Table or index id (u64 BE) | 8 | 8 | 8 | 8 |
| NULL / non-NULL tag per component | — | 1 | 2 | 1 |
| Secondary-key components | — | 16 + 2 terminator | 8 + 8 | 8 |
| Primary key (u64, fixed) | 8 (key) | 8 (value) | 8 (suffix) | 8 (suffix) |
| Row header, NULL bitmap, slots | 3 + 20 | — | — | — |
| Row text payload | 40 | — | — | — |
| **Total** | **86** | **42** | **41** | **32** |

That is **201 bytes per row**, 115 of them in the three indexes. Metadata that the index
definition already implies costs 9–11 bytes per index record (8-byte id, 1–2 tags); fixed
8-byte integers cost 6–7 bytes each for values below 2^24; per-record framing (slot + key
length) is 6 bytes. Page headers (32 + 24 + 8 bytes per page) and separator keys in interior
nodes are under 2% of the footprint at 100k rows. There is no alignment padding.

SQLite stores the same index records as a varint header, serial types, varint integers and a
varint rowid, framed by a 1–2 byte payload length and a 2-byte cell pointer: about 25, 15 and
12 bytes for the three index records and about 58 bytes for the row, roughly **110 bytes per
row**. It also omits the table id from rows (one B-tree per table) and NULL tags (serial types).

Measured footprint after the same 100k-row load (`idxbench`, both tables): SQLite 3.55.0
**2,082 pages (17.1 MB)**. The PinDB prototype C0 needs 3,369 pages for `items` alone, at about
73% leaf fill.

## Candidates measured in the prototype

`pinprofile compactidx` (real B+ tree, only the entry bytes differ; order-preserving encodings
only):

- **C0** current.
- **C1** schema-aware: no NULL tag for NOT NULL components; namespace id as one byte.
- **C2** C1 plus order-preserving variable-length integers (length byte, minimal big-endian
  bytes) for integer components and primary-key suffixes.
- **C3** C2 plus an unterminated trailing TEXT component in unique-index keys.

| `idxbench` (6,250 groups) | Bytes/row | Leaf pages | Pages per 500-row txn |
|---|---:|---:|---:|
| C0 | 201 | 3,336 | 93 |
| C1 | 169 | 2,817 | 75 |
| C2 | 132 | 3,009 | 53 |
| C3 | 130 | 2,951 | 52 |
| SQLite 3.55.0 (engine) | ≈110 | — | 35.6 |

| `walproto` (1,000 groups) | Bytes/row | Leaf pages | Pages per 500-row txn |
|---|---:|---:|---:|
| C0 | 201 | 3,189 | 405 |
| C1 | 169 | 2,623 | 303 |
| C2 | 132 | 2,941 | 179 |
| C3 | 130 | 2,892 | 182 |
| SQLite (3.40.1, Phase 13.6B) | — | — | 125 |

Findings:

1. **Schema-aware encoding and compact integers cut pages per transaction by 44–56%.** They
   do not reach SQLite: C3 still changes 1.45× SQLite's pages in both workloads.
2. **Leaf fill fell from about 74% (C1) to about 54% (C2)**, so C2 has more leaves than C1
   despite 22% fewer bytes. The cause is the split heuristic (`Split::RunEnd`), which detects
   runs by comparing shared prefixes with neighbouring keys. It was tuned for 9-byte namespace
   prefixes and misfires once the shared prefix shrinks to 2 bytes, packing the left leaf to
   7/8 on scattered inserts. A compact format must be designed together with the split policy.
3. **Separator truncation** changes interior nodes only (32 of 3,369 pages) and cannot move
   pages-per-transaction materially; it is not worth a format change on its own.
4. **Unique-index primary-key references** are already minimal in layout (value, not key); the
   saving is from the integer encoding (8 → 4 bytes here).

## Estimates (not measured)

These need page-format changes the prototype cannot simulate with the current B+ tree. They are
computed from the measured layout and labelled as estimates.

| Change | Saving per row | Basis |
|---|---:|---|
| 1-byte key length for keys under 128 bytes, 2-byte slots | 12 bytes (3 per record) | Arithmetic |
| In-leaf prefix compression (shared prefix with the previous key, minus a 1-byte length) | ≈21 bytes on C3 | Mean shared prefix with the sorted predecessor: 4.3, 9.9, 6.1, 4.3 bytes |
| C3 + both | ≈97 bytes/row | — |

At the C1 fill factor (74%), 97 bytes/row would be about 131 bytes per row of leaf space,
roughly 1.2× SQLite's ≈110. Beating SQLite's footprint therefore also needs leaf fill above
about 85% (better split and merge policy, for example redistributing into a sibling before
splitting, as SQLite's three-way balance does).

## Combined configurations

| Configuration | `idxbench` pages per txn | WAL bytes per txn | Indexed insert |
|---|---:|---:|---:|
| 1. Current engine, WAL v1 | 75–86 (measured) | 615–700 KB (measured) | 24.9 µs/row (measured) |
| 2. Current engine, WAL v2 | 75–86 (measured) | 345–460 KB (measured) | 24.9 µs/row (measured, no change) |
| 3. Compact prototype C3, full-page WAL | 52 (prototype) | 426 KB (= 52 × 8,200, derived) | not measurable: format not integrated |
| 4. Compact prototype C3, WAL v2 | 52 (prototype) | not measured | not measurable |
| SQLite 3.55.0 | 35.6 | 292 KB | 6.28 µs/row |

Configurations 3 and 4 are not added up from estimates. The insert time cannot be predicted from
page counts alone: in configuration 1 the commit takes about 12 ms per 500 rows, of which B+ tree
staging is about 5.8 ms, WAL write and sync 3.7 ms, publication 1.4 ms and MVCC history capture
1.0 ms; statement execution adds about 2.5 ms. Fewer pages shrink staging, WAL and publication
roughly in proportion, but the per-key work (about 2,000 keys per transaction) remains.

## Conclusion

A compact entry format is necessary but not sufficient. Reaching SQLite's page counts needs, in
order of measured or estimated effect: compact integers and schema-aware keys (measured −44% to
−56%), a split and merge policy that keeps leaves above about 85% full, smaller record framing,
and probably in-leaf prefix compression. Beating SQLite's insert latency additionally needs the
per-key staging, history and publication costs reduced, which no encoding change provides.
