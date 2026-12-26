# Cost-based planning (Phase 14F)

With [statistics](STATISTICS.md) on every table a statement reads, the planner compares the
estimated cost of several complete plans and keeps the cheapest. Without them, or when any table
lacks them, it follows the fixed rules of [INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md)
exactly as before. The cost model only chooses among plans the rule planner's operators can run,
so every candidate returns the same rows; only the order of rows that no `ORDER BY` fixes may
differ.

Code: `crates/pinsql/src/plan/cost.rs` (estimates), `plan/search.rs` (the search),
`plan/access.rs` (`Choice`, the candidate paths), `plan/join.rs` (strategy by cost).

## Estimates

`cost::estimate` walks a finished plan bottom up. For each node it estimates the rows it
produces, the time until its first row (`startup`: the work of blocking operators beneath) and
the time until its last (`total`), in nanoseconds of the machine the constants were measured on.

| Node | Rows | Cost |
| --- | --- | --- |
| `Scan` full | table rows | rows × `SCAN_ROW` |
| `Scan` point lookup | 1 (0 for a NULL key) | `SEEK` |
| `Scan` prefix or range on the primary key | rows of the equality prefix × fraction of the range | `SEEK` + rows × `SCAN_ROW` |
| `Scan` index | entries of the equality prefix × fraction of the range | `SEEK` + entries × (`INDEX_ENTRY`, plus `FETCH`, or `FETCH_IN_ORDER` when every column of a non-unique index is fixed, unless covering) |
| `Filter` | input × product of the predicates' selectivities | + input × predicates × `PREDICATE` |
| `Join` index nested loop | left × right per probe × condition | left + left × (right per probe) |
| `Join` hash | left × right / max(distinct of each key) × condition | left + right + right × `HASH_BUILD` + left × `HASH_PROBE`; the build is startup |
| `Join` nested loop | left × right × condition | left + right + pairs × `PREDICATE` |
| `Aggregate` | product of the group columns' distinct counts, at most the input | + input × `AGGREGATE_ROW`; a hash aggregate is blocking |
| `Sort` | input | + n × log2(n) × `SORT_STEP` (log2(k) for top-k); blocking |
| `Limit` | at most count | startup + (total − startup) × (count + offset) / input rows |
| `Project`, `Distinct` | input | + rows × `OUTPUT_ROW`, `HASH_BUILD` |

`Limit` is what makes an ordered read that stops early (an index read in `ORDER BY` order, or
a primary-key scan) cheaper than reading everything and sorting.

### Selectivity

The independence assumption: a conjunction keeps the product of its conjuncts' fractions.

* `column = literal`: the common value's row count, or the bucket's rows divided by its distinct
  values. `column = parameter`, or a per-probe value of a join: non-NULL rows / distinct values.
* `column < literal` and the other ranges: the histogram, interpolated inside the bucket for
  numbers. A parameter bound: one third per side.
* An equality prefix of the primary key or of an index: that key's own distinct count of the
  prefix (`KeyStatistics`), which captures correlated columns; a single literal uses the column's
  common values and histogram instead.
* `column = column` of two tables: 1 / max(distinct). `IS NULL`: the NULL fraction. `NOT`, `OR`:
  complement and inclusion-exclusion. Anything else: 0.25.

### Constants

Measured with `examples/planbench.rs --mode calibrate` on the 4-CPU cloud VM (provisional), 200,000
rows, everything cached (`benchmarks/raw/phase14f-cost-model/calibrate-200k.csv`):

| Constant | ns | Measured as |
| --- | --- | --- |
| `SCAN_ROW` | 45 | primary-key range, per row |
| `PREDICATE` | 25 | full scan with a filter minus the plain scan |
| `INDEX_ENTRY` | 110 | covered index range, per entry |
| `FETCH` | 500 | non-covering index equality minus `INDEX_ENTRY` (717 measured on scattered rows; 500 fits the suite better) |
| `FETCH_IN_ORDER` | 350 | the same when every index column is fixed, rows then come in key order |
| `SEEK` | 700 | point lookup |
| `HASH_PROBE`, `HASH_BUILD` | 150, 200 | hash join over a full scan |
| `AGGREGATE_ROW` | 130 | hash `GROUP BY` minus the scan |
| `SORT_STEP` | 100 | full sort of 200,000 rows / (n log2 n) |
| `OUTPUT_ROW`, `WRITE_ROW` | 20, 2,000 | estimates |

## The search

* **One table:** a path that reads at most one row (the whole primary key, or every column of a
  unique index, fixed by equality) is taken at once. Otherwise each candidate path is planned
  as a whole plan (`Choice::Candidate`) and costed: the rule candidates, the full scan, and,
  when the statement has `ORDER BY`, `GROUP BY`, `DISTINCT` or `LIMIT`, a full read of every
  index (for its order). Without those clauses the part of the plan above the scan is the same
  for every candidate, so a candidate whose cost as if covering exceeds another's cost as if not
  is skipped.
* **Inner and cross joins of up to 5 tables:** every order of the tables, as a left-deep tree.
  Inner `ON` conditions join `WHERE` (equivalent for inner joins) and every expression is
  renumbered to the new combined row, so projections, `ORDER BY` and grouping are unchanged.
  Each join builds the index nested loop (when the right path can read the left row) and the
  hash join (or nested loop) and keeps the cheaper; access paths inside joins are chosen by
  their own estimated cost. **More than 5 tables:** greedily, adding at each step the table that
  keeps the estimated cost of the prefix lowest. The proposal named dynamic programming up to 6
  tables; exhaustive search up to 5 finds the same optimum for this cost model.
* **Any `LEFT JOIN`:** the written order, with costed strategies and access paths.
* `UPDATE` and `DELETE` choose their access path by its own estimated cost.

`pinsql::plan::alternatives` and `PreparedStatement::plan_alternatives` list every plan the search
compared, with a label and its estimate, followed by the rule plan. They are for `EXPLAIN`, tests
and benchmarks.

## Results (cloud VM, provisional)

`planbench`, 200,000 rows, 24 queries with every alternative measured in 3 alternating rounds
(`benchmarks/raw/phase14f-cost-model/planbench-suite-200k.csv`): the chosen plan was the fastest
measured plan, within 10%, for **24 of 24** queries; no chosen plan was more than 10% slower than
the rule plan. Where the plans differ, the cost planner is 2x to 190x faster: a primary-key range
over an unselective index (62x), the more selective of two indexes (116x), a full scan over a
range covering most of an index (3x), the selective table of a join first (174x), and a hash join
over a 100-row table instead of 200,000 primary-key probes (2x).

`idxbench` (100,000 rows, 6 alternating rounds): with `--analyze 1` the cost planner picks the
same plans as the rules, and every read is within 3.3% of the rule planner (acceptance: 10%).
Without statistics, every read is within 3.1% of a7eb6cb. `sqlbench` against a7eb6cb, 8 rounds:
SQL paths within 4.2% (unprepared point read 1.042, the bind now looks up statistics); the typed
`relational_typed` range read is 1.04x to 1.08x across builds that only add code it does not call
(an A/A run of one binary spreads 2%), most likely code layout.

Planning time (`planbench --mode planning`): preparing a statement whose tables have statistics
takes 3 to 4 µs more than with the rules for one table (one to two plans), up to 15 µs with
`ORDER BY` or `GROUP BY` (four or five plans), and about 100 µs for a three-table join (six
orders). A statement that reads one row by key costs 0.5 µs more. Prepared statements pay this
once.

## Limits

* Correlation between columns of different indexes is not modelled; parameters get average
  selectivities.
* Constants describe an in-memory working set; on a cold cache `FETCH` and `SEEK` grow.
* Statements prepared before `ANALYZE` keep their plan until a schema change replans them.
