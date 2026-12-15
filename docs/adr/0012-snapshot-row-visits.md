# ADR 0012. Stream SELECT rows within the executing snapshot

PinSQL already has a handwritten compiler, primary-key access rules, and an owned result
executor. Keep the borrowed point-lookup path for simple OLTP projections and add scoped row
visits for larger SELECTs. A typed scan plan chooses point, prefix, range or full access.
The streaming interpreter fuses the filter, projection and row count operators so those
stages need one pass over the rows.

A pull iterator maps naturally to PinCore's lending read cursor. An owned SQL iterator
that stores both the transaction and its borrowing cursor would introduce self-referential
state. Keep both on the execution stack and lend result values to a visitor. The same code
can visit a transaction's own pending writes using the existing paged overlay scan.
A caller stops by returning `ControlFlow::Break`, which releases an autocommit snapshot.

A vectorized pipeline could improve throughput for batches of rows with the same layout.
The current typed point benchmark and single-row operators provide no measured reason
to route these workloads through a batch buffer. Batch processing remains open for
sort, aggregation and join workloads with representative measurements.

The existing owned execution API retains its statement-level error and materialization
behavior. In a row visit, validation precedes delivery and row errors occur as rows are
consumed. An explicit per-row budget bounds projection slots and value payloads. Future
blocking operators need separate accounting for retained rows and operator state.

Amendment (2026-12-15): owned SELECT execution now reuses the fused visit pipeline and
collects its rows under `Limits::max_result_bytes`. It still returns all rows or an error, but
rows past LIMIT are no longer evaluated. UPDATE and DELETE target rows share that budget.

[SQL execution](../SQL_EXECUTION.md) · [Query memory](../QUERY_MEMORY.md)
