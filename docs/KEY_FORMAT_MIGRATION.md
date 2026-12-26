# Key format migration

A database's key format ([KEY_FORMAT_V2.md](KEY_FORMAT_V2.md)) is fixed when it is created.
Converting between format 1 and format 2, in either direction, is a **verified copy** into a
new database. Nothing is changed in place and the source is never replaced automatically.

## API

```rust
use pincore::relational::migrate::{self, MigrationOptions};

let report = migrate::copy_database(
    &source,                      // an open RelationalDatabase (format 1 or 2)
    &dest_tree,                   // must not exist
    &dest_wal,                    // must not exist
    MigrationOptions {
        key_format: KeyFormat::V2,
        max_pages,                // destination page capacity
        start,                    // destination WalStart (its own database identity)
        config,                   // destination TransactionConfig
        batch_rows: 0,            // 0: derived from config.max_write_keys
    },
)?;
```

`copy_database` returns a `MigrationReport` (schemas, tables, rows, index entries, write
batches, extra passes). `migrate::verify_copy(&source, &dest)` re-runs the verification on two
open databases at any later time. `migrate::is_incomplete(&dest_tree)` reports whether a copy
into that destination started and did not finish.

## What is copied

From one MVCC snapshot of the source, in this order:

1. Schemas (`public` always exists).
2. Tables, ordered so every foreign-key parent precedes its children, each created with its
   UNIQUE, CHECK and FOREIGN KEY constraints (names, columns, referential actions, parent).
   Column definitions, defaults and nullability are copied exactly; a column added with
   `add_column` is filled with its default in rows written before it existed.
3. Rows of each table, in primary-key order, in destination transactions of at most
   `batch_rows` rows, ended early once the rows and their entries could pass half of
   `max_write_bytes`. Constraint indexes are maintained as rows are inserted. A row whose key,
   row or entries do not fit the destination's formats fails the copy with
   `Error::MigrationRow`, which names the table and the row's primary key.
4. Secondary indexes that are not constraint indexes, with the bounded index build, after the
   table's rows are in place. Index ids are new; names, columns and uniqueness are preserved.

A table with a self-referencing foreign key may hold rows whose parent sorts after them. Such
rows are skipped and the table is scanned again until every row is in (`extra_passes`). A row
that refers to its own key is inserted at once. When a pass inserts nothing, the rows left refer
to each other in a cycle (or hang off one); they are inserted together in one transaction and one
batch, which checks references after staging every row. If they do not fit in one transaction
the copy fails with `Error::Migration`.

Dropped tables and indexes awaiting purge are not copied.

## Verification

Before the copy is declared complete, against the same snapshot:

- The schema lists and table lists are identical.
- Each table's column definitions and primary key, index set (name, columns, uniqueness,
  constraint flag), CHECK constraints and foreign keys (by parent name) are identical.
- Both tables are streamed side by side in key order (byte order equals value order in both
  formats) and every row must be equal. Floats compare by bit pattern, so NaN payloads and
  `-0.0` must match exactly.
- `verify_indexes` on the destination reports every index consistent and fully built, with the
  same number of entries as the source.

Any difference returns `Error::Migration`.

## Safety properties

| Property | How |
|---|---|
| The source is never modified | It is only read, through one snapshot; other writers may keep using it. |
| The destination is new | `tree`, `wal` or the marker existing fails with `Error::Migration("destination already exists")` before anything is written. |
| An incomplete copy is detectable | `<tree>.migrating` is written and synced before the destination is created, and removed only after verification passes and the destination has shut down. |
| Interruption is safe | A crash, kill or error at any point leaves the source untouched and the marker in place. |
| Unsupported sources are rejected | A source index still `Building` fails before anything is written; finish or drop it first. A source in an unknown format fails to open. |
| Memory is bounded | One row and one write batch at a time; verification streams both databases. |
| Storage exhaustion | The storage error (for example `LimitExceeded`) is returned; the marker stays. |

## Operational procedure

1. Stop writers if the copy must include their latest changes (the copy reflects the snapshot
   taken when it starts).
2. Back up the source files.
3. Run `copy_database` into new paths on a volume with room for a full copy plus its WAL.
4. On error, or if `is_incomplete(dest_tree)` is true, delete the destination tree, WAL,
   `.boundary`, `.alternate` and `.migrating` files and start again. Never open an incomplete
   destination as a replacement.
5. On success, optionally run `verify_copy` again, then replace the source files with the
   destination's yourself while no process has either database open.
6. Builds before key format 2 cannot open a format-2 database. To downgrade, migrate back to
   `KeyFormat::V1`.

## Tests

`crates/pincore/src/relational/migrate/tests.rs`:

- Format 1 → 2 → 1 round trip with two schemas, a composite primary key, NULLs, zero bytes in
  text and blobs, NaN and `-0.0`, a column added after rows existed, UNIQUE, CHECK and foreign
  key constraints (one self-referencing, with every child sorting before its parent), unique and
  composite secondary indexes, and small batches; constraints are enforced in the copy and index
  scans return the same rows.
- An empty database.
- Storage exhaustion part way through, a destination that exists, and a source index still being
  built: each fails, the source keeps every row and consistent indexes, and only a copy that
  started leaves the marker.
- Verification rejects a copy changed after migration.
