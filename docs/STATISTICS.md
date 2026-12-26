# Planner statistics (Phase 14E)

`ANALYZE` gathers the statistics the cost-based planner ([COST_MODEL.md](COST_MODEL.md)) reads.
Without them the planner follows its fixed rules ([INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md)),
exactly as before Phase 14E.

## Statement

```sql
ANALYZE;              -- every table in every schema
ANALYZE orders;       -- one table (schema public)
ANALYZE sales.orders;
```

`ANALYZE` returns `QueryResult::Ddl`. It runs outside any transaction and is refused inside
`BEGIN` (`ErrorKind::Transaction`), because it writes nothing that a rollback could undo. Each
table is read from its own fresh read snapshot, so writers are never blocked. It honors the
session's cancel token, checked every 1,024 rows; a cancelled `ANALYZE` keeps the statistics a
table had before. The Rust API is `RelationalDatabase::analyze(schema, table, cancelled)`,
`RelationalRead::statistics(&Table)`, `RelationalWrite::statistics(&Table)` and
`RelationalDatabase::forget_statistics(TableId)`.

## What is gathered

One pass over the table's rows, in primary-key order:

| Statistic | How | Accuracy |
| --- | --- | --- |
| Row count | counted | exact for the snapshot |
| NULLs per column | counted | exact |
| Distinct non-NULL values per column | HyperLogLog, 2,048 one-byte registers, with linear counting for small counts | about 2% (test: under 6% from 1 to 1M values) |
| Most common values per column (up to 16) | sample of 2,048 values (reservoir, fixed seed) | sampling error |
| Equi-depth histogram per column (up to 64 buckets) over the values that are not common | same sample | sampling error |
| Minimum and maximum non-NULL value per column (14G); the first histogram bucket starts at the minimum | compared with every row | exact (TEXT and BLOB cut to 64 bytes) |
| Distinct values of each leading prefix of the primary key | compared with the previous row | exact |
| Distinct values of each leading prefix of every ready index, and the rows where the prefix has no NULL | HyperLogLog of the combined values | about 2% |

TEXT and BLOB values are cut to 64 bytes in the sample, so very long values that share their
first 64 bytes count as one in the histogram. The same table gives the same statistics
every time: the sample's random numbers come from a fixed seed.

Memory does not grow with the table: at most 32 columns times (2,048 sampled values of at most
64 bytes, plus a 2 KiB sketch) and one 2 KiB sketch per index prefix (at most 16 indexes of 16
columns), about 5.5 MiB in the worst case and well under 1 MiB for usual tables.

## Where statistics live

Statistics are held in memory by the `RelationalDatabase` handle (shared by its clones and
every transaction of it). Nothing is written to the database file, the WAL or the journal, so
there is no format change and no recovery rule: a reopened database has no statistics until
`ANALYZE` runs again. The owner chose this on Dec 25, 2026 (see "Persistence" below).

A table's statistics are used only while its column definitions are the ones they were gathered
for: adding a column, for example, makes the planner ignore them until the next `ANALYZE`.
Index statistics are kept per index id, so an index created after `ANALYZE` has none, and the
planner estimates it from the column statistics.

## Stale statistics

Statistics are never updated by writes. They may describe an older snapshot than the one a
statement reads. This changes only which plan the planner picks, never the rows a statement
returns: every plan the cost model can pick is one the rule planner could also run, and all of
them return the same rows (`tests/planner.rs` checks this for every query it plans).

A prepared statement keeps the plan it was given when it was prepared or last revalidated after a
schema change; `ANALYZE` does not replan statements that are already prepared.

## Persistence (owner decision: in memory)

The Phase 14 proposal planned statistics in a new optional catalog section. That is a format
change: today a descriptor with an unknown section tag is refused as `UnsupportedFormat`
(INDEX_CATALOG.md), so a file analyzed by a newer build would no longer open in an older one.
A reserved `pin_` statistics table has the same problem (older builds reject stored `pin_`
names as corrupt). A sidecar file next to the database, like the clean-close record, would be
ignored by older builds but needs its own specification. Offered these three options, the
owner chose to keep statistics in memory (Dec 25, 2026), so Phase 14E changes no file format.
