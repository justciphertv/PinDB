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
values and expression payloads. Whole-statement accounting for owned results and blocking
operators remains open.

[SQL execution](SQL_EXECUTION.md)
