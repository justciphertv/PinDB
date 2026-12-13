# ADR 0009. Shard snapshot admission

Accepted for Phase 9. Transaction registration and release previously took the same exclusive gate as history mutation and tree publication. The 64-thread short-transaction benchmark exposed a lock convoy even though the database was read-only.

Use up to 32 independently locked shards with a stable preferred shard per thread. Split the exact active limit between shards and probe others when the preferred shard is full. Check the complete registry before reporting `TransactionLimit`. Maintain counts for the current boundary and an ordered map only for still-pinned older boundaries.

Keep physical publication and version lookup under the existing history gate. The writer modifies every registry descriptor with all shard locks acquired in index order. GC reads the shard minima while the history gate prevents the boundary from advancing. Resource-pressure commits that cannot retain history pause all shards together after verifying that the coordinator owns every active pin.

A separate single admission mutex would preserve a shared contention point. A lock-free epoch table would add a concurrent slot-reuse and memory-ordering protocol. The shard design makes the lock order and capacity explicit while preserving WAL and journal ordering.

[Snapshot management](../SNAPSHOT_MANAGEMENT.md) · [Benchmarks](../BENCHMARK_RESULTS.md#snapshot-admission-follow-up)
