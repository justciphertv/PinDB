# ADR 0007. Snapshot isolation with committed key-intent validation

Accepted for Phase 9. Reads pin a published boundary. Writes keep a logical overlay, rebase it on the current tree at the single coordinator, and reject newer intents for the same key. The group coordinator validates earlier accepted intents in FIFO order. Record effective changed transaction boundaries in the existing WAL. Publish only a complete group to shared readers.

Predicate validation and serialization-graph tracking are deferred. Snapshot-stable ranges do not prevent cross-transaction write skew. Unknown persistence outcomes are surfaced without retries.

[Isolation contract](../TRANSACTION_ISOLATION.md) · [Concurrency](../CONCURRENCY_MODEL.md)
