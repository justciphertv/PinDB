# Snapshot management

Acquisition takes the registry write lock briefly, reads the last published sequence and page count, and registers a pin. Work is independent of database size and proportional to the number of distinct active boundaries for the registry lookup. One registry pin represents each read or write transaction. A queued writer keeps its pin until the worker has determined the outcome. Closing a reader drops its pin without changing a physical page or WAL record.

Every point and range traversal resolves pages at the same sequence, including links between historical leaves. Current images are read from a positional handle for the same locked tree file. The manager synchronizes image resolution with physical tree publication. It releases this gate before invoking a point callback or returning a row. A cached root is pinned lazily, which avoids synchronization on repeated root visits. The read cursor owns or pins leaf images for its borrow duration.

The active count, oldest boundary, resident cache and historical page-read count are visible through `Database::stats`. The manager returns `TransactionLimit` at the active count cap. During a commit that can safely run without history, acquisition may return `SnapshotBusy` instead of waiting. An uncertain storage handle refuses further page resolution. Previously lent immutable bytes remain valid.

The low-level `WalReadSnapshot` remains the separately scoped owned-copy API used by existing code. This shared API keeps snapshot lifetimes tied to the database, so it prevents closure or reopen while their readers still use current disk pages.

[Reclamation](VERSION_RECLAMATION.md) · [Concurrency](CONCURRENCY_MODEL.md)
