# WAL-first storage (candidate C): research specification

**Status: research only. Not prototyped, not measured, not scheduled.** Nothing here changes the
engine. Compare with the other candidates in
[DURABLE_COMMIT_ARCHITECTURE.md](DURABLE_COMMIT_ARCHITECTURE.md). No performance number below is
measured; shares quoted are from [WRITE_PATH_PROFILE.md](../WRITE_PATH_PROFILE.md).

## 1. What changes

Today a committed batch is written to the WAL and, after both barriers, its images are written *in place*
into the tree file (unsynced) at publication; only a checkpoint syncs the tree, and the tree may be ahead of
the last checkpoint (redo overwrites). In a WAL-first design the WAL is the authority until a checkpoint:

```
 commit:   WAL append + flush ─▶ update page-version index ─▶ publish sequence   (no tree write)
 read:     page id ─▶ buffer pool ─▶ miss ─▶ newest committed version ≤ snapshot in WAL index?
                                              ├─ yes: read the frame from the WAL (or its cache)
                                              └─ no : read the tree file
 checkpoint: copy newest version of each dirty page WAL ─▶ tree, sync tree, record checkpoint, retire WAL
```

SQLite's WAL mode is this design (wal-index maps page → newest frame ≤ reader mark). PostgreSQL differs: it
writes dirty buffers lazily but never reads data pages from WAL, since the buffer pool holds the truth.

## 2. Page-version index

| Aspect | Design |
|---|---|
| Key | page id (and allocation generation, so a reused id never aliases) |
| Value | chain of `(commit_sequence, wal_generation, offset, frame length)` newest first, trimmed at the oldest live snapshot |
| Structure | open-addressed hash table per generation (page id → head), versions chained in a side array; rebuilt on open by one WAL scan |
| Concurrency | built under the version gate that already publishes a group; readers take an immutable `Arc` of the published table (same publication discipline as history) |
| Visibility | a reader at sequence S takes the newest entry with `commit_sequence ≤ S`; entries are inserted at publication, so partial groups are never visible (I7) |

PinDB already keeps before-images in memory for snapshots (MVCC, [ADR 0006](../adr/0006-page-version-mvcc.md)). A WAL
index would add a second version store (on-disk, WAL-resident) next to it; the two must agree on retention. The
cheaper variant keeps the existing in-memory history for *old* versions and uses the WAL index only for the
*newest committed* version of pages not yet in the tree.

## 3. Bounded recovery and memory

- **Recovery** scans the active generation (and the retiring one, see D) once, validates records, and builds the
  index: O(WAL bytes since the last checkpoint). It no longer *writes* the tree during recovery (today redo
  writes every image, then syncs), so a crash loop cannot amplify. The bound is `CheckpointPolicy::wal_bytes`
  (64 MiB default): a 64 MiB scan at sequential-read speed plus CRC verification.
- **Index memory**: one entry per distinct dirty page. At 8 KiB pages and 64 MiB of WAL, at most ~8,000
  distinct pages; entry about 24–32 bytes ⇒ ≈ 0.25 MB. Version chains for snapshot reads add one entry per
  retained version, bounded by the history budget (64 MiB by default, already accounted).
- **WAL read cache**: hot pages served from the buffer pool; a miss to the WAL is a random positional read in a
  file that may still be growing (needs the file data to be visible: the OS page cache provides it).
- **Backpressure**: if the index or the WAL exceeds its bound the writer waits for the checkpoint
  (shared with D).

## 4. Deferred tree writes and checkpointing

Publication no longer writes tree images: removes 0.58 µs/row of tree-file writes for indexed inserts (2.3%) and
27.9 µs per durable update (1.5%) from the profile; this is the *whole* direct saving, small next to the flush. The
cost moves to the checkpoint, which must write the newest version of each dirty page and sync: the same bytes as
today's cumulative in-place writes, but coalescable (sorted page order, contiguous runs, vectored writes).

Page reuse: a freed page id may not be reused while a WAL version of it is the newest committed or any snapshot
needs it; the allocation generation prevents aliasing, but the *file extent* of the tree must be extended by the
checkpoint, not by publication (a new page exists only in the WAL until checkpointed; a read for a page beyond the
tree end goes to the index).

## 5. Interactions

- **Single-flush (B)**: independent; the record format already carries full after-images. C needs the log
  record to be addressable by `(offset, length)` from the index, which B's self-contained, sector-aligned
  records are.
- **Checkpoint crash safety**: the tree is exactly at the last checkpoint plus unsynced in-place writes of
  that checkpoint's copy phase; replay from the last checkpoint overwrites any mix. Torn tree pages (I13) are
  repaired by the checkpoint's own re-copy, since the WAL still holds the image until the tree sync completes.
- **Large transactions**: a transaction larger than the WAL threshold must still fit in one record or be
  rejected; unchanged from today (`MAX_BATCH_PAGES`).
- **Storage exhaustion (I11)**: the WAL becomes the place where the database grows; the tree file can lag the
  logical size, so "disk full" can surface at checkpoint time as well as at commit. The checkpoint must reserve
  tree space before retiring the WAL.

## 6. Costs and risks

| Item | Cost |
|---|---|
| Read path | extra index probe on every pool miss; cold reads of recently written pages become WAL reads |
| Recovery | full WAL scan to rebuild the index on every open, even after a clean shutdown unless a checkpoint-at-close leaves the WAL empty (it does by default) |
| Complexity | second version store, reclamation rules across index, history and pins; new fault points |
| Format | the WAL record becomes a long-lived storage format (it is a log today); needs the compact/ delta frames to be self-contained across retention |
| Benefit on write targets | tree-write share only (≈1.5–2.3%) plus cheaper checkpoints; **no change to flush count** |

## 7. Evaluation plan if the owner wants to proceed

1. Measure first: publication tree-write cost under checkpoint pressure, and the checkpoint's current tree
   sync share, with `pinprofile checkpoint` and `writepath` (existing tools).
2. Prototype the index and the read path in `pinprofile` only (replay a recorded workload through an
   in-memory WAL index and count the extra probes, misses and bytes).
3. Specify recovery for the retiring generation together with [BACKGROUND_CHECKPOINTING.md](BACKGROUND_CHECKPOINTING.md).
4. Crash matrix additions: crash during checkpoint copy at each page, torn tree page with WAL image retained,
   page reuse across generations, index rebuild after interrupted rotation.

Recommendation: defer. The write targets are limited by the commit flush (B) and CPU/format work, and D already
removes the checkpoint pause without changing where reads are served from.
