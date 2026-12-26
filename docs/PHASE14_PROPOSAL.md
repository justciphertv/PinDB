# Phase 14 proposal: relational query execution and cost-based planning

Status: **14A to 14I done.** The owner authorized Phase 14 on Dec 23,
2026, for stages 14A to 14D, and stages 14E to 14I on Dec 25, 2026. Nothing here changes the
on-disk format, the WAL, or the default two-flush commit protocol: the owner chose in-memory
statistics for 14E rather than a catalog section.

| Stage | State |
|---|---|
| 14A Operator framework | Done. The tree is push-based, not pull-based ([ADR 0022](adr/0022-push-based-operator-tree.md)); results below |
| 14B `ORDER BY` | Done: in-memory sort, bounded top-k, sort elision, and an index read for `ORDER BY ... LIMIT` over a full scan |
| 14C Aggregation | Done: aggregates with NULL semantics and checked overflow, hash and ordered `GROUP BY`, `HAVING`, `DISTINCT` and `DISTINCT` aggregates |
| 14D Joins | Done: inner, LEFT and CROSS joins in written table order; index nested loop, hash and nested-loop strategies by fixed rule; predicate placement that keeps LEFT JOIN meaning |
| 14E Statistics | Done, in memory only ([STATISTICS.md](STATISTICS.md)): `ANALYZE`, row and NULL counts, distinct estimates, common values, histograms, key-prefix distinct counts |
| 14F Cost model | Done ([COST_MODEL.md](COST_MODEL.md)): estimates per operator, whole-plan search over access paths and join orders, strategies by cost; 24 of 24 suite queries pick the fastest plan |
| 14G Pushdown and index choice | Done ([COST_MODEL.md](COST_MODEL.md#phase-14g-pushdown-and-index-choice)): covering reads under joins and aggregates, `ORDER BY` through joins, comparisons carried across join equalities, `HAVING` on group columns moved into `WHERE`; 28 of 28 suite queries pick the fastest plan |
| 14H `EXPLAIN` | Done ([INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md#explain-costs-phase-14h)): `EXPLAIN COSTS` with estimated rows and cost per operator and the plans not chosen; `EXPLAIN ANALYZE` of a `SELECT` with rows, rows read, runs, time and memory per operator; measuring adds 0% to 4.6% to a 32-row read |
| 14I Spill to disk | Done ([SQL_EXECUTION.md](SQL_EXECUTION.md#spilling-to-temporary-files), [ADR 0027](adr/0027-temporary-files-for-sorts-and-hash-joins.md)): full sorts and hash joins write temporary files past `Limits::spill_threshold_bytes`, in the in-memory order; a sort and a hash join ten times the budget complete; files are removed after success, error, cancellation and a crashed process |

14A results (cloud VM, provisional): `sqlbench`, 8 alternating rounds of 5 trials against
fe210a2: prepared point read 0.996x, prepared 32-row range 0.980x, streamed 32-row range
0.951x of the baseline time. Cancellation stopped a 1M-row full scan within 0.26 ms of the
request at worst over 20 runs. The SQLite differential (`sqldiff`, both profiles, seeds 1 to 5)
passes unchanged. Raw results: `benchmarks/raw/phase14a-operators/`.

14B results: the new `query` differential profile (every SELECT ordered, the primary key last so
the order is total) matches SQLite exactly on seeds 1 to 40, `LIMIT` and `OFFSET` included,
without `--unordered`. A full sort over the statement budget returns `LimitExceeded`; under
`LIMIT` the sort holds at most `2 * (count + offset)` rows (at least 64). Raw results:
`benchmarks/raw/phase14b-order-by/`.

14C results: the `query` differential profile now also generates `GROUP BY` (one or two columns,
`HAVING`, `LIMIT`), aggregates without `GROUP BY`, `SELECT DISTINCT`, `COUNT(DISTINCT ...)` and
`AVG`; seeds 1 to 40 match SQLite exactly (1,653 aggregate statements, 758 of them returning
rows). `tests/aggregate.rs` covers NULL groups, empty input, overflow, both strategies against a
reference model, and budgets: a hash aggregation of about 10,000 groups fails in a 256 KiB budget
while the same grouping read in index order succeeds. Raw results:
`benchmarks/raw/phase14c-aggregation/`.

14D results (cloud VM, provisional): the `query` differential profile now also generates
inner, LEFT and CROSS joins of two and three tables, self-joins included; seeds 1 to 60 match
SQLite exactly (1,751 join statements in one run, 389 returning rows). `tests/join.rs` checks
two- to four-table joins with NULL keys and LEFT padding against a reference model, all three
strategies against each other, joins inside `BEGIN`, budgets and prepared replanning. The
acceptance row: a 1,000-row join on the customers' primary key took 0.965 of the time of the
same rows read by N prepared point reads (median of 6 rounds, the join faster in 4). Against
SQLite 3.45.1 on the same VM, PinDB is faster at point-read loops and whole-table `GROUP BY`
and 2.5x to 3.8x slower at joins, top-k and plain scans; most of that gap is the storage point
read and scan beneath the operators, which Phase 14 does not change. `sqlbench` against
fe210a2, 8 rounds: prepared point read 0.980x, prepared range 0.995x, borrowed range visit
0.990x; unprepared point read 1.021x. Raw results: `benchmarks/raw/phase14d-joins/`.

## 1. Starting point

PinSQL today runs single-table `SELECT`, `INSERT`, `UPDATE`, `DELETE`, index DDL and `EXPLAIN`.
Access paths are chosen by a fixed rule order ([INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md));
there are no statistics. A `SELECT` is one fused, streaming scan with filter, projection,
`OFFSET` and `LIMIT`; owned results are bounded by `Limits::max_result_bytes`. `ORDER BY`,
`GROUP BY`, `HAVING`, `DISTINCT`, aggregates and joins are rejected as unsupported.

Phase 14 adds the operators that need memory beyond one row (sort, aggregate, join), the
statistics a planner needs to choose among them, and the controls (memory budgets,
cancellation) that keep them predictable in an embedded process.

## 2. Principles

- Every new operator runs under an explicit per-statement memory budget and fails with
  `LimitExceeded` rather than growing without bound. Spilling to disk is a later stage, not a
  precondition.
- Results stay deterministic: an operator that changes row order states the order it produces.
- The rule-based planner remains the fallback; the cost model may only choose among plans the
  rule planner could also run, and `EXPLAIN` shows which one it chose and why.
- Each stage is an independently reviewable commit series with its own tests and benchmarks.

## 3. Stages, dependencies and acceptance criteria

| Stage | Scope | Depends on | Acceptance criteria |
|---|---|---|---|
| 14A Operator framework | Pull-based operator tree (scan, filter, project, limit) replacing the fused pipeline internally; per-statement memory meter shared by all operators; cooperative cancellation token checked every N rows | — | All existing tests and the SQLite differential pass unchanged; prepared point and 32-row range within ±5% of Phase 13.5 (`sqlbench`, 8 alternating rounds); cancellation stops a 1M-row scan within 10 ms of the request |
| 14B `ORDER BY` | In-memory sort under the budget; sort elision when an index or the primary key already yields the order; `ORDER BY … LIMIT k` as a bounded top-k heap | 14A | Differential tests with `ORDER BY` (SQLite comparison no longer needs `--unordered` for ordered queries); top-k memory O(k); over-budget sort returns `LimitExceeded`, never a partial result |
| 14C Aggregation | `COUNT`, `SUM`, `MIN`, `MAX`, `AVG` with SQL NULL semantics and checked overflow; `GROUP BY` (hash aggregation under the budget; streaming aggregation over an index in group order); `HAVING`; `DISTINCT` as grouping | 14A, 14B for sorted grouping | Differential coverage of NULL groups, empty input and overflow; hash aggregation memory charged per group; group-ordered index input uses O(1) group memory |
| 14D Joins | Inner and left outer joins; nested-loop join with index lookup on the inner side; hash join under the budget; join conditions on any columns, residual filters | 14A, 14C (shared hash tables) | Differential tests for 2–4 table joins including NULL join keys and outer-join padding; index nested-loop join on a PK/unique key at least as fast as N separate prepared lookups |
| 14E Statistics | Per-table row count; per-index distinct-key estimate and a fixed-size equi-depth histogram on the leading column; `ANALYZE` statement; statistics stored in the catalog with the existing descriptor format rules (new optional section, format-1 tables unaffected) | 14A | Statistics survive reopen and crash recovery (crash matrix extended); stale statistics never change results, only plans; `ANALYZE` on 1M rows completes in bounded memory |
| 14F Cardinality estimation and cost model | Selectivity for equality, ranges, conjunctions (independence assumption, documented); cost of scan, index scan (covering and non-covering, using the measured pool-miss cost), sort, aggregate and join; join order for up to ~6 tables by dynamic programming, greedy beyond | 14E | Planner picks the measured-faster plan on a benchmark suite of at least 20 queries with known best plans; no query regresses more than 10% against the rule planner on the existing `idxbench` workloads |
| 14G Pushdown and index selection | Predicate pushdown into scans and below joins; projection pushdown so covering scans apply under joins and aggregates; composite index selection by the cost model (prefix length, covering, order) | 14D, 14F | `EXPLAIN` shows pushed predicates; covering scans chosen under joins when they cover; differential suite passes |
| 14H `EXPLAIN` improvements | Estimated rows and cost per operator; chosen versus rejected access paths; `EXPLAIN ANALYZE` with actual rows, time and memory per operator | 14F | Output documented and stable enough for tests; `EXPLAIN ANALYZE` overhead under 5% on a 32-row range |
| 14I Memory-bounded execution, phase two | Optional spill of sort runs and hash partitions to temporary files under a byte budget, with cleanup on error and on cancellation | 14B–14D | Sort and hash join of a result 10× the budget complete; temporary files removed after success, error, cancellation and process restart |

`LIMIT`/`OFFSET` already exist; Phase 14 keeps their semantics and applies them after `ORDER BY`.

## 4. Correctness testing

- SQLite differential: extend the generator with `ORDER BY`, aggregates, `GROUP BY`/`HAVING`,
  `DISTINCT` and joins; compare ordered results exactly and unordered ones as multisets.
- Reference-model tests for each operator over random inputs, including NULLs, duplicates,
  empty inputs and budget boundaries.
- Plan-independence tests: the same query forced through every legal plan returns the same rows.
- Snapshot tests: long-running joins and aggregates see one snapshot while writers commit.
- Fuzzing: new targets for the parser and binder extensions and for operator trees.
- Crash matrix: statistics and any spill files across WAL, journal and tree cuts.

## 5. Performance benchmarks

- `sqlbench`/`idxbench` regressions (must stay within ±5%).
- New `joinbench` and `aggbench` with matched SQLite 3.55.0 counterparts: 2-table PK/FK join,
  3-table star join, `GROUP BY` on an indexed and a non-indexed column, top-k with and without
  an index, `COUNT(*)` over 1M rows.
- Planner benchmark: a fixed query suite with known best plans, scored by chosen-plan latency.
- Memory: peak heap per operator against the budget; spill throughput.

## 6. Out of scope for Phase 14

Window functions, subqueries beyond what join rewriting covers, `UNION`/`INTERSECT`, views,
parallel query execution, adaptive re-optimization, storage format changes, and any change to
the commit protocol.
