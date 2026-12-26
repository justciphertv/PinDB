# Index architecture

PinDB stores secondary indexes as ordinary records in the same B+ tree as rows and the
catalog. The decision and the alternatives are recorded in
[ADR 0013](adr/0013-secondary-indexes.md).

```text
SQL frontend      CREATE [UNIQUE] INDEX, DROP INDEX, EXPLAIN, index-aware planner
Execution         primary-key lookup/range, index lookup, index range, covering scan, table scan
Relational        table descriptor (columns, primary key, indexes), index maintenance,
                  uniqueness checks, bounded index builds, index verification
Transactions      write overlay, checked keys, checked ranges, first committer wins
Storage           one B+ tree: catalog (0x00-0x06), rows (0x20), index entries (0x21)
```

| Concern | Where it lives |
| --- | --- |
| Index metadata | Table descriptor, format 2 ([INDEX_CATALOG.md](INDEX_CATALOG.md)) |
| Entry layout and ordering | [INDEX_KEY_ENCODING.md](INDEX_KEY_ENCODING.md) |
| Maintenance on writes, builds, drops | [INDEX_MAINTENANCE.md](INDEX_MAINTENANCE.md) |
| Uniqueness under snapshot isolation | [UNIQUE_CONSTRAINTS.md](UNIQUE_CONSTRAINTS.md) |
| Access-path selection | [INDEX_QUERY_PLANNING.md](INDEX_QUERY_PLANNING.md) |
| Verification and recovery | [INDEX_RECOVERY.md](INDEX_RECOVERY.md) |

## Invariants

1. For every `Ready` index and every snapshot, each visible row has exactly one visible entry
   and each visible entry names a visible row whose indexed values it encodes.
2. A row and its entries change in one transaction, staged by one overlay `apply`. They are
   logged, published, checkpointed and recovered together; there is no separate index flush.
3. Writers maintain `Building` and `Ready` indexes alike. Only `Ready` indexes answer queries.
4. A writer whose descriptor is stale (an index was added or removed after its snapshot)
   cannot commit: the descriptor key is in its checked set.
5. Entry keys order exactly as the documented relational comparison, NULL first.

Invariant 1 is checked by `ReadTable::verify_indexes`, which walks rows and entries with
memory bounded by one record each. It also re-encodes each row's own primary-key columns and
counts a row stored under any other key as `misplaced`.

## Limits

* 16 indexes per table, 16 columns per index, indexes and columns sharing the 2 KiB
  descriptor.
* Entry keys share the 1 KiB key limit: the components plus the primary key must fit, or the
  write fails with `KeyTooLarge`.
* Float columns are not indexable (see ADR 0013).
* Descending index columns are not implemented; `DESC` in `CREATE INDEX` is rejected.
