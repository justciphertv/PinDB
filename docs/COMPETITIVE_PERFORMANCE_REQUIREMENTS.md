# Competitive performance requirements

**Permanent project directive.** PinDB's first public release requires reproducible wins over
SQLite across the release benchmark suite below. The minimum column is mandatory unless the
project owner revises it in writing; the competitive column is a stretch goal. Winning a subset
does not satisfy the gate. See also [AGENTS.md](../AGENTS.md).

## Rules

- A requirement passes only with repeated, alternating-order measurements whose advantage is
  outside run-to-run noise, on matched fixtures, durability, cache budgets and devices.
- Each status is one of **Passed**, **Failed**, **Provisional**, **Blocked by hardware**,
  **Not yet measured**. An unmeasured requirement is never Passed.
- Storage-sensitive results on a drive with less than 15–20% free space are Provisional.
- When a requirement fails: find the bottleneck, quantify it, prototype the best alternative,
  validate correctness, benchmark against the current implementation, keep or reject on
  evidence, and record what remains.

## Release gate

Status as of 2026-12-15, revision `dcc0dcf` (engine `e071b49`), from the Phase 13.5 SQLite
3.55.0 comparison: 100,000 rows, 16 MiB cache, NVMe, Windows, 3 rotated rounds
([raw](../benchmarks/raw/sqlite-3550-comparison/)). The C: drive had about 4% free space, so
everything below is at best Provisional. Only one dataset size and one cache budget have been
measured; the full matrix (10k–100M rows, 4 MiB–1 GiB) has not.

| Metric | Minimum | Competitive | Measured (PinDB vs SQLite) | Status |
|---|---|---|---|---|
| Prepared point reads | Faster | 2–3× | 1.47 vs 4.17 µs (2.8×) | Provisional |
| Unprepared SQL reads | Faster | 1.5–2× | 5.86 vs 7.10 µs (1.2×) | Provisional |
| Range scans | Faster | 2× | prepared 32-row 9.33 vs 8.60 µs; streamed 5.97 vs 8.60 µs | Failed (owned results) |
| Covering index scans | Faster | 2× | 32-row 10.8 vs 8.29 µs; 1,024-row 218 vs 167 µs | Failed |
| Non-covering index lookups | Faster | 1.5–2× | 10.3 vs 5.29 µs | Failed |
| Plain batch inserts | Faster | 2× | 8.85 vs 2.41 µs/row | Failed |
| Indexed batch inserts | Faster | 2× | 25.0 vs 6.51 µs/row | Failed |
| Single-writer durable transactions | Faster | 1.5× | 1.59 vs 0.76 ms (direct journal 0.93) | Failed |
| Concurrent durable transactions | Faster | 5–10× | SQLite harness is single-threaded | Not yet measured |
| Concurrent readers | Faster | 2–4× | — | Not yet measured |
| Mixed workloads | Faster | 2–3× | — | Not yet measured |
| Startup | Faster | 2× | PinDB 36 ms at 100k rows; no SQLite figure | Not yet measured |
| Memory consumption | Lower | 20–30% lower | — | Not yet measured |
| Database footprint | Smaller | 10–20% smaller | `idxbench` fixture after loading 100k rows into `items` (3 indexes) and `plain`: tree file 50.5 MB (6,165 pages) vs 17.1 MB (2,082 pages), 2.96× larger ([raw](../benchmarks/raw/wal-v2/)) | Failed (provisional) |
| Write amplification | Lower | 30–50% lower | WAL bytes per 500-row indexed commit, 100k rows: `walproto` workload 3.17 vs 1.02 MB (386 vs 125 pages, WAL v1); `idxbench` workload WAL v1 765–832 KB, **WAL v2 396–433 KB**, SQLite 3.55.0 294 KB (35.6 pages). PinDB also rewrites each changed page in the tree after every commit ([WAL v2](WAL_V2.md), [raw](../benchmarks/raw/wal-v2/)) | Failed (provisional) |

**Gate status: not met.** 2 of 15 requirements are provisionally ahead, 8 are behind
(footprint added on 2026-12-18), 5 are unmeasured. WAL v2 (opt-in, Phase 13.6C) cut indexed
insert WAL bytes by 48% but changed no row of this table from Failed: its measured effect on
time was −1.8% (indexed insert), −3.2% (plain insert) and −1.5% (durable update), provisional. Write amplification was first measured on 2026-12-18 with SQLite 3.40.1 (Python's
bundled build; WAL framing is the same as 3.55.0) and the `pinprofile walproto` capture.

## Phase-level engineering targets

Targets set for Phase 13.6 that serve the gate. They are evaluated against fresh matched SQLite
measurements, not against these numbers alone.

| Workload | Minimum | Stretch |
|---|---:|---:|
| WAL bytes, 512 scattered keys | ≤700 KB | ≤350 KB |
| 512 scattered-key staging | ≤3 ms | ≤2 ms |
| 2,000 sequential-key staging | ≤1.5 ms | ≤0.75 ms |
| Plain insert per row | ≤2.4 µs | ≤1.5 µs |
| Insert with three indexes | ≤6 µs | ≤4 µs |
| Single-writer durable update | ≤0.70 ms | ≤0.50 ms |
| Eight-writer durable throughput | 5× SQLite | 10× SQLite |
| Durable commit p99 | below SQLite | 50% below |
| Non-covering index lookup | ≤5 µs | ≤3 µs |
| Covering 1,024-row range | ≤160 µs | ≤100 µs |
| Prepared 32-row range | ≤8 µs | ≤5 µs |
| Streamed 32-row range | ≤5 µs | ≤4 µs |
| Clean open, 10k / 1M / 10M rows | ≤2 / 30 / 100 ms | ≤1 / 10 / 30 ms |
| Clean open, 100M rows | baseline | sublinear |
