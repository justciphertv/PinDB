# ADR 0033. Compact leaves: one shared key prefix per leaf and 2-byte slots

**Status: Accepted.** The owner chose it on Dec 31, 2026 ("Compact index pages"), as their OK to change the
file format. It takes the record framing of [ADR 0016](0016-compact-storage.md) (proposed) and replaces its
prefix groups with one prefix per leaf. Layout: [btree-node.md](../specs/btree-node.md#compact-area-layout-1).
Measurements: [compact-leaves](../../benchmarks/raw/compact-leaves/README.md).

## Context

At 1M rows the three covering index scans of the release gate lose to SQLite because their indexes do not
fit the 16 MiB cache (about 1,990 pages) and SQLite's do: `by_grp_score` 2,977 leaves against SQLite's
2,062 and `by_score` 2,499 against 1,586 (Dec 31 measurement). PinDB misses 0.36 to 0.43 pages per scan,
SQLite 0.03 to 0.12. More cache ways did not help. Each index entry pays a 4-byte slot, a 2-byte key length
and a key that repeats its namespace and most of its neighbours' leading bytes.

## Decision

1. **Compact leaf areas (layout 1).** Byte 4 of the slotted area header is the layout (1) and byte 5 the
   length of a key prefix stored once after the header. Directory entries are 2-byte offsets. A record is
   `uvar(suffix_len << 1 | has_value) suffix [uvar(value_len) value]`, as ADR 0016's Record Framing 2.
   Only leaves are compact; interior nodes keep layout 0.
2. **One prefix per leaf, not groups.** A leaf built from records stores the prefix its first and last keys
   share. Every key between them shares it, so a lookup compares the search key with the prefix once and
   binary-searches the suffixes in place, records keep O(1) positions, and values are lent from the page as
   before. Only keys handed to callers are rebuilt (prefix and suffix into a buffer). ADR 0016's groups
   compress further but need a group walk for every positional access and every key; modelled on the real
   1M-row leaves, one prefix per leaf already brings both scanned indexes below SQLite's size (1,794 and
   1,327 leaves).
3. **The layout is inherited.** The root leaf is created compact for a database with compact leaves, and
   every leaf a split, redistribution or merge builds takes its source leaf's layout, so no setting has to
   reach the write path. An insert outside a leaf's prefix rebuilds that leaf with a shorter prefix, or
   splits it when that no longer fits. Balancing costs a compact record with the prefix of all the records
   it divides, an upper bound for any page built from part of them.
4. **Leaf format 2, catalog meta version 4** (key format 2, row format 3, compact leaves).
   `RelationalDatabase::create_with_all_formats` and `MigrationOptions::leaf_format` choose it;
   `create_with_formats(key 2, row 3)` takes `LeafFormat::DEFAULT_NEW`, which was leaf format 1 except under
   the qualification-only feature `test-leaf-format-2`; since ADR 0034 it is compact leaves. Builds that predate it refuse version 4 with
   `UnsupportedFormat(4)`, and refuse a compact page itself as nonzero reserved bytes. Converting a
   database is the verified copy of `relational::migrate`.
5. **Integrity is unchanged.** Page header, CRC32C, page ids and generations, node header, child references,
   WAL formats and the zero-fill rule are as before. Decoding is strict: full decodes check record bounds,
   canonical headers, limits, overlap, zero free space and key order in one parse of each record; read
   loads keep bounds, headers and limits (ADR 0026).

## Consequences

- (+) Smaller leaves: at 1M rows the idxbench file is 158 MB against 203 MB (SQLite 174 MB), and the
  covering scans miss 0.10 to 0.19 pages per operation instead of 0.36 to 0.43.
- (−) Each key a caller receives from a compact leaf is copied into the cursor's buffer; full page checks
  parse every record header.
- (−) A new decoder: covered by the slotted-page model and exactness tests, the whole suite run with every
  tree compact (`PINDB_TEST_COMPACT_LEAVES`) and with `test-leaf-format-2` (now the default, ADR 0034), and
  the SQLite differential.
- Older files keep working unchanged, and nothing converts them in place.
