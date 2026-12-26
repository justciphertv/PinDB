# Index maintenance

## Row writes

Every relational write (`insert`, `upsert`, `update`, `delete`, `insert_batch`,
`update_batch`) computes the entries that change and stages them together with the row in one
overlay `apply`:

| Operation | Entries staged |
| --- | --- |
| insert | the new row's entry in each index |
| update | for each index whose entry changes: delete the old entry, write the new one |
| upsert | as update when a row exists, as insert otherwise |
| delete | delete the old entry in each index |
| batch | each row in turn; the batch is validated as a whole before anything is staged |

* An update that leaves an index's columns and the primary key unchanged writes nothing to
  that index.
* Tables without indexes do not read the old row; their write path is unchanged.
* The old row is read from the transaction's own view, so read-your-own-writes and savepoint
  restores apply to entries exactly as to rows: a savepoint rollback restores the overlay that
  holds both.
* Entries count against the transaction write limits (`max_write_keys`, `max_write_bytes`).

Readers see a row and its entries appear together because they are published by the same
commit. A snapshot reads entries and rows from the same version, so a scan of an older
snapshot finds the rows that snapshot sees.

## Conflict domains

| Change | Keys written | Conflicts with |
| --- | --- | --- |
| Any row change | row key, changed entry keys, descriptor checked | other writers of the same row, of the same unique value, and index DDL |
| Non-unique entry | includes the primary key | only writers of the same row |
| Unique entry (all non-null) | indexed values only | any writer of the same values |
| Index DDL | descriptor, name record | every writer holding the old descriptor |

## Creating an index

**In one transaction** (`RelationalWrite::create_index`, SQL `CREATE INDEX` inside
`BEGIN`): the index is added as `Ready`, the rows visible to the transaction are read in pages
and their entries staged, and the table's whole row range is registered as a checked range. A
row committed by anyone after the snapshot makes the commit conflict. The build must fit the
transaction's write limits.

**In bounded steps** (`RelationalDatabase::create_index`, SQL `CREATE INDEX` in
autocommit):

1. Publish the index as `Building`. Writers now maintain it.
2. Repeatedly fill the entries of at most `min(max_write_keys / 2, 1024)` rows in primary-key
   order, ending a step early (after at least one row) once its entries reach
   `max_write_bytes / 2` bytes. Each step registers the row range it read as a checked range and checks the
   descriptor, so a concurrent change to those rows makes the step conflict; the step is
   retried up to 64 times. Entries already maintained by writers are kept.
3. Mark the index `Ready`.

If a step fails for any reason other than a retried conflict (for example a duplicate in a
unique index), the index is removed before the error is returned. Memory is bounded by one page
of rows. An interrupted build leaves a `Building` index that queries ignore;
`RelationalDatabase::resume_index` completes it, `DROP INDEX` removes it.

## Dropping an index

`drop_index` removes the index from the descriptor and its name record, and writes a
retirement marker, in one transaction. Older snapshots keep reading the old descriptor and
its entries. `purge_dropped_index` deletes entries in bounded steps and removes the marker
with a final empty step. Indexes that enforce a UNIQUE table constraint cannot be dropped on
their own.
