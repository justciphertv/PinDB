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
- [`benchmarks/gate/run.sh`](../benchmarks/gate/README.md) measures every row below in one
  alternating-order run and marks each status provisional unless the run qualifies. Its
  scoreboard does not change a status here by itself; record qualified results in this table.
- When a requirement fails: find the bottleneck, quantify it, prototype the best alternative,
  validate correctness, benchmark against the current implementation, keep or reject on
  evidence, and record what remains.

## Release gate

Status as of 2026-12-19, Phase 13.6D (`1b48903`), from the matched `idxbench` comparison with
SQLite 3.55.0: 100,000 rows, 16 MiB cache, NVMe, Windows, 3 rotated rounds, plus one round at
1,000,000 rows ([raw](../benchmarks/raw/competitive-13-6d/)). PinDB figures are key format 2
with the redesigned balancing, WAL v1 unless noted; both are opt-in except the balancing. The
C: drive had about 3 GB free (99–100% full), so everything below is at best Provisional.

| Metric | Minimum | Competitive | Measured (PinDB vs SQLite) | Status |
|---|---|---|---|---|
| Prepared point reads | Faster | 2–3× | 100k: 1.81 vs 4.20 µs (2.3×); **1M: 10.79 vs 9.73 µs** | Failed at 1M (provisional) |
| Unprepared SQL reads | Faster | 1.5–2× | 5.86 vs 7.10 µs (Phase 13.5, not remeasured) | Provisional |
| Range scans | Faster | 2× | prepared 32-row 9.33 vs 8.60 µs; streamed 5.97 vs 8.60 µs (Phase 13.5) | Failed (owned results) |
| Covering index scans | Faster | 2× | 100k: 32-row 10.10 vs 8.22 µs, 1,024-row 235 vs 161 µs; 1M: 18.8 vs 8.3 µs | Failed |
| Non-covering index lookups | Faster | 1.5–2× | 100k: **3.48 vs 5.10 µs**; 1M: 24.1 vs 15.9 µs | Failed at 1M (provisional) |
| Plain batch inserts | Faster | 2× | 8.58 vs 2.42 µs/row (1M: 8.68 vs 2.73) | Failed |
| Indexed batch inserts | Faster | 2× | 22.45 vs 6.35 µs/row; WAL v2 21.39 (1M: 23.1 vs 6.45) | Failed |
| Single-writer durable transactions | Faster | 1.5× | indexed update 1.74 vs 0.83 ms; WAL v2 1.68 | Failed |
| Concurrent durable transactions | Faster | 5–10× | SQLite harness is single-threaded | Not yet measured |
| Concurrent readers | Faster | 2–4× | — | Not yet measured |
| Mixed workloads | Faster | 2–3× | — | Not yet measured |
| Startup | Faster | 2× | PinDB 36 ms at 100k rows; no SQLite figure | Not yet measured |
| Memory consumption | Lower | 20–30% lower | — | Not yet measured |
| Database footprint | Smaller | 10–20% smaller | 24.5 vs 17.1 MB (1.44×), was 50.5 MB; 1M: 248.8 vs 174.0 MB ([density](STORAGE_DENSITY_REPORT.md)) | Failed (provisional) |
| Write amplification | Lower | 30–50% lower | WAL bytes per 500-row indexed commit: WAL v1 335 KB, **WAL v2 208 KB** vs SQLite 291 KB (−29% with v2); plain insert v2 40 KB vs 53 KB. PinDB still rewrites each changed page in the tree after commit | Provisional pass with WAL v2 (opt-in) |

**Gate status: not met.** 2 requirements are provisionally ahead (unprepared reads, from
Phase 13.5, and write amplification, only with the opt-in WAL v2 and key format 2), 8 are
behind, 5 are unmeasured. Phase 13.6D
halved the footprint and won reads while the working set fits the cache (100k rows), but at
1M rows every read workload loses: the file is 1.43× SQLite's and a PinDB page miss pays a file
read, CRC and full node decode. Inserts and durable updates are unchanged in kind (3.5× and
2.1× behind). History of earlier statuses: Phase 13.5 (`dcc0dcf`) and Phase 13.6C reports.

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
