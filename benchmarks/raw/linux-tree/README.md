# Leaf packing, direct insertion and compact key decoding

Linux x86-64, Rust 1.98.1, cloud overlay storage. All binaries include the [previous publication and SQL changes](../linux-history/README.md). CSV commit IDs identify the base checkout, not the local changes. No durability, default format or page layout changes.

## Leaf occupancy

Release pinprofile fill with PINPROFILE_ROWS=40000, 500 keys per commit. One deterministic validated fixture per workload. Base uses the previous 90% append target. Packed raises the leaf ceiling to 98% while preserving the 90% interior ceiling. Only splits with a feasible cut in the target range use it. General balancing remains the fallback.

| Workload | Leaves before → after | Leaf fill before → after | WAL bytes/insert before → after |
|---|---:|---:|---:|
| Sequential |126 → 116|89.8% → 97.6%|58.0 → 55.9|
| Interleaved |224 → 207|88.7% → 96.0%|110.8 → 106.1|
| Random |148 → 146|76.5% → 77.5%|1168.6 → 1144.2|
| Clustered |183 → 180|61.9% → 62.9%|442.7 → 433.5|
| Variable length |727 → 734|78.0% → 77.2%|4001.9 → 4007.5|
| Churn |36 → 34|72.7% → 76.9%|1271.3 → 1256.5|

The variable-length workload regressed. Keeping the policy for the much larger savings on ascending and interleaved loads leaves a need to test subsequent row growth and more seeds.

## Direct insertion

Release pinprofile writepath with PINPROFILE_ROWS=20000, PINPROFILE_UPDATES=40 and PINPROFILE_COMMITS=16. Four pairs in alternating order, packed first in odd rounds. Inlinepage adds direct leaf encoding into a reserved slot. Updates and splits retain the existing record builder. Median prepared indexed allocations fell from 36.20 to 32.22 per row, plain from 12.41 to 11.42. Indexed wall time was 12.68 µs/row in both cases and plain went from 4.11 to 4.28. Retained for allocation savings. No isolated throughput claim.

## Matched budget comparison

Follow [the Linux reproduction instructions](../../../docs/LINUX_SQLITE_COMPARISON.md) using treebase (previous build), treenew (packing plus direct insertion), decode (also fixed-size loads for short integer bodies), and sql (SQLite 3.46.1). Each engine runs once in each position across four rounds. Order is sql/treebase/treenew/decode, the reverse, treenew/sql/decode/treebase, then the reverse. PinDB uses the latency profile, compact key 2, row 3 and WAL 2. Both use 100k rows, 16 MiB cache budgets and approximately 64 MiB checkpoint budgets. Each number is the median of 12 prepared trial means from the logs in µs/op or µs/inserted row. The last columns count rounds where decode had a lower median than each comparison build.

| Workload | treebase | treenew | decode | sql | vs treenew | vs treebase |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 1.552 | 1.578 | 1.497 | 1.483 | 3 | 4 |
| unique_point | 2.937 | 2.989 | 2.842 | 2.154 | 2 | 3 |
| prefix_eq16 | 7.268 | 7.044 | 6.568 | 3.459 | 3 | 4 |
| composite_eq_range | 4.722 | 4.605 | 4.307 | 2.431 | 4 | 4 |
| range32 | 10.550 | 10.350 | 9.532 | 5.627 | 3 | 3 |
| range1024 | 273.594 | 273.695 | 242.066 | 156.806 | 4 | 4 |
| update_indexed | 694.769 | 735.001 | 701.458 | 248.724 | 2 | 1 |
| insert_indexed | 9.528 | 10.014 | 9.529 | 3.118 | 3 | 3 |
| insert_plain | 4.111 | 4.398 | 3.979 | 1.201 | 2 | 1 |

The new fixture used 2,416 pages (19,791,872 bytes), down 5.9% from 2,568. SQLite used 2,082 (17,055,744 bytes). The remaining gap is 16%. The 1,024-row scan improved 11.5% across the combined changes, with consistent gains vs the otherwise identical treenew build. Prepared primary reads were close to SQLite, with no demonstrated win. Indexed inserts were flat and durable updates slightly slower. No write speed gain can be inferred from this run. See the raw files for the borrowed path, tails and losses.
