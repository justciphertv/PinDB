# Faster join probes

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** After the owner dropped the node
search index on Dec 23, 2026 ([tree-lookups](../tree-lookups/README.md)), the work moved to the
join executor, leaving the point-read path alone. Two commits, with no change to the file
format, the log format or the commit protocol:

- 6e2c56e: an index nested loop whose right side is a primary-key point lookup on a read
  snapshot opens the right table once per join and reuses one key buffer. Before, it opened
  the table and built a key tuple for every left row.
- the commit after it: that probe reads through `ReadTable::probe`. The probe remembers the
  leaves its reads visited in the snapshot, each with the separators around it, up to 64. A
  later key that falls in one of them searches only that leaf. Probe keys come in left-row
  order, not key order, so it keeps a sorted set of leaves rather than just the last one. Once
  full, the set starts over. It holds at most 64 leaves (512 KiB of pages) and their interior
  nodes until the join ends.

**Instructions per joined row** (callgrind, `joinbench pk_join`, 200,000 orders, 10,000
customers): 6,846 at 78f11f2, 6,422 after 6e2c56e, and 5,587 after both (−18%).

**joinbench, three-way.** `joinbench-three-way.csv`: 6 rounds of `--trials 5`, rotating order:
PinDB at 78f11f2 (before), PinDB with both commits (after), and `sqlite-joinbench` (SQLite
3.45.1). Checksums match in every round. Medians, in µs per statement:

| Workload | Before | After | After / before | After faster | After / SQLite |
|---|---:|---:|---:|---:|---:|
| `pk_join` | 768 | 593 | 0.770 | 6 of 6 | 1.85 |
| `pk_lookups` | 787 | 801 | 0.996 | 3 of 6 | 0.60 |
| `left_join` | 2,554 | 2,552 | 0.986 | 4 of 6 | 2.49 |
| `group_join` | 2,588 | 2,646 | 0.977 | 5 of 6 | 2.44 |

`left_join` and `group_join` probe the `orders(cid)` index by prefix range, not by primary-key
point, so these commits leave them as they were. `pk_lookups` and the scans run code these
commits do not change, so their rows show this VM's noise.

**Read paths.** `sqlbench-ab.csv`: 8 alternating rounds of `sqlbench --trials 5`, 78f11f2
against both commits. Point and range reads are level, at 0.98 to 1.03 across the raw,
relational and SQL paths (the unprepared point read came out at 0.86, which is noise, since
these commits do not touch that path).

**Correctness.** The pincore tests compare reads through the visited leaves with plain reads on
random keys. Those keys include misses, keys past both ends and more leaves than the set holds,
while later commits split and reuse pages under the snapshot. The SQLite differential passes
(`query` seeds 1 to 60, with 1,751 joins, and `base` and `indexed` 1 to 20).
