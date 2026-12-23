# Per-thread reader cache

Status: implemented, on by default (`TransactionConfig::reader_cache_pages = 256`). Code:
`crates/pincore/src/database/reader_cache.rs` and `SnapshotPager::{private_copy, keep}` in `database.rs`.

## Problem

Point reads stopped scaling past one or two threads: about 500k reads/s at 1 thread and still about 550k at 8 on the
cloud VM, while SQLite reached 880k. Every page a read visited wrote to memory every other reader also wrote: the
history `RwLock`, the shared node cache's shard lock and counters, and the cached node's reference count. perf showed
the CPU each read spent there rising from about 0.65 µs at 1 thread to about 5 µs at 4, while the search itself stayed
around 2 µs. SQLite does not have this problem because each connection has its own page cache.

## Design

Each reading thread keeps a direct-mapped table of decoded copies of the nodes it read, per database (up to four
databases per thread). A copy is valid for one committed state, named by the publication epoch and the committed
sequence it was taken at:

- `ReadState::epoch` mirrors `History::publications`. A publication stores it under the history write lock in the
  same step that increments `publications`, before it writes any page or invalidates the shared cache. It sits on a
  cache line of its own; readers only load it.
- A copy is taken only under the history read lock, from the shared cache or a checked load, and only by a snapshot
  whose sequence equals `History::sequence`, so no retained older version can apply to it.
- A lookup (`private_copy`) runs before the shared path and takes no lock: it matches when the epoch has not moved
  and the snapshot's sequence is the one the copies were taken at. A reader that loads the epoch just before a
  publication bumps it belongs to a snapshot that began before that commit, so the pre-commit copy is exactly what it
  must see. Any other case falls through to the existing path, which is unchanged.
- Interior nodes and the root are copied on their first miss. A leaf is copied only on its second miss in the
  same slot: leaves are many, and copying each one (an 8 KiB copy) on every miss cost a single reader about 12% of
  its time for few hits. With this rule one thread read 13% faster and four and eight threads were unchanged.
- The first copy taken at a new epoch drops all of that thread's older copies for the database. Each slot holds its
  own `Arc<Node>`, so a hit changes no reference count another thread uses.
- Copies of a database that has been dropped are freed the next time that thread takes a copy.

No file format changes. The shared buffer pool is unchanged and still serves misses, older snapshots and writers.

## Cost

Up to `reader_cache_pages` decoded pages (about 8 KiB each) per reading thread per database: about 2 MiB per thread by
default, which is SQLite's default per-connection cache size. Copies are not counted in `BufferPoolStats`. Set
`reader_cache_pages = 0` to turn the cache off. Every commit empties the caches lazily, so a write-heavy workload
gains less (see mixed reads below).

## Results

Cloud VM, provisional ([raw results](../../benchmarks/raw/reader-cache/README.md)). Point reads at 100k rows went from
497k, 443k, 527k and 548k reads/s at 1, 2, 4 and 8 threads to 544k, 812k, 1,132k and 1,024k; SQLite measured 667k,
297k, 615k and 881k in the same rounds. Reads alongside writers went from 519k to 692k at 4 threads and from 555k to
824k at 8. Write throughput did not change. Peak memory rose by about 2 MiB per reading thread.

Not measured yet: 1M rows, and a read set much larger than 256 pages per thread.

## Tests

`database/reader_cache.rs` (versioning, capacity, dropped databases) and `reader_cache_reads` in
`database/tests.rs`: an older snapshot on the same thread keeps seeing its version after a commit; three reader
threads never see a torn snapshot while 40 commits run, with the cache off, tiny and default; copies never leak between
databases. Both snapshot tests fail if the cache ignores the commit version.
