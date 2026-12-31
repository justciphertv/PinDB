# ADR 0016. Compact persistent storage (row format 3, record framing 2, leaf prefix groups)

**Status: Proposed; partly superseded.** Row format 3 is implemented. Record Framing 2 is implemented
for leaves by [ADR 0033](0033-compact-leaves.md), with one key prefix per leaf in place of prefix groups.
The rest still **needs the owner's approval before any persistent format changes** (AGENTS.md: no new on-disk format without specification, version identification,
compatibility and migration rules, recovery and corruption validation, and approval).

## Context

After key format 2 (ADR 0015) the `idxbench` file is 24.51 MB against SQLite 3.55.0's 17.06 MB
(1.44×), and at 1M rows PinDB loses every read workload that misses the cache; the footprint
requirement ([COMPETITIVE_PERFORMANCE_REQUIREMENTS.md](../COMPETITIVE_PERFORMANCE_REQUIREMENTS.md))
is failed. The byte-level accounting ([STORAGE_DENSITY_REPORT.md](../STORAGE_DENSITY_REPORT.md))
attributes the gap to fixed-width integers and a 2-byte offset per variable column in rows,
6 bytes of framing per record, repeated namespaces and primary keys in every record, and about
2.9 MB of unused leaf space. An isolated prototype (`pinprofile compactproto`) re-encoded the
fixture's real records and pages under the candidates below, round-trip verified byte for byte.

## Decision proposed

1. **Row Format 3** ([spec](../research/ROW_FORMAT_V3.md)): schema-aware rows; one header byte
   (version + offset-table flag); null bits only for nullable columns; primary-key columns never
   stored; zigzag/LEB128 integers; LEB128 text length; optional field-offset table (off by
   default). 63.0 → 47.9 bytes per fixture row; full-row decode −27%, single-column −31…−40%.
2. **Record Framing 2** ([spec](../research/RECORD_FRAMING_V2.md)): self-delimiting records with a
   one-byte `klen<<1|has_value` header, 2-byte directory entries, layout identifier in today's
   reserved area-header bytes. Offsets are 16 bits for page sizes up to **65,591 bytes** (stated
   limit; larger pages need a new layout byte).
3. **Leaf prefix groups** ([spec](../research/LEAF_PREFIX_COMPRESSION.md)): groups of up to N
   records (default 8, per-page, recorded in the page) with a full-key restart at each group head;
   lookups binary-search restart keys and scan one group; no lookup ever depends on more than one
   group. Leaves only; interiors keep full separators.
4. **One storage format version** recorded in the catalog meta record next to the key format;
   compact storage requires key format 2. Older builds reject the database before reading data.
   Pages keep layout 0 as today's exact bytes, so a compact database may hold legacy pages.
5. **Migration and downgrade are verified copies** (`relational::migrate` with a
   `storage_format` option); never in place.
6. **Integrity is untouched**: page header, CRC32C, ids, allocation generations, child
   references with generations, WAL v1/v2 formats, commit markers and the recovery boundary are
   byte-identical; the zero-fill invariant is kept; decoding is strict and fail-closed.
7. **Rejected**: schema-derived value lengths (page decoding would need the catalog; the catalog
   is in the same tree; −1.6% of the file; 142 vs 6 ns per record scan in the prototype);
   in-place mixed-format upgrade (row bytes are not self-identifying); dense 2-byte slots as a
   stopping point (they do not reduce WAL delta runs).

## Evidence (model sizes; fixture 100k rows × 2 tables; SQLite 17,055,744 bytes)

| Combination | File | × SQLite |
|---|---:|---:|
| Current | 24.45 MB (actual 24.51) | 1.434 |
| Row format 3 | 21.12 | 1.238 |
| R3 + framing 2 | 19.70 | 1.155 |
| Prefix groups (row format 2) | 18.90 | 1.108 |
| **R3 + prefix groups (16)** | **15.45** | **0.906** |
| R3 + prefix groups (8) | 15.85 | 0.929 |

Below SQLite only with row format 3 **and** prefix groups together; the 15 MB stretch is not
reached (15.45 at the measured fill, 15.29 at 90%). Details, risks and the size model:
[COMPACT_STORAGE_ARCHITECTURE.md](../research/COMPACT_STORAGE_ARCHITECTURE.md).

## Consequences

- (+) −37% file at the measured fill; fewer pages touched per scattered commit and fewer cache
  misses at large sizes (the latter **not measured**).
- (−) In-leaf search +30–50% (about +40–60 ns of ~1.8 µs per point lookup), scans +17% per record
  with framing 2 and +65…90% with groups (3.6 → 4.2–4.5 → 5.9–6.8 ns); insert rewrites a group (WAL delta bytes ≈ today's at limit 8, 1.7× at 16).
- (−) The size is a **model**: the balancing code has to become layout-aware (record cost depends
  on the neighbour) and the fill the real policies achieve on denser records is unproven (±3%).
- (−) New decoder, fuzz target and differential tests; tools that read pages must learn the layouts.
- (−) 127 schema versions per table unless the offset flag moves to the descriptor.

## Required before approval to implement

Owner decisions: group limit default, schema-version limit, offset table option, whether to
also pursue the nibble-packed record header (≈ −0.4 MB) and higher leaf fill for the 15 MB
stretch. Evidence still owed: implementation-level fill with the real balancing code; a
cache-bound read benchmark at 1M rows (not run here, would exceed this study's fixture limit);
WAL v2 write-amplification benchmark with group rewrites; fuzzing and corruption matrix;
power-loss status unchanged (physical power-loss testing is not done).
