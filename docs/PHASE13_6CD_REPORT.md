# Phase 13.6C–D report: WAL v2 and compact storage research

Date: 2026-12-18. Revisions: WAL v2 `30162d4`, instrumentation `c7e326c` (both pushed after the
Windows gate), research and prototype in the following commit. Phase 14 has not started; no
release was published.

All write timings are **provisional**: the only NVMe drive (C:) had 9–13 GB free of 953 GB
(about 99% full) throughout. Physical power-loss testing is still outstanding for WAL v1 and v2.

## 1. WAL v2 (rule L): implemented, opt-in

What was built ([specification](WAL_V2.md)):

- `TransactionConfig::wal_format` selects `WalFormat::V1` (default) or `WalFormat::V2 {
  anchor_pages }`. Builds before v2 reject a v2 batch with `UnsupportedFormat(2)`.
- A v2 batch logs each page as a full image, a compact image (longest zero run dropped) or a
  byte-range delta against the newest image of that page earlier in the same WAL generation.
  Frames say explicitly which images remain delta bases, so reader and writer can never disagree
  and recovery memory is capped (8,192 anchors, 64 MiB).
- Recovery verifies every v2 record in full, rebuilds each page, checks base and target
  checksums and the page decoder, then hands the exact revision-1 encoding to the unchanged
  replay path. Boundaries, torn tails and acknowledged-loss detection are revision 1's. Both
  durability barriers, the page format and the journal format are unchanged.
- Revision-1, `PNWD` and revision-2 records may follow each other in one generation; downgrade
  rotates to an all-revision-1 generation. Not implemented: rule K and logical replay (not
  approved).

### Qualification

| Check | Windows (`c7e326c`, clean worktree) | Linux (boxd, `c7e326c`) |
|---|---|---|
| fmt, Clippy `-D warnings` | clean | clean |
| Tests default / all-features / direct journal | 681 / 682 / 682 passed, 0 failed | 678 / 678 / 678 passed, 0 failed |
| Doctests | 6 passed | 6 passed |
| v2 codec tests (7), v2 crash images (6), `_wal_v2` relational, index, constraint and checkpoint-fault variants (6) | pass | stress, 20 rounds |
| Historical fixtures written by `9f2e8fe` (v1, v1 + `PNWD`) | open, recover, continue in v2 | 3 rounds |
| `wal_v2` decoder fuzz target | regression seeds and mutations pass | 83.9M executions in 300 s, 0 panics or hangs |
| `pinpower kill-cycles --wal v2` | 40 cycles, PASS, index consistent | 40 cycles, PASS (121,949 acknowledged commits) |

The recovery failure matrix is in [WAL_V2.md](WAL_V2.md#recovery-failure-matrix).

### Performance ([raw](../benchmarks/raw/wal-v2/), five rotated rounds, 100k rows)

| Workload | WAL v1 | WAL v2 | SQLite 3.55.0 |
|---|---:|---:|---:|
| WAL bytes per 500-row indexed insert | 765–832 KB | 396–433 KB (−48%) | 294 KB |
| Indexed insert, 3 indexes | 24.29 µs/row | 23.86 µs/row (−1.8%) | 6.36 µs/row |
| Plain insert | 9.03 µs/row | 8.74 µs/row (−3.2%) | 2.43 µs/row |
| Durable indexed update | 1,815 µs | 1,788 µs (−1.5%) | 829 µs |
| Reads (seven shapes) | — | within ±2% | — |

**WAL v2 met the volume objective and missed the latency objectives.** In this benchmark the
500-row commit takes about 12 ms, of which WAL write and sync are about 3.7 ms; B+ tree staging
(5.8 ms), publication (1.4 ms), MVCC history capture (1.0 ms) and statement execution (2.5 ms)
are the rest. The v2 frame encoding costs about 0.4 ms of what the smaller write saves. The
Phase 13.6B prototype's −85% figure was for the `walproto` workload's 3.17 MB commits; the timed
benchmark's commits are 4–5× smaller and dominated by other costs.

**Recommendation:** keep WAL v2 opt-in. It is correct and qualified, halves WAL volume and does
not regress reads, but it does not move any competitive requirement from Failed. Make it the
default only together with the storage changes below, after owner review.

## 2. Compact index entries: research and prototype

See [COMPACT_INDEX_FORMAT.md](research/COMPACT_INDEX_FORMAT.md) (byte-level breakdown, SQLite
comparison, measured candidates) and the proposed
[byte layout](research/COMPACT_INDEX_LAYOUT.md) ([ADR 0015](adr/0015-compact-key-format.md)).

| `idxbench` workload, 100k rows | Bytes/row | Pages per 500-row txn |
|---|---:|---:|
| Current (prototype C0; engine 75–86) | 201 | 93 |
| Schema-aware keys (C1) | 169 | 75 |
| + compact integers (C2) | 132 | 53 |
| + unterminated unique text (C3) | 130 | 52 |
| SQLite 3.55.0 | ≈110 | 35.6 |

In the `walproto` workload the same candidates take pages from 405 to 182, against SQLite's 125.

Findings:

1. The 386 vs 125 pages figure and the timed benchmark's ~80 vs 36 are different workloads
   (1,000 vs 6,250 groups); both are now reported.
2. Compact keys cut pages per transaction by 44–56% but leave PinDB at about 1.45× SQLite.
3. **The footprint gap is 2.96×** (50.5 vs 17.1 MB after the same load), larger than the
   entry-size gap. Leaf fill is the other half: the prototype exposed that the `RunEnd` split
   heuristic drops fill from about 74% to 54% once keys get short.
4. Estimated, not measured: 1-byte key lengths and 2-byte slots (−12 bytes/row) and in-leaf
   prefix compression (−21 bytes/row) would bring entries to about 97 bytes/row; at ≥85% fill
   that approaches SQLite's footprint.

**Not integrated.** Integrating key format 2 needs owner approval (it is an incompatible key
format). The split policy, record framing and prefix compression are a further page-format
proposal.

## 3. Combined configurations

| Configuration | Pages/txn | WAL bytes/txn | Indexed insert |
|---|---:|---:|---:|
| 1. Engine, WAL v1 | 75–86 | 765–832 KB | 24.29 µs/row |
| 2. Engine, WAL v2 | 75–86 | 396–433 KB | 23.86 µs/row |
| 3. Compact prototype, full-page WAL | 52 | 426 KB (52 × 8,200) | not measurable (not integrated) |
| 4. Compact prototype, WAL v2 | 52 | not measured | not measurable |

Configurations 3 and 4 are not summed from estimates.

## 4. Engineering targets

| Metric | Before | Now | Target | Status |
|---|---:|---:|---:|---|
| Pages per 500-row indexed insert (`walproto`) | 386 | 386 engine; 182 prototype | ≤125 | Missed |
| WAL volume, repeated indexed inserts | 3.17 MB (`walproto`) | `idxbench` 396–433 KB with v2 | ≤500 KB | Met for `idxbench` with v2; `walproto` with v2 not re-measured |
| Indexed insert | 25 µs/row | 23.86 µs/row | ≤6 | Missed |
| Plain insert | 8.85 µs/row | 8.74 µs/row | ≤2.4 | Missed |
| Non-covering index lookup | 10.3 µs | 9.87 µs | ≤5 | Missed (not worked on this phase) |
| Footprint | — | 2.96× SQLite | beat SQLite | Missed |

## 5. Linux qualification

All checks passed at `c7e326c` ([raw](../benchmarks/raw/linux-qual-c7e326c/)): 678 tests in
each configuration and 6 doctests, 20 stress rounds of the checkpoint, crash-matrix and WAL v2
tests, `sql_exec` fuzzing (202.1M executions), all 17 targets, a dedicated `wal_v2` campaign
(83.9M executions) with no panics, hangs or allocation failures, and 40 v2 kill cycles. The VM
was stopped afterwards. `2561ece` adds only the prototype, harness output and documents; its
Windows gate passed (681 / 682 / 682) and it was not rerun on Linux.

## 6. Remaining correctness questions

- Physical power-loss behavior of v2 is untested. Its torn-write model is the same as v1's
  (record checksum, journal boundary), but the delta chain means a lost earlier record of the
  generation makes later deltas unreadable; recovery reports that as corruption, never as
  silent data loss. That case cannot occur without a device dropping already-synced bytes.
- The anchor set is copied (shared snapshot plus overlay) per prepared group; at 2,048 anchors
  this was not visible in the profile but has not been measured separately.

## 7. Next steps, in order

1. Owner decision on key format 2 (ADR 0015).
2. Split and merge policy for leaf fill ≥85% (needed by any compact format).
3. Per-key commit costs: staging, MVCC history capture, publication. These are now the largest
   insert costs and do not depend on the WAL format.
4. Free space on C:, or authorized hardware, for definitive write numbers.
