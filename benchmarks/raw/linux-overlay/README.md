# Overlay, projection and slow commits

Linux x86-64 cloud storage, Rust 1.98.1. The checkout ID in benchmark output excludes local changes. Fenced is the [preceding build](../linux-adjacent/README.md). Overlay removes a duplicate write-map search, skips conflict probes for a single writer at the current boundary, and copies committed keys only at publication when an external snapshot requires history. Reservation still includes every potential key. Copying inside the gate may increase wait time under long-lived readers. Project also reuses the slot and payload byte count from projection when charging owned results.

## Comparison

Follow the [corrected Linux procedure](../../../docs/LINUX_SQLITE_COMPARISON.md), increasing updates to 300. PinDB latency profile with opt-in key 2, row 3 and WAL 2. SQLite 3.46.1 with FULL sync and 8,168 checkpoint frames. 100,000 rows, 16 MiB cache per engine, three trials, 3,000 read operations and 20 insert batches. Run files use sql/fenced/overlay/project, its reverse, overlay/sql/project/fenced, then its reverse. Medians of 12 prepared trial means from the logs in µs per operation or inserted row. Final two columns count faster rounds for Project out of four.

| Workload | Fenced | Overlay | Project | SQLite | vs Overlay | vs Fenced |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 1.451 | 1.446 | 1.501 | 1.517 | 1 | 1 |
| unique_point | 2.831 | 2.957 | 2.954 | 2.157 | 2 | 1 |
| prefix_eq16 | 4.915 | 4.871 | 5.050 | 3.454 | 1 | 2 |
| composite_eq_range | 3.481 | 3.428 | 3.464 | 2.431 | 2 | 3 |
| range32 | 7.143 | 7.138 | 7.132 | 5.661 | 4 | 3 |
| range1024 | 168.703 | 164.949 | 169.087 | 154.746 | 2 | 3 |
| update_indexed | 600.417 | 564.473 | 580.653 | 294.259 | 2 | 1 |
| insert_indexed | 10.063 | 8.114 | 8.092 | 3.412 | 1 | 3 |
| insert_plain | 4.050 | 3.517 | 3.638 | 1.449 | 2 | 4 |

Indexed and plain insert times fell 19.6% and 10.2% vs Fenced. Primary lookup was within 2% of SQLite with overlapping variation. No reliable lead. Unique lookups and short prefix reads regressed. Update means were lower in the pooled median but higher in three rounds. Median trial p99 was 933, 850, 913 and 542 µs respectively.

## Durability investigation

Decode and fenced files repeat the earlier update follow-up (500 read operations, 300 updates, ten batches, four alternating pairs, decode first). The earlier 880 → 1,081 µs p99 regression reversed to 1,130 → 966 µs on unchanged binaries. Neither direction is stable.

Tail files use release pinprofile writepath with PINPROFILE_WAL=2, PINPROFILE_ROWS=100000, PINPROFILE_UPDATES=1000 and PINPROFILE_COMMITS=6. Each run reported 1,000 complete update groups. The new tail_us rows average the same ten slowest groups by worker service time. These are neither independent phase percentiles nor client p99. Service averaged 1,550, 1,357 and 1,455 µs in those groups. WAL sync plus journal accounted for 87%, 85% and 76%. Dedicated storage and concurrent readers are needed to qualify tail latency. Neither persistence barrier changed.

## Isolated checks

Release pinprofile writepath with PINPROFILE_ROWS=20000, PINPROFILE_UPDATES=40 and PINPROFILE_COMMITS=16. Four alternating pairs starting with pathfinal (Fenced) then overlayprof (Overlay). Median indexed allocations fell 23.03 → 19.01, plain 8.49 → 7.47. Prepared indexed wall time fell 10.30 → 9.27 µs/row. Native indexed rose 7.04 → 8.13 and updates rose 598 → 704 µs in these short runs.

Release pinprofile results with PINPROFILE_TABLES=wide,texts and PINPROFILE_SIZES=32,1024. Four alternating pairs, overlayprof first. Owned median execution µs for wide rows fell 22.47 → 22.12 and 558.85 → 548.30. Text fell 11.13 → 10.85 and 216.16 → 213.41. Small differences may be noise. Wide 1,024-row streaming rose 437.62 → 441.87. Retained for avoiding duplicate payload traversal with the same enforced budget.

Rejected raising REDISTRIBUTE_LIMIT from 15/16 to 31/32 of two pages. Release pinprofile fill, PINPROFILE_ROWS=40000, validated each tree. Overlayprof vs denseprof leaf counts fell 180 → 175 clustered and 734 → 726 variable length but rose 146 → 151 random and 34 → 36 churn. Sequential and interleaved counts were unchanged. No format changes.
