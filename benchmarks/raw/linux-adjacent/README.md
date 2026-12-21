# Batch inserts and single-pass covering scans

Linux x86-64, Rust 1.98.1, cloud overlay storage. These are development measurements. The raw files name the base checkout 8c8716b. Build labels distinguish local changes to that checkout.

## Design

- In one staged batch, a new key may follow the last one without descending the tree again. Its lower bound is the last inserted key. Its exclusive upper bound is the following record or, at a leaf end, the nearest ancestor separator to the right. An absent upper bound at a leaf end means the rightmost path. Only the immediately following operation can consume the saved slot. A delete clears it. Replacements, duplicates, out-of-order keys, full leaves and buffer evictions return to normal descent. Splits do not leave a hint.
- Only uniquely owned dirty nodes are mutated directly. An interior root's count is updated with the leaf, under the same atomic batch. The first insert already dirtied this root. No page is shared across batches through this hint. WAL persistence and publication are unchanged.
- Previously SQL located the primary suffix by parsing index components and then parsed those components again to project them. The new cursor collects them during framing validation, then reads the primary components. Up to eight values stay on the stack. Escaped TEXT and BLOB still read the original row from the same snapshot. The original cursor interface remains available.

## Matched budget comparison

Use [the previous reproduction procedure](../../../docs/LINUX_SQLITE_COMPARISON.md) with the 100,000-row fixture, 16 MiB cache, 3 trials, 3,000 operations, 40 updates, 20 batches, and 8,168 SQLite checkpoint frames. PinDB uses the opt-in latency profile, key 2, row 3 and WAL 2. SQLite 3.46.1 uses FULL sync. Decode is the [previous build](../linux-tree/README.md). Adjacent adds reuse inside a leaf and at the rightmost edge. Fenced adds parent separator bounds and single-pass scans. Order was sql/decode/adjacent/fenced, its reverse, adjacent/sql/fenced/decode, then its reverse.

Median of 12 prepared trial means from the logs in µs per operation or inserted row. Last columns count rounds where fenced had a lower median, out of four. The database stayed at 2,416 pages vs SQLite's 2,082.

| Workload | Decode | Adjacent | Fenced | SQLite | vs adjacent | vs decode |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 1.557 | 1.511 | 2.127 | 1.476 | 2 | 1 |
| unique_point | 3.326 | 4.103 | 2.868 | 2.058 | 4 | 3 |
| prefix_eq16 | 6.530 | 7.317 | 4.823 | 3.403 | 4 | 4 |
| composite_eq_range | 4.245 | 4.300 | 3.444 | 2.452 | 4 | 4 |
| range32 | 9.663 | 9.605 | 7.164 | 5.635 | 4 | 4 |
| range1024 | 242.747 | 240.247 | 171.008 | 154.196 | 4 | 4 |
| update_indexed | 637.061 | 675.174 | 698.064 | 270.297 | 0 | 2 |
| insert_indexed | 9.566 | 9.339 | 9.277 | 3.174 | 3 | 3 |
| insert_plain | 4.038 | 4.049 | 4.061 | 1.322 | 1 | 1 |

The first matrix showed a primary lookup regression. Round 3 of fenced had an unusually high warm p99 (23.8 and 17.6 µs vs about 2 µs in other rounds). No samples were dropped. Repeat files use identical arguments with decode then fenced in odd rounds and reverse in even rounds. The primary regression did not reproduce (1.554 → 1.481 µs). No point-read win claimed. Both scans improved again (32 rows 9.942 → 7.373 µs, 1,024 rows 242.935 → 170.082 µs). Writes varied. The repeat showed slower indexed inserts (9.670 → 10.626), plain inserts (3.911 → 4.227) and updates (625.815 → 720.685). No general write latency win.

## Isolation

Cover files compare adjacent and onepass (only scan decoding changed), same compact configuration at 20,000 rows, 2,000 operations, three trials, five updates and three insert batches. Four alternating pairs with adjacent first in odd rounds. Prepared 32-row scans went from 9.27 to 6.87 µs and 1,024-row scans from 242.06 to 165.52 µs, faster in all four rounds. Plain insert time went from 3.73 to 3.89 µs in this small sample.

Release pinprofile writepath with PINPROFILE_ROWS=20000, PINPROFILE_UPDATES=40 and PINPROFILE_COMMITS=16. Four alternating pairs per experiment, starting with the earlier build. Pathbase is decode, pathfast is adjacent, pathfinal is fenced. Extra files are the second experiment. Values below are medians per inserted row. These use the profiler's default key 2 and WAL 1. The scan changes do not execute in this insert workload.

| Build | Indexed allocations | Plain allocations | Indexed commit µs | Plain commit µs |
|---|---:|---:|---:|---:|
| pathbase |32.220|11.416|7.781|2.241|
| pathfast |29.203|11.416|6.451|2.109|
| extrapathfast |29.203|11.416|5.978|2.271|
| extrapathfinal |23.029|8.490|5.634|1.719|

## Durable group commits

Release pathfinal pinprofile commit, PINPROFILE_WRITERS=2,4,8, PINPROFILE_OPS=600 per writer count. PINPROFILE_COALESCE_US=0, 10, 50 in odd rounds, reverse in even rounds. Four rounds. Medians of throughput and per-run client p99. Independent raw keys and sustained producers. This is a PinDB tuning experiment, with no SQLite counterpart.

| Writers | tx/s at 0 / 10 / 50 µs | p99 µs at 0 / 10 / 50 µs |
|---|---|---|
|2|2433 / 2556 / 2564|1385 / 1196 / 1128|
|4|4223 / 5126 / 5404|1387 / 1414 / 1437|
|8|9539 / 11517 / 11823|1469 / 1273 / 1335|

For eight continuously active writers, the existing 10 µs window had the lowest median p99 and 50 µs the best throughput. Four writers traded higher p99 for throughput. Use Database::from_tree_coalesced with Duration::from_micros(10) or Duration::from_micros(50) to test these settings. Immediate drain remains the default. Both persistence barriers are unchanged. Cloud storage does not establish physical power-loss behavior.

## Update follow-up

Update files repeat the decode/fenced ordering and 100k-row fixture with 300 updates per trial, 500 read operations and ten insert batches. The median trial mean went from 588.1 to 598.6 µs, with each build faster in two rounds. Median trial p99 rose from 879.8 to 1,080.9 µs. The larger mean regression in the short repeat did not persist at the same magnitude. Tail latency remains a concern. Isolate sync time from CPU work on dedicated storage before attributing it to the engine or qualifying this change.
