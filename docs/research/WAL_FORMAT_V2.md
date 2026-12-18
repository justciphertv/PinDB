# WAL format v2 proposal: compact images and anchored byte deltas

Status: **proposal, not implemented, awaiting owner approval.** The production engine writes
and reads WAL revision 1 (`PNWB`), and optionally the experimental `PNWD` records of
[ADR 0005](../adr/0005-replay-anchored-wal-deltas.md). Evidence and rationale:
[HYBRID_WAL_ARCHITECTURE.md](HYBRID_WAL_ARCHITECTURE.md).

## Scope

- The **WAL record format** changes. The **database page format does not**: tree pages, the
  slotted layout, page checksums and allocation generations stay exactly as they are, and no
  tree file needs migration.
- The recovery journal (`PNWR`) format does not change. Its slots still name the acknowledged
  batch end and position (I5).
- The commit protocol does not change: WAL sync, then journal sync, then publication.

## Records

A WAL v2 generation file keeps the existing 52-byte generation header **unchanged**
(revision 1). The generation header is shared with the recovery journal binding
(`encode_generation_header`), and current readers compare it byte for byte, so changing its
revision would make older builds report corruption instead of an unsupported format. The
revision is carried by each batch instead. A writer never mixes revisions inside one generation.

**Batch** (`PNWB`, header revision 2). Frames are variable-length, so the v1 rule "length =
64 + count × 8,200 + 8" no longer holds and the header grows to 72 bytes: bytes 0–59 keep the v1
fields at the same offsets (magic, revision 2, zero flags, identity, epoch, transaction id,
commit sequence, first LSN, frame count), bytes 60–63 hold the u32 body length, 64–67 are
reserved zero, and 68–71 hold the header CRC32C over bytes 0–67. LSNs still advance by the frame
count, so positions (I6) are unchanged. The body is a sequence of frames in ascending page-id
order, each:

| Bytes | Field |
|---:|---|
| 8 | Page id |
| 1 | Frame kind: 1 full image, 2 compact image, 3 byte delta |
| 1 | Reserved, zero |
| 2 | Body length (compact and delta) |
| … | Body |

- *Full image:* the 8,192-byte page, as in v1.
- *Compact image:* u16 head length, u16 heap length, the first `head` bytes of the page and the
  last `heap` bytes; the gap is zeros. Valid only if the rebuilt page passes the page decoder.
- *Byte delta:* u32 base page checksum, u32 target page checksum, u16 run count, then runs of
  (u16 offset, u16 length, bytes) in ascending, non-overlapping order, never covering the
  checksum field. Valid only if a base image for the page exists earlier **in the same
  generation**, its checksum equals the recorded base checksum, base and target generation and
  kind are equal, and the rebuilt page's checksum equals the target checksum.

The 8-byte commit marker keeps its v1 meaning: CRC32C over the entire encoded batch, so a
batch is still all-or-nothing (I2).

**Checkpoint** (`PNWK`) records are unchanged.

## Writer rules (rule L)

1. The first frame of a page in a generation is a full or compact image.
2. A frame whose allocation generation, live/free kind or page kind differs from the page's
   previous frame is a full or compact image.
3. Otherwise the writer may emit a byte delta against the page's previous frame in this
   generation, if the delta is smaller than the compact image.
4. The writer computes deltas from the committed image the stage started from, never from a
   tree page read back from disk.
5. The writer tracks the distinct pages logged in the active generation. When the replay memory
   bound (default: the checkpoint threshold's worth of compact images, configurable) would be
   exceeded, it forces a checkpoint before appending.

## Reader rules

1. Replay a generation from its first batch. Keep the newest image per page.
2. A delta with no prior image in the generation, a base checksum mismatch, a target checksum
   mismatch, overlapping or out-of-range runs, or a body length mismatch is **corruption**, not
   a torn tail, if the batch lies before the journal boundary.
3. Torn-tail and acknowledged-loss rules are exactly those of v1, applied to batch boundaries.

## Version detection and compatibility

| Reader \ file | WAL v1 | WAL v2 |
|---|---|---|
| Current release (v1 reader) | Reads | Rejects: `decode_batch_header` returns `UnsupportedFormat(2)` at the first v2 batch |
| v2 reader | Reads | Reads |

- A v2 build **writes** v2 only after the owner enables it for a database. The switch happens at
  a rotation, so a generation is all v1 or all v2, and no tree-file change is needed.
- An older build that meets a v2 batch during recovery has already redone the v1 batches before
  it (idempotent fixed-offset writes) and then fails with `UnsupportedFormat`. It acknowledges
  nothing and writes no WAL, so a v2 build can still recover the database afterwards. This must
  be covered by a fixture test.
- **Upgrade:** open with a v2 build; recovery replays any v1 generation as today; the next
  rotation starts a v2 generation.
- **Downgrade:** with a v2 build, checkpoint and rotate while quiesced with v2 writing disabled,
  so the active generation is v1 and empty, then open with the older build. Opening a database
  whose active generation holds v2 batches with an older build fails with `UnsupportedFormat`;
  it never misreads a v2 frame as a v1 image.
- **Interrupted migration:** there is no in-place migration. A crash during the switching
  rotation leaves either the old v1 generation active (the journal slot was not activated) or
  the new v2 generation active and empty; both are valid states for a v2 reader.
- **`PNWD` records:** a v2 reader keeps reading revision-1 generations containing `PNWD` records
  during the transition; v2 writers never emit them. Removal of `PNWD` support is a later,
  separate decision.

## Required tests before integration

1. Historical fixtures: committed v1 generations (with and without `PNWD`) from the current
   release, opened and recovered by the v2 reader; a v2 generation rejected by the current
   release.
2. Differential replay: every workload in `pinprofile walproto`, plus the relational and SQL
   crash matrices, replayed from v2 and compared page for page with v1 replay of the same
   commits.
3. Randomized transaction sequences with crash cuts at every byte offset of a v2 batch, including
   inside delta runs; repeated recovery after an interrupted recovery.
4. Torn tree pages under v2 (the base must come from the log); page reuse and splits across
   generations; checkpoint and rotation interruption at each step; index consistency and
   transaction atomicity after every recovery.
5. Decoder fuzzing of v2 frames (`pinfuzz` `wal` target extended).
6. Physical power-loss qualification remains outstanding for v1 and v2 alike.
