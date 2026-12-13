# Version reclamation and backpressure

The manager keeps page versions and recent committed write intents in retirement order by publication boundary. A history entry ending at sequence S is unnecessary once the oldest active snapshot is at or above S. Removing a key's older retirement entry does not erase its newer conflict stamp. If there are no snapshots, the current sequence is the reclamation cutoff.

A drop that removes the last pin at an older boundary on its shard and a new write reservation each reclaim at most 64 entries. `Database::reclaim_versions(limit)` provides explicit bounded maintenance for a caller that wants to drain a backlog. Reclamation scans the shard minima under the version gate. New registrations can only use the published boundary, so a concurrent release can make a sampled minimum conservative without permitting early reclamation. Previously lent bytes have their own pinned immutable decoded image.

The reservation includes an 8 KiB page and a fixed metadata charge per displaced slot plus each changed transaction's key bytes and a metadata charge. Space is reserved before collecting images. Free slots can be charged conservatively during preflight. The configured budget counts retained and pending history, with allocator-specific overhead beyond the charge excluded. The current cache has a separate budget. Staged page images, queued overlays, one lazily pinned root per transaction, caller-held cursor images and directory allocation slack are separate resources. Write keys, write bytes, active transactions and pending writes have explicit limits.

Default limits are 1,024 active transactions, 64 queued requests, 64 MiB of accounted history, and a 1 MiB or 4,096-key write overlay per write transaction. The savepoint can hold one extra bounded copy of that overlay. The history limit is per database handle and independent of the buffer pool limit.

With active external pins, a write that exceeds the budget returns `HistoryFull` before WAL append. Closing or cancelling the old readers makes reclamation possible. With only the executing group's private pins, the worker may proceed without saving older images. New acquisitions receive `SnapshotBusy` until that bounded commit finishes. The allocator may reuse a physical slot as soon as the current tree frees it because a displaced live allocation has its own historical image whenever an old snapshot can still use it.

[Snapshot management](SNAPSHOT_MANAGEMENT.md) · [Retention decision](adr/0008-version-reclamation-and-checkpoints.md)
