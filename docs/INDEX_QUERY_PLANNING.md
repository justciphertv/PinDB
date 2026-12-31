# Index Query Planning

> **Phase 14F:** these fixed rules are the plan for every statement whose tables have no
> statistics. When every table a statement reads has `ANALYZE` statistics, the planner compares
> estimated costs instead; see [COST_MODEL.md](COST_MODEL.md).

How PinSQL chooses between the primary key, secondary indexes and a full scan, how index-backed
plans execute, and how prepared statements stay correct when indexes change. Storage-level index
design is in INDEX_ARCHITECTURE.md and INDEX_KEY_ENCODING.md; DDL in SQL_DIALECT.md.

Without statistics the planner is a fixed rule set, not a cost model: it reads no statistics and never looks at
data. The cost-based planner (Phase 14F) is described in COST_MODEL.md.

## Access paths

`plan::AccessPath` (marked `#[non_exhaustive]`):

| Path | Chosen when | Reads |
| --- | --- | --- |
| `PointLookup` | Equality on every primary-key column | At most one row |
| `PrefixRange` | Equality on a leading primary-key prefix | Rows with that prefix |
| `Range` | Optional primary-key prefix plus a bound on the next key column | Rows between the bounds |
| `Index` | Equality on a leading prefix of a ready secondary index, plus an optional bound on its next column | Index entries in index order, each followed by its row |
| `FullScan` | Nothing above applies | Every row |

An `Index` path whose equalities cover every column of a unique index reads at most one row
(`AccessPath::is_unique_lookup`); EXPLAIN calls it a unique index lookup.

## Selection rules

1. The `WHERE` clause is split into its top-level `AND` conjuncts.
2. A conjunct is usable when it is `column op value` (either operand order), `op` is `=`, `<`,
   `<=`, `>` or `>=`, and the value is a non-NULL literal or a parameter of exactly the column's
   type. `<>`, `OR`, `NOT`, `IS [NOT] NULL`, arithmetic, column-to-column comparisons and
   comparisons with NULL are never usable; they stay in the residual filter.
3. The primary key and every ready secondary index each form a candidate: equalities on their
   leading columns in order, then one lower and one upper bound on the next column. A
   candidate that consumes nothing is dropped. When every bound on a side is a literal, the
   tightest is used (largest lower, smallest upper; on a tie the exclusive operator) and the
   others are consumed, since the range implies them: `id > 10 AND id > 100` scans from 100.
   If any bound on a side is a parameter, its value is unknown when planning, so every bound
   on that side is consumed: the first is the bound and the others are alternatives. At
   execution the executor evaluates them all and scans from the tightest, so
   `id > $1 AND id > $2` never scans rows the other bound excludes. A NULL among them selects
   no rows, as the comparison would. EXPLAIN lists the alternatives after the bound
   (`lower>[id: $1] lower>$2`, `age>=$1 age>0`). All bounds on one column have the
   column's own type (rule 2), so they can always be compared. An empty range such as
   `id >= 100 AND id < 50`, or contradictory parameter values, scans nothing and returns no
   rows.
4. The best candidate wins. Candidates are compared on these properties in order, and the
   first difference decides:
   1. reads at most one row;
   2. more equality columns;
   3. has a range bound;
   4. is the primary key (it needs no second lookup per row);
   5. is unique;
   6. has fewer columns;
   7. has the lower index id (the older index).
5. Every conjunct the chosen path did not consume stays in a residual `Filter`, in its original
   order.

The last tie-break makes the choice independent of catalog order. Examples, with
`by_name (name)` unique, `by_age (age)` and `by_age_name (age, name)`:

| `WHERE` | Path |
| --- | --- |
| `id = 1 AND name = 'x'` | `PointLookup` (single row, primary key wins the tie) |
| `name = $1` | unique `by_name` lookup |
| `age = 3` | `by_age` (fewer columns than `by_age_name`) |
| `age = 3 AND name > 'm'` | `by_age_name`, equality on `age`, range on `name` |
| `age = 3 AND name = 'x'` | `by_name` (single row beats two equalities) |
| `id > 1 AND age = 3` | `by_age` (an equality beats a range) |
| `age >= $1 AND age < $2` | `by_age` range |
| `age IS NULL`, `age <> 3`, `age = 1 OR age = 2` | `FullScan` |

`BETWEEN` is not part of the dialect. `col >= a AND col <= b` is the equivalent range.

### Why consumed conjuncts need no residual check

An index entry's components use the primary key's order-preserving encoding, and a conjunct is
only consumed when its value has the column's exact type, so storage key order is SQL order. An
equality or bound never matches NULL in storage, exactly as in SQL. Index entries are kept in
the same transaction as their rows, so every visible row has exactly one entry under its
current values.

REAL and DOUBLE columns cannot be indexed, and DESC index columns are rejected, until their
ordering semantics are designed.

## Execution

* Read snapshots use `ReadTable::scan_index`. Each entry's row is read from the same snapshot
  and passed to the row pipeline borrowed, so filters, projection, `OFFSET`/`LIMIT`, streaming
  visits and the borrowed visitor work unchanged, and a `LIMIT` stops the index scan early.
* Write transactions use `WriteTable::index_range`, which merges the transaction's own writes,
  in pages of at most 512 entries (or the transaction key limit); each page resumes after the
  last entry key. A transaction reads its own inserts, updates and deletes through the index.
* An entry without a visible row is reported as `Corrupt`; it would mean the index and table
  disagree.
* `UPDATE` targets read through an index are sorted back into primary-key order before the
  first write, so the choice of index never changes whether an `UPDATE` succeeds (writes are
  row-at-a-time and checked immediately). `DELETE` needs no reordering: it checks references
  once all of its rows are removed, so its outcome does not depend on the visiting order.
* Without `ORDER BY`, rows come back in the order of the access path: index order for index
  paths. See SQL_DIALECT.md.

## ORDER BY and sort elision

The planner adds a `Sort` (or, under `LIMIT`, a bounded `TopK`) only when the access path does
not already yield the requested order (`plan/order.rs`). A primary-key path yields primary-key
order; an index path yields index order, then primary-key order for a non-unique index. Columns
fixed by equality may appear anywhere among the keys. Each remaining key must be the next column
of that order, a bare column, ascending, with NULL first (or on a NOT NULL column). A path that
reads at most one row satisfies any order.

One rewrite is made: `ORDER BY` with `LIMIT` over a full scan, whose keys lead a secondary index,
reads that index from its start (`Index t_a []` in `EXPLAIN`) so the scan stops after `LIMIT`
rows. Without `LIMIT` the planner sorts in memory, because a full non-covering index scan reads
every row a second time. This is a fixed rule, not a cost decision.

## Aggregation strategy

`GROUP BY` runs as `OrderedAggregate` when the access path already delivers equal group values
together: every group expression is a bare column, and those columns (minus ones fixed by
equality) are the leading columns of the path's order in any arrangement. It holds one group at
a time. Otherwise it runs as `HashAggregate`, which holds every group. A full scan is read
through a secondary index instead when that index's leading columns are exactly the group
columns and it covers every column the query reads, so the scan reads index entries only.

## Joins

Joins form a left-deep tree in `FROM` order; tables are never reordered (`plan/join.rs`). Each
conjunct of `WHERE` and of an inner join's `ON` goes to the lowest place that keeps its meaning:
a conjunct over one table goes to that table's scan, where it can choose the access path, unless
that table is the right side of a LEFT JOIN; a `WHERE` conjunct that reads a LEFT JOIN's right
side stays in a filter above that join, since below it a removed row would become a padded one;
anything else goes to the join that brings in the last table it reads. A LEFT JOIN's own `ON`
conjuncts that read only its right table go to the right scan; the rest stay at that join.
Conjuncts are placed without regard to whether they can fail, so a conjunct on one table can run
before, and is not guarded by, a conjunct on another (SQL_DIALECT.md).

The strategy of each join is a fixed rule, in this order:

1. **Index nested loop** when the right table's access path, chosen by the rules above over its
   own conjuncts plus the join conditions with left columns read as per-row values, uses a left
   column in a key or bound. Each left row runs one point lookup, prefix, range or index scan.
   The probe copies out of each right row only the columns the statement reads above the join.
2. **Hash join** when the condition holds equalities between an expression of the left tables
   and one of the right table, of one type or two integer types. The right rows are read once
   into a hash table keyed by the right expressions.
3. **Nested loop** otherwise: the right rows are read once and every pair is tested.

Conjuncts the strategy does not enforce stay in the join's condition and are tested on every
candidate pair. On a read snapshot the left side streams; inside `BEGIN` an index nested loop
reads the left rows first ([query memory](QUERY_MEMORY.md)). A join keeps the order of its
first table, so when every `ORDER BY` key is a column of that table, that table's access path
can provide the order and the sort is skipped; any other `ORDER BY` sorts the join's result.

## Columns copied by operator scans

A scan under a sort, an aggregation or a join copies each row it passes up into owned values.
After planning a `SELECT`, the planner marks on every such scan the columns that the nodes above
read: the select list, `ORDER BY` keys, `GROUP BY` expressions and aggregate arguments, filters
over a join, join conditions, hash keys, and the left columns an index probe reads
(`plan/used.rs`). The scan leaves the other columns NULL instead of decoding and copying them.
Residual filters directly over a scan read the stored row first and need no column. `EXPLAIN`
does not show the marks. `UPDATE` and `DELETE` read whole rows.

## Covering scans

A `SELECT` through an index is *covering* when every column it projects or filters on is an
index column or a primary-key column. A covering scan answers from the index entries alone and
does not read the table row, which removes one row lookup per entry (and, when the table does
not fit in the page cache, one page miss per entry).

* The planner marks the access path covering after choosing it; covering never changes which
  path is chosen. `EXPLAIN` appends ` covering` to the scan line.
* Values are decoded from the entry's index components and primary-key suffix (or, for a unique
  entry without NULLs, its stored primary key) and passed to the row pipeline borrowed, exactly
  like row values.
* TEXT and BLOB components containing a NUL byte are stored escaped in the index key. An entry
  with an escaped component reads its row from the same snapshot instead, so results are
  identical either way.
* Write transactions get covering scans too: `WriteTable::index_range` pages already merge the
  transaction's own writes.
* `UPDATE` and `DELETE` never use covering scans, because they need the whole row.

## EXPLAIN

`EXPLAIN` before a `SELECT`, `INSERT`, `UPDATE` or `DELETE` returns one TEXT column, `plan`,
with one row per line of the plan. Children are indented two spaces. Nothing is executed.

```
EXPLAIN SELECT id FROM accounts WHERE balance > 10 AND balance <= $1 AND id <> 2 LIMIT 5

Limit count=5
  Project [id]
    Filter (id <> 2)
      Scan public.accounts Index by_balance [] balance>10 balance<=$1 covering
```

Scan lines name the path:

| Text | Meaning |
| --- | --- |
| `FullScan` | every row, primary-key order |
| `PointLookup [k: v]` | one row by full primary key |
| `PrefixRange [k: v]` | rows with a primary-key prefix |
| `Range lower>=[...] upper<[...]` | a primary-key range |
| `UniqueIndex name [c: v]` | a unique index; one row when every column is listed |
| `Index name [c: v] next>=x next<y` | equalities on the index prefix, then an optional range on the next column |
| `... covering` | index path answered from index entries without reading rows |
| `Join index_nested_loop` | inner join, one probe of the right scan per left row |
| `LeftJoin hash [l = r]` | LEFT JOIN through a hash table on the right keys |
| `Join nested_loop` | inner join testing every pair |

A join line has its left input, then its right input, indented under it. Conditions it tests
on each pair follow the strategy as ` on ...`. A right scan's key that reads the left row shows
as `outer.column` (qualified with its table when the left side is itself a join). Above the join,
columns are qualified with their table.

```
EXPLAIN SELECT o.id, c.name FROM o JOIN c ON c.id = o.cid WHERE o.amount > 900

Project [o.id AS id, c.name AS name]
  Join index_nested_loop
    Filter (amount > 900)
      Scan public.o FullScan
    Scan public.c PointLookup [id: outer.cid]
```

A `Filter` line holds the residual predicates. A prepared `EXPLAIN` is replanned whenever the
plan it shows could change, indexes included, and inside a transaction it shows the plan as
that transaction sees the schema.

### EXPLAIN COSTS (Phase 14H)

`EXPLAIN COSTS` prints the same lines, each followed by the planner's estimate for that node:
the rows it produces and the time to produce them all ([COST_MODEL.md](COST_MODEL.md)). The right
side of an index nested-loop join is estimated `per loop`, for one left row. When every table
has statistics, `Rejected:` lines follow, cheapest first: each plan the search compared and did
not choose, by what sets it apart (an access path, a join order, or the plan the rules would
give), with its estimate. When a table has no statistics, a last line names it.

```
EXPLAIN COSTS SELECT t.id, u.w FROM t JOIN u ON u.tid = t.id WHERE t.a = 7

Project [t.id AS id, u.w AS w]  (rows=10 cost=13.2us)
  Join index_nested_loop  (rows=10 cost=13.0us)
    Scan public.t Index t_a [a: 7] covering  (rows=9 cost=1.7us)
    Scan public.u Index u_tid [tid: outer.id]  (rows=1 per loop cost=1.2us)
Rejected: join order u, t  (rows=10 cost=219.9us)
```

### EXPLAIN ANALYZE (Phase 14H)

`EXPLAIN ANALYZE SELECT ...` runs the statement in the snapshot it would run in, discards its
rows, and adds to each line what the node did after its estimate:

| Text | Meaning |
| --- | --- |
| `rows=N` | rows the node passed up, over every run |
| `read=N` | for a scan, rows read from storage before any filter |
| `loops=N` | runs; for the right side of an index join, one per left row |
| `time=T` | the node's own time, without its inputs and without the nodes above |
| `time counted above` | the node ran inside the node above, whose time includes it |
| `memory=B` | the most statement memory the node held at once (sort buffers, hash tables) |
| `not run` | the plan never needed the node |

A last line gives the rows and the time of the whole run. A plain scan, filter, projection and
limit run as one fused pipeline, as they do outside `EXPLAIN ANALYZE`, so the root holds the
time and every row count is exact. Other plans run through the operator tree: rows reach a
parent by a call into it, so an operator's own time is its run minus the time spent in its
parent, measured on 1 row in 32 (and the first) and scaled; own times there are estimates,
row counts are exact. See SQL_EXECUTION.md for the cost of measuring.

## Prepared statements

A table's `SchemaStamp` includes an index section: id, uniqueness and columns of each ready
index, in id order. Index ids are never reused.

* `SELECT`, `UPDATE` and `DELETE` guard the whole stamp. `CREATE [UNIQUE] INDEX`, `DROP INDEX`,
  an index build finishing, or dropping and recreating an index under the same name all change
  it. The statement is then replanned automatically (`Revalidation::Rebound`). Index DDL cannot
  change parameters or result columns, so it never makes a statement fail.
* `INSERT` and `CREATE INDEX` ignore the index section: storage maintains every index on every
  write, and `CREATE INDEX` rechecks existence when it runs.
* Index changes on other tables invalidate nothing.
* Revalidation is always against the executing snapshot. An older snapshot replans to the
  indexes it can see; DDL inside a transaction is seen by that transaction only, and rollback
  restores the committed stamp.
* At execution the index is looked up by id in the snapshot's descriptor. If it is missing or
  not ready (which validation rules out), the statement fails with `SchemaChanged` and never
  reads a different index.

## Tests

* `crates/pinsql/src/plan/tests.rs`: the rules above, and a 4,000-case model property test over
  a table with a nullable indexed column and composite indexes. It checks that rows selected by
  the path, then filtered by the residual, are exactly the rows the whole predicate selects.
* `crates/pinsql/tests/index_query.rs`: invalidation by every index change, historical
  snapshots, DDL inside transactions and rollback, concurrent DDL between executions; a
  differential test running one random workload on two databases, one indexed, comparing
  every query in autocommit and inside open transactions, after failed statements are rolled
  back by their statement savepoint, after checkpoints and after a restart; snapshot visibility
  of index reads; UPDATE outcome independence from the access path.
