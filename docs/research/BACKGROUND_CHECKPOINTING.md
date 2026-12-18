# Background checkpointing (proposal)

Status: proposal, not implemented. Independent of the WAL v2 proposal: either can ship alone,
and they must be qualified separately.

## Problem (measured, Phase 13.6A)

An automatic checkpoint runs on the commit worker as a FIFO barrier: sync the tree, write the
checkpoint record, prepare the successor generation, activate it in the journal, retire the old
one. Each automatic checkpoint took 60–140 ms with all writers waiting; at 64 writers and the
64 MiB default, commit p99 rose from 26 ms (manual) to 62 ms and throughput fell by up to 11%
([raw](../../benchmarks/raw/checkpoint-policy/), NVMe at 97% full, provisional). Almost all of
the pause is the tree sync, which flushes every page published in place since the last
checkpoint.

## Design: rotate first, sync later

The tree already tolerates being ahead of a checkpoint: redo replays full images at fixed
offsets, so pages written after the checkpointed commit are simply overwritten again. That makes
a fuzzy checkpoint possible without changing what recovery does.

1. **Boundary (foreground, short).** At a group boundary the worker records commit `C` (the last
   published commit), switches appends to the prepared successor generation and activates it in
   the journal with a "retiring predecessor" slot that still names the old generation and its
   start. Writers wait only for this switch: one journal write and sync, measured at 0.09–0.7 ms
   p50 in earlier phases.
2. **Sync (background).** A checkpoint thread syncs the tree. Commits after `C` keep publishing in
   place into the OS cache meanwhile; their images are in the successor generation, so whatever
   mix of pages the sync captures is covered by redo.
3. **Retire (background, then a short journal write).** After the tree sync completes, write the
   checkpoint record for `C`, clear the retiring slot in the journal, and delete the old
   generation.
4. **Backpressure.** If the successor generation reaches the threshold again while a background
   sync is still running, writers wait (bounded WAL growth: at most two generations). The wait is
   measured and reported in `CheckpointStats`.

Recovery after an interrupted background checkpoint: if the journal still has a retiring slot,
replay the retiring generation from its start, then the active generation. Both are complete
redo logs (and under WAL v2 rule L each starts with full images), so no tree page is trusted.

## Interactions

- **Snapshots:** readers use in-memory before-images; the checkpoint never reads the WAL for them.
- **Page reuse:** freed pages are reused only after the version reclaimer releases them, as today;
  a page reused after `C` is a full image in the successor generation.
- **Rotation failures:** each step keeps the existing fault points
  (`CheckpointFault::TreeSync`, `CheckpointRecord`, `SuccessorPrepare`, `JournalActivate`,
  `Retire`) and their tests apply with the order changed.
- **WAL v2:** compatible: the generation switch at `C` is exactly where rule L requires new full
  images.
- **Incremental budgets:** instead of one tree sync, a later step could write and sync dirty
  ranges in slices with a per-slice time budget. Not needed for the first version.

## Open questions before implementation

1. Journal format: the two-slot journal must express "active plus retiring". Today a slot names
   one generation; adding a predecessor field is a journal format change and needs its own
   compatibility rule.
2. Whether the OS (NTFS `FlushFileBuffers`, Linux `fsync`) gives a consistent result when the
   file is written concurrently with the sync. Correctness does not depend on it (redo covers
   everything after `C`), but latency does.
3. Measured target: writer pause per checkpoint ≤ 2 ms, 64-writer commit p99 within 10% of manual,
   WAL bounded at two generations.
