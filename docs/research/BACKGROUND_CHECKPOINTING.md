# Background checkpointing (proposal)

Status: proposal, not implemented (extended with the Phase 13.6D research below; still research only). Independent of the WAL v2 proposal: either can ship alone,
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

## Phase 13.6D research update: concurrent generations, publication, backpressure, reclamation

Research only; nothing implemented or measured beyond Phase 13.6A. Part of the candidate comparison in
[DURABLE_COMMIT_ARCHITECTURE.md](DURABLE_COMMIT_ARCHITECTURE.md) (candidate D).

### Generation states

```
  ACTIVE(g) --threshold--> ROTATING --switch durable--> ACTIVE(g+1) + RETIRING(g) --tree sync ok + checkpoint record--> RETIRED
      |                       |                              |                                                          |
      | commits append to g   | writers paused: one          | commits append to g+1, publish in place                  | g deleted
                              | journal write + flush        | background thread syncs the tree
```

- **ROTATING (the only writer pause).** At a group boundary the worker records the last published commit C,
  checks that the successor header is already prepared (done ahead of time, off the commit path, as
  `SuccessorPrepare` does today) and makes the journal switch durable. Cost: one journal write and flush
  (0.09-0.7 ms p50 in earlier phases; a flush measured about 0.65 ms on the provisional NVMe in the 13.6D
  prototype). Target pause <= 2 ms.
- **Retiring state without a journal format change.** The journal slot names one generation
  (`ActiveGeneration`). Instead of adding a predecessor field, the successor's generation header would carry the
  predecessor's identity and start (`retires = g`, `redo_from = C`). Recovery that finds g+1 active reads that
  header; if the predecessor file exists and no checkpoint record covering C is durable in it, it replays g
  first. The journal keeps its current meaning and the extra field lives in the new, opt-in generation header,
  which is versioned together with the WAL v2 / single-flush revisions. (The alternative, the journal field the
  13.6A text proposed, is a journal format change and needs its own migration rule.)
- **RETIRING.** A checkpoint thread syncs the tree. Commits after C publish in place into the OS cache meanwhile;
  their images are in g+1, so any mix of pages the sync captures is covered by redo (the tree is fuzzy, as
  today). When the sync returns, it appends and syncs the checkpoint record for C in g. Generation g is deleted
  only after that flush, never merely after the tree sync.

### Commit publication during a checkpoint

Publication order is unchanged (WAL flush, then publish under the gate). The tree sync runs on a different file
than the commit flush, so on devices where parallel flushes overlap (the boxd Linux VM showed overlap; NTFS on
NVMe did not, Phase 12H and the `commitproto` pipelined rows) commits keep flowing. On NTFS a long tree sync may
still delay the commit flush because the device serializes flushes. Measuring this is the first task of any
prototype: run `pinprofile checkpoint` with writers and a concurrent `sync_all` of a dirty file and compare commit
p99. In-place page writes by the commit thread after C may overlap the sync thread's work; correctness does not
depend on it.

### Backpressure and bounds

- At most two generations exist. If the successor reaches `wal_bytes` while the sync is still running, the commit
  worker blocks new groups on a condition and records the wait in `CheckpointStats`. Replay memory is bounded by
  two generations of `wal_bytes` (128 MiB at the default) plus the retained-version budget.
- A soft limit (for example 75% of the successor) delays groups proportionally so the p99 does not become a cliff.
- The WAL v2 replay memory bound (rule L step 5) applies per generation.

### Safe reclamation and shutdown

- A generation file is deleted only after (1) the tree sync returned, (2) the checkpoint record covering C is
  durable, and (3) recovery of g+1 alone would not need g (its first frames are full images, rule L). Readers
  never pin WAL files (they read before-images in memory), so no reader blocks deletion.
- Shutdown: stop admitting groups, wait for RETIRING to finish (or run a final synchronous checkpoint as today),
  rotate, close; `on_shutdown` semantics are unchanged. A shutdown that times out leaves RETIRING state, which
  recovery handles.
- A failed tree sync is reported to the next commit, which fails with a reopen-required error, as
  `CheckpointFault::TreeSync` does today; g stays on disk and recovery replays both.

### Fault points and tests

The existing fault points (`TreeSync`, `CheckpointRecord`, `SuccessorPrepare`, `JournalActivate`, `Retire`) stay.
Crash images are added for: ROTATING before and after the journal write; ACTIVE+RETIRING at every commit boundary
and mid-record; between tree sync and checkpoint record; between checkpoint record and deletion of g; a torn
successor header; repeated recovery after each. Acceptance: writer pause <= 2 ms, 64-writer commit p99 within 10%
of manual, WAL bounded at two generations, zero lost acknowledged commits in the crash matrix and in `pinpower`.

### Interaction with the single-flush log

With the single-flush log ([SINGLE_FLUSH_COMMIT.md](SINGLE_FLUSH_COMMIT.md)) the anchor is forced at rotation, so
the lost-tail window resets at every rotation, and the new generation header is written before the switch. The
rotation pause is then one header write plus one anchor write, each a flush, on the pause path.
