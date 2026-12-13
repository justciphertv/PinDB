# Database concurrency model

`Database` is a cloneable, thread-safe handle. Read transactions can share a consistent immutable view, and different transactions can hold different sequences. A write overlay is private until its owner consumes it with commit or rollback. The coordinator owns the mutable `WalTree` and is the only thread that prepares, publishes, checkpoints or rotates it.

The registry and version directory share a short read-write gate. Snapshot registration and version reclamation take its write side. Page resolution takes its read side for the version decision and acquisition of a validated page. The gate does not span a full scan, a user callback or the lifetime of a transaction. Physical publication takes the write side after WAL and journal persistence. Cache locks nest underneath the version gate. The file's same-handle positional reads cannot race seek-based tree writes because publication excludes them. Checkpoint syncs the tree without moving its cursor and remains serialized with writer work.

The FIFO drains immediately up to the existing group limit, with checkpoint and rotation requests as barriers. Logical validation includes earlier accepted members. If group preparation or history reservation fails safely, the worker may stage requests individually in FIFO order. A failure after entering an ambiguous persistence path stops further commits and is never retried. The worker acknowledges each accepted request after publication.

Shutdown takes ownership of the last database handle, joins the coordinator, and releases file ownership. A live handle or transaction yields `InUse`. Dropping the last handle also joins. Applications that want WAL retirement before closing can request rotation explicitly.

[Transaction architecture](TRANSACTION_ARCHITECTURE.md) · [Commit protocol](WAL_ARCHITECTURE.md)
