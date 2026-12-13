# Experimental hybrid WAL

`WalTree::enable_wal_deltas` opts the current handle into compact single-page records. Existing applications continue to write revision-1 full-page records by default. Current readers accept a mix. The experimental writer uses full frames for multipage transactions, allocations, reclamation, generation changes, unavailable anchors, and modifications that cannot fit the compact bounds.

The reconstruction base is a full live-page record in the current replay suffix. A deterministic 64-entry direct-placement table retains those full anchors. A delta cannot become an anchor or depend on another delta. The writer and scanner reset anchors after every checkpoint and WAL rotation. In particular, suffix replay following a checkpoint can rebuild any anchor it needs without opening an older log or trusting the current contents of a damaged tree page.

A `PNWD` revision-2 record retains transaction identity, first LSN, commit sequence, and WAL generation identity in its checksummed header. A bounded payload identifies the page and records the anchor and result page checksums. It contains up to 16 ordered, disjoint byte replacements. The outer CRC32C covers the whole record. Replay validates the anchor, the reconstructed page, page allocation generation, and the normal transaction sequence. It hands the resulting full image to the existing tree replay path. [Storage format](STORAGE_FORMAT.md) · [WAL decision](adr/0005-replay-anchored-wal-deltas.md)

Acknowledgment still requires a synced WAL and a synced independent recovery boundary before publishing tree images. Distinct transactions in a group retain their own positions and recovery records. Checkpoint sync and file retirement keep their established ordering.

The earlier format remains readable. Engines built before the compact reader reject the new record magic. Use a current reader to recover any retained compact WAL before downgrading. Finish a checkpoint and WAL rotation with all writes quiesced, then confirm that no active suffix contains compact records. Existing tree page bytes require no migration. Moving a database with pending compact records to an older build is unsupported.

Tests cover a corrupted compact record, an absent or mismatched anchor, invalid patch extents, a torn tree page, an acknowledged truncated WAL, preserved group positions and the first full image after a checkpoint. The existing full-page crash matrix also ran. A separate modeled test interrupts a compact-WAL checkpoint at four byte offsets and verifies the full anchor and following delta in the new WAL generation. Physical power-loss qualification remains outstanding. [Verification archive](../benchmarks/raw/phase-7-8/)

## Shared transactional publication

The transaction worker stages each accepted logical batch over the current tree and uses the existing individually framed group. It reserves RAM history before the append. WAL sync and independent journal persistence precede acquisition of the version gate. Under that gate the worker writes the final staged tree images, installs history and publishes the last sequence of the group. A new snapshot at this point sees the complete group. Receipts follow the switch. A publication failure returns an uncertain outcome, even if the next open proves the group durable.

Synchronous checkpoint and rotation requests are FIFO barriers. They still sync the current tree before retiring any generation. Old readers use before-images in memory and never pin WAL anchors or prior files. Compact records continue to use replayable complete anchors. Reopen validates and replays the current durable tree without rebuilding the volatile versions. [Concurrency model](CONCURRENCY_MODEL.md) · [Version reclamation](VERSION_RECLAMATION.md)
