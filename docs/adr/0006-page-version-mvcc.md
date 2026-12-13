# ADR 0006. Preserve overwritten pages for live snapshots

Accepted for the Phase 9 shared handle. Keep volatile immutable before-images of displaced live slots, indexed by slot and ending commit sequence. Resolve roots, child references and sibling links at the same boundary. Validate the allocation generation after selecting the image. The existing tree and WAL formats remain valid.

Persisted shadow paging would need a different allocator and durable root publication. Record versions would not preserve historical structure by themselves. Logical undo would add reconstruction to the read path. An owned copy charges the full database to every snapshot. The selected architecture bounds historical memory and concentrates changes at commit preparation and page resolution.

[MVCC architecture](../MVCC_ARCHITECTURE.md)
