# ADR 0004. Budget committed-node residency and decouple read offsets

**Status note (Dec 27, 2026):** the default placement is now four-way; see [ADR 0030](0030-four-way-page-cache-by-default.md). The rest of this record stands.

The fixed root and sharded cache from [ADR 0003](0003-committed-read-cache.md) evolve into a configured pool. Direct mapping remains the default. The experimental four-way policy gives bounded preference to internal nodes and allows workload comparisons without changing the storage format.

Per-set load guards serialize cold loads without keeping a shard’s resident lock during I/O. A full page reference keys residency and publication invalidates by ID under exclusive tree access. A pinned node cannot be evicted. If the set has no available victim, the read uses a transient decoded node. Budgets account for capacity and omit caller-owned snapshots, transient buffers, and filesystem caching.

The file pager uses standard-library explicit-offset reads on Unix and Windows. Mutable operations remain exclusive and retain their seek and sync behavior. Direct-journal access remains on the aligned path. A checked cursor fallback remains available on other targets.

The alternatives considered were a larger fixed cache, generalized replacement state, and asynchronous prefetch. A caller budget and a bounded per-set guard address capacity and repeated concurrent loads with limited synchronization. Worker-based prefetch and adaptive admission require measured support. [Buffer pool architecture](../BUFFER_POOL_ARCHITECTURE.md) · [Larger working sets](../LARGE_DATABASE_PERFORMANCE.md)
