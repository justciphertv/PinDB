# Page-version MVCC

The writer continues to stage complete changed pages with the existing copy-on-write pager. Before a commit overwrites a live slot that another open snapshot may need, the shared manager preserves its immutable before-image in memory. Unchanged pages stay in the current tree file. A snapshot captures a commit sequence and the corresponding allocated-page bound. The root address remains stable, and its version is resolved by the same rule as every descendant and sibling.

For a page and snapshot sequence, select the first retained before-image whose ending sequence is greater than the snapshot sequence. If there is no such image, use the current committed page. The generation stored with the retained image must match the requested allocation generation. A freed or recycled slot can coexist with the old allocation because a reader resolves the saved image rather than applying the new generation to its old address. Newly allocated slots and free before-images need no saved version because they were unreachable in the older tree.

Current pages share the established decoded buffer pool. Before the WAL append, the manager validates the previous image's checksum and header and keeps its payload. The first historical reader decodes the payload, and later readers share that immutable node. The snapshot keeps its first resolved decoded root for the rest of its lifetime. The lending cursor pins its decoded leaf while a row is borrowed. An eviction or a later commit cannot alter the bytes behind that reference.

## Alternatives

Persisted page copy-on-write would require a new root publication and allocator format and would create extra durable pages. Record versions would require a payload format change and a second mechanism to preserve internal pages and range traversal. Logical undo or record-delta histories would have to reconstruct page layout and structural edits on historical reads. Full logical snapshot copies scale with row count at acquisition. Volatile before-images retain only displaced live pages, reuse the existing recovery format, and make the retention limit explicit.

[Decision record](adr/0006-page-version-mvcc.md) · [Reclamation](VERSION_RECLAMATION.md)
