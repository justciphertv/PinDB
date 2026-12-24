# Per-thread reader cache

Status: implemented, on by default (`TransactionConfig::reader_cache_pages = 32`; 256 until Dec 24, 2026). Code:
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

Up to `reader_cache_pages` decoded pages (about 8 KiB each) per reading thread per database: about 256 KiB per thread
by default. The default was 256 pages (about 2 MiB, SQLite's default per-connection cache size) until the Dec 24 release
gate run put PinDB's peak memory at 81 MiB against SQLite's 34.5 MiB over the 16-thread cells; 32 pages hold the
interior nodes every path reads and the hottest leaves, and keep nearly all of the read scaling (see the default change
below). Copies are not counted in `BufferPoolStats`. Set
`reader_cache_pages = 0` to turn the cache off. Every commit empties the caches lazily, so a write-heavy workload
gains less (see mixed reads below).

## Results

Cloud VM, provisional ([raw results](../../benchmarks/raw/reader-cache/README.md)). Point reads at 100k rows went from
497k, 443k, 527k and 548k reads/s at 1, 2, 4 and 8 threads to 544k, 812k, 1,132k and 1,024k; SQLite measured 667k,
297k, 615k and 881k in the same rounds. Reads alongside writers went from 519k to 692k at 4 threads and from 555k to
824k at 8. Write throughput did not change. Peak memory rose by about 2 MiB per reading thread.

Not measured yet: 1M rows, and a read set much larger than 256 pages per thread.

## Recent tables

Each statement used to open its table through the catalog: a name lookup under a shared `RwLock`, a point read of
the table's descriptor record in the tree, and a byte comparison against the shared descriptor cache. That was about
12% of a single reader's time, and the shared locks were contended too.

`ReadState::epoch` now also holds the commit sequence of the latest commit that wrote a catalog key (stored in the
same locked step, before that commit is visible) and an identifier unique to the open database. Each thread keeps the
last 16 tables it opened, with the snapshot sequence each was validated at. A remembered table is reused when the
latest catalog change is at or before both that sequence and the new snapshot's, which means no catalog commit lies
between them; otherwise the statement validates through the catalog as before and the entry is replaced.

Six alternating rounds, readers only: 1 thread 635k to 764k reads/s with the leaf rule already in (SQLite 713k), 4
threads 975k to 1,630k (SQLite 731k), 8 threads 1,107k to 1,598k (SQLite 949k). A noisier second run put 1 thread
level with SQLite (451k and 454k). Raw results are in the same folder.

## Tests

`database/reader_cache.rs` (versioning, capacity, dropped databases) and `reader_cache_reads` in
`database/tests.rs`: an older snapshot on the same thread keeps seeing its version after a commit; three reader
threads never see a torn snapshot while 40 commits run, with the cache off, tiny and default; copies never leak between
databases. Both snapshot tests fail if the cache ignores the commit version. `a_recent_table_is_never_used_across_a_catalog_change`
in `relational/tests.rs` checks an older snapshot after a schema change, reuse across a data-only commit and a
rename; it fails if either half of the reuse rule is dropped.

## Default cut to 32 pages (Dec 24, 2026)

Cloud VM, provisional ([raw results](../../benchmarks/raw/reader-cache-32/README.md)). The release-gate concurrency
cells (100k rows, 16 MiB shared cache, 1 to 16 threads) with 256 pages per thread against 32: the highest peak RSS fell
from about 75 to about 48 MiB; point reads from 4, 8 and 16 threads came out at 0.9 to 1.0 of the 256-page rate, still
well above SQLite's; single-thread point, unique-index and range reads at 100k and 1M rows were level. 16 pages saved
about 6 MiB more but made single-thread unique-index reads about 10% slower.

