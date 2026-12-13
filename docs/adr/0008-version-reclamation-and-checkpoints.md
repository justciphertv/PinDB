# ADR 0008. Reclaim versions in boundary order outside the WAL

Accepted for Phase 9. Snapshot registration and publication use the same gate. Retain before-images through the oldest active boundary, charge memory before append, and reclaim eligible entries in bounded steps. A reclaimed physical slot may be reused because the old live allocation remains represented by its before-image for active snapshots.

Place checkpoint and WAL rotation in the commit FIFO. Historical readers do not pin a WAL generation. Compact log anchors continue to follow the existing replay-suffix rules independently of snapshot garbage collection. Reopen builds only the latest durable tree and starts with an empty process-local registry.

[Version reclamation](../VERSION_RECLAMATION.md) · [WAL architecture](../WAL_ARCHITECTURE.md)
