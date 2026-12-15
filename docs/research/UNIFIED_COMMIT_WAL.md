# Research: a unified commit WAL (one persistence barrier per commit)

Status: research only. Nothing here is implemented, scheduled, or a format commitment. Current durability guarantees stay in force until a design meets every acceptance criterion below and passes physical power-loss qualification.

## Why this exists

A durable commit pays two persistence barriers in a fixed order (`wal_tree.rs`, `RecoveryJournal::advance`):

1. Append the batch to the active WAL generation and sync it.
2. Write the inactive slot of the independent recovery journal (`recovery_boundary.rs`, magic `PNWR`) with the new `RecoveryBoundary { wal_end, commit_lsn, commit_sequence }` and sync it.

Only after both barriers does the worker publish tree images and acknowledge. On the internal NVMe drive the whole durable update measured 1.49–1.50 ms p50. On the 12 TB USB hard drive it measured 66.7–74.7 ms p50, where each barrier costs tens of milliseconds ([profile note](../RELATIONAL_PROFILE.md)). The Phase 9 phase profile already shows journal persistence at 0.69 ms p50 buffered and 0.09 ms p50 direct, with p99 stalls of 10–17 ms ([latency analysis](../TRANSACTION_LATENCY_ANALYSIS.md)). Removing the second barrier would roughly halve durable latency on slow-flush devices and remove one tail-latency source everywhere.

## What the journal guarantees today

The journal is not redundant. It provides four properties the WAL cannot provide about itself:

| Property | Mechanism today |
| --- | --- |
| **Acknowledged-commit loss is detected, not silent.** | The journal records the acknowledged `wal_end`. On open, `WalFile::open_with_boundary` / `inspect_locked` require the WAL to contain that exact complete batch. If a device or filesystem loses a synced WAL tail, recovery fails with corruption instead of quietly rolling back acknowledged transactions. |
| **Active generation selection across rotation.** | `ActiveGeneration { start, base_slots }` names which WAL file is live and the tree extent at rotation. Retiring a generation never depends on scanning both files to guess. |
| **Torn-tail disambiguation.** | A partial record past the recorded boundary is provably unacknowledged, so `open_repairing_tail` may trim it. A partial record *before* the boundary is corruption. Without an external boundary these two cases look the same. |
| **Ambiguous-commit resolution.** | A complete batch beyond the boundary (WAL synced, journal not) is secured by syncing and advancing the journal during recovery before replay can expose it (`wal_tree.rs` recovery path). |

Two-slot (here three-slot) write-inactive-then-flip gives the journal its own torn-write safety. Each slot is a full checksummed page.

## Candidate designs

### A. Commit record inside the WAL, journal only at rotation/checkpoint

Each batch already carries a checksummed header with first LSN, commit sequence and generation identity. Make the batch's own trailer the commit record, and write the journal only on generation activation, rotation and checkpoint.

- Barriers per commit: **1**.
- Loses: detection of a lost acknowledged WAL tail. After a crash the engine can no longer tell "the last 3 acknowledged batches vanished" from "they were never written". A device that acknowledges `FlushFileBuffers`/`fsync` but drops the data (known on some USB bridges and consumer drives without power-loss protection) turns into silent acknowledged-transaction loss.
- Torn-tail handling must rely on CRC and sequence continuity alone. This is the SQLite-WAL / Postgres model, and it is sound only under the assumption that a completed sync is honored.

Verdict: weakens a guarantee PinDB currently provides. **Not acceptable as a drop-in.** Possible only as an explicit, documented opt-in durability level.

### B. Chained WAL with forward commitment (one barrier, detection preserved for all but the last batch)

Each batch header carries the checksum of the previous batch and the expected `wal_end` of itself. On recovery, the newest complete batch is trusted only if its chain is intact. A lost tail of *k* batches is detected whenever a later surviving artifact (a checkpoint record, the next generation's header, or the tree's checkpointed `page_count`) names an LSN beyond the surviving tail.

- Barriers per commit: **1**.
- Detection: a lost tail is detected if *anything* durable references beyond it. A lost tail at the very end with no later reference is still undetectable, which is exactly case A's gap but narrower.
- Ordering: checkpoint must durably record the WAL end it covers *before* the WAL bytes it supersedes may be retired. That ordering already exists.

Verdict: better than A, but it still cannot detect loss of the final acknowledged batch(es) after the last checkpoint. Same guarantee class as A unless combined with C.

### C. Amortized journal (barrier coalescing, not removal)

Keep the journal, but advance it once per *group* (already true) and, under load, allow the journal write for group *n* to overlap the WAL sync of group *n+1*. Acknowledge group *n* only after its journal barrier completes. Under concurrency this hides the second barrier behind the next group's first barrier.

- Barriers per commit: still 2, but pipelined. A lone writer sees no gain. An eight-writer load could approach one barrier of latency per group.
- Guarantees: unchanged, since the acknowledgment still waits for both.
- Complexity: the worker must manage two in-flight groups and keep publication order equal to sequence order.

Verdict: the only option found that keeps every current guarantee. It helps throughput under load and does nothing for single-writer latency.

### D. Write the boundary into the WAL with a write-through second copy

Write the journal slot with write-through (`FILE_FLAG_WRITE_THROUGH` / `O_DSYNC`) in the same submission as the WAL sync. The experimental Windows direct journal already does a version of this and measured 0.09 ms p50 journal persistence. That is effectively a cheaper barrier, not one fewer. Platform-specific, and its ordering relative to the WAL flush must be proven on each OS.

## Recovery guarantee matrix

| Failure | Today | A | B | C |
| --- | --- | --- | --- | --- |
| Torn WAL tail after last ack | Trimmed (proved unacked) | Trimmed by CRC | Trimmed by CRC + chain | Same as today |
| Lost acknowledged WAL tail (device lied) | **Detected → open fails** | Silent loss | Detected unless it is the final tail | **Detected** |
| WAL synced, journal not (crash mid-commit) | Batch secured during recovery | N/A | N/A | Same as today |
| Torn journal slot | Other slot survives | N/A (rotation only) | N/A | Same as today |
| Corrupted mid-log batch | Corruption error | Corruption error (chain/CRC) | Corruption error | Same as today |
| Checkpoint retires generation too early | Prevented by FIFO barrier ordering | Must re-prove | Must re-prove | Same as today |

## Backward compatibility

Any WAL format change needs a new record magic or revision (as `PNWD` revision 2 did). Older engines must reject the new records rather than misread them. Recovery must accept old-format suffixes. Downgrade requires a clean checkpoint + rotation with writes quiesced, mirroring the compact-WAL policy in [WAL architecture](../WAL_ARCHITECTURE.md). The journal file format (`PNWR`) can remain unchanged under C and D. Under A and B it would carry only generation records.

## Acceptance criteria before any implementation

1. No guarantee in the "Today" column may weaken by default. A weaker mode must be opt-in, named, and documented.
2. Extend the crash matrix (`wal_tree/crash_matrix.rs`) with: lost acknowledged tail of 1 and *k* batches, torn journal slot during pipelined advance, crash between overlapping groups.
3. Fuzz the new record decoder with the `pinfuzz` harness (`wal_batch`, `wal_compact`, `wal_file` targets) before merge.
4. Physical power-loss qualification on at least one consumer SSD, one NVMe with PLP, and one USB-bridged HDD, since that is the device class where barriers cost most and lie most.
5. Report durable-commit latency only between runs on the same device.

## Recommendation

Do not remove the journal barrier. Prototype **C (pipelined journal advance)** first, since it keeps every guarantee and targets the multi-writer case where tails were measured. Evaluate **D** per platform as a barrier-cost reduction. Treat **A/B** only as an explicit relaxed-durability mode after power-loss qualification exists, because their benefit is largest exactly on devices whose flushes are least trustworthy.

## Phase 12 update (2026-12-15)

The SQLite comparison ([SQL benchmarks](../SQL_BENCHMARKS.md)) puts a number on the cost this
document describes. On the internal NVMe drive a prepared durable `update_one` took 1.53 ms in
PinDB against 0.74 ms in SQLite 3.43.2 (WAL, `synchronous=FULL`). On the USB hard drive it was
78.9 ms against 35.5 ms. Both ratios are about 2.1x, and they hold across a 50x difference in
flush cost. SQL execution is a few microseconds of each update, so the gap is the barrier count:
SQLite's WAL commit issues one flush, PinDB issues two.

That makes the comparison a like-for-like statement of the trade in design A. SQLite in WAL mode
cannot tell a lost acknowledged WAL tail from one that was never written; PinDB can, and pays one
flush for it. Phase 12 does not change the recommendation:

- **Default stays two barriers.** Nothing in this phase weakens lost-tail detection.
- **C remains the first prototype.** It costs nothing for correctness and helps only
  multi-writer throughput. A lone writer, which is what `update_one` measures, will not see it.
- **A single-writer gain requires an explicit relaxed mode** (A or B), named, opt-in and
  documented as matching SQLite WAL's guarantee. It should not ship before the power-loss
  qualification in acceptance criterion 4, because the USB hard drive, where it would help most,
  is the device class most likely to acknowledge a flush it has not completed.

No WAL or journal format change was made in Phase 12.
