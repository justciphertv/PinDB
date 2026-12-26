# PinSQL execution

PinSQL runs through the relational transaction visible to the session. Autocommit SELECTs
use a read snapshot. SELECT inside BEGIN sees the write transaction's overlay. Mutations
and DDL continue to use the existing statement rollback and durable commit machinery.
[Architecture](SQL_ARCHITECTURE.md) · [Database lifecycle](DATABASE_LIFECYCLE.md)

## Row visits

`Session::visit_prepared` validates a prepared SELECT and visits each projected row through
a callback. The callback borrows the result columns and row values. It can copy values it
needs after the call or return `ControlFlow::Break` to stop. The return value is the number
of rows delivered, including any row whose callback stopped the visit.

A scan follows the plan's access path and preserves primary-key order. On read snapshots,
PinCore lends the row and only requested fields are decoded for expressions. Write
transactions read bounded pages of merged overlay rows. WHERE consumes only TRUE results.
OFFSET skips matching rows before projection. LIMIT ends the visit as soon as the requested
number is delivered.

Later errors can follow rows already delivered. An early stop leaves later rows unevaluated.
The owned `execute` and `execute_prepared` APIs run a SELECT through the same fused pipeline
and collect the rows, so LIMIT stops their scan too and rows past it are never evaluated. They
still return all rows or an error, never a partial result. Collected rows are charged against
`Limits::max_result_bytes` ([Query memory](QUERY_MEMORY.md)).
Row visits accept SELECT only. [Execution model decision](adr/0012-snapshot-row-visits.md)

## Operators, memory and cancellation

A SELECT plan runs as a tree of push-based operators, one per plan node
([decision](adr/0022-push-based-operator-tree.md)). A node hands each row it produces to its
parent, and a parent that needs no more rows stops the whole tree, so the scan reads nothing
further. A plain scan, residual filter, projection and limit run through the fused pipeline
described above; every other plan runs through the operator tree. Both give the same rows in the
same order.

A join node reads its right side once per left row (index nested loop), or holds it in a hash
table or a list (hash and nested-loop joins), and pushes each joined row to its parent. On a read
snapshot both sides read the same snapshot through two shared handles, so the left side streams.
When the right side is a primary-key point lookup there, the join opens the right table once and
probes it through `ReadTable::probe`, which remembers up to 64 leaves its reads visited and
searches only the one that covers a later key, instead of walking from the root for each left
row ([results](../benchmarks/raw/join-probe/README.md)).
The strategies and their choice are in [INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md#joins).

A primary-key scan or range reads its rows a leaf at a time (`RowCursor::visit_rows`): the tree
cursor hands out a leaf's rows in one loop and checks the range end once per leaf. A leaf the
scan reads whole has its rows checked once per row layout and is then marked, so later scans
skip the row check there ([ADR 0024](adr/0024-row-checks-once-per-cached-leaf.md)).

A scan's residual `WHERE` conjuncts are prepared once per execution (`exec/filter.rs`). A column
compared with a non-NULL literal or parameter, and a column tested with `IS [NOT] NULL`, are
checked against the borrowed scanned value; every other conjunct, and any row such a test cannot
decide, goes through the general evaluator, so rows and errors do not depend on which path ran.
The general evaluator compares two plain operands (columns, literals, parameters) without
copying them.

Every operator of one statement shares one memory meter, which starts at
`Limits::max_result_bytes`. An operator that holds rows (collected results, UPDATE and DELETE
targets, sort buffers, aggregation and DISTINCT tables, and the held side of a join) charges
them there and fails with `LimitExceeded` once the budget is spent. It never returns a partial result.

`Session::set_cancel_token` makes a session watch a `CancelToken`. Calling `cancel` on any clone
of the token, from any thread, stops the running statement with `ErrorKind::Cancelled`, and every
later statement until `reset`, except `COMMIT` and `ROLLBACK`. A statement is refused before it
starts, so inserts, DDL and primary-key lookups that never reach a scan are cancelled too. Scans look at the token every `CANCEL_CHECK_ROWS` (1,024) rows,
so a full scan stops within the time it takes to read that many rows: 0.26 ms at worst on the
cloud VM for a 1M-row table (`examples/cancelbench.rs`). A cancelled write statement leaves no
effects, and inside `BEGIN` the transaction stays open, as after any failed statement. A row
visit that is cancelled may already have delivered rows, as after any later error.

## EXPLAIN ANALYZE

`EXPLAIN ANALYZE` (format in INDEX_QUERY_PLANNING.md) runs the `SELECT` as a plain execution
would and discards its rows. A plan the fused pipeline runs is measured there: the pipeline
counts rows read and kept through a generic hook that compiles to nothing for ordinary
statements, and the whole run is timed once. Other plans run through the operator tree with a
profile in the execution context: each operator's runs are timed, one call into its parent in 32
is timed and scaled to estimate the time spent above it, memory charges go to the operator
running at the time, and scans read inside another operator (a fused filter, a top-k, an index
join's right side) count their rows and runs. The root's rows and time come from the caller.

Measuring cost, `planbench --mode explain` (cloud VM, provisional,
`benchmarks/raw/phase14h-explain/`): the measured run of a 32-row read is 0% to 4.6% slower than
the same run unmeasured (an A/A run spreads under 1.5%). The whole `EXPLAIN ANALYZE` statement,
with planning checks and the text it returns, takes 1.5x to 2x the plain statement's time.
