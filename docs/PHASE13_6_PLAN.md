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
| B | Write amplification. The commit profile (`bfae131`) showed WAL append and sync at ~48% of a scattered commit and page encoding at 7%, so the stage now starts with the WAL: hybrid compact-image and byte-delta records ([research](research/HYBRID_WAL_ARCHITECTURE.md), [format](research/WAL_FORMAT_V2.md), [ADR 0014](adr/0014-hybrid-wal-direction.md)). Mutable slotted pages follow | plain and indexed inserts, staging, write amplification | Prototype measured; WAL v2 awaiting owner approval |
| C | Compact rows, keys and index entries; versioned format behind a spec and owner approval. Now the main indexed-insert lever: PinDB touches 386 pages per 500-row indexed commit against SQLite's 125 | footprint, cache misses, write amplification, indexed inserts | Not started; should be approved together with B |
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
