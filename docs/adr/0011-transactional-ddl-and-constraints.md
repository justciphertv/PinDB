# ADR 0011 — Snapshot-visible schema and constraints

**Status** Accepted for Phase 10.

Persist DDL using the shared transaction overlay. Validate descriptor dependencies alongside write-set keys at the commit coordinator. Preserve first-committer-wins conflicts on exact row and name keys. Use table IDs for namespace ownership and retire dropped rows in bounded transactions.

Reject table-wide mutation guards because each row writer would contend on the same written key. A read-validation dependency allows independent row writers while detecting stale metadata. Reject eager row rewrites for add-column because append-only layouts and constant defaults preserve compatibility without a multi-page migration. General constraints across several records need an explicit enforcement design.
