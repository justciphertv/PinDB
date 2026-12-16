# Unique constraints

A unique index rejects a second row whose indexed values are all non-null and equal to an
existing row's. Rows with a NULL in any indexed column never conflict with each other, as in
the SQL standard and SQLite.

## How uniqueness is enforced

The entry of a unique index whose components are all non-null is keyed by the values alone;
the primary key is stored as the value ([INDEX_KEY_ENCODING.md](INDEX_KEY_ENCODING.md)).

1. **Within a transaction.** Before staging the entry, the writer looks the key up in its own
   overlay and snapshot. A holder other than the row being rewritten fails the statement with
   `UniqueViolation(index name)`. A value freed earlier in the same transaction can be reused.
   A batch is checked as a whole.
2. **Across concurrent transactions.** Two transactions that both see the value as free write
   the same entry key. The commit coordinator accepts the first and fails the second with
   `Conflict` (first committer wins). The protected object is the logical value, not a
   physical entry that includes a primary key, so snapshot isolation cannot admit a duplicate
   through write skew.
3. **Index creation.** Building a unique index over existing rows reports
   `UniqueViolation` on the first duplicate and removes the index.
4. **Recovery.** Entries are recovered with their rows from the same WAL batches; a committed
   duplicate cannot exist after recovery because it could not have been committed.

The retrying transaction in case 2 sees the committed value and reports `UniqueViolation`.

## Observed behavior under snapshot isolation

* If T1 deletes the holder of a value and T2 inserts the same value from an older snapshot,
  T2 reports `UniqueViolation` (it still sees the holder). It would succeed when retried after
  T1 commits.
* If T1 changes a row's value to `v` while T2 inserts `v`, both write the key for `v`; the
  second committer conflicts.

Tests: `unique_indexes_reject_duplicates_but_allow_nulls_and_same_row_rewrites`,
`concurrent_inserts_of_one_unique_value_commit_at_most_once`,
`failed_bounded_build_removes_the_index_and_duplicates_are_reported`.
