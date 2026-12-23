# Phase 14C: aggregates, GROUP BY, HAVING, DISTINCT

Cloud VM, 4 vCPUs, Linux. Correctness evidence only; performance against SQLite is measured
after Phase 14D.

**SQLite differential.** `sqldiff --profile query`, seeds 1 to 40 at 400 statements, against
Python's SQLite 3.45.1: 0 mismatches. Beside the ordered SELECTs of Phase 14B, the profile now
generates `GROUP BY` over one or two columns (optional `HAVING COUNT(*)`, `HAVING SUM(...)`,
`HAVING MIN(...) IS NOT NULL`, optional `LIMIT`, ordered by every group column), aggregates over
the whole filtered table, and `SELECT DISTINCT` ordered by every output column. Aggregate calls
are `COUNT(*)`, `COUNT`, `SUM`, `MIN`, `MAX` and `AVG`, some with `DISTINCT`. 1,653 such
statements ran, 758 returning at least one row (the rest hit dropped tables or empty filters,
which compare too). `AVG` results print with six decimals on both sides.

The `base` and `indexed` profiles, seeds 1 to 20, pass unchanged.

**Read paths.** `sqlbench-ab.csv`: 6 alternating rounds of `sqlbench --trials 5`, fe210a2
against the 14C tree before one small binder change (the ORDER BY alias list is now built only
when there is an ORDER BY). Medians: prepared point read 0.83x, prepared 32-row range 0.86x,
streamed range 0.79x of the baseline time. This VM drifted by up to 30% between rounds, so the
gains are noise, not a speed-up. Unprepared point reads came out at 1.08x (the new build was
faster in 1 round of 6), which may be the extra parse and bind work per statement; it is outside
the ±5% acceptance rows (prepared paths) and is rechecked after 14D.
