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
| `execute_prepared` (owned result) | 100,000 | 11.0 MB | 100,098 |
| `visit_prepared` | 100,000 | 150 B | 100,004 |
| `visit_prepared_ref` | 100,000 | 57 B | 3 |
| `visit_prepared_ref`, `LIMIT 10` | 10 | 57 B | 3 |

Before Phase 12G the owned result peaked at 14.0 MB with 200,023 allocations (one row vector
and one TEXT value per row); the contiguous layout below removes the row vectors. Owned results
grow with the result. Both visitors stay flat: `visit_prepared` allocates
and frees one TEXT value per row, and `visit_prepared_ref` allocates nothing per row. The
warm-up run leaves the scanned pages in the fixture's 16 MiB buffer pool, so the measured run
adds no page memory; a cold scan can add up to the pool budget on any path. Allocation
counts do not depend on the drive; this run used the USB HDD scratch directory.

## Statement budget

`Limits::max_result_bytes` (default 256 MiB) bounds the rows one statement holds:

- the rows a SELECT returns through `execute` or `execute_prepared`;
- the whole target rows an UPDATE or DELETE collects before it writes (the Halloween rule).

Each held row is charged a vector header, one `Value` slot per column and its TEXT and BLOB
bytes. SELECT rows no longer have their own vector (see below), so for them the header charge
is a conservative allowance that covers chunk slack; the limit's behavior did not change.
Spare capacity is not charged otherwise: a SELECT result can hold one partly filled chunk
beyond the meter, and UPDATE/DELETE target lists the unused tail of their outer vector. A statement over budget returns
`LimitExceeded`. An autocommit write then commits nothing. Inside `BEGIN`, its savepoint
undoes it and the transaction stays usable. Row visits do not use this budget: they hold one
row at a time under their own `max_row_bytes`.

## Result layout (Phase 12G)

`QueryResult::Select { rows }` is a [`Rows`] value instead of `Vec<Vec<Value>>`. Rows are packed
`width` values at a time into chunks of up to 4,000 `Value` slots (125 KiB with today's
32-byte `Value`). The first chunk starts at four rows and doubles until full, later chunks
are allocated full, and no chunk is ever copied on growth. A result therefore makes one
allocation per chunk instead of one per row, drops with one deallocation per chunk, and holds
at most one partly filled chunk of slack. TEXT and BLOB payloads are still owned per value.

API: `rows.len()`, `rows.width()`, `rows.get(i)` / `rows[i]` (a `&[Value]` slice),
`rows.first()`, `for row in &rows` (slices), `for row in rows` (owned `Vec<Value>` per row),
`rows.to_vecs()` / `into_vecs()` for the old shape, `Rows::from_rows`, and comparison with
`Vec<Vec<Value>>`. `rows.len()`, `rows[i][j]` and `for row in &rows` work unchanged; code that
called `Vec` methods such as `as_slice()`, or needs `Vec<Vec<Value>>`, calls `into_vecs()`.

Measured with `pinprofile results` (raw data and full table:
[sql-contiguous-rows](../benchmarks/raw/sql-contiguous-rows/)), call plus iteration plus drop,
median of three alternating rounds:

| Shape | 32 rows | 1,024 rows | 100,000 rows | Allocations at 1,024 rows |
|---|---:|---:|---:|---:|
| narrow, Windows | -29% | -39% | -45% | 1,040 → 17 |
| narrow, Linux | -10% | -24% | -11% | |
| nullable, Windows | -17% | -29% | -42% | 1,724 → 701 |
| nullable, Linux | -6% | -9% | +12% | |
| texts, Windows | -9% | -14% | -7% | 3,089 → 2,066 |
| texts, Linux | -1% | +1% | -17% | |
| blobs, Windows | -12% | -18% | -31% | 2,064 → 1,041 |
| blobs, Linux | -11% | +6% | +19% | |
| wide (16 cols), Windows | -10% | -12% | +16% (noisy; -13% in the sweep) | 1,054 → 34 |
| wide (16 cols), Linux | +0% | +1% | -3% | |

Dropping a 1,024-row narrow result fell from 24 µs to 1.3 µs on Windows. Peak heap for
100,000-row results fell 6–33% (narrow 9.5 → 6.4 MB). Medium wide results can peak higher
(1,024 wide rows: 549 → 641 KB) because the last chunk is allocated full.

Two layouts were rejected first. A single growing vector copied itself on growth and was 15–50%
slower for wide 10,000–100,000-row results, with up to 1.5× peak memory. 8,192-value chunks
(256 KiB) were fastest on Windows but cross glibc's 128 KiB mmap threshold: equal-size chunks
are then mapped and unmapped for every result. 4,000 values stay below it.

**glibc caveat.** On Linux with default malloc settings, results of roughly 10,000 rows or more
can be slower than the old layout (blobs 10,000 rows +36%, wide 10,000 +35%, nullable 100,000
+12% in the final run). When such a result is dropped, glibc coalesces the freed chunks at the
top of the heap and returns them to the OS; the next query faults the pages back in. Small
per-row blocks stayed in glibc's caches and avoided this. With `MALLOC_TRIM_THRESHOLD_` and
`MALLOC_MMAP_THRESHOLD_` raised, the chunked layout was faster than the old one in every
measured case (-9% to -28%). Applications that repeatedly materialize large results on glibc can
set those tunables (or `GLIBC_TUNABLES=glibc.malloc.trim_threshold=…`), use another global
allocator, or stream with `visit_prepared_ref`. The Windows heap did not show the effect.

The dialect has no ORDER BY, GROUP BY, DISTINCT or JOIN, so there is no blocking operator
state to account for. Adding any of them requires charging its retained rows here.

[`Rows`]: ../crates/pinsql/src/exec/rows.rs

[SQL execution](SQL_EXECUTION.md)
