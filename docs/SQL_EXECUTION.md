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
