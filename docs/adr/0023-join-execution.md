# ADR 0023. Joins run in written order with fixed strategies, and stream on read snapshots

Status: accepted for Phase 14D (Dec 23, 2026). The owner authorized Phase 14 on Dec 23, 2026.

## Decision

PinSQL plans a join as a left-deep tree in `FROM` order and never reorders tables. Each join
gets one of three strategies by a fixed rule: an index nested loop when the right table's
access path can use a left column as a key or bound, a hash join when the condition has a
typed equality between the two sides, and a nested loop otherwise
([INDEX_QUERY_PLANNING.md](../INDEX_QUERY_PLANNING.md#joins)). Predicates go to the lowest
place that keeps their meaning, which for a LEFT JOIN keeps `WHERE` conjuncts on the right
table above the join.

On a read snapshot the index nested loop streams: the left side is scanned through one shared
handle on the snapshot (`&RelationalRead`) and each left row probes the right table at once
through a second handle on the same snapshot (`Store::shared_read`). Inside a write
transaction a scan holds the transaction for its whole visit, so the left rows are collected
under the statement budget first, as ADR 0022 expected for every join.

## Why

- Reordering needs cardinality estimates; Phase 14F brings those. The written order is
  predictable and is what `EXPLAIN` shows.
- A read snapshot is immutable and `RelationalRead` reads through `&self`, so two shared handles
  can be open at once. Streaming keeps an index nested loop's memory constant in the left side's
  size, and a `LIMIT` stops both scans early.
- Hash and nested-loop joins hold their right side, charged to the budget like any blocking
  operator, so a join never returns a partial result.

## Consequences

- Join output order, without `ORDER BY`, is the left table's order with each row's matches in
  the right side's order; SQLite may differ.
- Every scan under an operator, both sides of a join included, copies only the columns the
  statement reads above it (`plan/used.rs`).
- A badly written table order can choose a nested loop where SQLite would pick another order.
  Phase 14F and 14G (cost model, join ordering) are the place to change that.
