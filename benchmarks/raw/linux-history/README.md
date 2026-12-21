# Publication and SQL insert experiments

Linux x86-64 on cloud overlay storage, Rust 1.98.1, base 8c8716b with the contiguous space shortcut from [the previous study](../../../docs/LINUX_SQLITE_COMPARISON.md). The base hash in the CSV files excludes local edits. Each build used the same scratch device. Times are development evidence only.

## Write path

Release pinprofile writepath with PINPROFILE_ROWS=20000, PINPROFILE_UPDATES=60 and PINPROFILE_COMMITS=20. Four rounds, before/history/borrow in odd rounds, reverse in even rounds. History skips publication of unreachable versions and avoids populating the last request's temporary key set. Borrow also borrows exact-type short VALUES rows directly from parameters and literals. Wider rows, conversions and diagnostics go through the original evaluator.

| Median of four runs | Before | History | Borrow |
|---|---:|---:|---:|
| Indexed allocations/row |42.99|41.68|36.68|
| Plain allocations/row |17.79|17.45|12.45|
| Prepared indexed µs/row |17.88|13.15|15.12|
| Prepared plain µs/row |5.19|4.93|4.33|
| Indexed durable update µs |842|603|731|

Five fewer allocations per prepared row for both SQL cases. Plain statement time fell in all four pairs. Indexed wall time regressed vs history alone in the median. The update control also varied although it does not invoke the insert shortcut. Retain borrowing for the allocation savings and plain inserts. An isolated indexed SQL latency win is unproven.

The two history files use pinprofile writepath history with PINPROFILE_ROWS=20000, otherwise defaults. One diagnostic run per build. After 12 insert commits without outside snapshots, accounted history fell from 38,712,568 bytes to zero. With one or four pinned snapshots, history remains available. Capture, temporary allocations and preflight budget checks still occur. This change targets retention, publication work and later reclamation.

## SQLite comparison

Use the previous study's corrected reproduction commands and add the previous latency binary (prior) between SQLite and the new latency binary in each round. Both PinDB builds use opt-in key 2, row 3, WAL 2 and the same two flushes. SQLite 3.46.1 uses FULL sync and 8,168 frames. Prepared paths, median of 12 trial means in µs per operation or per inserted row. Last column counts rounds in which the new PinDB median beat prior PinDB, out of four.

| Workload | Prior | New | SQLite | Faster rounds |
|---|---:|---:|---:|---:|
| pk_point | 1.485 | 1.567 | 1.496 | 1 |
| unique_point | 3.059 | 2.933 | 2.185 | 3 |
| prefix_eq16 | 7.152 | 7.149 | 3.394 | 1 |
| composite_eq_range | 4.657 | 4.589 | 2.478 | 3 |
| range32 | 10.467 | 10.443 | 5.713 | 3 |
| range1024 | 271.801 | 269.798 | 156.328 | 2 |
| update_indexed | 637.391 | 643.667 | 304.778 | 3 |
| insert_indexed | 11.991 | 9.236 | 3.321 | 4 |
| insert_plain | 4.655 | 3.865 | 1.238 | 4 |

Both insert paths improved in every pair, by 23% and 17% in the pooled medians. The primary point median regressed 5.5%, with no direct point evaluator change. Cold and warm trials need separate investigation. Single-update latency remains dominated by persistence. Compact fixture sizes were unchanged at 21,037,056 bytes versus SQLite's 17,055,744. No read or density win is claimed.

## Group commits

Release pinprofile commit with PINPROFILE_WRITERS=1,8 and PINPROFILE_OPS=400. Four rounds before/borrow/window, reversing on even rounds. Window uses the borrow build with eight writers only and PINPROFILE_COALESCE_US=50. Default is zero. Separate raw key-value fixture with no SQLite counterpart. Medians across runs, including median of per-run p99 values.

| Build | Writers | Transactions/s | p50 µs | p99 µs | Mean group |
|---|---:|---:|---:|---:|---:|
| Before |1|2351|387|1174|1|
| Borrow |1|2378|386|789|1|
| Before |8|8210|744|2011|4.91|
| Borrow |8|8904|677|1598|5.00|
| Window |8|12251|607|1313|7.34|

The existing 50 µs option raised throughput in each eight-writer pair vs immediate drain. Keep immediate drain as the default until mixed traffic and lower concurrency are measured. A short cloud run cannot qualify storage hardware or tail latency.
