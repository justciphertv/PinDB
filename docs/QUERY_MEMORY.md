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

## Result columns (Phase 13.5, `62e6aa8`)

`QueryResult::Select { columns, .. }` is `Arc<[ResultColumn]>` instead of `Vec<ResultColumn>`.
A prepared statement builds its column list once and every execution shares it, so an
execution no longer clones each column name (width + 1 allocations per query). An unprepared
`execute` builds a fresh `Arc` per call, so its allocations are unchanged.

This is a public field type change (source-breaking for some callers):

| Caller code | Status |
|---|---|
| `columns.len()`, `columns[i]`, `columns.iter()`, `&columns[..]` | Unchanged: `Arc<[T]>` dereferences to `[T]` |
| Passing `&columns` where `&[ResultColumn]` is expected | Write `&*columns` or `&columns[..]` |
| Needing an owned, mutable `Vec<ResultColumn>` (`push`, `sort`, by-value `into_iter`) | Call `columns.to_vec()`; it copies the names once |
| Comparing with a `Vec<ResultColumn>` | Compare slices: `*columns == *expected` |
| Building a `QueryResult::Select` in tests | `columns: vec![..].into()` |

`ResultColumn` and `Rows` are unchanged. The shared list holds only names and types, never row
values, and is immutable, so sharing it across results and threads exposes nothing from one
execution to another. A result keeps the `Arc` alive after its prepared statement is dropped;
the list is freed when the last holder goes.

Inside row visits (`visit_prepared`, `visit_prepared_ref`), a primary-key point lookup now lends
the stored row to the callback instead of copying it: streamed point reads fell from 20.3 to
1.0 allocations per query. There is no API change; borrowed values were already scoped to the
callback.

## Result layout (Phase 12G)

`QueryResult::Select { rows }` is a [`Rows`] value instead of `Vec<Vec<Value>>`. Rows are packed
`width` values at a time into chunks of up to 4,000 `Value` slots (125 KiB with today's
32-byte `Value`). The first chunk starts at four rows and doubles until full, later chunks
are allocated full, and no chunk is ever copied on growth. A result therefore makes one
allocation per chunk instead of one per row, drops with one deallocation per chunk, and holds
at most one partly filled chunk of slack. TEXT and BLOB payloads are still owned per value.

Since Jan 1, 2027 ([ADR 0036](adr/0036-shared-result-payloads.md)) a chunk holds 16-byte cells
instead of `Value`s (4,000 cells, 62.5 KiB). A cell holds no heap data: every TEXT and BLOB
payload of a result is appended to a few shared buffers that only grow (512 bytes first,
doubling to 1 MiB; a longer value gets a buffer of its own), so a result of 32 rows with a name
each makes one payload allocation instead of 32 and drops without freeing any value.

API: `rows.len()`, `rows.width()`, `rows.get(i)` and `rows.first()` (a `RowView`, whose
`get(j)` and `iter()` give `ValueRef`s borrowed from the result), `for row in &rows` (views),
`for row in rows` (owned `Vec<Value>` per row), `rows.to_vecs()` / `into_vecs()` and
`RowView::to_vec()` for owned values, `Rows::from_rows`, and comparison with `Vec<Vec<Value>>`
(a `RowView` compares with `[Value]` and `Vec<Value>`). Indexing (`rows[i][j]`) is gone, since a
row no longer is a `[Value]` slice.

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

**glibc caveat (Phase 12G), now mitigated.** On Linux with default malloc settings, results of
roughly 10,000 rows or more were slower than the old layout (blobs 10,000 rows +36%, wide 10,000
+35%, nullable 100,000 +12% in the 12G run). When such a result is dropped, glibc coalesces the
freed chunks at the top of the heap and returns them to the OS; the next query faults the pages
back in. The result-chunk cache below removes that regression on the measured workloads.

## Result-chunk cache (Phase 12 stabilization)

When a materialized result is dropped, its full chunks (exactly 4,000 slots, 125 KiB) are
emptied and up to four of them stay on the dropping thread for the next result to reuse. Cells
hold no heap data, so a cached chunk holds no values, page guards, snapshots or database handles.
A small result's first chunk starts at four rows and doubles. Since Jan 1, 2027 a thread also
keeps one such first chunk when a dropped result had only that chunk and it holds at most 512
cells (8 KiB), and one emptied text buffer of at most 16 KiB from a result that had only one;
the thread's next result starts in them when they are large enough. They count 8 KiB and
16 KiB against the per-process bound (on top of the per-thread chunk bound) and are freed with
the thread's other chunks. On the 100,000-row `sqlbench` fixture the small chunk alone made
prepared 32-row range reads 3 to 4% faster (7.93 to 7.58 us, eight alternating rounds, cloud
VM); see ADR 0036 for the shared payload buffers.

| Bound | Default | Setting |
|---|---:|---|
| Chunks per thread | 4 | [`MAX_THREAD_CHUNKS`], fixed |
| Bytes per thread (allocation capacity) | 512 KiB | `Limits::result_cache_thread_bytes` |
| Bytes per process (allocation capacity) | 16 MiB | `Limits::result_cache_process_bytes` |

Either limit at zero (or below one chunk) disables the cache for results built by that session;
those results never touch thread-local state. The bounds count allocation capacity, not
logical result size. The process total is one atomic counter, updated once per cached or reused
chunk, never per row. `pinsql::exec::trim_result_cache()` frees the calling thread's chunks at
once and makes every other thread free its chunks on its next cache access;
`result_cache_retained_bytes()` reports the process total. A thread's chunks are freed when the
thread exits. `Limits::max_result_bytes` is unchanged: a reused chunk has exactly the capacity a
new one would have.

Thread-local storage was chosen over a database-scoped pool. A pool needs a lock or a lock-free
queue on every chunk handoff and a reference from each result back to its database, so that
results can be dropped after the session; a thread-local cache needs neither, and the atomic
counter provides the process-wide bound. A hybrid (thread-local first, shared overflow) would
retain more memory to help only threads that drop large results without building one. The
evidence below did not show a case that needed it.

Measured against `1977d6c` (one `Vec` per row), `ae8674c` (12G chunks, no cache), and the
cache build with the cache on and off. Raw data and scripts:
[phase12-stabilization](../benchmarks/raw/phase12-stabilization/).

**Linux, one thread** (boxd VM, glibc, `pinprofile results`, call plus iteration plus drop,
median of three alternating rounds, ns/op):

| Result | Original | 12G | 12G + cache | Cache off |
|---|---:|---:|---:|---:|
| blobs, 10,000 rows | 2.40 M | 3.71 M (+54%) | 2.28 M (-5%) | 2.42 M |
| wide, 10,000 rows | 4.94 M | 6.98 M (+41%) | 4.70 M (-5%) | 7.06 M |
| narrow, 100,000 rows | 11.7 M | 13.6 M (+16%) | 10.7 M (-8%) | 13.3 M |
| nullable, 100,000 rows | 16.1 M | 19.1 M (+19%) | 13.5 M (-16%) | 16.7 M |
| blobs, 100,000 rows | 33.7 M | 39.7 M (+18%) | 25.7 M (-24%) | 40.3 M |
| wide, 100,000 rows | 78.5 M | 71.8 M (-9%) | 48.7 M (-38%) | 71.6 M |

Percentages compare with the original layout. Turning the cache off restores the 12G behavior
within run-to-run noise (blobs 10,000 rows is the noisiest cell). Results of 1–1,024 rows do not
use the cache and moved within noise (±10% on cells of 2–200 µs).

**Linux, 1–64 workers** (`pinprofile workers`, each worker on its own session, 1 s per cell,
two rounds). Worker threads use glibc's per-thread arenas, which did not show the 12G
regression: the 12G layout was already 2–200% faster than the original at every result size
from 10,000 rows up, because one allocation per row contends on the allocator. The cache added
up to +61% on wide 100,000-row results (1–8 workers), +19–29% on blobs 10,000 rows (4–16
workers) and +28–39% on texts 100,000 rows (16–32 workers). Some cells were lower than 12G
(nullable 100,000 rows at 16–64 workers, −11% to −27%), but the same binary with the cache off
was lower by a similar amount (−17% to −22%), so those differences are not caused by the cache.
On this 4-vCPU VM the cache-off-versus-12G spread across all cells is about ±20%, which bounds
what the multi-worker runs can resolve. With one million rows (narrow and nullable, 1–8
workers), the cache was −10% to +25% against 12G and +8% to +250% against the original.

**Windows NVMe.** The Windows heap did not show the 12G regression. The cache was neutral to
positive on one thread (blobs 10,000 rows −19%, wide 10,000 rows −10% against 12G; other cells
within noise). With 1–64 workers (one round, results of 1,024 rows or more) the 12G layout
ranged from −14% to +247% against the original (mostly +25% to +247%); the cache moved cells by
−19% to +71% against 12G and the same binary with the cache off by −22% to +69%, so this run
cannot separate the cache from noise there.

**Point reads.** Unchanged: single-row results bypass the cache. See the paired single-row
analysis and the `sqlbench` check in [SQL benchmarks](SQL_BENCHMARKS.md#phase-12-stabilization-2026-12-16).

**Retained memory.** The cache itself holds at most 512 KiB per thread and 16 MiB per process
(measured maximum: 16,768,000 bytes with 64 workers, under the 16,777,216-byte bound). Peak
resident memory with the cache was at or below the 12G build's, or within 3% of it, in every
multi-worker cell but one (wide 100,000 rows, 8 workers: +12%). One effect is not visible in those numbers: on glibc, the speedup comes from a cached
chunk near the top of the heap keeping glibc from returning the freed memory below it to the
OS. Resident memory after large queries on one thread therefore stays near the largest
result's footprint, as it did before 12G, instead of dropping:

| After repeated queries (Linux, one thread) | Original | 12G + cache | Cache off |
|---|---:|---:|---:|
| narrow, 100,000 rows | 58.3 MB | 54.3 MB | 48.2 MB |
| wide, 100,000 rows | 117.9 MB | 114.9 MB | 65.3 MB |
| blobs, 100,000 rows | 158.6 MB | 154.9 MB | 154.9 MB |

That memory is bounded by the largest result the thread built (itself bounded by
`max_result_bytes`) and is reused by the next result, but it is held by the allocator, not by
the cache, so the cache's byte limits do not count it. Applications that need resident memory
to fall after large queries can set the cache limits to zero, call `trim_result_cache()` after
the work, or stream with `visit_prepared_ref`.

Blocking operators charge what they hold to the same statement budget (`max_result_bytes`),
through one per-statement meter that the collected result shares
([SQL_EXECUTION.md](SQL_EXECUTION.md#operators-memory-and-cancellation)). A full `ORDER BY` sort
holds every input row and its key values; past `Limits::spill_threshold_bytes` (default 128 MiB)
it writes them to temporary files in sorted runs and merges the runs (Phase 14I,
[SQL_EXECUTION.md](SQL_EXECUTION.md#spilling-to-temporary-files)), and without a spill directory it
fails with `LimitExceeded` when they do not fit; it never returns a partial result. Under `LIMIT`, the sort keeps at most `2 * (count + offset)`
rows (at least 64) and releases the rest, so its memory does not grow with the input. Once it
has cut the buffer, a row whose keys sort after every kept row is dropped before it is copied.
`HashAggregate` charges each group when it first appears (its key encoding, its values and its
aggregate states, plus 64 bytes of table overhead), each value a `DISTINCT` aggregate
remembers, and the TEXT or BLOB bytes of the value each `MIN` or `MAX` keeps (a replaced value
is released). `OrderedAggregate` holds one group and releases it once emitted. `SELECT DISTINCT`
charges each distinct row it remembers.

Joins charge the side they hold, and each join charges the slots of the one combined row it
builds, as wide as every table joined so far. A hash join charges every right row and its key encoding (plus
64 bytes per entry) before it reads the first left row, and past the spill threshold partitions
both sides to temporary files instead; a nested-loop join charges every right
row. An index nested loop on a read snapshot holds nothing: each left row is probed as it
arrives, through a second handle on the same snapshot. Inside `BEGIN` the transaction cannot be
probed while one of its own scans is open, so the index nested loop first collects the left
rows, charged like a sort's input, then probes. A statement that does not fit fails with
`LimitExceeded` and returns no partial result.

[`Rows`]: ../crates/pinsql/src/exec/rows.rs
[`MAX_THREAD_CHUNKS`]: ../crates/pinsql/src/exec/chunk_cache.rs

[SQL execution](SQL_EXECUTION.md)
