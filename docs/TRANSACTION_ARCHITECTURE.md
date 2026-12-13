# PinCore transaction architecture

Phase 9 adds a shared key-value transaction interface in `pincore::database`. A `Database` clone shares one bounded commit queue, one writer that owns the WAL tree, one snapshot registry, and one version-aware committed read path. Existing `WalTree` and `WalCommitQueue` entry points remain available for storage-level callers.

```text
Database clones
    |
    +-- Read transaction --> registered sequence --> B+ tree cursor
    |                                                |
    |                                      page-version resolver
    |                                      /                    \
    |                          retained before-image      current node cache
    |
    +-- Write transaction --> private key overlay --> bounded FIFO
                                                        |
                                              serialized coordinator
                                                        |
                                          existing staged B+ tree pager
                                                        |
                                          WAL sync --> journal persist
                                                        |
                                            atomic page publication
```

## Lifecycle

An active transaction can read and stage changes privately. Dropping it or calling rollback cancels the private write set. Commit consumes the write handle and hands one request to the FIFO. The worker resolves conflicts, builds a candidate against the latest tree, reserves history, and uses the existing WAL and recovery-journal protocol. A receipt contains the process-local write ID and the durable sequence for a changed commit. No-op commits have no new sequence. If a commit may have reached durable storage, the error is `OutcomeUnknown` and the caller must reopen before deciding how to reconcile that operation.

A write ID is unique within its manager lifetime. The logical WAL ID used by new shared-manager commits is assigned from the persisted commit sequence. Opening a tree derives visibility from the recovery journal. No new persisted counters are required. Checked counters report exhaustion. Page generations belong to allocation lifetimes and remain independent of commit ordering.

[Public API](TRANSACTION_API.md) · [Isolation](TRANSACTION_ISOLATION.md) · [Publication and recovery](WAL_ARCHITECTURE.md)
