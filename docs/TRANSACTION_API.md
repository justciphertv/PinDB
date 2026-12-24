# PinCore transaction API

Build on an existing recovered or freshly created WAL tree using `Database::from_tree`. With a tree path, WAL path, maximum page count and original `WalStart`, use `Database::create`, `Database::open` (which cuts off a torn final WAL record only when it was never acknowledged), or `Database::open_strict`, which refuses that record without changing a file. `Database::cut_tail` reports what an open cut off. A successful strict open still recovers and can write, so open a copy to examine files unchanged. The sample below accepts the existing tree so the caller can choose its paths and WAL identity. To evaluate compact WAL, explicitly enable it on that tree before transferring ownership.

```rust
use pincore::database::{Database, DatabaseError, TransactionConfig};
use pincore::wal_tree::WalTree;

fn update(tree: WalTree) -> Result<(), DatabaseError> {
    let db = Database::from_tree(tree, TransactionConfig::default())?;
    let before = db.begin_read()?;
    let original = before.get(b"account")?;

    let mut write = db.begin_write()?;
    write.put(b"account", b"200")?;
    write.with_savepoint(|save| {
        save.put(b"memo", b"approved")?;
        Ok(())
    })?;
    write.commit()?;

    assert_eq!(before.get(b"account")?, original);
    assert_eq!(db.begin_read()?.get(b"account")?.as_deref(), Some(&b"200"[..]));
    drop(before);
    db.shutdown()
}
```

Use `shutdown()` on the sole remaining handle to wait for file release before reopening or moving the database. Live transactions and clones retain ownership and cause `InUse`. Ordinary destruction signals the coordinator to finish asynchronously. [Database lifecycle](DATABASE_LIFECYCLE.md)

Use `with_value` for a borrowed point value and `scan` for a lending cursor. A long, one-pass scan can opt out of sibling admission. Owned point reads remain available through `get`. Write transactions add put, delete, a bounded owned merged range, rollback and cancellation. A write savepoint can be released or rolled back explicitly. Dropping it restores its saved overlay. One active savepoint is supported at a time, and its copied write set is bounded by the transaction limits.

`Conflict`, `HistoryFull` and `QueueFull` indicate the transaction did not reach durable commit. The commit call consumes its write transaction. The application can rebuild those operations using a fresh snapshot. Never automatically retry an `OutcomeUnknown` operation. Reopen with the original file identity and reconcile the application intent against recovered state.

Future SQL operators can share the read transaction and keep point values or cursor rows borrowed during evaluation. The logical key overlay can represent table, index, and catalog changes in one atomic commit. Constraint enforcement and SQL savepoint names remain future work.

[Isolation guarantees](TRANSACTION_ISOLATION.md) · [Resource limits](VERSION_RECLAMATION.md)

To evaluate batching under sustained concurrent writers, use `Database::from_tree_coalesced(tree, config, Duration::from_micros(80), None)`. The window is opt-in and can be at most 250 µs. The fourth argument can carry the bounded profiling channel. A single ready write takes the immediate path. Evaluate CPU cost and tail latency against the default using your actual producer count. [Measured trade-offs](TRANSACTION_LATENCY_ANALYSIS.md#bounded-group-coalescing)
