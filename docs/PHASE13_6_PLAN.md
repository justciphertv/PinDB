# Phase 13.6 plan: competitive storage engine engineering

Starting point: `dcc0dcf` (engine `e071b49`). Goal: meet the release gate in
[COMPETITIVE_PERFORMANCE_REQUIREMENTS.md](COMPETITIVE_PERFORMANCE_REQUIREMENTS.md) without
weakening correctness or durability. Phase 14 does not start until the owner authorizes it.

## Baseline

The engine is unchanged since the Phase 13.5 SQLite 3.55.0 comparison, so those numbers are the
working baseline. They are **provisional**: C: (the only NVMe drive) had about 4% free space
(37 GB of 953 GB) at the start of this phase, below the 15–20% required for definitive write
measurements. Definitive write qualification needs freed space or other authorized hardware.

## Stages, in order

| Stage | Work | Main gate items | Status |
|---|---|---|---|
| A | Checkpoint lifecycle: automatic thresholds, shutdown checkpoint, stats, failure handling ([design](CHECKPOINT_ARCHITECTURE.md)) | WAL growth, startup after reuse | Done: `703a85b`, qualified on Windows and Linux. Writer pause per checkpoint remains (see A2) |
| A2 | Background checkpointing ([proposal](research/BACKGROUND_CHECKPOINTING.md)) | commit p99 under checkpoints | Proposed |
| B | Write amplification. The commit profile (`bfae131`) showed WAL append and sync at ~48% of a scattered commit and page encoding at 7%, so the stage now starts with the WAL: hybrid compact-image and byte-delta records ([research](research/HYBRID_WAL_ARCHITECTURE.md), [format](research/WAL_FORMAT_V2.md), [ADR 0014](adr/0014-hybrid-wal-direction.md)). Mutable slotted pages follow | plain and indexed inserts, staging, write amplification | WAL v2 (rule L) implemented opt-in and qualified (`30162d4`, `c7e326c`; [WAL_V2.md](WAL_V2.md)): −48% WAL bytes, −1.8% indexed insert time. Mutable slotted pages not started |
| C | Compact rows, keys and index entries; versioned format behind a spec and owner approval. Now the main indexed-insert lever: PinDB touches 386 pages per 500-row indexed commit against SQLite's 125 | footprint, cache misses, write amplification, indexed inserts | Research and prototype done ([research](research/COMPACT_INDEX_FORMAT.md), [proposed layout](research/COMPACT_INDEX_LAYOUT.md)): −44% to −56% pages per indexed transaction, still 1.45× SQLite. **Awaiting owner approval** of the key-format change; split policy and record framing are a separate page-format proposal |
| D | Durable commit architecture: keep two-flush default; research a qualified replacement | single-writer and concurrent durable commits | Not started |
| E | Non-covering lookups and range execution | index lookups, covering and owned ranges | Not started |
| F | Fast clean open: persistent allocation metadata instead of full page scan, lazy validation | startup | Not started |
| G | Windows and Linux concurrency: cache-miss read scaling, write-only collapse | concurrent readers, mixed | Not started |
| H | Memory: split Linux RSS into engine, allocator, stacks, OS cache | memory | Not started |
| I | Full SQLite qualification matrix (10k–100M rows, 4 MiB–1 GiB, application workloads, concurrent SQLite configurations) | all | Not started; needs storage |

## Expected size of the gaps

From existing profiles, not new measurements:

- **Inserts (3.7–3.8×):** the 500-row indexed commit touches 386 pages (SQLite 125) and logs
  each as a full 8 KiB image. The WAL prototype cuts its WAL bytes by 78–93% when pages are
  revisited within a generation, which is estimated to save 6–7 µs of the 25 µs per row; the
  page count itself needs denser index entries (Stage C).
- **Durable updates (2.1×):** the second flush is the cost. No design that keeps lost-tail
  detection with one flush is known (Phase 12H); Stage D starts from that result.
- **Non-covering lookups (2×):** buffer-pool misses (about 10 µs each on Windows). Density
  (Stage C) and internal-node retention are the levers; cached lookups already win.
- **Startup:** about 78% of a clean open is the full page scan and tree validation; Stage F
  removes them from clean opens while keeping validation before first use.

Each stage follows the AGENTS.md workflow and ends with a qualified commit.

## Phase 13.6C–D update (2026-12-18)

- **WAL v2 is the wrong main lever for inserts.** In the timed `idxbench` insert, WAL write and
  sync are about 30% of a commit; staging (5.8 ms), publication (1.4 ms), MVCC history capture
  (1.0 ms) and statement execution (2.5 ms) dominate a 12 ms, 500-row transaction. Halving WAL
  bytes saved 1.8%.
- **The footprint gap is about 3×** (50.5 vs 17.1 MB), larger than the page-count gap. Entry
  bytes explain part of it (201 vs ≈110 bytes per row); leaf fill explains the rest.
- **Next, in order:** owner decision on the compact key format; a split and merge policy that
  keeps leaves above ~85% full (also needed for compact keys, which exposed a split heuristic
  that drops fill to 54%); per-key commit costs (staging, history capture, publication).

## Independent review findings (2026-12-20)

An independent engine review at `39d9b59` ([handoff](CODEX_ENGINEERING_HANDOFF.md),
[engine review](research/CODEX_ENGINE_REVIEW.md),
[durability review](research/DURABILITY_INDEPENDENT_REVIEW.md)) reproduced the 1M-row read gap and
added the items below. None changes a competitive requirement. Each is its own qualified commit.

| Item | Severity | Workstream and order |
|---|---|---|
| Owned SQL point read bypasses `max_result_bytes` (`exec.rs` point fast path) | P2 correctness | Fix now, isolated from the format work; measure fast-path overhead |
| Automatic checkpoint can overtake a queued write | P2 scheduling | Durable commit research defines priority and starvation rules first; fix after history retention lands |
| Windows concurrent reads serialize on the shared file object (64 workers: 129k vs 334k ops/s) | Performance | After the formats land; overlapped reads only with a tested locking and version contract |
| Buffer pool admission and replacement | Performance | Four-way admission stays optional; revisit with Page Format 2 density at 1M rows |
| Clean-open validation (1M rows: 62 ms slot scan, 136 ms tree validation; target 30 ms) | Performance | After Page Format 2, which provides the batching hook; no check may be skipped or deferred past first use |
| Public-API persistence fault matrix | Qualification | After history retention lands (shares `database/tests.rs`) |
| First-commit and parent-directory durability on creation | Durability | Test both, with shared and split parents; any fix needs its own review |

Order of integration: snapshot history retention, Row Format 3, Page Format 2, result-budget fix
(independent, may land earlier), then batched index maintenance, specialized SQL insert, startup
validation batching, checkpoint scheduling, Windows reads and buffer pool. Durable commit
alternatives stay research until a measured proposal is approved.
