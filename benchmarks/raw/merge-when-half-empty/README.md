# Merge only half-empty leaves, cloud VM, provisional

Measured on Dec 30, 2026, about 10:30 PM US Central, on a 4-CPU cloud VM with a virtual disk: every number here
is provisional. The owner chose this rule change ("Merge when half empty"). `old` is `ce7b79b`, `new` tries a
merge after a leaf delete only when the leaf is under half full (docs/specs/btree-node.md). `idxbench --ops 300
--trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2`, 4
alternating rounds, with the device flush removed by the `LD_PRELOAD` shim in
[write-profile-b84ea0c](../write-profile-b84ea0c/nosync.c) (`fsync` and `fdatasync` return at once), because the
disk's flush times varied from 400 to 800 us that evening and hid differences of tens of microseconds. Medians
of the `pindb_prepared` rows, ns per operation:

| Rows | Workload | old | new | new / old | Rounds new was faster |
|---|---|---:|---:|---:|---:|
| 100k | update_indexed | 74084 | 70415 | 0.95 | 4/4 |
| 100k | insert_indexed | 5197 | 5164 | 0.99 | 3/4 |
| 100k | insert_plain | 1267 | 1272 | 1.00 | 2/4 |
| 100k | pk_point | 4377 | 4232 | 0.97 | 1/4 |
| 1M | update_indexed | 145765 | 113871 | 0.78 | 4/4 |
| 1M | insert_indexed | 5508 | 5551 | 1.01 | 1/4 |
| 1M | insert_plain | 1258 | 1243 | 0.99 | 2/4 |
| 1M | pk_point | 6529 | 6657 | 1.02 | 1/4 |

Reads run before the writes and do not use the changed code; their differences are noise. At 1M rows each update
loaded 6 pages from the file while staging, 4 of them siblings read only to test a merge; it now loads 2.

Fill after deletes (in-memory tree, 60,000 random keys, then random deletes): leaf pages after deleting 30% were
434 before and 439 after; after 50%, 70% and 90%, 268, 176 and 59 before against 268, 179 and 59 after.
