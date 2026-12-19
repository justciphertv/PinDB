# Compact persistent storage: coordinated design (Stage C2)

Status: **research and isolated prototype only. No persistent format is changed; nothing is
integrated.** Decision record: ADR [0016](../adr/0016-compact-storage.md) (Proposed). Component
specs: [ROW_FORMAT_V3.md](ROW_FORMAT_V3.md), [RECORD_FRAMING_V2.md](RECORD_FRAMING_V2.md),
[LEAF_PREFIX_COMPRESSION.md](LEAF_PREFIX_COMPRESSION.md). Evidence:
`benchmarks/raw/compact-storage/` (README there), tool `pinprofile compactproto` and
`pinprofile density`.

## Goal and result

`idxbench` (100k rows × 2 tables, three secondary indexes, key format 2): PinDB 24.51 MB, SQLite
3.55.0 17.06 MB. Target below SQLite, stretch 15 MB.

| Combination (model, measured per-namespace leaf fill) | File | × SQLite | At 90% fill | At 100% fill |
|---|---:|---:|---:|---:|
| Current | 24.45 MB (actual 24.51) | 1.434 | 24.13 | 21.72 |
| Row format 3 (R3) | 21.12 | 1.238 | 20.67 | 18.64 |
| Framing 2 only (F2) | 23.12 | 1.355 | 22.77 | 20.49 |
| Prefix groups of 16 only (P16, row format 2) | 18.90 | 1.108 | 18.69 | 16.82 |
| R3 + F2 | 19.70 | 1.155 | 19.32 | 17.42 |
| R3 + P8 | 15.85 | 0.929 | 15.65 | 14.07 |
| **R3 + P16** | **15.45** | **0.906** | 15.29 | 13.76 |
| R3 + P32 | 15.31 | 0.898 | 15.10 | 13.62 |
| R3 + offset table + P16 | 16.16 | 0.948 | 16.02 | 14.37 |

Combinations below 17.06 MB: every one containing prefix groups **and** row format 3 (and with
row format 2, P16 reaches 18.9 MB, still above). R3+P16 is **15.45 MB, 9.4% below SQLite**; the
15 MB stretch is **not reached at the measured fill** (15.45; 15.29 at 90% fill; only 100%
fill, which no random-insert B+ tree achieves, gets to 13.8). The remainder above 15 MB is named in
"What remains".

**Model caveat.** Sizes are model estimates: the real records of the fixture are re-encoded and
packed into real 8 KiB images, but page counts come from packing at the *fill the real tree
reached for the current encoding*, not from running the real insert/split policies on the new
sizes (see [Size model](#size-model)). It reproduces the actual current file within −0.23%.
Treat ±3% as the model's uncertainty until the balancing code runs on the new format.

### What remains in R3 + P16 (15.45 MB, bytes by category)

From `compactproto-100k.csv` section `account`: text payload 8.00 MB (identical in SQLite, the
floor); key bytes 2.22 MB (restart keys 0.34 MB, stored suffixes 1.88 MB); record framing 1.30
MB (2.6 bytes per record: two `uvar` header bytes plus the stored value length); integers
(varint) 0.98 MB; text length bytes 0.40 MB; row header byte 0.20 MB; group headers and directory
0.10 MB; page headers 0.12 MB; **free space 1.71 MB** (leaf fill ≈ 87–90%); primary-key references
in index entries 0.33 MB; interior 0.07 MB. Candidates not taken: a nibble-packed one-byte record
header (371,611 of 500,009 records have `shared < 15` and `suffix < 7`, so ≈ −0.37 MB, −2.4%, at
the price of two header forms); text length elision (not possible); raising leaf fill to 95%
(−0.9 MB, needs balancing work and costs insert writes); prefix-aware interior separators
(−0.03 MB). Together about 14.1 MB: **the 15 MB stretch needs the nibble header or higher leaf
fill in addition to this proposal; it is not part of it.**

## Design

Three independent layers, **one database format version**. The layers can be implemented and
verified separately (row 3 needs only the row codec; framing 2 and prefix groups share the area
layout), but they ship under one catalog identification so there is exactly one new thing to
validate, document and migrate.

| Layer | Where it lives | Changed bytes |
|---|---|---|
| Row Format 3 | value bytes of row records (`relational/row.rs`) | the value |
| Record Framing 2 | slotted area header, directory, record headers (`slotted.rs`, node codec in `btree.rs`) | the area (bytes 4–7 of the area header and below) |
| Leaf prefix groups | leaf slotted areas only | the area of leaf nodes |
| **Unchanged** | page header (magic, revision, kind, id, generation, payload length, **CRC32C**), node header (kind, level, root count, sibling link and generation), interior child references (identifier + generation), key format 2, WAL record formats, recovery journal, page ids and generations, the zero-fill rule | — |

### Versioning and identification

- **Database level**: the catalog meta record already carries the key format and makes older
  builds fail with `UnsupportedFormat` before reading data (ADR 0015). Add a *storage format*
  field (current = 1, compact = 2) to the same record. A database has one storage format; there
  is no per-table mix (row bytes are not self-identifying: format-3 header bytes alias format 1/2's).
  Builds without the field read it as absent = 1.
- **Page level**: each leaf's area header carries a *layout* byte (0 = today's bytes). Layout 0
  pages in a compact database are legal (a page just migrated, or one whose writer chose the
  conservative layout), so a reader dispatches per page and a downgrade tool has a defined target.
  A build without the layouts sees non-zero reserved header bytes and returns
  `Corruption("nonzero slotted header reserved bytes")` for the page: fail-closed, and the
  catalog gate stops it earlier.
- **Never silently reinterpret**: reading a compact page under the old rules is impossible (the
  header check, then CRC, both fail closed); reading an old page under the compact rules is
  correct because layout 0 is exactly the old encoding (verified: `SlottedPage::decode` accepts
  the prototype's layout-0 areas and returns the same records).
- **Recorded decisions the owner must make** (ADR): schema versions ≤ 127 with an in-row flag,
  or move the offset flag into the descriptor (255); default group limit (8 proposed); whether
  the offset table is exposed as a per-table option.

### Migration: verified copy

Same mechanism as key format migration (`relational::migrate::copy_database`,
[KEY_FORMAT_MIGRATION.md](../KEY_FORMAT_MIGRATION.md)): read one MVCC snapshot of the source,
write a new database with `storage_format = 2`, stream both in key order and compare **logical**
rows (column values, floats by bit pattern), verify index counts and `verify_indexes`, remove the
incomplete-marker only then; the source is never modified or swapped automatically. Because
rows are re-encoded, the byte-level verification of the prototype (row 2 → 3 → values → row 2
byte-identical on 400,000 rows) is complementary: it proves the row codecs are lossless; the
copy proves the whole database. Downgrade is the same copy to `storage_format = 1`.
`MigrationOptions` gains `storage_format`; `KeyFormat` is independent (compact storage requires
key format 2, since key format 1 keys do not self-delimit as the row decoder needs).

An in-place upgrade (re-encode pages as they are touched, mixed layouts) is **rejected**:
row-format aliasing makes a mixed database ambiguous, and it would give up the clean "interrupted
copy leaves the original intact" property.

### Recovery invariants

1. **Integrity information is untouched.** Every page keeps its CRC32C over header and payload,
   id and allocation generation; interior references keep the 16-byte (id, generation) pair;
   WAL v1/v2 records, commit markers and the recovery boundary are byte-identical. Compact
   storage removes no check.
2. **Page images remain whole and self-validating.** A leaf is decoded and validated in full
   before it enters the cache, exactly as today (`Node::decode`); the strict decoder is the
   validator and rejects every inconsistency listed in the specs. The prototype's decoder rejects
   structural damage in all layouts (flip tests) and the CRC rejects the rest.
3. **Zero-fill invariant kept**: every byte outside header, directory and live records is zero,
   so a stale fragment can never be misread as a record and "equal logical content" implies
   "equal bytes" for writer-packed pages.
4. **Row and key decoding need only the page and the descriptor of the stored schema version**;
   the schema-derived value length option (which would need the catalog to parse a page) is
   rejected for exactly this reason (RECORD_FRAMING_V2.md).
5. **Crash atomicity** is the existing one: a commit is one WAL batch of whole-page images or
   byte deltas followed by a commit marker; a page is either fully the old or fully the new
   image after recovery. Group rewrite (below) happens in the staged in-memory image before the
   batch is formed, so no partially rewritten group is ever logged.
6. **Interrupted migration** leaves the source intact and the destination marked incomplete.
7. **Recovery by an unaware build** stops at the catalog gate; no page of a compact database is
   ever interpreted by it.

### Interaction with mutable slotted pages (MUTABLE_SLOTTED_PAGES.md)

The mutable-image design edits the encoded page in place with a contiguous-free-space counter
and a fragmentation counter. With 2-byte directory entries an insert moves half as many bytes of
directory; with prefix groups an insert rewrites **one group** (about 6 changed runs, prototype
`delta` section) instead of shifting the whole directory (about 200 runs), but must re-derive the
`shared` length of the record after the insertion point. The in-place editor therefore operates on
**groups**, not records: find group → decode to scratch → modify → re-encode → write the new
extent at the heap tail (or compact) → zero the old extent → patch the directory entry. Free-space
accounting needs the live bytes of a page (sum of group extents); keep a counter in the reserved
header bytes or recompute at compaction (open implementation choice, must be validated against a
walk in debug builds). Splits and merges must size records with the layout's cost function
(neighbour-dependent) — the one real change to `split_point`/`three_cuts`/`redistribute`.

### Interaction with WAL v2 byte deltas

Deltas are runs of `u16 offset, u16 length, bytes` against an anchor image, at most 16 runs per
record in the experimental compact record and bounded by the delta's size versus the compact
image. Measured on fixture pages at the measured fill (`delta` section, ≈ 12,000 inserts, bytes
that differ between before and after image):

| Layout | Changed bytes / insert | Runs / insert |
|---|---:|---:|
| Current (engine `SlottedPage`, 4-byte slots) | 237 | 203 |
| Framing 2, dense 2-byte slots | 231 | 184 |
| Prefix groups, limit 8 (group of 6) | **222** | **6** |
| Prefix groups, limit 16 (group of 12) | 407 | 6 |
| Prefix groups, limit 32 (group of 24) | 774 | 6 |

Dense 2-byte slots do **not** help deltas (a mid-page insert still shifts the directory tail,
~180 runs, so such deltas exceed the run budget and fall back to compact images exactly as
today). Prefix groups change the picture: 6 runs fit the budget, so more commits can log deltas;
the byte count is comparable at limit 8 and worse at larger limits. **This is why limit 8 is the
proposed default; the WAL v2 benchmark must be rerun on a real implementation before the limit
is fixed.** Whole-page images are smaller or equal in the worst case (a 1.7 MB smaller file also
means proportionally fewer pages touched by scattered commits, the largest write-amplification
effect, unmeasured here).

## Size model

`compactproto` loads the fixture with the real engine (key format 2, `idxbench` loader),
checkpoints, and reads the file's 2,976 leaf pages. Every record is classified by namespace.
For each variant:

1. rows are transcoded (row 3) or kept; every transcoded row is verified byte-exact against the
   engine's `RowLayout::encode`;
2. records are packed greedily in key order into 8 KiB areas with the layout's exact cost
   function (equal to the encoded size, asserted per page) and each packed page is encoded,
   CRC-sealed, decoded and compared;
3. **fill**: per namespace, the byte limit per page is *calibrated on the current encoding* so the
   packer reproduces the real tree's leaf page count for that namespace (items rows 1,034 → 1,028
   model pages, `by_grp_score` 283 → 283, ...). The same limit (82–90% of capacity) is applied to
   every variant. 90% and 100% limits bracket it;
4. interior pages are rebuilt over the first keys of the leaves at the measured interior fill
   (current: 15 → 15 pages) with the layout's separator cost;
5. total = leaf + interior + the one page outside the tree.

The model reproduces the actual current file at 24,453,120 vs 24,510,464 bytes (−0.23%).
Its assumption is that balancing leaves the same *fraction* of each page empty when records get
smaller. Fill is workload dependent (random insert 76%, sequential 90%: BTREE_BALANCING.md); a
delete-heavy or random-update workload will fill less, for SQLite as well.

## Accounting of the current 24.5 MB (summary)

Full table with every category: [STORAGE_DENSITY_REPORT.md](../STORAGE_DENSITY_REPORT.md);
raw `accounting-100k.csv` (categories sum to the file size: 24,510,464).

## Risks

1. **Fill assumption** (above): the largest source of model error; mitigated only by
   implementing it. Prefix compression makes record size depend on the neighbour, which is a new
   input to `Split::Append` (the 87.5–90% target) and `redistribute`.
2. **CPU**: in-leaf search +30–50% with groups, full-row decode −27% with row 3; page-fetch savings
   not measured. Must be weighed with a cache-bound read benchmark at 1M rows (not run here).
3. **Complexity and fuzzing surface**: a new area decoder with variable-length headers and
   neighbour-dependent state; needs a dedicated fuzz target, the corruption matrix, differential
   tests against layout 0, and property tests over insert/delete/split/merge sequences.
4. **Migration is a copy**: needs 2× disk and time; no in-place path.
5. **One-way door for tools**: external tools reading pages (`pinprofile`, fuzz harnesses, any
   dump tool) must learn the layouts.
6. **Row format aliasing** forces the database-wide gate; a per-table choice is not possible.
7. **127 schema versions** per table with the in-row flag (open decision).
8. The prototype validates codecs and sizes, **not** concurrency, MVCC page versions, or
   WAL replay; those interact only through whole-page images and are argued, not tested, above.
9. Timings are CPU-only and were taken on a machine under other load (three runs agree within
   about 5%, apart from occasional outliers); no I/O timing was taken (the scratch drive is an
   HDD, which is also why the fixture build takes about 70 s).
