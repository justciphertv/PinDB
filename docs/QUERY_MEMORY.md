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

`Session::visit_prepared_ref` charges the same budget but hands the callback borrowed
`ValueRef`s. Values that come straight from a stored column point into the row the scan is
on; computed values live in a per-statement buffer that is reused for each row. The borrow
ends when the callback returns, so a reference cannot outlive its row (the method's doctest
shows that keeping one does not compile).

## Measured peak heap

`pinprofile memory` runs one full SELECT of `id, name, balance` over the 100,000-row
`accounts` fixture after a warm-up run, and records the highest heap size above the starting
size with a counting allocator. Raw CSV: [benchmarks/raw/query-memory](../benchmarks/raw/query-memory/).

| Path | Rows | Peak heap | Allocations |
|---|---:|---:|---:|
| `execute_prepared` (owned result) | 100,000 | 14.0 MB | 200,023 |
| `visit_prepared` | 100,000 | 150 B | 100,004 |
| `visit_prepared_ref` | 100,000 | 57 B | 3 |
| `visit_prepared_ref`, `LIMIT 10` | 10 | 57 B | 3 |

Owned results grow with the result. Both visitors stay flat: `visit_prepared` allocates
and frees one TEXT value per row, and `visit_prepared_ref` allocates nothing per row. The
warm-up run leaves the scanned pages in the fixture's 16 MiB buffer pool, so the measured run
adds no page memory; a cold scan can add up to the pool budget on any path. Allocation
counts do not depend on the drive; this run used the USB HDD scratch directory.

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
