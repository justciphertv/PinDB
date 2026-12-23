# ADR 0022. Query operators are push-based

Status: accepted for Phase 14A (Dec 23, 2026). The owner authorized Phase 14 on Dec 23, 2026.

## Decision

PinSQL executes a SELECT plan as a tree of operators, one per plan node, that **push** rows to
their parent: `ops::produce(node, sink)` runs a node and calls `sink(row)` for each row it
produces, and a sink that needs no more rows answers `ControlFlow::Break`, which travels down to
the scan so it stops reading. Every operator of one execution shares an `ExecContext`: the
parameter values, one `MemoryMeter` that holds the statement's budget
(`Limits::max_result_bytes`), and a `CancelCheck` that looks at the session's `CancelToken`
every `CANCEL_CHECK_ROWS` (1,024) rows a scan reads.

The fused scan, filter, projection and limit pipeline of Phase 13.5 stays as the executor for
that plan shape. It is the same operator chain, specialized so that a projected column borrows
the scanned row instead of copying it. Any other plan runs through the operator tree. UPDATE and
DELETE collect their target rows through the operator tree.

## Why not pull-based

The Phase 14 proposal described a pull-based (`next()`) tree. `pincore` only offers visitor
scans whose rows borrow the snapshot for the duration of one callback
(`ReadTable::scan`, `with_row`, `scan_index`), and write transactions return pages of owned
rows. A pull-based scan operator would have to copy every row it reads into an owned buffer
before its parent could test it. Pushing lets a filter test the borrowed row and copy only the
rows that survive, and needs no change to `pincore`.

Pull-based execution would also let an index nested-loop join probe the inner table while the
outer scan is open. With push, the scan holds the store for the whole visit, so Phase 14D
materializes the outer rows under the statement budget before probing. (Phase 14D kept that only
for write transactions; on a read snapshot the join streams through two shared handles, see
[ADR 0023](0023-join-execution.md).)

## Consequences

- Operators that need memory beyond one row (sort, aggregation, hash tables, an outer join side)
  charge what they hold to the shared meter and fail with `LimitExceeded`, never with a partial
  result. Spilling to disk is Phase 14I.
- `ErrorKind::Cancelled` is new. A cancelled write statement is rolled back like any failed one.
- Prepared point reads and 32-row ranges did not move beyond noise (raw results in
  `benchmarks/raw/phase14a-operators/`).
