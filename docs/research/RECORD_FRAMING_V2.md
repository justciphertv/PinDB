# Record Framing 2 (proposed)

Status: **research and isolated prototype only (Stage C2); no persistent format changed.**
Prototype: `crates/pinprofile/src/compactproto/leaf.rs` (`Framing::F2`). Companion specs:
[LEAF_PREFIX_COMPRESSION.md](LEAF_PREFIX_COMPRESSION.md) (builds on this framing),
[ROW_FORMAT_V3.md](ROW_FORMAT_V3.md), [COMPACT_STORAGE_ARCHITECTURE.md](COMPACT_STORAGE_ARCHITECTURE.md),
ADR [0016](../adr/0016-compact-storage.md). Current layout: [../specs/btree-node.md](../specs/btree-node.md).

## What framing costs today

Every leaf record pays a 4-byte slot (2-byte offset, 2-byte length) and a 2-byte key length:
**6 bytes per record, 3.0 MB on the fixture's 500,009 records**, with 1,000,018 + 2,000,036 bytes
in the two categories ([accounting](../STORAGE_DENSITY_REPORT.md)). The record's end is stored
twice: once as the slot length and once implicitly by the key length plus the value that fills
the rest.

## Layout

The 32-byte page header (magic, version 1, kind, id, generation, payload length, **CRC32C**) and
the 24-byte node header (kind, level, root count, sibling link with generation) are **unchanged**.
The slotted area header (8 bytes) gains a layout identifier in bytes that are reserved zero today:

```text
area header := count u16 | heap start u16 | layout u8 | group limit u8 | reserved u16 = 0
```

| layout | Meaning |
|---:|---|
| 0 | Current: 4-byte slots, `klen u16 key value` (identical bytes to today; accepted by today's `SlottedPage::decode`, verified) |
| 1 | **Framing 2**: 2-byte slots, explicit lengths |
| 2 | Framing 2 with schema-derived value lengths (not recommended, below) |
| 3, 4 | Prefix-compressed groups (explicit / derived), see [LEAF_PREFIX_COMPRESSION.md](LEAF_PREFIX_COMPRESSION.md) |

Framing 2 (layout 1):

```text
directory entry := u16 record offset, relative to the area start        (2 bytes, no length)
record          := uvar(klen << 1 | has_value)  key  [uvar(vlen)]  value
```

- `uvar` is canonical LEB128 (see ROW_FORMAT_V3.md). `klen << 1 | has_value` is one byte for keys
  up to 63 bytes (all fixture keys; the 1,024-byte key cap needs two bytes).
- `has_value = 0` means an empty value and **no length byte at all**. That is every non-unique
  secondary-index entry (their entire payload is in the key), 40% of the fixture's records, and
  it removes the length byte the generic `klen, vlen` header would charge them.
- `vlen` is stored when `has_value = 1`. A record of 1–2,048 value bytes costs a one- or two-byte
  length.
- Records are self-delimiting; the record's extent is its header, key, optional length and value.

Per record: current **6 bytes** (2-byte key length + 4-byte slot) → **3 bytes** for a non-unique
index entry (2-byte slot + 1 header) and **4 bytes** for a row or unique-index entry (2-byte slot
+ 1 header + 1 length).

### Derived value lengths (rejected as the default)

Layout 2 omits `vlen` when an *oracle* knows the namespace's value length from the key
(row: parse the row; unique-index entry: the primary-key reference's own length byte; non-unique
entry: zero). Measured effect on the fixture: one byte for each row and unique-index record, **1.5 bytes per
fixture row** (0.30 MB of records, 0.38 MB of file after fill, −1.6%). It is not recommended because:

1. **Bootstrap cycle.** The registry of namespace shapes is the catalog, and the catalog lives in
   the same tree; a leaf mixing catalog and row records cannot be decoded, validated or scanned
   (`WalTree::validate`, fuzzing, recovery tools) until the catalog is read. The prototype hid
   this with a registry handed to the codec.
2. **Page validation needs the schema.** A page is no longer self-checking; a decoder with a
   stale or missing descriptor (mid-`ALTER`, dropped table awaiting purge) cannot find record
   boundaries.
3. **CPU.** The oracle parses every row to find its end: prototype scan cost of the `items` rows
   rose from 6 to 142 ns per record (the prototype oracle also hashes the namespace id; a real
   one would be cheaper but never free).

An explicit `vlen` is one byte; keep it.

## 16-bit directory offsets

A directory entry is the offset of a record inside the **slotted area** (not the page). An offset
is at most `area length − 1`. The area is `page size − 56` bytes (32 + 24 header bytes), so an
offset fits 16 bits **iff the page size is at most 65,591 bytes** (area ≤ 65,535). The engine's
`SlottedPage` already caps its area at `u16::MAX`.

| Page size | Area bytes | Largest directory offset reached in the prototype | Fits |
|---:|---:|---:|---|
| 4,096 | 4,040 | 3,933 | yes |
| 8,192 (today's only size) | 8,136 | 8,092 | yes |
| 16,384 | 16,328 | 16,310 | yes |
| 32,768 | 32,712 | 32,617 | yes |
| 65,536 | 65,480 | 65,461 | yes |
| 131,072 | 131,016 | — | **refused** (`encode_area` returns an error; it never wraps) |

(Measured by packing and strictly decoding a real page of fixture records at each size,
`compactproto-100k.csv` section `limits`; unit test
`sixteen_bit_offsets_cover_every_supported_page_size`.) **Stated limit:** Record Framing 2 and
everything built on it supports page sizes up to **65,591 bytes**. Larger pages need a different
layout identifier (4-byte offsets); the layout byte makes that a compatible addition. Today the
engine supports only 8,192-byte pages, so nothing is lost.

The record count `u16` is not a limit either: at 3 bytes per record the densest 8 KiB page holds
under 2,800 records.

## Interior nodes

An interior record is `uvar(klen << 1) key child` (16-byte child reference: identifier and
allocation generation, **kept: the generation is what rejects stale references**) with a 2-byte
directory entry: 6 → 3 bytes of framing per separator. Interior pages are about 0.5% of the file;
the model applies this framing to them and no prefix compression.

## Validation (decode must reject)

Every item the current `SlottedPage::decode` rejects, and: an unknown layout byte or a nonzero
group-limit byte on layouts 0–2; nonzero reserved bytes 6–7; a directory entry below the heap
start or at/after the area end; overlapping records (extents sorted and compared); any nonzero
byte outside the header, directory and live records (the **zero-fill invariant is kept**); a
`has_value` flag on an empty value; a record running past the area; keys not strictly ascending.
Verified by the prototype's strict decoder: it flips every 7th byte of every layout's page and
requires that no flipped page decodes to the original records (`corrupt_pages_are_rejected`).

**Old builds fail closed.** A build that does not know the layouts rejects the page with
`Corruption("nonzero slotted header reserved bytes")` because bytes 4–7 are nonzero; the CRC32C
and every page-level integrity field are untouched.

## Measurements

Per-record directory and record bytes (all 500,009 records, packed; section `size`):

| Variant | Directory + record bytes per fixture row (5 records) | Model file size | × SQLite 3.55.0 (17,055,744) |
|---|---:|---:|---:|
| Current framing, row format 2 | 106.7 | 24.45 MB | 1.434 |
| **Framing 2** (+ 2-byte slots) | 100.7 (−6.0) | 23.12 MB | 1.355 |
| Framing 2, derived lengths | 99.2 (−7.5) | 22.74 MB | 1.333 |

Framing 2 alone is −1.34 MB. Its larger value is that it is the base of prefix compression, and
that it removes the 2-byte length that made per-record headers non-composable.

In-leaf search (CPU only, ns per lookup, median of 3 tool runs; engine `SlottedPage` binary
search for reference): items rows 68 current-prototype / 78 engine / **69** F2; `by_email` 98 / 107
/ **109**; `by_grp_score` 127 / 129 / **138**; `by_score` 125 / 124 / **130**. Framing 2 costs
**0–11%** more per lookup (a varint read per probe instead of a fixed `u16`), against ~1.8 µs for
a whole point lookup. Sequential scan: 3.6–3.8 → 4.2–4.5 ns per record (+17%).

## Round-trip verification

All 2,976 actual leaves (500,009 records) re-encoded and strictly decoded back to identical keys
and values, re-encoded byte-identical, and the encoder's cost function equals the encoded size for
every page; 2,808 packed pages at the measured fill likewise. For layout 0 the engine's own
`SlottedPage::decode` accepts the produced area and returns the same records.
