# Hybrid WAL architecture (Phase 13.6B research)

Status: research and an isolated prototype. Nothing here changes the production engine, the
WAL format it writes, or the default two-flush commit. The prototype is `pinprofile walproto`
(`crates/pinprofile/src/walproto.rs`); raw results are in
[`benchmarks/raw/wal-representations/`](../../benchmarks/raw/wal-representations/). The format
proposal is [WAL_FORMAT_V2.md](WAL_FORMAT_V2.md) and the decision record is
[ADR 0014](../adr/0014-hybrid-wal-direction.md) (proposed, awaiting owner approval).

## 1. What the engine guarantees today

These are the invariants any new WAL must keep. They come from the code at `6c11d9e`
(`wal.rs`, `wal_file.rs`, `wal_tree.rs`, `recovery_boundary.rs`, `database.rs`) and the
existing decision records.

| # | Invariant | Where it holds today |
|---|---|---|
| I1 | A commit is acknowledged only after its WAL batch is synced (barrier 1) and the independent recovery journal names that batch's end and position and is synced (barrier 2). | `publish_committed`, `RecoveryJournal::advance` |
| I2 | A batch is one transaction: header (identity, transaction id, commit sequence, first LSN, page count), unique ascending page frames, commit marker binding the whole batch. A batch without a valid marker never applies. | `wal.rs` |
| I3 | Every frame is a complete, checksummed after-image including page id, allocation generation and kind. Redo writes images at fixed offsets without decoding the old page, so a torn tree page is simply overwritten. | `WalTree::open` redo loop |
| I4 | Tree images are written in place at publication, after both barriers, and are **not** synced per commit. Only a checkpoint syncs the tree; the checkpoint record names the last published commit, then rotation retires the old generation. | `checkpoint`, `checkpoint_or_rotate` |
| I5 | Acknowledged-loss detection: on open the WAL must contain the exact complete batch the journal names. A lost synced WAL tail fails recovery; a partial record past the boundary is provably unacknowledged and may be trimmed. | `open_with_boundary`, [UNIFIED_COMMIT_WAL.md](UNIFIED_COMMIT_WAL.md) |
| I6 | Positions are continuous: each batch starts at the previous commit LSN and the next commit sequence. Generations are bound to a database identity and epoch. | `scan_records` |
| I7 | Readers never see a partial group: history is installed and the sequence switched under the version gate after the tree images are written. Old snapshots read before-images from memory, never from the WAL. | `publish_shared_group` |
| I8 | Page reuse increments the allocation generation; every reference carries id and generation, so a stale reference is detected. | page format, `file_pager` |
| I9 | Transactional semantics (snapshot isolation, first-committer-wins, atomic index maintenance, constraints, savepoints, rollback) are decided before staging. The WAL logs only the resulting page images, so it never has to re-run logical checks. | `database.rs`, `relational/` |

The existing experimental compact format (`PNWD`, [ADR 0005](../adr/0005-replay-anchored-wal-deltas.md))
already applies the key safety rule below, but only to single-page transactions and only
against a 64-slot table of full images. It never helps a multipage commit, which is every
insert benchmark.

## 2. Baseline (measured)

Windows 11, i9-9900K. Prototype scratch on D: (Seagate ST12000DM0007 USB HDD, NTFS, 41% used);
only CPU and byte counts are taken from those runs. Append-and-sync timings were taken on C:
(Intel SSDPEKNW010T8 NVMe, NTFS, 98% full: **provisional**). Engine defaults: 8 KiB pages,
16 MiB buffer pool, two-flush durable commits, `CheckpointPolicy::MANUAL` in the harness so the
WAL keeps the full page history.

| Workload (100k rows, 40 commits) | Frames per commit | Full-page WAL bytes per commit | SQLite 3.40.1 WAL bytes per commit (8 KiB pages) |
|---|---:|---:|---:|
| `scat512`: 512 scattered new keys | 437.4 | 3,586,342 | 3,836,667 (467 frames) |
| `scat128` | 120.6 | 989,197 | 974,418 (119) |
| `seq512` | 9.7 | 79,612 | 106,398 (13) |
| `upd_small`: 512 updates, 8 bytes changed each | 423.6 | 3,473,387 | 3,479,271 (424) |
| `del512` | 391.9 | 3,213,447 | 3,254,153 (396) |
| `sql_indexed`: 500 SQL rows, 3 indexes | 386.2 | 3,166,707 | 1,022,893 (125) |
| `sql_plain`: 500 SQL rows, no index | 8.9 | 73,257 | 53,405 (7) |

Two corrections to the brief's baseline:

- **3.5 MB is about 427 distinct pages, not 578.** A batch holds each page once
  (`8 + 8,192` bytes per frame plus 72 bytes of header and marker). The ~578 in the staging
  profile counted pages the stage marked dirty, which includes pages written more than once
  within the commit; this was inferred from the frame accounting, not re-profiled.
- **For raw scattered keys PinDB and SQLite write the same WAL volume.** Both log full 8 KiB
  pages and touch about the same number of pages. The difference that matters for the indexed
  insert benchmark is the page count: **PinDB touches 386 pages per 500-row indexed commit,
  SQLite 125.** PinDB's index entries take about three times the space (shared-tree key
  prefixes, primary-key suffixes, record framing), so a scattered secondary index spans about
  three times as many leaves. That is a density problem (Stage C), which no WAL encoding fixes.

Commit-phase shares for the 512 scattered keys (bfae131 profile, NVMe, provisional): WAL append
27%, WAL sync 21%, publication 14%, tree mutation 8%, page encoding 7%, WAL frame build 6%,
journal 4%, reads 0.3%. Separately: CPU is mutation, encoding and frame build (about 21%); storage
writes are the WAL append and the tree publication (41%, the publication writes go to the OS
cache); synchronization latency is the WAL and journal syncs (25%); queue waiting is zero in a
single-writer profile and shows up only in the multi-writer checkpoint runs.

## 3. Candidate representations

All five were implemented in the prototype and replayed against every logged frame. Every
reconstructed page was compared byte for byte with the logged full image; the run fails on any
mismatch other than the slot-layout case noted under C.

| | Representation | Needs a base page | Measured bytes per frame (100k) | Encode CPU per frame | Replay CPU per frame |
|---|---|---|---|---|---|
| A | Full image (today) | No | 8,200 | 0.7–1.2 µs (copy) | — (fixed-offset write) |
| A0 | Compact full image: header, node header, slot directory, heap; free gap elided | No | 54–80% of A (e.g. `scat512` 6,270, `sql_indexed` 6,230) | 1.3–2.7 µs | 1.2–3.2 µs |
| B | Byte-range delta (gaps < 8 bytes merged, checksum field excluded) | Yes | 30 (`upd_small`) – 2,450 (`upd_large`); `scat512` 587, `sql_indexed` 483 | 5.4–11 µs byte loop; **1.1–4.1 µs word-wise** | 1.1–1.6 µs |
| C | Slot operations (insert / delete / replace at a slot, node header) | Yes | 20 (`del512`) – 1,150 (`upd_large`); `scat512` 134, `sql_indexed` 100 | 4–10 µs (diffing record lists) | 2.2–6.4 µs |
| D | Compressed compact image (zlib/deflate level 1, per frame) | No | 7–25% of A0 | **28–68 µs** | 11–18 µs |
| E | Hybrid: smallest usable of A0, B, C per frame | Per frame | see section 5 | sum of the tried encoders | as chosen |

Findings per representation:

- **A0 is free safety.** It needs no base, so it is always valid where a full image is
  required. It saves 8–40% on its own, depending on how full pages are (`sql_indexed` 3.17 → 2.41 MB per commit, −24%; `scat512` at 1M rows −9%).
- **B is the practical delta.** It replays at the same cost as a full image, and the word-wise
  encoder (one compare per 8 bytes, identical output, checked on every frame) costs about
  1–2 µs per scattered-insert page. Inserting into the middle of a slot directory shifts every
  later 4-byte entry, which is why B is 3–5× larger than C on inserts.
- **C is smallest but not physically deterministic.** Replaying the operations through
  `SlottedPage` reproduced the exact page bytes in 58–100% of frames (lowest for clustered and
  growing records: `clus512` 1,096 of 1,879 at 100k, `upd_large` 3,842 of 5,176; 92–99.5% for
  scattered inserts and `sql_indexed`). The rest are
  logically equal but laid out differently, because the B+ tree reaches the final page through a
  different sequence of inserts, relocations and compactions than a final-state diff. A replayed
  page that differs physically from the image the engine published breaks I3-style checksum
  validation and any later byte delta against it. C is therefore only usable when it replays
  exactly (the hybrid checks this) or if the engine logged its own operation sequence during
  mutation, which is a B+ tree write-path change. Its encode cost here is diffing; logging at
  mutation time would make it near zero.
- **D is too expensive for the commit path.** Deflate level 1 takes 28–68 µs per frame, which is
  11–26 ms of CPU for a 386-frame commit, more than the whole commit today. The ratios are
  flattering because the fixtures repeat values. A faster codec (LZ4 class) would need a new
  dependency and was not measured; even at 5–10× faster it would cost more than B.
- **E** is only worth its complexity as "A0 or B, plus C when exact". The measured gain of C
  over B inside the hybrid comes mostly from inserts.

## 4. The base-page problem

A delta is only as safe as its base. Today recovery never reads a base: it overwrites (I3). With
deltas, recovery must obtain the exact base image, and the obvious base, the tree page, is
overwritten in place after every commit (I4) and may be torn by a crash. Two rules keep every
base recoverable:

**Rule L (log-anchored).** The first frame of a page in a WAL generation (after a checkpoint
or rotation) is a full image (A0 qualifies). Later frames of that page in the same generation
may be deltas against the page's previous frame in that generation. Recovery replays the
generation from its start, keeping the newest image of each page in memory, so every base is
reconstructed from the log itself and the tree page is never trusted. This is the PostgreSQL
`full_page_writes` rule. It keeps I3, I4 and the existing publication path unchanged.

**Rule K (checkpoint-anchored).** Any frame may be a delta against the page's image at the last
completed checkpoint. This requires that the checkpointed image survives until the next
checkpoint completes, which today it does not (I4). It needs two engine changes: published
pages stay in memory (or a side store) and are not written to the tree between checkpoints
(deferred write-back), and the checkpoint itself is torn-write safe, for example by writing the
pages first to a synced double-write area. Both are large, separate designs.

When a full image is mandatory, under either rule:

1. The first frame of a page under rule L, in every generation.
2. Any frame whose allocation generation differs from its base (allocation, reuse after
   reclamation), and every frame of a free slot.
3. Any frame whose base cannot be validated: base checksum mismatch, missing base, or a page
   kind change.
4. A delta that would be larger than A0.
5. The first frame after recovery itself has rewritten the page (the replayed image becomes
   the base only once it has been logged again; see section 6, failure 10).

## 5. Measured write-amplification reduction

Hybrid bytes per commit, including the 72-byte batch header and marker, against the full-page
WAL. "Every N" simulates a checkpoint (new generation) every N commits.

| Workload | Rows | Full | A0 only | Rule L, every 8 | Rule L, every 40 | Rule K, every 40 |
|---|---:|---:|---:|---:|---:|---:|
| `scat512` | 100k | 3,586,342 | 2,743,308 | 1,344,508 | **532,493** | 273,354 |
| `scat512` | 1M | 4,070,552 | 3,709,210 | 3,276,626 | 1,938,022 | **56,680** |
| `scat128` | 1M | 1,049,057 | 945,571 | 914,157 | 786,363 | 14,372 |
| `upd_small` | 1M | 4,102,122 | 3,658,912 | 3,228,064 | 1,893,292 | 15,171 |
| `sql_indexed` | 100k | 3,166,707 | 2,407,218 | 680,575 | **224,611** | 120,198 |
| `seq512` | 1M | 79,612 | 62,596 | 51,172 | 49,913 | 49,459 |

Raw files list all eleven workloads at 100k rows and the nine key-value workloads at 1M rows. The
SQL workloads at 1M rows and every 10M-row case were not measured (see the raw README).

- **Rule L meets the ≤700 KB target for `scat512` only when pages are revisited within a
  generation.** At 100k rows a 40-commit generation revisits most pages:
  −85%. At 1M rows most pages are touched once per generation, so most frames are first touches:
  −52%. At the default 64 MiB threshold a hybrid generation holds far more commits than 40, so
  steady-state savings at 100k are larger than the table, and at 10M rows smaller.
- **Rule K meets it at every size** (−92% to −99% for scattered inserts, updates and deletes; −69% to −73% for clustered inserts and growing records; −38% for sequential appends), because the base never needs re-logging, but
  only with deferred write-back and a torn-safe checkpoint.
- Sequential appends gain little under either rule: most frames are new pages.

## 6. Recovery architecture and failure matrix (rule L)

Recovery replays the active generation from its start in commit order. It keeps the newest
image of each page touched so far in memory (bounded by the generation's distinct pages, which
is bounded by WAL bytes / smallest full image), applies each delta to that image, validates the
base checksum before and the target checksum after, and writes final images to the tree.

| # | Failure | Today | With rule L deltas |
|---|---|---|---|
| 1 | Torn tree page | Overwritten by the full image | Unchanged: the base comes from the log; the tree page is never read |
| 2 | Torn WAL record past the boundary | Trimmed, proved unacknowledged | Unchanged |
| 3 | Torn or corrupt record before the boundary | Corruption, open fails | Unchanged; a delta's own CRC and the base/target checksums add detection |
| 4 | Missing delta dependency (base frame absent, e.g. log damage) | n/a | Detected: no image for the page in this generation, so the frame is not a valid first frame; open fails with corruption |
| 5 | Out-of-order persistence inside the WAL | Marker and position checks | Unchanged; deltas live inside the same batch framing |
| 6 | Page reuse / generation mismatch | Generation in the image | Delta rejected unless base and target generations match; reuse forces a full image |
| 7 | Several deltas to one page in one generation | n/a | Applied in commit order against the replay-held image |
| 8 | Interrupted checkpoint | Tree sync incomplete; old generation retained; replay overwrites | Unchanged: the old generation is self-contained (its first frames are full) |
| 9 | Interrupted rotation | Journal two-slot activation | Unchanged; the new generation's first frames are full |
| 10 | Recovery interrupted by another failure | Redo is idempotent (fixed-offset overwrites) | Still idempotent: replay never reads the tree, so a half-written redo is redone from the log. The tree written by redo becomes the base only after a checkpoint |
| 11 | Corrupted or incomplete recovery anchor (journal slot) | Two-slot journal, the valid slot wins | Unchanged; the journal format is untouched |
| 12 | Acknowledged WAL tail lost by the device | Detected (I5) | Unchanged; the journal still names the batch end. A delta-encoded batch is shorter, so the boundary offset differs, nothing else |

Rule K adds failures that this table does not cover (a torn double-write area, a checkpoint that
writes pages out of order with respect to the double-write sync, readers of dirty pages after a
crash) and is not proposed for implementation yet.

What the prototype tested: differential replay of every frame of eleven workloads at 100k and
1M rows (sizes and replay checked on all of them), rejection of every truncation of a delta and
of a compact image, rejection of a wrong base, a corrupted base and a generation change (unit
tests in `walproto.rs`). Not tested: crash points inside an integrated engine, which only exist
once the format is integrated, and physical power loss, which remains outstanding for the
current protocol too.

## 7. Expected effect on commit time

WAL bytes are not commit time. Append-and-sync of one WAL write on the NVMe drive (provisional,
98% full), median of 40 per round, three rounds:

| Bytes per commit | Append + sync |
|---:|---|
| 3,166,707 (today, `sql_indexed`) | 4.36–4.99 ms |
| 2,407,218 (A0 only) | 3.69–4.38 ms |
| 680,575 (rule L, every 8) | 1.57–2.56 ms |
| 224,611 (rule L, every 40) | 1.00–1.57 ms |
| 120,332 (rule K) | 0.96–1.27 ms |

A 500-row indexed commit would save roughly 3–3.5 ms of its ~12.5 ms (6–7 µs per row), and pay
about 0.4–0.8 ms more CPU for word-wise deltas. That moves the indexed insert from about
25 µs/row to an estimated 18–19 µs/row: not the ≤6 µs target, and still about 3× SQLite.
What remains, from the same profile:

1. **Pages per commit** (386 vs SQLite's 125): compact index entries and keys (Stage C). This is
   the largest lever and a format change of the page contents.
2. **Publication** writes every changed page in place after every commit (14%): deferred
   write-back would batch these into checkpoints. It is also what rule K needs.
3. **Staging CPU** (mutation, encoding, frame build, about 21%): proportional to pages per
   commit, so Stage C shrinks it as well; mutable slotted pages address the encoding share.
4. **The second barrier** (journal, 4% here, larger for small commits): unchanged by design.

## 8. Recommendation

1. **Representation:** rule-L hybrid of compact full images (A0) and word-wise byte deltas (B).
   Add slot operations (C) only if the B+ tree logs its own page operations; do not ship
   final-state slot diffs, because up to 42% of them (clustered inserts) do not replay to the same bytes. Do not use
   compression on the commit path.
2. **Expected reduction:** −8% to −40% from A0 alone (−24% for `sql_indexed`); −78% to −93% for revisited
   pages (`sql_indexed` at 100k: 3.17 MB → 0.22–0.68 MB); about −52% for scattered writes to a
   1M-row tree. Rule K would give −92% to −99% for scattered writes at the cost of two large engine changes.
3. **Measured CPU and recovery overhead:** encode about 1–4 µs per delta frame (word-wise) and
   1.3–2.7 µs per compact image; replay 1.1–1.6 µs per delta and 1.2–3.2 µs per compact image,
   comparable to today's fixed-offset write. Recovery memory: one image per distinct page in the
   active generation.
4. **Remaining SQLite gaps:** indexed insert stays about 3× behind after the WAL change; plain
   inserts and durable single-row updates are dominated by the two barriers and staging, which
   the WAL encoding barely changes (`sql_plain` writes 9 frames per commit).
5. **Complementary changes needed:** compact index and row encoding (Stage C), deferred
   write-back with background checkpointing ([BACKGROUND_CHECKPOINTING.md](BACKGROUND_CHECKPOINTING.md)),
   then mutable slotted pages.
6. **Risks and open questions:** recovery becomes decode-dependent for delta frames; the replay
   memory bound must be enforced; the delta encoder must use the exact committed base the stage
   started from, which the staging cache has today but must be proven for every path (splits,
   merges, reclaimed pages); interaction with the existing `PNWD` records (the proposal
   supersedes them); and physical power-loss qualification of the current protocol is still
   outstanding.
7. **Readiness for owner approval:** the format proposal is ready for review, but I recommend
   approving it **only together with** the Stage C density work, because on its own it reaches
   neither the indexed-insert target nor the SQLite gate.
