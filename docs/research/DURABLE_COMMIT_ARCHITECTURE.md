# Durable commit architecture (Phase 13.6D research)

**Status: research and an isolated prototype. Everything here is experimental.** Nothing in this
document changes the production commit path, removes a persistence barrier, weakens a guarantee,
is enabled by default, or proposes a persistent format for adoption. The default stays the
two-flush durable commit ([AGENTS.md](../../AGENTS.md)). The decision record is
[ADR 0017](../adr/0017-durable-commit-architecture.md) (Proposed). Focused specs:
[SINGLE_FLUSH_COMMIT.md](SINGLE_FLUSH_COMMIT.md), [WAL_FIRST_STORAGE.md](WAL_FIRST_STORAGE.md),
[BACKGROUND_CHECKPOINTING.md](BACKGROUND_CHECKPOINTING.md). Prior work this builds on:
[UNIFIED_COMMIT_WAL.md](UNIFIED_COMMIT_WAL.md) (including the Phase 12H result),
[HYBRID_WAL_ARCHITECTURE.md](HYBRID_WAL_ARCHITECTURE.md), [WAL_FORMAT_V2.md](WAL_FORMAT_V2.md).

Prototype: `pinprofile commitproto bench|sim` (`crates/pinprofile/src/commitproto/`, never called
by the engine). Raw evidence: [benchmarks/raw/durable-commit/](../../benchmarks/raw/durable-commit/README.md).

**Measurement caveat.** The NVMe (Intel SSDPEKNW010T8 on `C:`) was 97% full: every NVMe number is
**provisional**. The USB HDD (Seagate ST12000DM0007 on `D:`) is a different device; durable timings
are never compared across drives. Plain files, one host, Windows 11 / NTFS, i9-9900K. No Linux or
physical power-loss measurement was made. Physical power-loss testing is **not done**.

## 1. What each barrier guarantees today

A durable commit is: stage → build WAL batch → **barrier 1** (append, `sync_all` the WAL) →
**barrier 2** (write the inactive slot of the recovery journal `*.boundary`, `sync_all`) → publish
tree images and history under the version gate → acknowledge (`wal_tree.rs`, `publish_committed`,
`RecoveryJournal::advance`).

```
 writer thread            WAL file                 journal (3 slots)         tree file / memory
 ─────────────            ────────                 ─────────────────         ──────────────────
 stage + encode batch
 append batch ───────────▶ [..|PNWB hdr|frames|PNWC marker]
 sync_all  ═══ barrier 1 ═▶ durable (batch complete or torn tail)
                                                  write inactive slot:
                                                  {wal_end, commit_lsn, seq}
 sync_all  ═══ barrier 2 ═══════════════════════▶ durable (names batch end)
 version gate: write tree images (not synced), install history, publish seq ──▶ visible to readers
 acknowledge
```

**Barrier 1 (WAL sync) provides durability and atomicity of the transaction.** The batch is one
record: header (identity, transaction id, commit sequence, first LSN, frame count, header CRC),
unique ascending full-page frames, and an 8-byte commit marker holding a CRC32C over the whole
batch (I2). After barrier 1 the transaction is recoverable by redo (I3): frames are complete
after-images written at fixed offsets, so torn tree pages are simply overwritten. If the process
dies after barrier 1 and before barrier 2, the batch is complete in the WAL, so recovery treats it
as committed (an *ambiguous commit*: durable but not acknowledged).

**Barrier 2 (journal sync) adds knowledge the WAL cannot hold about itself.** It durably records
*which batch end was acknowledged*, in a file that fails independently of the WAL file:

| Journal adds | Without it |
|---|---|
| **Lost acknowledged tail is detected** (I5). Open requires the WAL to contain the exact complete batch the journal names (`open_with_boundary`, `inspect_locked`). If WAL bytes that were flushed later vanish (filesystem truncation, a restored older WAL, a device or bridge that dropped data it reported durable, a bug), open fails with corruption. | A WAL whose acknowledged suffix is gone is a perfectly valid shorter log: recovery silently rolls back acknowledged transactions. |
| **Torn tail vs. mid-log damage.** A partial record *after* the boundary is provably unacknowledged and may be trimmed (`open_repairing_tail`); a partial record *before* it is corruption. | Both look identical; recovery must pick one policy for both. |
| **Active generation selection** across rotation (`ActiveGeneration { start, base_slots }`). | Needs scanning both generation files and guessing; rotation atomicity must be rebuilt another way. |
| **Ambiguous-commit resolution.** A complete batch past the boundary is secured by advancing the journal before replay exposes it. | The same decision is made on the batch alone: it is accepted. |

What barrier 2 does **not** do: it does not make the commit durable (barrier 1 already did), and it
does not protect against a device that also drops the journal write. On a device that honors
neither flush both artifacts vanish together and detection fails too. The journal catches the class
of loss where the WAL's bytes are lost *selectively* while a later, small, separately flushed write
survives; it is a cross-file consistency witness, and its strength depends on how that class of
failure actually presents on real hardware, which only physical testing can show.

### 1.1 Recovery state transitions (current)

```
                     open
                       │ read journal: pick newest valid slot (torn slot ignored)
                       ▼
            ┌──────────────────────┐
            │ boundary B, generation G │
            └──────────┬───────────┘
                       │ scan WAL generation G from its header
        ┌──────────────┼────────────────────────────┬──────────────────────┐
        ▼              ▼                            ▼                      ▼
  batches end at B   complete batches continue   partial record after B   B not found / partial
  exactly            after B (barrier-2 gap)     (torn, unacknowledged)    record before B
        │              │                            │                      │
        │              │ secure: sync journal at    │ strict open: reject  │ CORRUPTION
        │              │ new end, then replay       │ repairing open: trim │ (lost-tail or
        ▼              ▼                            ▼ then replay          ▼  mid-log damage)
              replay batches after last checkpoint record (redo, idempotent)
                       │
                       ▼
              validate tree, publish committed sequence  ──▶ repeat open: same state
```

### 1.2 Interrupted checkpoint / rotation (current)

Order is fixed: tree `sync` → checkpoint record in the old WAL (sync) → successor header written
and synced → journal `activate` (generation switch, sync) → old generation truncated. A crash at
each point leaves either the old generation active (journal not switched) or the successor active
and empty; the old WAL is only retired after the switch is durable. The checkpoint FIFO barrier
holds all writers for 60–140 ms (almost all of it the tree sync).

## 2. Measured flush physics (prototype, plain files)

`pinprofile commitproto bench`, 16 KiB payload record (about 20 KB with padding), 2,000 commits per
cell (HDD: 100), 3 rounds in alternating order, medians of rounds; two NVMe runs shown as `run1/run2`.
**NVMe provisional (97% full).**

Single writer, NVMe (µs):

| Sequence | Flushes | Bytes/commit | p50 | p99 | p99.9 |
|---|---:|---:|---:|---:|---:|
| `cur_two_flush`: append (grows) + `sync_all`, 8 KiB slot + `sync_all` (today) | 2 | 25,088 | 1,308 / 1,309 | 4,251 / 2,124 | 9,019 / 8,242 |
| `cur_two_flush_data`: same with `sync_data` | 2 | 25,088 | 1,322 / 1,302 | 3,903 / 2,221 | 18,550 / 18,435 |
| `tuned_two_flush`: preallocated, 4 KiB-aligned positional I/O, `sync_data` ×2 (A) | 2 | 24,576 | 1,289 / 1,306 | 2,566 / 2,122 | 14,952 / 13,894 |
| `tuned_direct_journal`: tuned WAL flush, write-through slot (today's opt-in shape) | 1 | 24,576 | 762 / 764 | 2,329 / 1,251 | 3,769 / 3,083 |
| `single_flush`: self-contained record, one `sync_data` (B) | 1 | 20,480 | 687 / 668 | 2,808 / 1,130 | 4,030 / 2,384 |
| `single_anchor_lag16`: `single_flush` + background anchor flush every 16 commits | 1.06 | 20,736 | 740 / 696 | 2,785 / 1,340 | 3,322 / 2,458 |
| `single_anchor_pipelined`: ack waits for own flush and anchor(n-1), concurrent | 2 | 24,576 | 1,142 / 1,133 | 3,751 / 1,888 | 8,280 / 3,690 |
| `single_write_through`: record via write-through handle, no flush call | 0 | 20,480 | 115 / 106 | 570 / 527 | 1,750 / 804 |

Payload sensitivity (single writer, one run): 4 KiB payload: two-flush 1,290, single 669, write-through
82 µs p50; 42 KiB payload (a durable-update-sized batch): 1,438 / 805 / 208 µs.

Group commit, NVMe, 16 KiB, `run1/run2` p50 µs and commits/s (flushes per commit in parentheses):

| Writers | `cur_two_flush` | `tuned_two_flush` | `single_flush` | `single_anchor_lag16` |
|---:|---|---|---|---|
| 4 | 2,689 / 2,657 µs; 1,300 / 1,448/s (0.94) | 2,641 / 2,655; 1,322 / 1,405 (0.95) | 1,459 / 1,407; 2,525 / 2,583 (0.48) | 1,550 / 1,518; 2,198 / 2,464 (0.55) |
| 16 | 2,422 / 1,951; 5,792 / 5,630 (0.16) | 2,099 / 2,284; 6,124 / 5,830 (0.15) | 1,507 / 1,554; 8,914 / 9,241 (0.08) | 1,732 / 1,591; 7,816 / 9,115 (0.13) |
| 64 | 3,798 / 3,817; 14,666 / 15,609 (0.03) | 3,904 / 3,645; 13,909 / 16,718 (0.03) | 3,749 / 2,746; 16,236 / 20,488 (0.02) | 3,217 / 3,001; 16,607 / 19,144 (0.03) |

(Full tables, p99/p99.9 and the other modes: `benchmarks/raw/durable-commit/`.) The group committer
drains whatever is queued, no coalescing window; latency includes queueing behind the in-flight
flush, which is why 4-writer latency exceeds the single-writer figure.

What the numbers say:

1. **A flush costs about 0.65 ms on this NVMe/NTFS stack regardless of how it is issued.** Preallocation,
   aligned positional writes, `sync_data` instead of `sync_all`, and a smaller journal slot did not move
   the two-flush p50 (1.29–1.32 ms in all three variants). Candidate A's "fewer metadata writes" has
   nothing to remove here: the journal slots already exist and `FlushFileBuffers` cost is dominated by
   the device.
2. **Dropping the second flush halves the commit** (1.31 → 0.67–0.69 ms), as the Phase 12H model
   predicted, and a background anchor every 16 commits keeps 94% of that (0.70–0.74 ms, +0.06 flush
   per commit). The existing write-through journal slot gets within 10% (0.76 ms) but depends on the
   device honoring write-through.
3. **Overlapping the anchor flush with the WAL flush (pipelined) does not pay on NTFS**: 1.13 ms, the same
   finding as Phase 12H (`par`). Two flushes to two files serialize in the device or filesystem.
4. **A write-through (FUA-style) write of a preallocated record costs 0.11 ms, six times a flush.** It is
   the only mode that could meet the durable-update target with margin. Whether it is *durable* is exactly
   what only physical power-loss testing (and the HDD run below) can answer.
5. Under group commit the gap narrows (flushes amortize across the group) but single-flush is still
   15–40% faster at 16 writers (8.9–9.2k vs 5.6–5.8k commits/s).

USB HDD (different device; not comparable with the NVMe rows): see §6.1.

## 3. Reference architectures (described, not copied)

Descriptions are from the public documentation and the author's general knowledge of these
systems, not re-verified against current source in this task.

- **SQLite WAL (`synchronous=FULL`).** Appends frames to the WAL; each frame header carries a salt pair
  and a cumulative checksum so recovery walks frames until the chain breaks. The commit frame carries the
  database size in pages. One `fsync` per commit; no independent record of the acknowledged end, so a lost
  tail is a shorter valid log (this is the `0.83 ms` baseline). Readers use a shared wal-index to find the
  newest page version in the WAL; checkpoints copy committed frames to the database file up to the oldest
  reader's mark and the WAL restarts when no reader holds it. This is WAL-first storage (candidate C) with
  a hash index per WAL.
- **LMDB.** No log: copy-on-write B+tree, new pages written to unused space, then `fsync` data, then write
  the *meta page* (one of two, alternated, holding the root and transaction id) and `fsync` again. Two
  flushes per commit, the second naming the committed root, so an interrupted commit leaves the previous
  meta valid. Readers are lock-free on the old root; page reuse waits for readers. The meta page plays the
  role of PinDB's journal slot but as the *commit point*, not an acknowledgment witness.
- **libmdbx.** Same lineage with three meta pages and durability modes that trade the second flush for
  weak/steady meta signatures (`MDBX_SAFE_NOSYNC`, `MDBX_UTTERLY_NOSYNC`): in weak modes the newest commits
  may be lost on power failure but the database stays consistent, restoring the last *steady* meta. It makes
  the same trade proposed here for a lagged anchor: bounded rollback of recent commits instead of a flush per
  commit, with consistency kept.
- **RocksDB.** WAL of 32 KiB blocks with typed, checksummed fragments; one `fsync` per write batch when
  `sync=true`, with group commit by a leader write thread. Recovery modes (`kTolerateCorruptedTailRecords`,
  `kAbsoluteConsistency`, `kPointInTime`, `kSkipAnyCorruptedRecords`) are an explicit policy for how much
  tail damage to accept. A separate MANIFEST (version edits) records the live file set and is synced at
  flush/compaction, not per write. Acknowledged-tail loss by the device is not detectable by default.
- **PostgreSQL.** Every WAL record has a CRC and a back-link; the end of WAL is where the chain stops. A
  commit writes a commit record and `XLogFlush`es up to it: one flush, shared by concurrent committers
  (group commit; `commit_delay`/`commit_siblings`), with `wal_sync_method` choosing `fdatasync`/`O_DSYNC`.
  `pg_control` is rewritten at checkpoints (checkpoint location, minimum recovery point), not per commit.
  Full-page images after each checkpoint protect against torn data pages (the role PinDB's full after-images
  play). The checkpointer is a background process that spreads writes over the interval and writes
  a checkpoint record when done; WAL is recycled behind the redo point. This is candidate D.

Pattern: every one of these systems commits with one flush on the acknowledgment path (LMDB's second is the
commit itself) and none keeps an acknowledgment witness that survives loss of the log tail. PinDB's journal
is stronger than all of them, and costs exactly the flush that separates it from the SQLite baseline.

## 4. Candidates

Invariants (the fourteen used for the matrix below): **1** atomic recovery; **2** acknowledged commits
recovered; **3** incomplete transactions rejected; **4** corrupted records detected; **5** ordering
(sequence/LSN continuity, WAL-before-visibility); **6** snapshot visibility (readers never see a partial
group; old snapshots keep before-images); **7** index consistency; **8** constraint integrity;
**9** interrupted checkpoint/rotation safe; **10** page reuse safe (generation counters); **11** storage
exhaustion handled; **12** failed writes/flushes (no acknowledgment, writer poisoned/reopen); **13** torn
tree pages repaired by redo; **14** repeated recovery stable. 6–8 are decided before staging and never depend
on the commit protocol (I9 in the hybrid-WAL document); they hold for every candidate as long as the logged
images and the publication gate are unchanged.

### A. Optimized two-flush

Faster journal persistence, fewer metadata writes, aligned positional I/O, write-through, adaptive group
commit, persistence scheduling. **Guarantees: identical to today** (same two barriers in the same order).

*Can it hit the targets?* On the measured NVMe/NTFS stack, no. Every tuning that is possible without
changing the number of flushes was measured (preallocation, `sync_data`, 4 KiB-aligned positional writes,
smaller slot): p50 stayed 1.29–1.32 ms against 1.31 ms for today, so a durable indexed update stays at
about 1.31 + 0.39 = **1.7 ms against the 0.8 ms target**, and 0.8 ms is not reachable with two real flushes
at 0.65 ms each. On hardware with power-loss-protected write caches (flush ≈ 30–100 µs) two flushes would fit
(0.2 + 0.4 = 0.6 ms), but that is a property of the device, not the design, and was not measured here. The
write-through variant (`tuned_direct_journal`, the existing opt-in) reaches 0.76 ms for the commit and
about 1.15 ms for the update, still short of 0.8 ms, and its guarantee depends on write-through being honored.
Adaptive group commit and scheduling help throughput only (Phase 12H, UNIFIED_COMMIT_WAL candidate C); the
pipelined variant measured no latency gain on NTFS. **Verdict: keep as the default and the baseline; it cannot
reach the single-writer targets on this hardware.**

### B. Single-flush WAL commit (self-contained transaction record)

Full specification: [SINGLE_FLUSH_COMMIT.md](SINGLE_FLUSH_COMMIT.md). The commit record is one sector-aligned,
self-contained unit: header (generation identity tag, commit sequence, first LSN, frame count, payload length,
previous-record CRC, header CRC), frames, trailer (length, whole-record CRC, sequence echo). One flush makes
it durable; the acknowledgment follows that flush.

**The guarantee that cannot be reproduced with one barrier.** *Detection of a lost acknowledged WAL tail with
no window.* Detecting the loss of record n requires a durable artifact that names n and survives its loss. With
one ordered persistence event per commit the only durable write for n is the record itself; if the device drops
it, nothing names it and recovery cannot tell "lost" from "never written" (this is the Phase 12H argument and
the prototype's `drop_suffix_no_anchor` suite: 820 of 860 loss cases are silent). Writing the witness
*concurrently* does not help (a witness naming a record whose bytes never landed is indistinguishable from the
loss it should reveal), and the pipelined variant needs the same two flushes (1.13 ms).

**A valid checksum does not prove a commit was acknowledged, and recovery must not treat it so.** Three
distinct things: (a) a complete valid record proves the transaction was *fully written*, not that the client was
told; recovery accepts it (as the current engine does for a batch past the boundary: durable-but-unacknowledged
is the normal outcome of a crash between flush and acknowledgment, and a client that did not get a reply must
treat the outcome as unknown); (b) the *absence* of a record never proves it was not acknowledged (the lost-tail
problem); (c) a *self-consistent older log* (a restored backup, a rolled-back snapshot of the file) is entirely
valid by checksum and chain, so only an independent artifact can reveal it (`rollback_and_anchor_integrity`:
nine of nine older-log restores recovered silently without an anchor). Identity tags and sequence continuity
reject foreign and stale bytes; they cannot reject an old but genuine log.

**What it costs to keep detection** (options, all measured or simulated in the prototype):

| Scheme | Flush on ack path | Detection window | Prototype |
|---|---:|---|---|
| None (SQLite WAL model) | 1 | unbounded: any acknowledged suffix | `single_flush`; sim: all losses silent |
| Anchor flushed in the background every *K* commits (and at checkpoint, rotation, close, and after *T* ms idle) | 1 (+1/K off path) | ≤ *K* commits or *T* ms, whichever bound the policy sets | `single_anchor_lag16`: +4–8% latency; sim lag 1/4/16: max silent window = lag |
| Anchor(n-1) flushed concurrently with record n, ack waits for both | 2 (concurrent) | the newest commit only | `single_anchor_pipelined`: no gain on NTFS (1.13 ms) |
| Anchor before ack (today's journal) | 2 (serial) | none | `cur_two_flush` |
| Anchor inside the *next* record ("previous-commit confirmation") | 1 | detects loss of record n only if record n+1 survives, i.e. a *middle* loss; the final tail is unprotected | covered by chain CRC + `reorder_*` suite |
| Anchor carried into the tree file at checkpoint | 0 per commit | everything since the last checkpoint | checkpoint record already exists |
| Group commit as the window | 1 per group | the in-flight groups | bound shown in the group tables |

The log also records, in each record, the newest anchor sequence the writer knew was durable. Recovery then
detects a *rolled-back anchor file* (anchor older than the log confirms) in addition to a lost tail.

*Can it hit the targets?* Single-writer durable update ≈ 0.67 + 0.39 = **1.06 ms**; with history-skip
(Stage E, −0.12 ms) ≈ 0.94 ms; still above 0.8 ms on this NVMe. It reaches the target only if the flush is
≤ about 0.4 ms (device-dependent) or by combining with a write-through record (§4.E). Insert targets are
CPU-dominated (§5).

### C. WAL-first storage

Full specification: [WAL_FIRST_STORAGE.md](WAL_FIRST_STORAGE.md). The WAL is authoritative until a
checkpoint; committed page versions are read from the WAL through a page-version index; tree-file writes are
deferred to the checkpoint. It removes the in-place tree writes from publication (≈0.6 µs/row indexed, 0.15
µs/row plain of the profile, 28 µs per durable update) and moves that cost to the checkpoint. It does **not**
reduce the number of commit barriers (a WAL-first engine still flushes the WAL to commit) and it adds read-path
cost: a page miss may go to the WAL, the index must be maintained under the version gate, and memory is
bounded only by checkpoint frequency. It changes recovery from "redo into the tree" to "rebuild the index", and
replaces the "tree may be ahead of the checkpoint" fuzziness with a clean "tree is exactly at the last
checkpoint". It is orthogonal to B and a prerequisite for cheap background checkpoints. Not prototyped; no
numbers are claimed. **Verdict: promising for the 7%-class publication cost and for checkpointing, but it is a
storage-engine rewrite whose benefit on the write targets is small compared with the flush; defer.**

### D. Durable WAL with background checkpointing

Extended in [BACKGROUND_CHECKPOINTING.md](BACKGROUND_CHECKPOINTING.md). Writers pause only for a
rotation (journal switch), the tree sync runs concurrently, at most two generations exist, and writers wait
(backpressure) only when the successor fills while the sync is still running. It attacks the 60–140 ms writer
pauses (commit p99 62 ms at 64 writers vs 26 ms manual) and is independent of B: every guarantee in the matrix
below is unchanged provided redo from either generation is complete (the "retiring" state in §4.D.1).

#### 4.D.1 State machine

```
 ACTIVE(g)  ──threshold──▶  ROTATING  ──journal switch durable──▶  ACTIVE(g+1) + RETIRING(g)
                                                                   │ tree sync (background)
                                                                   ▼
                                       checkpoint record for C ──▶ RETIRED(g) deleted
 crash in ROTATING            : g active (switch not durable)       -> replay g
 crash in ACTIVE+RETIRING     : replay g from its start, then g+1   -> both are complete redo logs
 crash after checkpoint record: replay after C in g+1, drop g
```

## 5. Invariant matrix

`=` same as today. Power-loss column assumes an honest device (flushes honored); the last section covers a
lying device. "P" = process crash, "L" = physical power loss.

| # | Invariant | Today | A | B (anchored) | C | D |
|--:|---|---|---|---|---|---|
| 1 | Atomic recovery | record CRC marker | = | self-contained record + trailer CRC; tested at every byte and every sector subset | = (WAL record unchanged), index rebuilt | = |
| 2 | Acknowledged commits recovered | ack after flush 1 and 2 | = | ack after the record flush: recovered under honest flush (P and L) | = | = |
| 3 | Incomplete transactions rejected | CRC marker; torn tail trimmed past boundary | = | torn tail cannot be told from a lost tail: trimmed, bounded by the anchor | = | = |
| 4 | Corrupted records detected | corruption before boundary, torn tail after | = | valid record after an invalid one ⇒ corruption (sector-aligned scan); identity tag rejects foreign/stale | = | = |
| 5 | Ordering | LSN/sequence continuity | = | chain CRC + sequence + LSN | = | publication order = sequence order unchanged |
| 6 | Snapshot visibility | version gate | = | = (publication unchanged) | in-WAL versions become visible only after publish | readers use in-memory before-images; checkpoint never serves reads |
| 7 | Index consistency | one transaction logs primary and index pages | = | = | = | = |
| 8 | Constraint integrity | decided before staging | = | = | = | = |
| 9 | Interrupted checkpoint | FIFO barrier order | = | generation header + anchor reset ordered like the journal switch | tree = exactly the last checkpoint; interrupted checkpoint ⇒ replay | retiring-state recovery (two generations) |
| 10 | Page reuse | generation counters | = | = | reuse must not recycle a page still indexed in the WAL | reuse after C only |
| 11 | Storage exhaustion | commit fails before ack | = (preallocation) | preallocated capacity makes ENOSPC a rotation event, not a write failure | WAL growth bounded by checkpoint; must fail cleanly | at most two generations; writers block |
| 12 | Failed write/flush | writer needs reopen | = | poisoned writer, never acknowledged (`fail_flush`: 126 cases) | = | checkpoint failure keeps old generation |
| 13 | Torn tree pages | redo overwrites | = | = | tree rewritten only at checkpoint; torn page repaired by replay | = |
| 14 | Repeated recovery | stable | = | deterministic; zero-repair idempotent; interrupted repair at every sector (`interrupted_repair_and_repeat`: 16,181 cases) | = | = |
| – | **Lost acknowledged tail** (device/fs dropped flushed bytes) | **detected, window 0** | = | **detected only below the anchor; silent window ≤ K commits / T ms** | = | = |
| – | **Rolled-back WAL** | detected by journal | = | detected by the anchor; log confirms anchor so anchor rollback is also detected | = | = |

### 5.1 Process crash vs. physical power loss

- **Process crash** (kill, panic): the OS keeps everything handed to `write`. Every candidate recovers every
  acknowledged commit, including B with a pending anchor (the anchor is only a witness). Tested for the
  current engine by `pinpower kill-cycles`; for B only by the simulator.
- **OS crash**: unflushed OS-cached writes are lost; flushed data is not. A, B, C, D unchanged in kind.
- **Physical power loss with an honest device** (flush returns ⇒ durable, no reordering across flush):
  every candidate keeps invariant 2; B's torn tail is detected by the record trailer and the tail rule.
- **Physical power loss with a device that loses data it reported durable**: today the commit survives only if
  the loss hits the WAL and spares the journal write (detection, not recovery: the acknowledged commit is gone,
  open fails loudly). A device that loses both, or loses the journal and keeps the WAL, behaves as without
  detection/with ambiguous-commit securing respectively. B detects a loss deeper than the anchor and silently
  rolls back a loss inside the window (`drop_suffix_*` suites). **No candidate can recover the lost
  transaction**; the only difference is whether the engine knows.

## 6. USB HDD results, independent review and the write targets

### 6.1 USB HDD results (different device; never compared with the NVMe rows)

`hdd-16k.csv`: 100 commits per single-writer cell, 256 per group cell, 3 alternating rounds, medians (p50 /
p99 in ms). **Latency here is much higher than the 66.7 ms two-flush p50 recorded in Phase 12H on the same
drive** (320 ms now), so this run was evidently slowed by drive state or background activity (not
investigated); read ratios inside the run, not absolute values. p99.9 of 100 samples is the maximum.

| Writers | `cur_two_flush` | `tuned_two_flush` | `tuned_direct_journal` | `single_flush` | `single_anchor_lag16` | `single_anchor_pipelined` | `single_write_through` |
|---:|---|---|---|---|---|---|---|
| 1 | 320 / 479 | 333 / 560 | 216 / 375 | 174 / 267 | 167 / 267 | 158 / 250 | 42 / 76 |
| 4 | 592 / 1,033 | 600 / 1,050 | 375 / 517 | 292 / 487 | 280 / 508 | 225 / 486 | – |
| 16 | 300 / 779 | 305 / 681 | 201 / 622 | 158 / 350 | 151 / 365 | 153 / 380 | – |
| 64 | 325 / 705 | 351 / 724 | 228 / 437 | 217 / 358 | 225 / 417 | 208 / 471 | – |

Flush counts per commit match the NVMe run (2.0 / 1.0 / 1.06). Unlike NTFS on the NVMe, the pipelined
single-flush variant (record and previous anchor flushed concurrently, acknowledgment waits for both)
was as fast as the plain single flush on the HDD (158 vs 174 ms at one writer): the two flushes overlapped
here. That is one run on one drive in an unexplained slow state and is not a conclusion; if it holds it is
the only variant with window of one commit and one flush-latency, and it deserves a repeat on a quiet drive
and on Linux. The write-through record measured 42 ms against 174 ms for a real flush, the same
signature as Phase 12H (write-through completes into a volatile cache), so it is a speed figure and not a
durability figure on this device.

## 6.2 Independent review findings folded in (main `0188f97`, read-only)

[DURABILITY_INDEPENDENT_REVIEW.md](DURABILITY_INDEPENDENT_REVIEW.md) (in the main repository) agrees with
the conclusion above: keep both ordered persistence operations; a single-flush WAL is not
contract-equivalent as a drop-in because an ordinary WAL record cannot witness its own missing suffix; WAL-first
storage defers tree writes but needs a bounded directory, protected redo anchors and safe retirement and would keep
the journal if detection is retained; background checkpointing targets maintenance tail latency, not singleton
latency; adaptive grouping and faster journal writes are throughput/cost items that must preserve ordering. It adds
two items, evaluated here from code reading at 39d9b59 (no production code was changed and neither was
reproduced with a running engine, so both remain **unmeasured findings**).

**(a) Automatic checkpoint scheduling** (`database.rs`, `CheckpointTracker`, `coordinate`):

1. *Runs on the commit worker as a FIFO barrier.* `checkpoint_or_rotate` executes inline after a commit group
   when `due()` holds, so every writer waits for the whole tree sync (60–140 ms measured in 13.6A); there is no
   concurrency with commits. That is candidate D's problem statement, unchanged.
2. *The trigger is checked only after a group and only when no command is queued.* The guard
   `barrier.is_none()` defers maintenance while a barrier command is pending ("the next group re-checks"). Under
   steady load that is fine; the effective threshold is the policy value plus up to one group's WAL bytes, and under
   a continuous stream of manual `checkpoint()` or `rotate_wal()` calls the automatic one is repeatedly deferred.
3. *`wal_bytes` measures the active file's end offset minus a mark, not "bytes since the last checkpoint".* The
   mark is initialized to the WAL size at open. After a reopen with an unreplayed WAL suffix the tracker therefore
   starts at zero although that suffix already counts toward recovery cost and replay memory, so the first
   automatic checkpoint after a crash comes up to one threshold (64 MiB) late. For a legacy single-WAL binding
   (`tree.rotation_available()` false) only `checkpoint()` runs and the file is never truncated, so bytes since the
   mark and file size diverge.
4. *A failed automatic checkpoint is not backed off.* On `Err` the failure counter increments and the tracker is
   not reset, so `due()` is still true after the next group and the worker retries a full checkpoint after every
   group, each time stalling writers. A persistent fault (disk full, tree sync error) turns into a stall per commit
   (whether another path latches `read.failed` was not traced). A bounded retry with backoff and a degraded-mode policy belongs in the
   design of D.
5. *Counting.* `commits` counts successful transactions, not groups, and is reset only by a successful
   checkpoint, consistent with item 4.

These are scheduling-policy defects independent of the commit protocol: they apply equally to every candidate
and must be fixed (or specified) in any background-checkpoint design: threshold from "bytes of redo that
recovery would replay", not the file offset; overshoot bound; backoff and a hard failure policy; interaction with
manual maintenance. No code was changed here.

**(b) Initial creation and directory persistence.** `WalTree::create` creates the tree, journal, WAL and alternate
WAL (`create_new`), and syncs each *file* (`pager.sync`, `RecoveryJournal::create` → `store.sync`,
`WalFile::create`, `create_standby`), but nothing in `pincore` syncs the *parent directory* (a search for any
directory open or sync finds none), and the rotation path creates no new names but truncates and reuses the two
alternating files. Consequences, hedged because actual namespace loss was not demonstrated by the review or here:

- On Linux (ext4/XFS) a file's data fsync does not guarantee that the new directory entry is durable. After
  power loss shortly after creation, a database could reopen with a file missing although `create` returned and
  even a first transaction was acknowledged. Creating all four files in one directory narrows the exposure to
  one directory sync; split tree and WAL directories need two.
- On Windows/NTFS metadata operations are journaled and a flushed file usually has its name durable, but this is
  an implementation property that std does not expose a portable way to force; it was not tested here.
- This is a precondition of *every* candidate (the lost-name case is not detectable by any log), so it belongs in
  the durability contract regardless of the commit design: sync the parent directory (once per distinct parent)
  after creation of the tree, WAL, alternate WAL and journal and before the first acknowledgment, and again if
  rotation ever creates a name. It costs one-time microseconds to milliseconds at database creation and nothing per
  commit. It changes no on-disk format. It is the cheapest robustness item in this document and it is
  **not part of the experimental single-flush proposal**, so it could be considered separately by the owner.
- Test to add: a fault-injection create that reverts to the pre-sync directory state (drop un-synced names)
  and verifies `open` fails loudly rather than reporting an empty/new database; physical qualification should
  cut power immediately after create and after the first acknowledged commit.

Both findings leave the recommendation unchanged and move to the front of any implementation order: fix
directory persistence and checkpoint failure/overshoot policy first (no format change, no guarantee change),
then D, then the opt-in B level behind physical qualification.

### 6.3 Effect on the write targets

The HDD finding from Phase 12H (write-through acknowledged into a volatile cache) means any design that depends on write-through (`tuned_direct_journal`, `single_write_through`) must be treated as unsound on that device until shown otherwise; the HDD rows measure its speed, not its safety.

| Target | Today | A | B anchored | B + write-through record | C | D |
|---|---|---|---|---|---|---|
| Durable indexed update ≤0.8 ms | ≈1.7 ms | ≈1.7 ms | ≈1.06 ms (0.94 with history skip) | ≈0.5 ms (0.4) *if* write-through is durable | ≈ −0.03 ms | none |
| Plain insert ≤2.4 µs/row (500-row commit) | 8.8 µs | −0 | −1.4 µs (journal flush share, profile 1.44 µs/row) | −2.7 µs | −0.15 µs | none |
| Indexed insert ≤6 µs/row | 20.5 µs | −0 | −1.5 µs | −3 µs | −0.6 µs | none |
| Checkpoint pause 60–140 ms | pauses writers | – | – | – | smaller sync | ≤2 ms target |

Insert numbers are the profile's flush shares (`WRITE_PATH_PROFILE.md`) scaled, **not** measurements of 500-row
commits through a prototype. The insert targets need the CPU fixes (staging, history, overlay: ≈ −10 µs/row)
and compact formats; no commit architecture reaches 6 µs or 2.4 µs alone.

## 7. Recommendation

**Candidate B with a lagged anchor, as an explicit, opt-in, named durability level, plus candidate D as
an independent change; defer C.** Rationale: B halves single-writer commit latency on measured hardware
(1.31 → 0.70 ms with the anchor), keeps every invariant except the zero-window lost-tail detection, replaces
that with a window the policy bounds and the simulator verifies, needs no platform-specific flag, and the
two-flush default stays available. It is the only candidate that moves the durable-update gap; D removes the
tail-latency pause; A and C do not change the flush cost. The write-through record is a possible further step
that must not be considered before physical qualification. Full reasoning, compatibility and risks:
[ADR 0017](../adr/0017-durable-commit-architecture.md).

## 8. Physical power-loss qualification plan (outstanding)

None of the above is qualified against physical power loss. Required before any default change:

1. **Hardware.** (a) One consumer NVMe without PLP, (b) one NVMe or SATA SSD with PLP, (c) one USB-bridged
   HDD, (d) the same drive classes under Linux (ext4 and XFS, default mount options). Record model, firmware,
   write-cache state (`hdparm -W`, `queue/write_cache`, Windows "write caching" and "turn off write-cache buffer
   flushing" = off), bridge/controller. Dedicated disposable devices and a switched power source (smart PDU
   or relay on the device's or the host's supply); no UPS on the test host.
2. **Workload.** Extend `pinpower` (crates/pinpower) with a mode that drives the prototype (or the engine, once
   one exists) through the proposed commit levels: 4 writers, deterministic `(writer, seq)` transactions, plus
   a mix with group commit 1/4/16/64, checkpoints/rotations with a small WAL, and an idle gap longer than the
   anchor period so a cut lands both inside and outside the anchor window. Power cut at random moments and at
   three targeted phases (steady commits, during checkpoint, during rotation).
3. **Off-device acknowledgment ledger.** As in [PHYSICAL_DURABILITY_TESTING.md](../PHYSICAL_DURABILITY_TESTING.md):
   `pinpower ledger-server` on a second machine, intent line before commit, acknowledgment line after, each
   made durable on the ledger host before the writer continues. For B the ledger additionally records the
   writer's view of the anchor (`N` lines: anchor sequence and time) so the *measured* silent loss can be
   compared with the promised window.
4. **Verification.** `pinpower verify` plus new checks: (i) per writer `acked ≤ recovered ≤ intended` (the
   existing test); (ii) every case where `recovered < acked` is classified: detected (open fails with
   lost-tail) vs silent; silent losses must lie inside the configured window and **must be zero for the
   two-flush default**; (iii) torn-sector inspection of the log tail (scan beyond the valid end, count valid
   records after an invalid one: must be zero); (iv) the same three-cycle repeated recovery.
5. **Acceptance.** ≥ 50 cuts per level per device, ≥ 10 during checkpoint/rotation, ≥ 10 inside the anchor
   window; zero silent loss for two-flush; for single-flush, silent loss ≤ window in every cut and zero
   undetected loss beyond it; zero torn transactions; zero unrecoverable opens. Any anomaly stops the run and
   preserves the device image and ledger.
6. **Interpretation.** A pass qualifies one device stack only. The write-through record needs its own
   campaign, including a deliberate comparison against the `FlushFileBuffers` path on the same device, because
   the Phase 12H HDD result shows write-through can be acknowledged from a volatile cache.

## 9. Open questions

0. Directory persistence at creation and the automatic-checkpoint scheduling defects (§6.2) apply to every candidate and should be decided first.

1. Whether real consumer devices lose WAL bytes *selectively* (so the current journal's detection ever fires) or
   lose flushed data wholesale (so it never does). This decides how much of the journal's value B gives up.
2. Linux behavior: parallel `fsync` overlap (the boxd VM showed it) and `O_DSYNC` cost on real hardware.
3. How the anchor interacts with `CheckpointPolicy` and shutdown (forced anchor at rotation/close is
   specified; idle-timer anchors need a timer thread or piggybacking on the next commit).
4. Whether recovery should refuse to open (like today) or open read-only with a warning when the anchor is
   missing/older than the log confirms.
5. Alignment unit: 512 B in the prototype; 4 KiB on 4Kn devices (a header field, not measured here).
6. CPU accounting per commit was not separated from wall time.
