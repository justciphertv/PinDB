# Phase 14B: ORDER BY, top-k and sort elision

Cloud VM, 4 vCPUs, Linux. Provisional.

**SQLite differential.** `sqldiff --profile query` (new): the indexed schema, and every SELECT
has an `ORDER BY` of random keys (columns, expressions, output column numbers, aliases, every
direction and NULL placement) followed by the primary key, so results compare exactly, with
`LIMIT` and `OFFSET`. Seeds 1 to 40 at 400 statements, against Python's SQLite 3.45.1: 0
mismatches, 2,854 SELECTs (975 returning more than one row). The `base` and `indexed` profiles,
seeds 1 to 20, also pass unchanged.

The first run found one difference: SQLite treats a negative integer literal in `ORDER BY` as a
column number, which is always out of range, while PinSQL sorted by the constant. PinSQL now
rejects it as SQLite does.

**Cancellation.** `cancelbench.csv`: `cancelbench --runs 20` (1,000,000 rows). The new
`operator_sort` path runs the same full scan under `ORDER BY balance DESC`, through the
operator tree's sort. Worst stop 0.21 ms (fused path 0.31 ms in this run).
