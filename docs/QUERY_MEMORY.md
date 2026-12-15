# PinSQL query memory

`Session::visit_prepared` takes a caller-supplied `max_row_bytes`. It charges one `Value` slot
per projected column plus the byte lengths of TEXT and BLOB values in the row. It returns
`LimitExceeded` before delivering a row that exceeds the budget. Concatenation checks the
combined payload before reserving it. Expression operands also face a per-value payload
limit. Several operands can be live at once during evaluation, up to the configured
expression depth.

Streaming keeps one output row and, inside a write transaction, one overlay page. Page
length is bounded by the lesser of 512 and the transaction's key limit. The caller owns
memory for rows it copies. Storage pages, snapshot history, catalog descriptors and
prepared statements use their existing budgets. The current byte meter covers projected
values and expression payloads.

## Statement budget

`Limits::max_result_bytes` (default 256 MiB) bounds the rows one statement holds:

- the rows a SELECT returns through `execute` or `execute_prepared`;
- the whole target rows an UPDATE or DELETE collects before it writes (the Halloween rule).

Each held row is charged its vector header, one `Value` slot per column and its TEXT and BLOB
bytes. Spare capacity from vector growth is not charged, so actual use can exceed the meter
by up to the size of the outer row vector's unused tail. A statement over budget returns
`LimitExceeded`. An autocommit write then commits nothing. Inside `BEGIN`, its savepoint
undoes it and the transaction stays usable. Row visits do not use this budget: they hold one
row at a time under their own `max_row_bytes`.

The dialect has no ORDER BY, GROUP BY, DISTINCT or JOIN, so there is no blocking operator
state to account for. Adding any of them requires charging its retained rows here.

[SQL execution](SQL_EXECUTION.md)
