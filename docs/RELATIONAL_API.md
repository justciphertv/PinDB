# Native relational API

`RelationalDatabase::create` and `open` use the same explicit tree path, WAL path, page limit, `WalStart`, and `TransactionConfig` as the shared storage API. Supply a unique database identity when creating and retain the initial identity and position for reopening. Cloning the shared handle opens no additional file handle. Checkpoint and WAL rotation delegate to the shared transaction coordinator.

```rust
use pincore::relational::{Column, DataType, RelationalDatabase, Result, TableDefinition, Value, ValueRef};

fn create_and_query(db: &RelationalDatabase) -> Result<()> {
    let mut write = db.begin_write()?;
    let accounts = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("owner", DataType::Text),
            Column::new("balance_cents", DataType::Int64),
        ],
        vec![0],
    )?;
    write.create_table("public", "accounts", accounts)?;
    write.open_table("public", "accounts")?.insert(&[
        ValueRef::Int64(1), ValueRef::Text("Alex"), ValueRef::Int64(10000),
    ])?;
    write.commit()?;

    let read = db.begin_read()?;
    let table = read.open_table("public", "accounts")?;
    let key = table.prepare_key(&[ValueRef::Int64(1)])?;
    let balance = table.with_key(&key, |row| row.get(2).map(ValueRef::to_owned))?;
    assert_eq!(balance, Some(Value::Int64(10000)));
    Ok(())
}
```

Use `with_row` or `with_key` for callback-scoped borrowed values. `get` returns owned values. Read scans lend `RowRef` through `next_row`. Write scans merge the overlay with the snapshot and return a bounded owned result. Write tables support insert, replace-at-key upsert, existing-row update with an optional key move, delete, and atomic batches. Consult [constraints](CONSTRAINTS.md) for batch semantics and [schema management](SCHEMA_MANAGEMENT.md) for transactional DDL.

`with_savepoint` rolls back its scope when the callback errors or unwinds. Dropping a write transaction or calling `rollback` abandons pending changes. A conflict is safe to handle by starting a new transaction. An uncertain commit outcome requires reopening and inspecting durable state.
