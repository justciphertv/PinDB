# Phase 14D: inner and left joins

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional**: this VM's results drift by tens of
percent between rounds, and nothing here replaces a qualifying run on the owner's Windows
machine.

**SQLite differential.** `sqldiff --profile query`, seeds 1 to 60 at 400 statements, against
Python's SQLite 3.45.1: 0 mismatches. Beside the statements of 14B and 14C, the profile now
generates joins in ten shapes: inner, LEFT and CROSS joins of two and three tables, self-joins
with aliases, conditions on keys and on non-key columns, `WHERE` filters on either side
(including `IS NULL` on a LEFT join's right side), each with a total `ORDER BY`. One 60-seed run
executed 1,751 join statements; 389 returned rows, 282 of them more than one row, 195 of those
from LEFT joins. The `base` and `indexed` profiles, seeds 1 to 20, pass unchanged.

**Tests.** `tests/join.rs` checks inner and LEFT joins of two to four tables against a reference
model with NULL keys and keys that match nothing, `ON` against `WHERE` for LEFT joins, all three
strategies giving the same rows, joins inside `BEGIN` seeing the transaction's writes, a hash
join over the statement budget failing with `LimitExceeded` while an index probe of the same
5,000 rows succeeds in it, a prepared join replanning after DDL on the joined table, NULL and NaN
hash keys, and the binder's errors (ambiguous and unknown names, duplicate table names, RIGHT
and FULL joins, `USING`, comma joins).

**Joins against SQLite.** `joinbench-vs-sqlite.csv`: 6 alternating rounds of
`examples/joinbench.rs --trials 5` against `benchmarks/sqlite-joinbench.c` (system SQLite
3.45.1, WAL, 8 KiB pages, 64 MiB cache, `ANALYZE` run), same fixture and statements, with
matching checksums in every round. 10,000 customers, 200,000 orders, index on `orders(cid)`.
Medians of the per-round medians, microseconds per statement:

| Workload | PinDB | SQLite | PinDB / SQLite | PinDB faster |
|---|---:|---:|---:|---:|
| `pk_join` (1,000 orders joined to their customer) | 815 | 329 | 2.47 | 0 of 6 |
| `pk_lookups` (the same rows read by 1 range + 1,000 point reads) | 851 | 1,354 | 0.61 | 6 of 6 |
| `left_join` (100 customers with their orders, ~2,075 rows) | 2,934 | 1,075 | 2.70 | 0 of 6 |
| `group_join` (the same, grouped with COUNT and SUM) | 2,933 | 1,127 | 2.61 | 0 of 6 |
| `group_scan` (COUNT and SUM per cid, whole table) | 66,161 | 79,747 | 0.84 | 6 of 6 |
| `top_k` (10 largest amounts, whole table) | 34,390 | 9,008 | 3.79 | 0 of 6 |
| `full_scan` (a filter matching nothing, whole table) | 17,833 | 5,092 | 3.55 | 0 of 6 |

The 14D acceptance row: `pk_join` against `pk_lookups` in the same PinDB run, median 0.965 of
the lookups' time, the join faster in 4 of 6 rounds. An earlier 6-round run of the same 14D
build (`joinbench-vs-sqlite-before-topk.csv`) gave 1.03 with the join faster in 2 of 6, so the
two are level within this VM's noise.

What the SQLite gap is made of, from a callgrind profile of `pk_join`: about three quarters of
each joined row is the storage point read of the customer (tree descent and leaf decode in
`pincore`), the same work `pk_lookups` does per row. SQLite keeps its cursor between probes,
which makes its joined row cheaper than its own point read (329 against 1,354 microseconds per
1,000). The `full_scan` row shows the same for scans: PinDB's plain scan of 200,000 rows takes
3.5 times SQLite's, and `top_k` and the joins sit on that scan. Neither is changed by Phase 14,
which adds operators and keeps the storage layer as it is.

**Top-k.** A follow-up commit drops a row that sorts after every row the top-k buffer kept at its
last cut before the row is copied. `top_k` went from 58,145 microseconds, 6.01 times SQLite
(`joinbench-vs-sqlite-before-topk.csv`), to 34,390, 3.79 times SQLite. The rest is the scan
above plus one copy of each row into the operator tree.

**Read paths.** `sqlbench-ab.csv`: 8 alternating rounds of `sqlbench --trials 5` (100,000 rows),
fe210a2 against the 14D tree with the top-k change. Median ratios of new to baseline time, and
the rounds the new build was faster: prepared point read 0.980 (5 of 8), prepared 32-row range
0.995 (5 of 8), streamed range 0.996 (6 of 8), borrowed range 0.990 (5 of 8), all within the
±5% acceptance band. Unprepared point read 1.021 (2 of 8) and unprepared range 1.012 (2 of 8).

An earlier 8-round run, before one binder fix, had the unprepared point read at 1.082 with the
new build faster in 0 of 8 rounds, the cost noted after 14C. A callgrind comparison showed about
1,900 more instructions per statement spread over the parser, binder and planner, the largest
single item a copy of the table descriptor that every `SELECT` made in the binder. The binder
now moves the descriptor instead, which removed a quarter of the difference; the rest is the
larger statement tree (join, grouping and ordering clauses) built and dropped per statement.
Update rows measure the durable commit and swing with the disk.
