# Runtime consolidation of parameter range bounds (Stage 4)

`WHERE id > $1 AND id > $2` used the first bound as the range and kept the second as a
residual filter, so the scan could read rows the second bound excludes. Every bound on a side
is now consumed; the executor evaluates them and scans from the tightest (NULL selects
nothing; an equal value prefers the exclusive bound). Applies to primary-key ranges (last
tuple element) and secondary-index ranges.

Verification:

- `cargo test -p pinsql --test index_query parameter_bounds_pick_the_tightest_at_execution`:
  5 statement shapes (primary key, single-column index, composite index after an equality,
  mixed literal and parameter bounds), 300 parameter sets each with equal values, contradictory
  ranges and NULLs, one prepared statement reused per shape; results equal an unindexed copy
  with every bound as a filter, 1,500 of 1,500.
- Planner property tests (`access_path_plus_residual_selects_the_same_rows_as_the_predicate`
  and the index variant, 4,000 generated clauses each) model alternatives as enforced bounds.
- SQLite differential (`sqldiff` seeds 1–5 × 3,000 statements, base and indexed profiles,
  Python sqlite3 3.40.1): all match (`base-*.txt`, `indexed-*.txt`). The generator emits
  literal SQL, so this is a regression check on literal multi-bound plans; parameter values
  are covered by the unindexed-copy differential above.

API note: `PlanNode::Scan::access` is now `Box<AccessPath>`, and `IndexBound` / `KeyBound`
have an `alternatives` field.
