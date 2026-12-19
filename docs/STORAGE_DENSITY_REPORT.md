# Storage density report (Phase 13.6D, stage C)

Byte-level accounting of the `idxbench` fixture after key format 2 and the balancing redesign.
Fixture: `items(id BIGINT PRIMARY KEY, email TEXT NOT NULL, grp BIGINT NOT NULL, score BIGINT
NOT NULL, note TEXT NOT NULL)` with a unique index on `email` and indexes on `(grp, score)` and
`score`, plus `plain` (same columns, no indexes), 100,000 rows each, loaded in 800-row
transactions and checkpointed. Tool: `pinprofile density` (every byte of the tree file is
attributed; the categories sum exactly to the file size, and the totals equal `idxbench`'s
`footprint_bytes`). Raw: `benchmarks/raw/storage-density/`.

## Totals

| Database | File | Bytes per row (200k rows) |
|---|---:|---:|
| PinDB `c78a260` (key format 1, old balancing) | 50,503,680 | 252.5 |
| PinDB key format 1, new balancing | 33,218,560 | 166.1 |
| **PinDB key format 2, new balancing** | **24,510,464** | **122.6** |
| SQLite 3.55.0 (page size 8192, WAL, after checkpoint) | 17,055,744 | 85.3 |

Key format 2 plus balancing cut the file by 51.5%; it remains **1.44× SQLite** (7.45 MB, about
37 bytes per row). The same ratio holds at 1M rows: 248.8 MB vs 174.0 MB (1.43×).

## Where the bytes go (key format 2)

| Category | Bytes | Per row | Notes |
|---|---:|---:|---|
| Row text payload (`email`, `note`) | 8,000,000 | 40.00 | Identical in SQLite. |
| Row fixed-width integers (`grp`, `score`) | 3,200,000 | 16.00 | 8 bytes each; SQLite stores them in 1–3 bytes. |
| Slot directory | 2,000,036 | 10.00 | 4 bytes per record, 5 records per `items` row and 1 per `plain` row. |
| Unused leaf space | 2,853,120 | 14.27 | Leaf fill 88.2%. |
| Index text components (`email`) | 1,600,000 | 8.00 | Unterminated in the unique index. |
| Key length prefixes | 1,000,018 | 5.00 | 2 bytes per record. |
| Index primary-key references | 1,002,621 | 5.01 | `svar(id)`. |
| Index integer components | 964,302 | 4.82 | `svar` (format 1: 12.00). |
| Index namespaces | 900,000 | 4.50 | 3 bytes per entry (format 1: 13.50). |
| Row variable-column offsets | 800,000 | 4.00 | 2-byte end offsets. |
| Row primary key | 668,414 | 3.34 | `svar(id)` (format 1: 8.00). |
| Row namespaces | 600,000 | 3.00 | (format 1: 9.00). |
| Row header and null bitmap | 600,000 | 3.00 | Format and version bytes, one bitmap byte. |
| Page headers | 191,424 | 0.96 | 64 bytes per page. |
| Interior records and unused interior space | 121,920 | 0.61 | |
| Index NULL tags, text terminators | 0 | 0 | Removed by key format 2 (format 1: 3.00). |
| Pages outside the tree, catalog | 8,609 | 0.04 | |

Against format 1 with the same balancing, key format 2 saved 8.7 MB (43.5 bytes per row):
namespaces −15.0, index integer components −7.2, primary-key references in index entries −7.0,
row primary keys −4.7, NULL tags and terminators −3.0, and the unused leaf space that
proportionally came with them −5.8. Leaf fill is unchanged.

## Remaining gap and proposed formats (not implemented; need approval)

Estimates from the measured accounting and the fixture's value distribution
(`density-estimate.py`), at the measured 88.2% leaf fill:

| Change | Saves | Format change |
|---|---:|---|
| **Row format 3**: integers as varints (`grp`, `score` average 4.8 bytes instead of 16) | 1.94 MB (9.7 / row) | Row encoding (versioned per row, like format 2's elision) |
| Row format 3: one header byte when no column is nullable, 1-byte varint lengths instead of 2-byte end offsets | 0.80 MB (4.0 / row) | Row encoding |
| **Record framing 2**: 2-byte slots (record lengths derivable from the key length and row header) | 1.00 MB (5.0 / row) | Slotted page layout |
| Record framing 2: 1-byte key length below 128 bytes | 0.50 MB (2.5 / row) | Slotted page layout |
| **Total** | **4.24 MB** → about **19.6 MB** | |

That still leaves PinDB about **15% larger than SQLite**. Closing the rest needs leaf prefix
compression: every record in a leaf repeats its 3-byte namespace, so each `items` row pays about
15 bytes of repeated namespace across its row and three index entries (estimated −1.5 MB). With
all three changes the estimate is about 18 MB, which is about 6% above SQLite; footprint parity
is not reachable by encoding alone without also matching SQLite's density of index records.

None of these changes is integrated. Row format 3 and record framing 2 change persistent formats
and require a written specification and owner approval under ADR 0015's process; prefix
compression changes the page format and needs its own ADR.

## Stage C2: complete accounting of the 24.5 MB file and compact-storage research

Refined `pinprofile density` (every page of the file walked; the categories sum to the file
size, enforced by the tool). Raw: `benchmarks/raw/compact-storage/accounting-100k.csv` (this
supersedes the category list above, which it splits further; the totals are unchanged).
Key format 2, 24,510,464 bytes, 200,000 rows (bytes per row = bytes / 200,000):

| Category | Bytes | Per row | % |
|---|---:|---:|---:|
| Row value: text payload (`email`, `note`) | 8,000,000 | 40.00 | 32.6 |
| Row value: fixed-width integers (`grp`, `score`, 8 B each) | 3,200,000 | 16.00 | 13.1 |
| Slot directory (4 B per leaf record) | 2,000,036 | 10.00 | 8.2 |
| Leaf free space (contiguous; zeroed fragments: 0) | 2,853,120 | 14.27 | 11.6 |
| Index key: text component (`email`) | 1,600,000 | 8.00 | 6.5 |
| Record framing: key length prefix (2 B per record) | 1,000,018 | 5.00 | 4.1 |
| Index entry: primary-key reference (duplicates the row key) | 1,002,621 | 5.01 | 4.1 |
| Index key: integer components | 964,302 | 4.82 | 3.9 |
| Row value: variable-column end offsets | 800,000 | 4.00 | 3.3 |
| Row key: primary key | 668,414 | 3.34 | 2.7 |
| Repeated object ids: row keys 400,000 + index keys 600,000 | 1,000,000 | 5.00 | 4.1 |
| Key tag bytes: row 200,000 + index 300,000 | 500,000 | 2.50 | 2.0 |
| Row value: format and schema-version bytes | 400,000 | 2.00 | 1.6 |
| Row value: NULL bitmap | 200,000 | 1.00 | 0.8 |
| Page headers (32 B, CRC32C) + node headers (24 B) + area headers (8 B) | 191,424 | 0.96 | 0.8 |
| Interior: separator keys 26,315 + child references 47,600 + slots 11,900 + key lengths 5,950 + free 30,155 | 121,920 | 0.61 | 0.5 |
| Pages outside the tree (page 0, not a node) / free pages | 8,192 / 0 | 0.04 | 0.03 |
| Catalog records | 417 | 0.00 | 0.0 |
| NULL tags, text terminators and escapes | 0 | 0.00 | 0.0 |
| **Total** | **24,510,464** | **122.55** | **100** |

(Percentages are rounded; the table lists repeated object ids and tag bytes as one line each
where the CSV has four.) Duplicated primary keys in index entries are the 1.00 MB above plus
their share of the unique-index values; interior separators are 0.03 MB, 0.1% of the file. There
are no zeroed fragments and no free pages in a freshly loaded and checkpointed file.

### Compact storage research (not implemented)

[ADR 0016](adr/0016-compact-storage.md) (Proposed) and the specs
[ROW_FORMAT_V3](research/ROW_FORMAT_V3.md), [RECORD_FRAMING_V2](research/RECORD_FRAMING_V2.md),
[LEAF_PREFIX_COMPRESSION](research/LEAF_PREFIX_COMPRESSION.md),
[COMPACT_STORAGE_ARCHITECTURE](research/COMPACT_STORAGE_ARCHITECTURE.md). `pinprofile
compactproto` re-encodes the fixture's real rows, keys and pages (round-trip verified; model
reproduces the actual file within 0.23%). Estimated file size, measured per-namespace leaf fill:

| Combination | File | × SQLite 17.06 MB |
|---|---:|---:|
| Current | 24.45 MB | 1.43 |
| Row format 3 | 21.12 | 1.24 |
| Row format 3 + record framing 2 (2-byte slots) | 19.70 | 1.16 |
| Prefix groups only | 18.90 | 1.11 |
| **Row format 3 + prefix groups of 16** | **15.45** | **0.91** |
| Row format 3 + prefix groups of 8 | 15.85 | 0.93 |

This **supersedes the earlier estimate** (19.6 MB with rows and slots, about 18 MB with prefix
compression): prefix groups remove far more than the namespace repeat (every key shares most of
its predecessor), so the combination is estimated below SQLite. The 15 MB stretch is not reached
(15.29 MB at 90% leaf fill). Costs: in-leaf search +30–50% CPU, full-row decode −27%. The sizes
are model estimates until the balancing code runs on the new layout.

## Effect of density on reads

At 100k rows the key format 2 database (24.5 MB) almost fits the 16 MiB benchmark cache's
working set, and PinDB wins point lookups (1.81 vs 4.20 µs) and non-covering unique lookups
(3.48 vs 5.10 µs). At 1M rows neither database fits; PinDB's 1.43× larger file and its more
expensive page miss (file read, CRC and full node decode) make it lose every read workload
(primary-key lookup 10.79 vs 9.73 µs, unique lookup 24.10 vs 15.89 µs, 32-row covering range
18.76 vs 8.32 µs). Density is therefore also a read-performance requirement.
