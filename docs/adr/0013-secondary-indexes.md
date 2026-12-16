# ADR 0013 — Secondary indexes as namespaced entries in the shared tree

**Status** Accepted for Phase 13.

## Context

Rows already live in the single shared B+ tree under `0x20 | table id | primary key`. The
transaction manager validates write sets and exact `checked` keys at commit
(first committer wins, ADR 0007) and writes every table change through one durable commit
(ADR 0011). Phase 13 needs secondary indexes, unique constraints that hold under snapshot
isolation, and later foreign keys.

## Options considered

1. **An independent B+ tree per index.** Each index gets its own root page. Every commit
   would have to publish several roots atomically; the WAL, recovery journal, compact WAL
   reconstruction, page reclamation and snapshot page history all assume one tree. Dropping
   an index frees a whole tree, but every other operation gets more complex.
2. **Namespaced entries in the existing tree.** Index entries are ordinary keys under a new
   tag. They inherit WAL logging, recovery, MVCC page versions, checkpoints, reclamation and
   the write-set conflict rules unchanged. Dropping an index is a bounded purge of its
   namespace, exactly like dropping a table.
3. **Shared storage with logically separate trees.** Several roots inside one file. Combines
   the publication problem of option 1 with little gain over option 2.

Measured cost of option 2: an entry shares pages with rows, so a scan of one index touches
only that index's key range (namespaces are contiguous), while cache locality between a row
and its entries is no better or worse than separate trees. Write amplification is one extra
key per index per changed row, logged in the same WAL batch.

## Decision

Use option 2. Entries are `0x21 | index id | component* | [primary-key suffix]`
(`INDEX_KEY_ENCODING.md`). Index metadata lives in the table descriptor (descriptor format
2), so

* every writer already loads it with the table and maintains every index in the same
  `apply` call as the row;
* every writer already validates the descriptor key at commit, so a writer that loaded the
  descriptor before `CREATE INDEX` or `DROP INDEX` committed conflicts instead of committing
  rows with missing or extra entries;
* prepared statements revalidate against the descriptor bytes and see index changes.

Unique entries whose components are all non-null omit the primary key from the key and store
it as the value. Two transactions inserting the same value then write the same key, and the
second committer conflicts: uniqueness is protected by the existing write-write rule rather
than by a new lock.

The commit coordinator gains **checked ranges**: a transaction may register `[lower, upper)`,
and its commit conflicts if any key in that range was committed after its snapshot. Index
builds use them so a concurrent row change cannot be missed; foreign keys use them for parent
deletes (`FOREIGN_KEYS.md`). The check reads the coordinator's retained key-version map,
which already keeps every key written after the oldest active snapshot.

Large tables are indexed in bounded autocommit steps with an index lifecycle state
(`Building`, then `Ready`). Writers maintain `Building` indexes; queries ignore them.

## Consequences

* No new durability barrier, file or recovery path. The dual-barrier commit is unchanged.
* Descriptors are limited to 2 KiB, which bounds the number of indexes and constraints a
  table can carry together with its columns. At most 16 indexes of up to 16 columns each.
* Float columns cannot be indexed: SQL comparisons on floats are IEEE (`NaN = NaN` is false,
  `-0.0 = 0.0`), which no single byte order represents.
* A second concurrent inserter of a unique value receives `Conflict`, not
  `UniqueViolation`; retrying reports the violation from the newer snapshot.
* Tables without indexes keep writing descriptor format 1 and pay nothing on the write path.
