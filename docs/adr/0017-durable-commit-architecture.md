# ADR 0017. Durable commit architecture (single-flush log with a lagged anchor, background checkpointing)

**Status: Proposed. Experimental.** Decision 2 is built as an opt-in level without a new log format in
[ADR 0028](0028-one-flush-commit-with-lagged-journal.md); the rest is not implemented in the engine. Nothing here changes the default
two-flush commit, removes a persistence barrier, weakens a guarantee, or adopts a persistent format. Every
step needs the owner's approval and physical power-loss qualification before it can be enabled by default
(AGENTS.md). Physical power-loss testing is **not done**.

## Context

A durable commit pays two flushes: WAL sync, then recovery-journal sync. They cost 1.31 ms together in the
isolated prototype on the provisional NVMe (≈0.65 ms each) and about 79% of a 1.84 ms durable indexed update
([WRITE_PATH_PROFILE.md](../WRITE_PATH_PROFILE.md)). SQLite WAL with `synchronous=FULL` commits in 0.83 ms with one
flush. The release gate asks for durable updates ≤0.8 ms (floor, ≤0.70 ms in the phase targets), plain insert
≤2.4 µs/row, indexed insert ≤6 µs/row, and automatic checkpoints currently pause writers 60–140 ms. Phase 12H
showed that one barrier cannot keep zero-window lost-acknowledged-tail detection. This ADR records the
Phase 13.6D evaluation of four alternatives
([research](../research/DURABLE_COMMIT_ARCHITECTURE.md)): A optimized two-flush, B single-flush with
self-contained records, C WAL-first storage, D background checkpointing.

## What each barrier provides (summary)

Barrier 1 (WAL sync) makes the transaction durable and atomic (record CRC marker, redo of full images). Barrier
2 (journal sync) durably names the acknowledged batch end, which gives lost-acknowledged-tail detection, the
torn-tail versus mid-log distinction, generation selection and ambiguous-commit resolution. It does not make the
commit durable and does not protect against a device that also loses the journal write.

## Evidence

Prototype `pinprofile commitproto` on plain files, NVMe **provisional** (97% full), 3 alternating rounds, two runs
([raw](../../benchmarks/raw/durable-commit/README.md)); single writer, 16 KiB record, p50:

| Sequence | Flushes | p50 | p99.9 |
|---|---:|---:|---:|
| Two flush, today's shape | 2 | 1.31 ms | 8–9 ms |
| Optimized two flush (prealloc, aligned, `sync_data`) | 2 | 1.29–1.31 ms | 14–15 ms |
| Single-flush record | 1 | 0.67–0.69 ms | 2.4–4.0 ms |
| Single-flush + background anchor every 16 commits | 1.06 | 0.70–0.74 ms | 2.5–3.3 ms |
| Single-flush, anchor concurrent and awaited | 2 | 1.13–1.14 ms | 3.7–8.3 ms |
| Existing opt-in direct-journal shape | 1 + write-through | 0.76 ms | 3.1–3.8 ms |
| Write-through record, no flush call | 0 | 0.11 ms | 0.8–1.8 ms |

Group commit at 16 writers: 8.9–9.2k commits/s single-flush against 5.6–5.8k two-flush. A fault simulator
(`commitproto sim`, 40,000+ cases) verifies that the single-flush format accepts exactly the complete commits at
every byte cut and every sector subset, treats a surviving later record after a missing one as corruption,
never acknowledges after a failed flush, keeps recovery and interrupted repair stable, and detects suffix loss
below the anchor while the silent window never exceeds the anchor lag.

## Decision proposed

1. **Keep the two-flush commit as the default.** It is the only mode with zero-window lost-tail detection and
   the baseline for every comparison.
2. **Specify, and later prototype in the engine behind an experimental feature, a single-flush commit with a
   lagged anchor** ([spec](../research/SINGLE_FLUSH_COMMIT.md)) as an explicit, named, opt-in durability level,
   never default without the owner's approval and physical qualification. Anchor forced every *K* commits
   (default proposal 16) or *T* ms (default proposal 5 ms of unanchored commits), and always at checkpoint,
   rotation and close.
3. **Pursue background checkpointing independently**
   ([research](../research/BACKGROUND_CHECKPOINTING.md)), with the retiring state carried in the successor's
   (opt-in) generation header so the journal format does not change.
4. **Defer WAL-first storage** ([research](../research/WAL_FIRST_STORAGE.md)): its direct saving (tree-write share,
   ≈2%) is small next to the flush, it adds read-path and recovery cost, and it does not change the barrier count.
5. **Do not pursue optimized two-flush as a latency fix:** measured no gain on this stack. Adaptive group commit
   remains a throughput option.
6. **Treat write-through records as a research item only.** They measured 0.11 ms but the Phase 12H USB result
   shows write-through can complete from a volatile cache; no decision before physical qualification.

## Findings from the independent review (main `0188f97`) that apply to every candidate

Read from code at 39d9b59; neither was reproduced with a running engine. (a) Automatic checkpoints run inline on
the commit worker; the byte trigger measures the active file offset from a mark initialized at open (a reopened
unreplayed suffix is not counted), is checked only after a group when no command is queued, and a failed automatic
checkpoint is retried after every group with no backoff. (b) No directory sync exists anywhere in `pincore`: tree,
WAL, alternate WAL and journal files are synced but their parent directory entries are not, so a power loss shortly
after creation could lose a name on file systems that do not order it (not demonstrated). Proposed, independent of
the commit design and format-free: sync each distinct parent directory after creation before the first
acknowledgment, and specify checkpoint failure backoff and an overshoot bound. Details:
[DURABLE_COMMIT_ARCHITECTURE.md §6.2](../research/DURABLE_COMMIT_ARCHITECTURE.md).

## Guarantees: what is kept and what is weakened

Kept (single-flush with anchor): atomic all-or-nothing transactions; acknowledged commits recovered after process
crash and after power loss on a device that honors flush; torn and incomplete records rejected; corruption before
the tail detected (a valid record after an invalid one is corruption); sequence, LSN and identity continuity;
failed flush never acknowledged; stable repeated recovery; snapshot, index and constraint invariants (unchanged,
decided before staging).

**Weakened, and only in this opt-in level: zero-window detection of a lost acknowledged tail.** With one flush
the engine can detect that the device dropped acknowledged data only below the newest durable anchor; a loss of
the last ≤ *K* commits or *T* ms is silent (rolled back to a valid earlier commit), exactly the SQLite-WAL
guarantee. Mitigations: the window is bounded and configurable; the anchor is forced at rotation, checkpoint and
close; the log records the newest known-durable anchor so a rolled-back anchor file is detected; two-flush stays
selectable per database; the simulator proves the bound, and physical testing must measure it
([plan](../research/DURABLE_COMMIT_ARCHITECTURE.md#8-physical-power-loss-qualification-plan-outstanding)).
A complete, valid-checksum record is accepted whether or not it was acknowledged (the same outcome as today's
ambiguous commit); a restored older but self-consistent log is detected only through the anchor.

## Compatibility and migration

No existing file is reinterpreted. The single-flush log has its own magic and revision; older builds reject it
as unsupported. It would be enabled only at a WAL rotation by explicit setting, one generation entirely old or
entirely new; the recovery journal keeps selecting generations; tree pages and the version-history design do not
change. Upgrade: open with a new build; the next rotation starts the new log. Downgrade: checkpoint, rotate to an
empty old-format generation while quiesced, open with the older build. An interrupted switch leaves either the old
generation active or the new one active and empty. Required before adoption: written format approval, historical
fixtures, extended crash matrix (lost tail of 1 and k commits, torn anchor, crash between anchor and rotation),
`pinfuzz` decoder targets, differential replay against the current format, physical power-loss qualification.

## Risks

- The journal's detection may be worth more on real devices than assumed (if devices lose WAL bytes
  selectively); then the weakened level gives up real protection. Only physical testing can say.
- The gain is device dependent: on a device with cheap flushes the two-flush path may already be adequate; on
  this NVMe it halves the commit, on the USB HDD single-flush was about 1.8x faster than two-flush in a run that was itself unusually slow (320 ms two-flush p50 against 66.7 ms in Phase 12H); see the raw README.
- A 4 KiB or sector alignment unit must be chosen per device (4Kn); padding costs space.
- Probe scan cost and the identity-tag forgery surface (availability only) are unreviewed.
- The prototype measures a log, not the engine: publication, history and the version gate are untouched, and
  CPU time is not separated from wall time.
- Anchor timer and idle behavior add a thread or piggyback.
- Background checkpointing on NTFS may not overlap the tree sync with commit flushes (the device serializes
  flushes); the gain there is unmeasured.

## Expected effect on the targets

| Target | Today | Expected with this proposal | Verdict |
|---|---|---|---|
| Durable indexed update ≤0.8 ms | ≈1.7 ms | ≈1.06 ms single-flush with anchor (0.94 with history-skip, Stage E); ≈0.5 ms only with a write-through record | **Not met** on this NVMe without write-through; depends on flush cost |
| Plain insert ≤2.4 µs/row | 8.8 µs | −1.4 µs (journal flush share at 500 rows); needs CPU fixes (staging, history, overlay) for the rest | Not met by this change alone |
| Indexed insert ≤6 µs/row | 20.5 µs | −1.5 µs from the flush; the remaining ≈14 µs is staging, history, overlay and format work | Not met by this change alone |
| Durable commit p99 below SQLite | worse | p99.9 improves 2–4× in the prototype; engine-level not measured | Unproven |
| Eight-writer durable throughput | 3,260–4,700 tx/s | +50–60% at 16 writers in the prototype | Unproven in engine |
| Checkpoint writer pause 60–140 ms | pauses | ≤2 ms target with D (rotation pause only) | Unmeasured |

Estimates for inserts scale the profile's flush shares, not a measured 500-row prototype. None of the
requirements is claimed met.

## Alternatives considered

- **A. Optimized two-flush.** Same guarantees; measured no improvement on NTFS/NVMe. Could help devices with
  expensive metadata flushes; not measured on Linux.
- **Mirrored record / parallel flush.** Rejected in Phase 12H; the pipelined anchor repeated that on NTFS.
- **Anchor in the next record only.** Detects loss of a middle record, not the tail; kept as a chain feature.
- **C. WAL-first storage.** Deferred (see above).
- **Write-through WAL.** Fast, unqualified, unsound on the tested USB HDD.

## Open questions

1. Real-device failure shape (selective WAL loss versus wholesale loss) and thus the real value of the journal.
2. Linux flush overlap and `O_DSYNC` on real hardware.
3. Default *K* and *T*, and whether the window should be configurable per transaction.
4. Open policy when the anchor is missing or older than the log confirms (refuse or read-only).
5. Alignment unit and the 4Kn format field; CPU per commit.
6. Whether the owner wants the single-flush level at all, given it matches SQLite's weaker guarantee.
