# WAL v2: format, implementation, compatibility and recovery

Status: **implemented, the default since Dec 31, 2026** (`TransactionConfig::default().wal_format` is
`WalFormat::DEFAULT_NEW`, [ADR 0034](adr/0034-benchmarked-formats-by-default.md)). `WalFormat::V1` still writes
revision 1, and an existing database opened with the default configuration starts writing revision 2; see
the downgrade steps below. Approved by the owner
for rule L only (Phase 13.6C); rule K and logical record replay are out of scope. Design
evidence: [research/HYBRID_WAL_ARCHITECTURE.md](research/HYBRID_WAL_ARCHITECTURE.md);
original proposal: [research/WAL_FORMAT_V2.md](research/WAL_FORMAT_V2.md), whose deviations
are listed at the end. Code: `crates/pincore/src/wal_v2.rs`.

## What changes and what does not

| Part | Change |
|---|---|
| WAL batch record | New revision 2 (`PNWB`, revision field 2). |
| WAL generation header (52 bytes) | Unchanged. |
| Checkpoint record (`PNWK`) | Unchanged. |
| Recovery journal (`PNWR`) | Unchanged: slots still name the acknowledged WAL end and position. |
| Tree pages, slotted layout, page checksums, allocation generations | Unchanged. No tree file is migrated. |
| Commit protocol | Unchanged: WAL write and sync, journal write and sync, then publication. Both barriers stay. |
| LSN accounting | Unchanged: a batch of *n* frames advances the LSN by *n*. |

## Record layout

Header, 72 bytes, little-endian:

| Offset | Bytes | Field |
|---:|---:|---|
| 0 | 4 | `PNWB` |
| 4 | 2 | Revision, `2` |
| 6 | 2 | Flags, zero |
| 8 | 16 | Database id |
| 24 | 8 | WAL epoch |
| 32 | 8 | Transaction id |
| 40 | 8 | Commit sequence |
| 48 | 8 | First LSN |
| 56 | 4 | Frame count, 1 through 1,024 |
| 60 | 4 | Body length in bytes |
| 64 | 4 | Reserved, zero |
| 68 | 4 | CRC32C of bytes 0–67 |

Bytes 0–59 sit at the same offsets as in revision 1, so a revision-1 reader reads the revision
field and reports `UnsupportedFormat(2)` instead of corruption.

The body holds the frames in strictly ascending page-id order. Each frame:

| Bytes | Field |
|---:|---|
| 8 | Page id |
| 1 | Kind: `1` full image, `2` compact image, `3` byte delta |
| 1 | Flags: bit 0 = **anchor** (keep this image as a delta base); other bits must be zero |
| 2 | Frame body length |
| … | Frame body |

- **Full image** (kind 1): the 8,192-byte page.
- **Compact image** (kind 2): `u16 head`, `u16 heap`, then the first `head` bytes and the last
  `heap` bytes of the page. The `8192 − head − heap` bytes between are zero. The writer drops
  the page's longest zero run after the 32-byte page header, and only when it is at least 8
  bytes long; the reader requires `head ≥ 32` and a non-empty gap.
- **Byte delta** (kind 3): `u32` page checksum of the base, `u32` page checksum of the target,
  `u16` run count (at least 1), then runs of `u16 offset, u16 length, bytes`, ascending and
  non-overlapping, each non-empty and inside the page. Runs may cover the page checksum field.

The record ends with the 8-byte commit marker of revision 1: `PNWC` and the CRC32C of every
preceding byte of the record. A batch is still all-or-nothing.

## Writer rules (rule L)

The writer keeps the active generation's anchors: the newest image of each anchored page. All
anchors are dropped by a checkpoint record and by WAL rotation (a new generation).

1. A page with no anchor is logged as a compact image (or a full image when no 8-byte zero run
   exists). It becomes an anchor while the anchor budget allows (`anchor_pages`, default
   2,048 pages = 16 MiB of images; at most 8,192).
2. An anchored page is logged as a delta against its anchor when the allocation generation and
   live/free state are unchanged and the delta is smaller than the compact image. Otherwise it is
   an image, still anchored.
3. Pages beyond the budget are logged as images without the anchor flag, so the budget never
   forces a checkpoint and never makes the reader hold more than the writer declared.
4. Deltas are computed from staged after-images and the anchor images the writer itself
   logged, never from tree pages read back from disk.
5. A prepared commit group works on a view of the anchors (a shared snapshot plus the frames it
   encodes). The view reaches the WAL state only after the group's write and sync succeed; a
   failed append marks the WAL for reopen, and reopening rebuilds the anchors from the file.
   Group members chain: a later member may delta against an earlier member's frame.

## Reader rules

1. Scanning a generation, the reader keeps exactly the frames flagged as anchors (the newest
   per page) and drops a page's anchor when an unflagged image of it appears. A checkpoint
   record drops all anchors.
2. Each v2 record is verified in full before it changes anything: header checksum, body length
   bounds, commit marker, frame order, frame kinds and flags, compact extents, delta runs.
3. A delta needs an anchor for its page. The anchor's checksum must equal the recorded base
   checksum, the rebuilt page's checksum field must equal the recorded target checksum, the
   rebuilt page must pass the full page decoder (magic, version, CRC, identity), and its
   generation and live state must equal the anchor's. Anything else is **corruption**, never a
   torn tail: a partial page is never accepted.
4. More than 8,192 anchors in one generation is corruption, so recovery memory is bounded
   whatever the writer's configuration.
5. The record is then re-encoded as the exact revision-1 batch of the same after-images and
   handed to the unchanged revision-1 decoder and replay. Boundaries, torn-tail handling and
   acknowledged-loss detection are therefore those of revision 1.
6. A record cut short by the end of the file is an incomplete tail, handled exactly as a
   revision-1 tail: the journal boundary decides whether it may be discarded. Header prefixes
   are checked against the expected position before a tail is accepted.

## Compatibility and migration

| Reader \ log | Revision 1 | Revision 1 + `PNWD` | Revision 2 |
|---|---|---|---|
| Builds before WAL v2 | Reads | Reads | Rejects: `UnsupportedFormat(2)` at the first v2 batch |
| This build | Reads | Reads | Reads |

- **Format detection** is per record: revision 1, `PNWD` and revision 2 can follow each other
  in one generation. The fixture test `crates/pincore/tests/wal_v1_fixtures.rs` opens databases
  written by the pre-v2 build at `9f2e8fe` (plain and with `PNWD`), checks their contents and
  continues writing v2.
- **Upgrade:** open with this build and set `wal_format: WalFormat::V2_DEFAULT`. Recovery
  replays whatever is logged; the next commit writes revision 2. Nothing is rewritten, so there
  is no migration step to interrupt. A crash at any point leaves a log this build reads.
- **Downgrade:** open with this build and `WalFormat::V1`, rotate the WAL (which checkpoints
  first) while no transaction is running, then shut down with the shutdown checkpoint enabled.
  The active generation then holds only revision-1 batches (covered by
  `mixed_generations_rotate_back_to_revision_one_for_downgrade`). An older build opening a
  database whose active generation still holds v2 batches stops with `UnsupportedFormat(2)`
  after redoing the revision-1 batches before them (idempotent full-page writes). It
  acknowledges nothing and writes no WAL, so this build can still recover the database
  afterwards.
- **`PNWD`** (ADR 0005): still read; a v2 writer never emits it. Removing it is a separate
  decision.

## Recovery failure matrix

Tests: `wal_v2::tests` (codec), `wal_tree::crash_matrix::v2` (tree), the `_wal_v2` variants of
the relational, index and constraint crash tests, the database checkpoint fault tests, the
`wal_v2` fuzz target, and `pinpower kill-cycles --wal v2`.

| Failure | Expected outcome | Test |
|---|---|---|
| Torn v2 batch, cut at every header byte, around every frame boundary, through bodies and the marker, before the journal names it | Previous state; tail discarded | `v2_batch_recovers_at_every_wal_cut_torn_journal_and_torn_tree` |
| Complete v2 batch, torn journal slot | Commit present (WAL complete) | same |
| Torn tree page after a v2 commit | Rebuilt from the log | same |
| Every tree write since creation lost | Rebuilt from the generation's own bases; tree byte-identical | same |
| Checkpointed tree plus random later commits, splits, merges, deletes, page reuse, checkpoints, rotations, reopens | Recovered tree byte-identical to revision-1 recovery of the same commits | `v2_recovery_matches_revision_one_byte_for_byte` (3 seeds × 160 commits) |
| Flipped byte inside an acknowledged delta | Open fails, files untouched | `damaged_acknowledged_v2_records_fail_closed` |
| Damaged run with a valid commit marker | Target checksum mismatch, open fails | same |
| Delta whose base anchor is missing | Corruption, open fails | same, and `wal_v2::tests::missing_wrong_and_damaged_bases_are_corruption` |
| Wrong base image | Base checksum mismatch | `missing_wrong_and_damaged_bases_are_corruption` |
| Unknown frame kind or flag | Corruption | `damaged_acknowledged_v2_records_fail_closed` |
| Generation change or free page across a delta | Writer emits an image; a forged delta is rejected | `generation_change_free_pages_and_growth_force_images` |
| Interrupted checkpoint record | Previous checkpoint; commits intact | `v2_survives_interrupted_checkpoint_rotation_and_group_chains` |
| Commit group cut inside its second member | First member may survive (documented group rule), second never partially | same |
| Rotation | New generation starts with images; format kept | same |
| Disk full at each automatic rotation step and each shutdown checkpoint step | Acknowledged commits survive; repeated recovery | `disk_full_at_each_*_wal_v2`, `repeated_recovery_after_interrupted_automatic_checkpoints_wal_v2` |
| Relational catalog, rows, indexes and constraints at WAL, journal and tree cuts | Atomic; index entries match rows; constraints enforced after recovery | `*_wal_v2` variants in `crash_matrix` |
| Process killed at random times, 8 writers, checkpoint every 1 MiB | Every acknowledged commit present; index consistent | `pinpower kill-cycles --wal v2` (40 cycles, Windows NVMe) |
| Old reader meets a v2 batch | `UnsupportedFormat(2)`, never corruption | `headers_reject_old_readers_and_bad_fields`, mixed-generation test |
| Physical power loss | **Not qualified** for v1 or v2 | [PHYSICAL_DURABILITY_TESTING.md](PHYSICAL_DURABILITY_TESTING.md) |

## Deviations from the Phase 13.6B proposal

- **Explicit anchor flag.** The proposal had the reader keep every frame's image and the writer
  force a checkpoint when a memory bound was reached. The implementation marks anchors in the
  log instead: the reader's set can never differ from the writer's, recovery memory has a hard
  cap, and the append path never triggers a checkpoint.
- **Runs may cover the checksum field.** The recorded target checksum is still verified, and
  the rebuilt page passes the full page decoder.
- **Revisions may mix in one generation.** The proposal switched formats only at rotation.
  Mixing is safe because detection is per record; downgrade still requires a rotation.
