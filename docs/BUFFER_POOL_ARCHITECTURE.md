# PinCore buffer pool

The committed read path keeps decoded immutable nodes. The root has dedicated storage. Nonroot nodes share 16 shards, each with a short resident lock and an independent loading mutex for each set. The default retains 512 nonroot slots in four-way sets (ADR 0030). Applications can change the budget through `WalTree::configure_buffer_pool` while holding exclusive access.

Placement uses the page ID. Hits compare the complete generation-bearing page reference. A miss acquires its set’s loading guard, checks residency again, and performs I/O and validation outside the resident lock. Other hits in the shard can proceed during I/O. Two misses in the same set serialize, and readers of a page already loaded by their peer reuse it. The load guard releases on error or unwinding.

A node evicted while nothing else holds it hands its page buffer to the next page read on the same thread, which reads into it instead of allocating and zeroing a new 8 KiB buffer; each thread keeps at most four. Existing owned values and lending cursors use the same validated nodes. An Arc pins a resident node while a cursor or lookup uses its bytes. A pinned entry is excluded from victim selection. If every candidate is pinned, the reader receives a transient owned node. Publication holds the tree exclusively and invalidates the changed IDs. Explicit tree validation and recovery continue to use the underlying pager.

The configured budget covers estimated capacity for decoded buffers, cache entries, loading mutexes, and the dedicated root. The implementation charges each configured slot conservatively and rounds down to whole sets per shard. Concurrent transient reads, allocator-specific overhead beyond the charge, owned read snapshots, staged writes, WAL anchors, and the OS page cache are outside this budget. The working-set measurement includes those process allocations and is separate from resident-pool accounting.

| Policy | Role |
| --- | --- |
| Direct indexing | One candidate per set, the default until ADR 0030. Preserves the smallest lookup and admission path, and is used for budgets under 65 pages. |
| Four-way LRU with internal-node preference | Default. Evicts the least recently used unpinned leaf of a set, or an internal node when no leaf can go. The root remains dedicated and internal-node residency stays bounded. |

At 4 MiB with four readers and a 100,000-row fixture, direct indexing led four-way placement in the mixed, hot/cold, and sequential workloads. The larger-budget runs tested the experimental four-way policy separately. [Capacity sweep and policy measurements](LARGE_DATABASE_PERFORMANCE.md)

Four-way placement originally evicted in admission order. Tracking recency kept its gains when the data overflows the pool and cut its loss on a working set slightly larger than the pool from 21% to 4%. That remaining loss is why direct indexing stayed the default until 1M-row covering index reads were measured against SQLite: four-way made them 24-34% faster, and the default changed (ADR 0030). [Cache, WAL and staging measurements](../benchmarks/raw/windows-cache-ways/README.md)

Validating a loaded page got cheaper for records packed in slot order, which made small-cache lookups and short ranges 3–7% faster on Windows (provisional). SQLite is still faster on most reads once the data overflows the pool. One run in that study hit an unexplained page checksum failure, which is open. [Page decode and placement against SQLite](../benchmarks/raw/page-decode/README.md)

The measured workload did not justify a background prefetch queue, timed batching, or a second production eviction policy. One-pass scans can now choose low-impact admission without changing the cache policy for other readers. [Read-side decision](adr/0004-buffer-pool-and-positional-reads.md)

## One-pass scans

Call `without_sibling_admission()` on a lending cursor before iteration to preserve resident pages during a one-pass scan. The initial seek follows the usual cache policy. Subsequent leaf links reuse resident images, including pages already loaded while waiting on the set guard. An uncached sibling is still read and validated, then retained only by the cursor. These misses contribute to ordinary cache-miss and leaf-load counters. They do not evict a resident entry. Concurrent scans of the same cold range can reread those pages.

Normal admission remains the default for existing callers. This mode is per cursor, retains the same borrow and generation rules, and has no persistent setting. The scan benchmark shows where it helps and where repeated ranges benefit from admission. [Benchmarks](BENCHMARK_RESULTS.md#follow-up-scan-admission-and-commit-profiling)

## Transactional version resolution

Phase 9 shares the current-version node cache across `Database` readers. Each resolved page first checks the snapshot's boundary against the version directory. Historical readers share before-images that the first of them decodes. Unmodified pages can use the current cache. A snapshot lazily pins its decoded root. This avoids a registry lookup and reference-count increment on later root visits. Current cache entries are invalidated at physical publication. Existing transactions can retain their immutable images while that happens.

Adaptive admission remains an explicit follow-up. Estimated row count is unavailable for arbitrary binary-key bounds, and Phase 7–8 showed a large regression when a fitting range bypassed admission. Shared cursors preserve the caller's per-scan choice and the default remains ordinary admission. [Version resolution](MVCC_ARCHITECTURE.md) · [Existing scan evidence](BENCHMARK_RESULTS.md#follow-up-scan-admission-and-commit-profiling)
