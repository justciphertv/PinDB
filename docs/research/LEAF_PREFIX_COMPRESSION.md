# Leaf prefix compression with restart points, and 2-byte slots (proposed)

Status: **research and isolated prototype only (Stage C2); no persistent format changed.**
Prototype: `crates/pinprofile/src/compactproto/leaf.rs` (`Framing::Prefix`). Builds on
[RECORD_FRAMING_V2.md](RECORD_FRAMING_V2.md) (area header, `uvar`, `has_value`, 2-byte offsets,
16-bit limit, validation rules). Coordination, versioning and migration:
[COMPACT_STORAGE_ARCHITECTURE.md](COMPACT_STORAGE_ARCHITECTURE.md); decision: ADR
[0016](../adr/0016-compact-storage.md).

## Why

Key format 2 left every record carrying its namespace and, in a sorted run, almost all of its
neighbour's key: consecutive row keys differ in the last byte of the primary key; consecutive
`by_email` keys share about 13 of 19 bytes; consecutive `by_score` keys share the namespace and
the high score bytes. In the fixture, keys, namespaces and primary-key suffixes are 7.6 MB of the
24.5 MB file. A leaf that stores each key against its predecessor removes most of that.

## Constraint: no scheme that needs every preceding key

A random lookup must not decode the page from its first record. The design below stores a **full
key at every restart point** and binary-searches only restart points, then scans at most one
group.

## Layout (layouts 3 and 4 of the area header)

```text
area header := count u16 (directory entries = groups) | heap start u16 | layout u8 (3) |
               group limit u8 (1..=255) | reserved u16 = 0
directory   := u16 offset of each group, ascending key order        (2 bytes per GROUP)
group       := n u8 (1..=group limit)  record{n}
record      := uvar(shared) uvar(suffix << 1 | has_value) suffix [uvar(vlen)] value
```

- The first record of a group is a **restart point**: `shared = 0`, `suffix` is the full key.
- Every other record shares `shared` leading bytes with the previous record of **its group**
  (never across a group boundary, never across a page).
- A group is the unit of search, rewrite and validation. Groups may hold fewer than the limit
  (page mutation keeps them between about 50% and 100% of it).
- `has_value`, `vlen` and the zero-fill invariant are as in Record Framing 2. Layout 4 omits
  `vlen` with the schema-derived oracle and is not recommended (same reasons).

The "2-byte slot" of Record Framing 2 survives as the 2-byte **group** directory entry: with
groups of up to 16 records the directory costs about 0.12 byte per record instead of 4, and a
group header byte (`n`) costs another 0.06.

### Operations

- **Lookup**: binary search the directory by comparing the search key with each group's restart
  key (a full key, read in place, no reconstruction); take the last group whose restart key is
  ≤ the search key; scan that group, rebuilding each key into a scratch buffer
  (`truncate(shared); extend(suffix)`) and comparing. Cost: ⌈log₂ groups⌉ full-key compares plus
  at most `group limit` incremental ones.
- **Scan**: sequential walk; one `truncate`/`extend` per record.
- **Insert**: find the group; rewrite that group (the record after the insertion point re-derives
  its `shared`); place the new group image in free space, zero the old extent, update one
  directory entry. A group that would exceed the limit splits into two groups of about half
  (one more directory entry; entries after it shift by 2 bytes).
- **Delete / update**: the same, on one group. Deleting a group's first record promotes the next
  record to a restart (its key is rebuilt from the previous one).
- **Page split / merge / redistribute**: re-encode the moved records; the cost of a record is
  `record_cost(previous key)`, so the balancing code (`split_point`, `three_cuts`,
  `redistribute` in `btree.rs`) must size records with the layout's cost function instead of
  `len + SLOT_SIZE`. This is the main code change; the policies themselves do not change.
- **Free space** after relocations is fragmented zero bytes inside the heap, as today. The live
  byte count is the sum of group extents; walking groups to compute it is O(records on the page)
  and already happens in strict decode; a `live bytes` counter in the reserved header bytes 6–7
  is an implementation option (not prototyped, would be validated against the walk).

## 2-byte slots, summarized

| | Current | Framing 2 (dense) | Prefix groups |
|---|---:|---:|---:|
| Directory bytes per record (limit 16, 12 used) | 4 | 2 | ≈ 0.25 (incl. group count byte) |
| Positional access to record *i* | O(1) | O(1) | O(1) to the group, then ≤ limit |
| Directory entries shifted by an insert at mid-page (page of 120) | ~60 × 4 B | ~60 × 2 B | ~5 × 2 B |

Offsets are 16-bit for every page size up to 65,591 bytes (RECORD_FRAMING_V2.md); the group
count `n` is one byte, so the limit is at most 255; a page holds at most 65,535 directory entries.

## Group size: measurements (fixture, 100,000 rows × 2 tables)

Model file sizes use rows in format 3 and the measured per-namespace leaf fill
(`compactproto-100k.csv`, `size`, `delta`, `search`; fill method in
[COMPACT_STORAGE_ARCHITECTURE.md](COMPACT_STORAGE_ARCHITECTURE.md#size-model)):

| Group limit | Model file | × SQLite | At 90% fill | Lookup ns (`by_email` / `by_score`) | Compares per lookup (`by_email`) | Changed bytes per insert (runs) |
|---:|---:|---:|---:|---:|---:|---:|
| none (framing 2, dense slots) | 19.70 MB | 1.155 | 19.32 MB | 109 / 130 | 7.2 | 231 (184) |
| 8 | 15.85 MB | 0.929 | 15.65 MB | 136 / 165 | 10.3 | **222 (6)** |
| **16** | **15.45 MB** | **0.906** | 15.29 MB | 164 / 182 | 13.4 | 407 (6) |
| 32 | 15.31 MB | 0.898 | 15.10 MB | 216 / 230 | 20.3 | 774 (6) |
| current encoding (engine `SlottedPage`) | 24.45 MB | 1.434 | 24.13 MB | 98 / 125 | 7.1 | 237 (203) |

Lookup times are the median of three tool runs, CPU only, in-leaf only (no page fetch, no
checksum): the engine's `SlottedPage` binary search measures 107 / 124. "Changed bytes" is the
number of bytes that differ between a page image before and after one insert (zeroing of the old
group counts), over about 12,000 inserts into pages at the measured fill, groups at 75% of their
limit (the model of a page after random inserts); the engine column is the real `SlottedPage`
inserting into real packed pages. Runs matter because WAL v2 byte deltas pay a header per
run: a mid-page insert in the current format shifts ~60 slots, changing ~200 separate runs of the
slot directory, while a group rewrite changes about 6.

- Prefix compression is what takes the fixture below SQLite: record framing 2 plus row format 3
  alone is 19.70 MB (1.155×).
- **A smaller group limit is the WAL-friendly choice** (limit 8 changes about as many bytes as
  today's format in 3% as many runs) and costs 0.40 MB (2.6%) of file against limit 16.
  The limit lives in each page's header, so writers can choose per page (for example 8 for pages
  that receive random inserts and 32 for the append edge of a sequential load) **without a
  format change**. Default proposed: **8**, revisit with the WAL v2 benchmark.
- Lookup cost: +30–50% in the leaf search (about 40–60 ns), against about 1.8 µs for a prepared
  point lookup at 100k rows. The smaller file is expected to repay it where the working set no
  longer fits the cache (the 1M-row losses of the density report); that is **not measured** here.
- Sequential scan: 3.6–3.8 ns per record today, 4.2–4.5 with framing 2, 5.9–6.8 with limit 16.

## Interior nodes

Not compressed in this proposal. Separators are full keys in framing-2 records (interior pages are
about 0.5% of the file). Suffix truncation (shortest distinguishing separator) and compressing
interior groups are possible later work with the same group machinery; neither is needed for the
fixture targets.

## Validation (in addition to RECORD_FRAMING_V2.md)

A group must have 1..=limit records; the first record of a group has `shared = 0`; `shared`
never exceeds the previous key in the group; the group extent (computed by walking its records)
must not overlap another group's; keys are strictly ascending across the whole page; the directory
is in ascending group order. Pages the strict decoder accepts re-encode **byte-identically** only
when groups are packed as the writer packs them; a page with relocated groups (after mutation)
re-encodes to a different but equivalent image, so the prototype's byte-for-byte check applies to
writer-packed pages and the mutation model is checked by decode equality.

## Verification

All 2,976 actual leaves and all 500,009 records round-tripped under every variant (including limits
8, 16, 32), strict decode equal to the originals, re-encoded identically; every packed page at
the model fill likewise (`verify` section). Unit tests: all layouts round trip and search every
key, cost function equals encoded size, structural corruption is rejected, 16-bit offsets at
every page size.

## Risks

1. **Write cost per insert** is proportional to the group limit (above); sequential appends are
   cheap because only the tail group is rewritten.
2. **Balancing code** must become layout-aware (record cost depends on the neighbour); fill
   predictions here assume the existing policies produce the same per-namespace fill with the
   smaller records. This is the largest modelling assumption (see the architecture document).
3. **Search CPU**: +30–50% in-leaf. Mitigation: smaller limit, or an optional 1-byte hash/hint
   array per group (not prototyped).
4. **Free-space accounting** needs the live-byte counter or a group walk.
5. **Fuzzing surface**: a new decoder with variable-length headers; needs a dedicated fuzz target
   and the corruption matrix of `docs/FUZZING.md`.
