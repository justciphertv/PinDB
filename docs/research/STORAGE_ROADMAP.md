# Deferred storage architecture roadmap (Phase 13.5 close-out)

Status: research only. Nothing in this document is implemented, and none of it changes the
persistent format, the WAL format, or the default two-flush commit protocol. It lists the
storage-engine opportunities that Phases 12 to 13.5 measured but deliberately left for later,
so that Phase 14 (query optimization) can start on a stable engine.

Every figure below is a Windows 11 measurement on the i9-9900K workstation with the Intel
SSDPEKNW010T8 NVMe drive (C:) unless stated otherwise. The drive was 94-95% full during Phase
13.5, so absolute write and flush latencies carry that caveat (see
`docs/PHASE13_5_REPORT.md`, "Benchmark reliability"). Relative comparisons were paired and
alternated.

Estimates are engineering estimates from the measured cost breakdowns, not promises.

| # | Opportunity | Measured bottleneck | Estimated benefit | Complexity | Correctness risk | Compatibility | Phase |
|---|---|---|---|---|---|---|---|
| 1 | Mutable slotted pages (edit staged pages in place) | Scattered commits re-encode and checksum every dirty page: a 512-key scattered commit touches ~580 pages and stages in 4.5-5.2 ms; copies were removed in 878142c, encoding remains | Indexed insert 24.7 -> ~15-17 µs/row; scattered staging roughly halved | High: new staged-page representation, split/merge on mutable pages | Medium: staged images must stay byte-identical on encode; every recovery test applies | None if the on-disk page encoding is unchanged | 15 (storage) |
| 2 | Compact record encoding | Rows carry per-column slot tables and padding; PinDB records are larger than SQLite's for the same row, which is most of the remaining insert gap after item 1 | Fewer pages per table (est. 15-30%), proportionally fewer dirty pages and WAL bytes | High | Medium: new decoder must be fuzzed like the current one | Format change: needs a row-format version and reader for both | 15+, after item 1 |
| 3 | Adaptive page splitting | be4a29f packs leaves for key runs (657 -> 334 leaves on sequential data); random inserts still split 50/50 | Higher occupancy for mixed workloads; fewer pool misses on non-covering lookups (each miss ~10 µs on Windows) | Medium | Low-medium: split point only, tree invariants unchanged | None | 15 |
| 4 | Improved page occupancy (merge/rebalance on delete-heavy workloads) | Not yet measured under delete-heavy load; reclamation keeps pages valid but not dense | Workload dependent | Medium | Medium: merges touch separators and free lists | None | 15+, measure first |
| 5 | Scan-resistant buffer management | A 1,024-row range or full scan can evict the hot point-read working set from the 16 MiB default pool; non-covering lookups at 16 MiB pay ~0.6 misses each | Stable point-read latency under mixed scan load | Medium: admission policy (e.g. 2Q/LRU-K style probation) | Low: cache policy only | None | 14 or 15 (planner can pass scan hints) |
| 6 | Random-write amplification reduction | 512 scattered keys write ~3.5 MB of WAL (full 8 KiB images); scattered pages are 90% full so zero-byte elision saves <10% | Requires item 1 or 7 to matter | - | - | - | with 1/7 |
| 7 | WAL compression / delta records | Same as 6; full-image WAL is what recovery replays without decoding | 2-5x less WAL for scattered commits (estimate) | High | High: recovery becomes decode-dependent; needs a periodic full image and a new record type | WAL format change | Only after physical power-loss qualification of the current protocol |
| 8 | Larger atomic transactions | Default limits: 4,096 keys and 1 MiB per transaction; 1,024 pages per WAL batch. A 2,000-key scattered commit or a 10,000-key transaction is refused (`LimitExceeded`) | Bulk loads and large UPDATE/DELETE without client-side chunking | Medium-high: spill of the write set, multi-record commit batches | High: atomicity across multiple WAL records must be provable at recovery | WAL format change for multi-record commits | 15+ |
| 9 | Persistent allocation metadata | Every open reads and checks every page slot to rebuild the free list (`page_scan`) and then validates the whole tree (`tree_validate`); both grow linearly with file size (Stage 5 measurements) | Open time independent of file size for the free-list part; validation could become optional/deferred | Medium | Medium: a stale free map must be detected and rebuilt | Format addition (new metadata page), old files rebuilt on open | 15 |
| 10 | Asynchronous storage I/O | Pool misses are synchronous positioned reads; under 4-64 readers the read p99 rises because readers queue on the device (Stage 3/5B) | Overlapped misses for scans; better tail latency | High (platform specific: IOCP / io_uring) | Medium | None | 16+ |
| 11 | Snapshot retry optimization | Unlocked snapshot loads retry when a publication lands mid-read: 217-3,688 retries per 2 s phase, locked fallback never needed | Small: retries cost one extra read each | Low | Low | None | Opportunistic |
| 12 | Single-flush durability | Default commit = WAL flush + journal flush: 1.48-1.54 ms vs SQLite 0.77 ms on NVMe; the opt-in direct journal is 0.90 ms | ~40% lower durable commit latency | Already implemented as `windows-direct-journal` | High: a one-barrier commit cannot detect loss of the newest acknowledged batch (Phase 12H); the USB HDD acknowledged write-through before persisting | None for the existing opt-in | Stays opt-in until physical power-loss qualification on target hardware |
| 13 | Checkpoint policy | `shutdown()` does not checkpoint and nothing checkpoints automatically, so the WAL grows across sessions and every open replays it again (Stage 5A: 1,000 uncheckpointed 50-update commits add 0.5–1.4 s to an open; a 1M-row open/close cycle took 2.68 s instead of ~0.4 s) | Bounded recovery time and WAL size without application code | Low-medium: checkpoint on shutdown and/or a WAL-size trigger in the coordinator | Low: checkpoint is an existing FIFO barrier; must stay optional for callers that need fast shutdown | None | 14 or developer preview (behaviour change, not format) |
| 14 | Scalable pool-miss path | With the working set larger than the pool (4–64 MiB at 1M rows), point-read throughput stays flat from 1 to 64 workers (49–177k/s); it scales 3.5–3.7x once the set fits (Stage 5A) | Read throughput that scales with readers on large databases | Medium: find the serialization point in the miss path (pool shard locks, file handle, allocation) before changing it | Low-medium: cache coherence with publication | None | 15, profile first |

## Ordering

1. Item 9 (allocation metadata) and item 3 (adaptive splits) are the cheapest structural wins
   and do not touch the WAL.
2. Item 1 (mutable slotted pages) is the main write-path project. Item 2 (compact records)
   only after it, because item 1 decides how much of the remaining gap is encoding.
3. Items 7 and 8 change the WAL and are gated on the physical power-loss qualification of the
   current protocol (`docs/PHYSICAL_DURABILITY_TESTING.md`).
4. Item 5 fits Phase 14 if the optimizer gains scan-size estimates it can pass to the pool.

## Explicitly out of scope

TOON or any replacement of JSON-related functionality, external storage engines, and any
single-flush default.

## Phase 13.6B update (2026-12-18)

Items 6 and 7 now have measurements ([hybrid WAL research](HYBRID_WAL_ARCHITECTURE.md)). The
zero-gap elision estimate above (<10%) was for scattered frames only; eliding the slotted
area's free gap saves 8–40% per commit across the measured workloads. Log-anchored byte deltas
save 78–93% when pages are revisited within a WAL generation and about 52% for scattered
writes to a 1M-row tree; checkpoint-anchored deltas save 92–99% on scattered writes but need deferred write-back.
Compression on the commit path was measured and rejected. The proposal is
[WAL_FORMAT_V2.md](WAL_FORMAT_V2.md) ([ADR 0014](../adr/0014-hybrid-wal-direction.md)), awaiting
owner approval; it does not change the page format. Item 2 (compact record encoding) is now the
larger indexed-insert lever: PinDB touches about three times as many pages as SQLite per
indexed commit.

## Phase 13.6C–D update (2026-12-18)

- **WAL v2 (rule L) is implemented, opt-in** ([WAL_V2.md](../WAL_V2.md)). In the timed
  `idxbench` insert it halves WAL bytes (765–832 → 396–433 KB per 500-row commit) and saves 1.8%
  of the time, because WAL I/O is about 30% of that commit. Rule K stays research.
- **Compact keys** ([research](COMPACT_INDEX_FORMAT.md), [proposed layout](COMPACT_INDEX_LAYOUT.md)):
  −44% to −56% pages per indexed transaction in the prototype, still 1.45× SQLite. Awaiting
  owner approval.
- **New priority: leaf fill.** The measured footprint is 2.96× SQLite's. The compact-key
  prototype showed the `RunEnd` split heuristic dropping fill to 54% once key prefixes shrink;
  a split and merge policy that keeps leaves above ~85% is needed for any compact format.
- **Per-key commit costs** (staging 5.8 ms, history capture 1.0 ms, publication 1.4 ms per
  500-row indexed transaction) are the largest remaining insert costs and are independent of
  the WAL format.
