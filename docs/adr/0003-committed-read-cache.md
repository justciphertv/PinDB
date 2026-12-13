# ADR 0003. Cache validated committed nodes

Implemented in the prototype WAL tree.

## Decision

Cache validated immutable B+ tree nodes in the committed read path. A dedicated root entry and 512 direct-indexed slots keep the memory budget fixed. Shard the slots across 16 mutexes. Use the page ID for placement and the full generation-bearing page reference for hits. Check pager health before consulting the cache.

Point lookups lend a value through a scoped callback. The lending cursor pins the current leaf and returns slices tied to a mutable borrow of the cursor. The owned point and range APIs use the same read path. The range follows leaf links and checks type, order, and a traversal bound.

## Alternatives

An uncached path repeats I/O, CRC32C, slot validation, and record decoding even with a warm OS cache. A single cache mutex was simple and helped single-reader throughput, but the four-reader test showed contention and a regression test demonstrated that data pages could evict the root. The fixed-size scheme keeps lookup and invalidation work bounded. CLOCK and segmented LRU need per-hit bookkeeping and more eviction state. Uniform random point misses above capacity provide limited evidence for changing the replacement policy.

## Publication and recovery

A miss fully decodes the current image. Concurrent misses can repeat I/O. They cannot observe a concurrently publishing writer because lookup and cursor access borrow the WalTree, and publication requires exclusive mutable access. Commit publication invalidates each changed ID before writing its staged image. Poisoned pagers reject reads. Validation and reopen read the file directly and independently of cache state. Snapshots retain their owned copy semantics.

The cache and cursor have no persistent encoding. The engine can roll back to an older implementation without migrating existing data. The test plan checks cache hits, root collisions, write invalidation, concurrent reads, page generations, borrowed lifetimes, snapshots, and the crash matrix. [Read performance analysis](../../READ_PERFORMANCE_ANALYSIS.md)
