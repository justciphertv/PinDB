# ADR 0026. Reads load pages with lighter checks

Status: accepted (Dec 24, 2026). The owner chose "Lighter page checks" on Dec 24, 2026, after being told that damaged
pages would be caught later, not when a read loads them.

## Decision

A read snapshot that loads a tree page checks its checksum, page header, node header, slot directory, that every record
lies inside the page, and every record's format (key length, value size, child reference). It no longer checks that
records are disjoint, that free space is zero, or that keys are strictly increasing.

- Every path that changes a page reads it with the full decoder, which keeps all the checks: commit staging
  and the check of the root page at open.
- `Database::verify`, and the whole-file checks an open runs after an unclean shutdown, keep all the checks.
- Every change that places a record (an insert, a separator insert or update, building a node from records, a merge)
  checks that its key is strictly between its neighbours', so the tree cannot write a node with keys out of order.
- `TransactionConfig::check_pages_on_read` (off by default) makes reads run the full decoder again, for files from a
  source that is not trusted.

No file or log format changes.

## What this changes

A page with a valid checksum but a damaged layout can only come from a bug that wrote it, or from someone who rewrote
the file and its checksum. Before, a read refused such a page the moment it loaded it. Now a read uses it: every byte it
returns still comes from inside the page, but records that overlap can return mixed-up bytes (which the row checks on
each read usually refuse), and keys out of order can make a lookup miss a row that is there instead of reporting
damage. The damage is still refused by the next write that touches the page, by `verify`, and by an open after an
unclean shutdown.

## Why

At 1M rows with a 16 MiB cache most reads load a page, and the key-order and layout checks were the largest part of a
load. Point reads ran at 0.86 of their time, unique-index reads 0.87 and prefix reads 0.79 (cloud VM, provisional; [raw
results](../../benchmarks/raw/lighter-read-checks/README.md)). They are still behind SQLite (0.60 to 0.80 of its speed).
