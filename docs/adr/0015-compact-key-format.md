# ADR 0015. Compact key and index-entry format

**Proposed, awaiting owner approval. Not implemented.**

Phase 13.6D measured why PinDB changes more pages than SQLite per indexed insert
([research](../research/COMPACT_INDEX_FORMAT.md)): index and row records carry an 8-byte object
id, a tag per NOT NULL component and fixed 8-byte integers, 201 bytes per `idxbench` row against
SQLite's ≈110. An isolated prototype on the real B+ tree measured −44% to −56% pages per
500-row indexed transaction from schema-aware, variable-length, order-preserving keys.

Decision proposed:

1. Database key format 2 ([layout](../research/COMPACT_INDEX_LAYOUT.md)): varint object ids,
   no tags for NOT NULL components, order-preserving signed and unsigned varints, unterminated
   trailing text in unique-index keys. Page, row, WAL and journal formats unchanged.
2. A database records its key format in the catalog meta record; older builds reject format 2
   with `UnsupportedFormat(2)` before reading data. Migration is a verified copy, never an
   in-place rewrite.
3. A separate page-format proposal follows for leaf fill (split and merge policy), record
   framing and prefix compression, because key format 2 alone leaves PinDB at about 1.45×
   SQLite's pages per transaction and the prototype exposed a split heuristic that drops leaf
   fill to 54% with short keys.

Not decided here: whether to ship key format 2 before the page-format change (the split policy
issue argues for designing them together).
