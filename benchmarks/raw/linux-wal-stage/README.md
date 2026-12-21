# WAL encoding and group staging

Project is the [previous build](../linux-overlay/README.md). Probewal skips the WAL v2 zero-run scan when a nonzero word rules out any gap large enough to match a small delta. Inconclusive probes still scan, with compact images winning ties. Staged adds both group optimizations. The first transaction uses the empty stage directly. Later transactions still fork for differential frames. Shared commits discard old values individually and direct callers keep their previous-value lists. The two persistence barriers and journal are unchanged.

## Matched comparison

[Linux procedure](../../../docs/LINUX_SQLITE_COMPARISON.md) with 100,000 rows, 3,000 read operations, 300 updates, 20 batches of 500, 16 MiB cache, latency profile and opt-in key 2, row 3, WAL 2. SQLite 3.46.1 FULL with 8,168 checkpoint frames. Run order was SQL/Project/Probewal/Staged, reversed, Probewal/SQL/Staged/Project, reversed. Medians of 12 prepared trial means from the logs in µs per operation or inserted row. Last two columns count rounds where Staged had a lower median out of four.

| Workload | Project | Probewal | Staged | SQLite | vs Probewal | vs Project |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 2.274 | 2.249 | 1.432 | 1.596 | 4 | 3 |
| unique_point | 2.952 | 3.010 | 2.835 | 2.282 | 4 | 4 |
| prefix_eq16 | 4.705 | 4.847 | 4.776 | 3.582 | 1 | 0 |
| composite_eq_range | 3.304 | 3.449 | 3.421 | 2.467 | 2 | 1 |
| range32 | 7.102 | 7.335 | 7.129 | 5.580 | 1 | 3 |
| range1024 | 161.179 | 158.885 | 165.032 | 155.589 | 1 | 1 |
| update_indexed | 618.977 | 568.960 | 565.223 | 279.021 | 3 | 3 |
| insert_indexed | 9.314 | 9.196 | 7.927 | 3.459 | 2 | 2 |
| insert_plain | 3.716 | 3.896 | 3.554 | 1.252 | 4 | 2 |

Median trial p99 for updates was 1,000 → 961 → 839 µs vs SQLite at 556. The indexed and plain insert medians improved but each beat Project in only two rounds. Read paths were unchanged, so the large primary lookup swing cautions against attributing timing changes to the edits. Prefix and long range reads lost ground. Indexed WAL bytes per commit ranged from 125,118 to 127,114 in Staged vs 125,118 in Project. Similar variation appeared in the prior study. Plain stayed at 31,350.

## Allocation and timing checks

Release pinprofile writepath at PINPROFILE_ROWS=20000. Four alternating pairs starting with projectprof then stagedprof. Default WAL with PINPROFILE_UPDATES=40 and PINPROFILE_COMMITS=16. The v2 files use PINPROFILE_WAL=2, 300 updates and 40 commits. Medians across files.

| Workload | WAL 1 µs/row before → after | WAL 2 µs/row before → after | WAL 2 allocated bytes/row before → after |
|---|---:|---:|---:|
| Prepared indexed insert | 8.52 → 9.75 | 10.18 → 11.06 | 11,337 → 11,203 |
| Prepared plain insert | 3.36 → 3.42 | 3.58 → 3.47 | 2,051 → 1,994 |
| Native indexed insert | 6.42 → 6.43 | 6.64 → 6.46 | 6,700 → 6,568 |
| Indexed update | 607 → 611 | 614 → 600 | 272,712 → 255,718 |

Retained for the allocation savings and lower measured staging time. WAL 2 update staging fell from 51 to 40 µs and allocations from 125.58 to 121.58 per update. WAL sync varied substantially. Prepared indexed staging fell from 967 to 952 µs/group while history capture rose from 903 to 1,086 µs. Investigate history capture next. WAL 2 median bytes per commit stayed equal in each profiler workload. No consistent overall insert speedup.

## Offline compression

Run idxbench as above with one trial, five updates, two insert batches and formats given in the key* files. At the footprint line after the load checkpoint, copy the scratch db/tree during reads and verify a second identical read of the reported size. Run `python3 benchmarks/page-compression.py key1row1 key2row3` on those snapshots. See compression.csv. Leave the binding page intact and model independent zlib level 1 pages with four bytes overhead and raw fallback. All data pages round-tripped and fit in 4 KiB on these synthetic fixtures. With 4 KiB rounding the compact tree would take 9,900,032 bytes vs 19,791,872 today. This excludes mapping overhead, update fragmentation and CPU cost. Fixed 8 KiB slots alone save no space. No disk format or engine compression change.
