# ADR 0019. Clean-close record

Status: accepted by the owner on Dec 22, 2026. Default on.

## Decision

A clean `Database::shutdown()` writes an advisory sidecar file, `<tree path>.clean`, bound to the exact journal
record, WAL generation and position, tree length and root image that were durable at shutdown, and holding the
allocator's free list. The next open checks it against the files and, when everything matches, skips the
whole-file slot scan and tree validation. Any other open runs the full checks as before.
`TransactionConfig::verify_on_open = VerifyOnOpen::Always` keeps the old behavior, and `Database::verify()` runs
the full checks on demand. The specification is [CLEAN_CLOSE_RECORD.md](../research/CLEAN_CLOSE_RECORD.md).

This revises the conclusion of [STARTUP_OPTIMIZATION.md](../research/STARTUP_OPTIMIZATION.md) to keep both
integrity passes on every open: they still run after every unclean shutdown.

## Why

Clean open was 9.7 ms at 100k rows and 103 ms at 1M on the cloud VM, almost all of it the two passes, against
SQLite's 0.08 ms. With the record it is 0.2 to 0.3 ms at every size measured.

## Alternatives

- A single combined pass: no format, but measured at most 30 to 40% faster and still proportional to file size.
- Validation in the background after open: keeps the cost, moves it, and needs a rule for errors found later.
- A field in the journal: older builds reject unknown journal record lengths, so it would break downgrade.

## Consequences

- After a clean shutdown, a structurally wrong but checksum-valid tree, a leaked page or damage to pages nobody
  reads is found by `verify()` or the next unclean open, not at open time. Damaged pages still fail their reads.
- No existing format changes. Older builds ignore the file; their writes make it stale.
- Shutdown takes about 1 ms longer.
- With `reuse_wal_space` on, shutdown cuts the old log bytes behind the active WAL before writing the record, so
  those databases keep the fast path. (Until 2026-12-23 they lost it after their first reuse rotation.)
