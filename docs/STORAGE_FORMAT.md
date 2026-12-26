# PinCore prototype storage format

PinCore currently writes the revision-1, 8 KiB prototype format. The read cache, borrowing cursor, right-edge split policy, and identical-value upsert elision preserve its encoding. Existing files can be opened directly. The prototype format remains internal to PinDB. [Prototype page layout](specs/prototype-page.md) · [B+ tree layout](specs/btree-node.md) · [WAL batch layout](specs/wal-batch.md)

| Component | Encoding |
| --- | --- |
| Tree page | 8,192 bytes. A 32-byte header stores magic, revision, kind, ID, allocation generation, payload length, and CRC32C. |
| B+ tree node | 24-byte node header followed by an 8,136-byte slotted area. |
| Slotted area | 8-byte header and 4-byte slots. Each slot stores a 16-bit byte offset and length. Records grow backward from the end of the area. |
| Leaf record | 2-byte key length, key bytes, value bytes. |
| Interior record | 2-byte separator length, separator bytes, 16-byte child reference. |
| WAL-backed tree | Binding in page 1 and permanent root in page 2. Standalone tree files use page 1 as the root. |
| WAL | 52-byte generation header. A committed batch has 64 bytes of header, 8 bytes of commit marker, and 8,200 bytes per full-page frame. |
| Recovery boundary journal | Three 8 KiB slots containing independent recovery boundary state. |

Multi-byte fields use little-endian encoding. Keys compare as arbitrary binary strings in lexicographic order. The allocated page size defines physical offsets. A zero-length payload on a live slot remains distinct from a freed slot. Free slots retain their last generation. Reuse increases the generation, so existing references cannot resolve to a different page image.

The split policy favors the densest feasible fill of the left leaf between 87.5% and 98% when an insertion appends to the rightmost leaf. The right leaf accepts subsequent appends. Other splits balance byte occupancy, including right-edge cases where variable record sizes prevent the denser division. The format accepts nodes written by both policies. Existing pages retain their current layout until ordinary tree mutations modify them.

Point callbacks and lending cursors retain access to validated immutable node bytes. File-backed misses validate the page CRC, identity and generation, then the node and slot layout before caching. Successful commit publication invalidates each changed physical ID, including free-slot transitions. A poisoned pager refuses further reads, including cached hits. Borrowed slices are scoped to a callback or a single cursor step. Snapshot entries continue to be owned copies.

A changed transaction appends and synchronizes the WAL, advances the independent recovery boundary, and publishes the staged tree images. The tree is synchronized at checkpoint before its WAL history is reclaimed. Group commit preserves a separate WAL record for each changed transaction. An identical-value upsert returns the previous value and leaves its page unchanged. A transaction with no staged page images follows the existing no-change path and advances neither the committed revision nor the WAL.

The two-way compatibility probe recovered a baseline file and pending WAL with the optimized build, wrote additional commits and reopened those commits with the baseline. Both checked every surviving key and value in the 480-entry result. Physical-device power-loss behavior requires separate testing. [Compatibility probe output](../benchmarks/raw/storage-optimization/format-compatibility.txt)

The 16 and 32 KiB builds in the measurement archive were isolated experiments on scratch files. The 4 KiB build failed the existing maximum-record split invariant. A supported alternative page size will require a versioned persistent layout and a reader that validates the stored size before reading page offsets.

## Experimental compact WAL records

The default writer continues to emit revision-1 batches. A reader on this revision also supports compact WAL record magic `PNWD` with explicit revision `2`. Existing tree pages, binding data, checkpoint records and recovery-journal slots keep their existing encoding. Multibyte compact fields are little-endian.

| Component | Encoding |
| --- | --- |
| Header | 64 bytes. The identity and position fields use the normal batch offsets. Offset 56 holds compact body length. Offset 60 holds the CRC32C of the first 60 bytes. |
| Body prefix | 8-byte page ID, 4-byte anchor page checksum, 4-byte result page checksum, and 2-byte patch count. |
| Patches | Between 1 and 16 sorted disjoint ranges. Each has a 16-bit page-relative offset, a 16-bit positive length, and the replacement bytes. |
| Trailer | 4-byte CRC32C of header and body before the trailer. |
| Limits | Maximum body length is 1,024 bytes including trailer. A compact record represents one live page at the anchor generation. It consumes the same LSN positions as its full-frame equivalent. |

Each compact record requires a full frame in its checkpoint replay suffix as an anchor. The bounded anchor table is cleared at checkpoints and rotation. Deltas cannot create chains. First writes and out-of-policy updates use full revision-1 records. Older readers reject the new magic. [Wire design and downgrade procedure](WAL_ARCHITECTURE.md)

## Phase 9 shared transactions

The page, journal and WAL byte layouts are unchanged by the transaction manager. Page generations continue to identify allocation lifetimes. Existing WAL commit sequences supply the shared read visibility boundaries. Historical before-images and conflict metadata are scoped to active handles and require no migration or recovery. Earlier readers can still read the stable full-image format. The existing explicit compatibility restrictions on experimental compact WAL continue to apply. [Shared publication protocol](WAL_ARCHITECTURE.md#shared-transactional-publication)

## Phase 10 relational records

Phase 10 keeps existing page, WAL, and recovery-journal framing. It introduces separately versioned catalog and row payloads inside PinCore records. Relational databases carry a format-1 marker bound to the database identity. Opening a raw database through the relational API requires explicit migration tooling, which remains future work. Older raw engines can still read structurally compatible PinCore files and lack the relational invariants. Operate relational file sets through the typed API. [Catalog layout](CATALOG_ARCHITECTURE.md) · [Rows](ROW_FORMAT.md) · [Keys](KEY_ENCODING.md)
