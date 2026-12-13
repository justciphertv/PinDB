# Snapshot management

Acquisition registers a pin under one of up to 32 registry shards. Each shard holds the last published sequence, its page count, and a count of pins at that boundary. The common path only updates these counts. A thread starts with a stable preferred shard and checks the others when it is full. Capacities sum to the configured transaction limit. Before reporting that limit, the manager checks all shards together to account for concurrent releases.

A queued writer keeps its pin until the worker determines the outcome. The coordinator moves live current pins into an older-boundary map when it publishes a changed group. Acquisition and release at the current boundary do not access the page-history gate. Releasing the last pin at an older boundary on its shard can trigger a bounded reclamation pass.

Every point and range traversal resolves pages at the same sequence, including links between historical leaves. Current images are read from a positional handle for the same locked tree file. The manager synchronizes image resolution with physical tree publication. It releases this gate before invoking a point callback or returning a row. A cached root is pinned lazily, which avoids synchronization on repeated root visits. The read cursor owns or pins leaf images for its borrow duration.

The active count, oldest boundary, resident cache and historical page-read count are visible through `Database::stats`. The manager returns `TransactionLimit` at the active count cap. During a commit that can safely run without history, acquisition may return `SnapshotBusy` instead of waiting. An uncertain storage handle refuses further page resolution. Previously lent immutable bytes remain valid.

The low-level `WalReadSnapshot` remains the separately scoped owned-copy API used by existing code. This shared API keeps snapshot lifetimes tied to the database, so it prevents closure or reopen while their readers still use current disk pages.

[Reclamation](VERSION_RECLAMATION.md) · [Concurrency](CONCURRENCY_MODEL.md)
