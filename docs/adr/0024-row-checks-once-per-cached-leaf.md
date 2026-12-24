# ADR 0024. A scan checks a cached leaf's rows once per row layout

Status: accepted (Dec 24, 2026). The owner chose "Check once per page" on Dec 24, 2026, after
being told that it changes when a damaged row is caught.

## Decision

Row decode checks every row it reads: its header, its null bitmap against the NOT NULL columns
and its variable-width offsets. A primary-key scan on a read snapshot now does that check once
per tree leaf and row layout. When a scan reaches a leaf it reads whole and finds it unmarked,
it checks every row of its table in the leaf with the full decode; if all pass, it marks the
leaf with the layout's mark and reads the rows through `RowLayout::decode_checked`, which builds
the same view without repeating the checks. A later scan under the same layout that finds the
mark reads the leaf the same way.

- Each `RowLayout` gets its own nonzero mark when it is built, so a leaf checked under one
  layout is checked again under any other, for example after a schema change.
- The mark lives on the decoded node. A snapshot's nodes never change; the two ways of taking
  a node for change (`own_node`, a staged store's `dirty_mut`) clear it. A plain copy, such as
  a reader's private copy, keeps it, since it holds the same bytes.
- A leaf that fails the check is not marked, so its rows go through the full decode and the
  fault is reported at the row it is in, as before.
- A visit that reads part of a leaf (the first and last leaves of a range) does not check or
  mark it, so a short range never decodes rows it does not return.
- Point reads, index fetches, write-transaction reads and Row Format 3 rows keep the per-read
  check.

## Why

The check was about 58 of the 444 instructions a repeated full scan spent per row, repeated for
pages already checked. `joinbench full_scan` did 11% less work and ran in 0.89 of its time.

## Consequences

- A damaged row is still refused, but a scan finds it when its leaf is first loaded and
  checked, not on every read. Bytes in memory that change after the check (a hardware fault)
  would no longer be caught by a later scan of the same cached leaf; the page checksum on load
  and `Database::verify` are unchanged.
- A decoded node is 8 bytes larger.
