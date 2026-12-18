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
| A | Checkpoint lifecycle: automatic thresholds, shutdown checkpoint, stats, failure handling ([design](CHECKPOINT_ARCHITECTURE.md)) | WAL growth, startup after reuse | In progress: implemented and tested, not yet gated |
| B | Mutable slotted pages: edit staged pages in place, encode and checksum once per page ([research](research/MUTABLE_SLOTTED_PAGES.md)) | plain and indexed inserts, staging | Not started |
| C | Compact rows, keys and index entries; versioned format behind a spec and owner approval | footprint, cache misses, write amplification | Not started |
| D | Durable commit architecture: keep two-flush default; research a qualified replacement | single-writer and concurrent durable commits | Not started |
| E | Non-covering lookups and range execution | index lookups, covering and owned ranges | Not started |
| F | Fast clean open: persistent allocation metadata instead of full page scan, lazy validation | startup | Not started |
| G | Windows and Linux concurrency: cache-miss read scaling, write-only collapse | concurrent readers, mixed | Not started |
| H | Memory: split Linux RSS into engine, allocator, stacks, OS cache | memory | Not started |
| I | Full SQLite qualification matrix (10k–100M rows, 4 MiB–1 GiB, application workloads, concurrent SQLite configurations) | all | Not started; needs storage |

## Expected size of the gaps

From existing profiles, not new measurements:

- **Inserts (3.7–3.8×):** staging is bound by encoding and checksumming about 580 changed pages
  per scattered 512-key commit. In-place page edits were estimated at 15–17 µs per indexed
  insert; the rest needs denser records (Stage C), which is a format change.
- **Durable updates (2.1×):** the second flush is the cost. No design that keeps lost-tail
  detection with one flush is known (Phase 12H); Stage D starts from that result.
- **Non-covering lookups (2×):** buffer-pool misses (about 10 µs each on Windows). Density
  (Stage C) and internal-node retention are the levers; cached lookups already win.
- **Startup:** about 78% of a clean open is the full page scan and tree validation; Stage F
  removes them from clean opens while keeping validation before first use.

Each stage follows the AGENTS.md workflow and ends with a qualified commit.
