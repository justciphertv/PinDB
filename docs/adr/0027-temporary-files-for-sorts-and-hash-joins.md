# ADR 0027. Sorts and hash joins write temporary files past a memory threshold

Status: accepted (Dec 26, 2026). Phase 14I, which the owner authorized with stages 14E to 14I on Dec 25, 2026.

## Decision

A full sort, and the right side of a hash join, hold rows in memory up to `Limits::spill_threshold_bytes` (default
128 MiB). Past it they write rows to temporary files: a sort as sorted runs it merges at the end, a hash join as 16
partitions per side by key hash (a Grace hash join), joined pair by pair. The joined rows of a spilled hash join pass
through the same spilling sort on (left row, output of that left row), so the output order is exactly the in-memory
join's.

Temporary files live in one directory per process, set with `pinsql::set_spill_directory`, by default `pinsql-spill`
in the system temporary directory, as SQLite's `temp_store_directory` is process-wide. A process writes into its own
subdirectory and holds a lock file there while it runs; its first spill removes the subdirectories whose lock it can
take. Every file is deleted when dropped. `Limits::max_spill_bytes` bounds what one statement writes.

No database file or log format changes: temporary files hold rows in a private encoding, are read only by the statement
that wrote them and never after a restart.

## Why

Before, a sort or hash join that did not fit in `max_result_bytes` failed with `LimitExceeded`. The proposal's
acceptance is a sort and a hash join of a result ten times the budget completing, and cleanup after success, error,
cancellation and restart.

* **Order is kept** because the planner drops `ORDER BY` when a join's first table already provides it (Phase 14G);
  a partitioned join that changed the order would return wrong results there. Restoring the order costs a sort of
  the join's output, only when the join spilled.
* **A per-process directory with a held lock** tells a live process's files from a dead one's with no process-id
  check, which has no portable safe API; `File::try_lock` succeeds only once the owner is gone.
* **Process-wide, not per session or per database:** a `Session` borrows a database handle that does not know its
  paths, and an embedded library's temporary directory is usually a process setting.

## Not done

Hash aggregation, `DISTINCT` and nested-loop joins still hold everything in memory, bounded by `max_result_bytes`.
