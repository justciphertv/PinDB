# Phase 13.6D report: compact keys, B+ tree balancing and migration

Revision range `c78a260..1b48903`. All performance figures are **provisional**: the only NVMe
drive (C:) had about 3 GB free (99–100% full) during every run. Raw evidence is under
`benchmarks/raw/` (paths per section).

## Commits

| Commit | Change |
|---|---|
| `f62d2c1` | Key format 2, opt-in ([KEY_FORMAT_V2.md](KEY_FORMAT_V2.md)); `compact_key` fuzz target; fix: `ReadTable::with_key` rejected every format-2 prepared key |
| `c7f4250` | B+ tree balancing: sequential-run hint, sibling redistribution, 2→3 split ([BTREE_BALANCING.md](BTREE_BALANCING.md)) |
| `46db18e` | Verified copy migration between key formats ([KEY_FORMAT_MIGRATION.md](KEY_FORMAT_MIGRATION.md)) |
| `2beb02e` | Fix: two per-entry allocations introduced with key format 2 slowed covering scans in both formats by 30–110% |
| `d117bb8`, `1b48903` | `idxbench --key-format`, `pinprofile density`, [STORAGE_DENSITY_REPORT.md](STORAGE_DENSITY_REPORT.md), raw matrix |

Key format 2 and WAL v2 remain opt-in; WAL v1 and key format 1 are the defaults. No other
persistent format changed. Both durability barriers are unchanged.

## Qualification

| Platform | Revision | Result |
|---|---|---|
| Windows 11, clean worktree | `1b48903` | fmt and Clippy (`-D warnings`) clean; tests 693 (key format 1), 694 (format 1 with every other feature), 693 (key format 2), 694 (all features), 0 failed; 6 doctests ([log](../benchmarks/raw/linux-qual-46db18e/gate-1b48903-windows.log)). An earlier gate on `d117bb8` failed on a Clippy lint (fixed in `1b48903`) and a linker crash in one configuration |
| Linux (boxd) | `46db18e` | 690 tests × 4 configurations (key format 1, format 1 with every other feature, key format 2, all features), 0 failed; 6 doctests; repeated balancing, migration and crash-matrix rounds on both formats; fuzzing 1.33 billion executions including 415M on `compact_key`, 0 panics, hangs or allocation failures; 20 process-kill cycles PASS ([raw](../benchmarks/raw/linux-qual-46db18e/)) |

The qualification gate now runs four test configurations so key format 1 never relies on
`--all-features` (which enables the format-2 test feature) for coverage, and fails when a
configuration reports no test results. Physical power-loss testing remains outstanding and has
not passed.

## Competitive results (idxbench vs SQLite 3.55.0, 16 MiB cache)

100k rows, median of 3 rotated rounds ([raw](../benchmarks/raw/competitive-13-6d/)):

| | `c78a260` | KF2, old balancing | KF1, new | KF2, new | KF2, new, WAL v2 | SQLite |
|---|---:|---:|---:|---:|---:|---:|
| Indexed insert, µs/row | 23.15 | 20.52 | 22.32 | 22.45 | 21.39 | **6.35** |
| Plain insert, µs/row | 8.84 | 8.79 | 8.19 | 8.58 | 8.54 | **2.42** |
| Durable indexed update, µs | 1,746 | 1,865 | 1,797 | 1,741 | 1,675 | **831** |
| Primary-key lookup, µs | 4.43 | 3.68 | 2.64 | 1.81 | **1.59** | 4.20 |
| Unique non-covering lookup, µs | 9.68 | 7.58 | 7.23 | 3.48 | **3.44** | 5.10 |
| Prefix equality (16 rows), µs | 7.63 | 7.77 | 7.15 | 7.03 | 6.94 | **6.05** |
| Composite equality + range, µs | 5.70 | 5.64 | 5.24 | **4.76** | 4.82 | 5.28 |
| Covering 32-row range, µs | 10.12 | 10.73 | 9.76 | 10.10 | 10.33 | **8.22** |
| Covering 1,024-row range, µs | 211.9 | 240.3 | 204.9 | 235.3 | 234.2 | **161.3** |
| File after load, MB | 50.5 | 39.3 | 33.2 | 24.5 | 24.5 | **17.1** |
| WAL bytes per 500-row indexed commit | 751,730 | 426,472 | 660,627 | 335,352 | **207,566** | 291,212 |

Insert timings vary about ±5% between rounds; differences among PinDB builds below that are
noise. 1M rows, one round: PinDB loses every read (primary key 10.79 vs 9.73 µs, unique lookup
24.10 vs 15.89 µs, covering 32-row 18.76 vs 8.32 µs), footprint 248.8 vs 174.0 MB, indexed insert
23.10 vs 6.45 µs/row; the load with key format 2 and WAL v2 took 62.8 s, as long as SQLite's 62.7 s.

### Phase targets

| Target | Result |
|---|---|
| Indexed insert ≤ 6 µs/row | **Missed**: 21.4 (WAL v2) |
| Plain insert ≤ 2.4 µs/row | **Missed**: 8.5 |
| Durable indexed update ≤ 0.8 ms | **Missed**: 1.68 |
| Non-covering lookup ≤ 5 µs | **Met at 100k** (3.44), missed at 1M (23.8) |
| Footprint smaller than SQLite | **Missed**: 1.44× |
| WAL volume below SQLite | **Met with WAL v2 + key format 2** (208 vs 291 KB), opt-in |
| Changed pages per transaction below SQLite | Met in bytes with WAL v2; page count not separately measured for v2 |
| Prepared point reads keep their lead | Kept at 100k (1.81 vs 4.20), **lost at 1M** |
| Range scans beat SQLite | **Missed** at both sizes |
| ≥ 80% representative leaf fill | Met for sequential and interleaved loads (90%); missed for random (76%), variable-length (76%), churn (73%), clustered (63%) |

## Failed and rejected experiments

- **Merge hysteresis** (merge below 3/8 full into ≤ 3/4 page, and a ≤ 7/8 variant): churned
  trees had 26–49% more leaves and 4–8% more WAL bytes per insert; rejected
  ([BTREE_BALANCING.md](BTREE_BALANCING.md)).
- **Key format 2 as first integrated**: covering scans regressed 30–110% in both formats from two
  per-entry heap allocations (namespace prefix `Vec`, canonical-varint check). Found by the
  matrix, fixed in `2beb02e`; format 2 still costs about 10% on 1,024-row covering ranges for
  varint decoding.

## Bottlenecks and next steps

- **Inserts and durable updates** (3.5× and 2.1× behind): unchanged in kind. WAL bytes fell
  below SQLite's with WAL v2, yet the commit time barely moved, because WAL write and sync are
  about 30% of an indexed commit (Phase 13.6C profile). The remaining time is statement
  execution, staging (decode, mutate, encode and checksum every changed page), publication and
  the second flush. A fresh profile on this revision is in
  [WRITE_PATH_PROFILE.md](WRITE_PATH_PROFILE.md) when written; Stages D–G (mutable pages,
  history publication, SQL insert path, publication) were not started.
- **Footprint**: row format 3 (varint integers, compact header) and record framing 2 (2-byte
  slots, 1-byte key lengths) are estimated to reach about 19.6 MB, still 15% above SQLite; leaf
  prefix compression about 18 MB. All change persistent formats and need owner approval
  ([STORAGE_DENSITY_REPORT.md](STORAGE_DENSITY_REPORT.md)).
- **Reads beyond the cache**: density plus a cheaper page miss (lazy record validation, cached
  decoded interiors) are needed to hold the read lead at 1M rows.

Phase 14 has not started. No release has been published.
