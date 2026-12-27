# ADR 0030. The page cache is four-way by default

**Status: Accepted.** The owner chose it on Dec 27, 2026 ("Four-way cache default") after the 1M-row read
measurements in [1m-reads-cache-ways](../../benchmarks/raw/1m-reads-cache-ways/README.md). It changes the
default of [ADR 0004](0004-buffer-pool-and-positional-reads.md). No file or format changes.

## Context

ADR 0004 kept direct placement as the default: each nonroot page has one slot, chosen by its page ID. At
1M rows with a 16 MiB cache, PinDB's covering index reads (`WHERE grp = $1`, short score ranges) read 4 to 16
times as many pages from the file as SQLite, which keeps those indexes in an LRU cache. Two hot pages that
share a slot push each other out however much room is left, and leaves push out interior pages. The opt-in
four-way policy, which evicts the least recently used leaf of a set first, already existed.

The Windows study kept direct placement because four-way lost by about 4% when the data sat just over the
cache. On the cloud VM that case still loses: storage point replays at 32 to 48 MiB on a 56 MB tree were 5 to
10% slower with four-way, with 1 to 3% more misses ([four-way-default](../../benchmarks/raw/four-way-default/README.md)).

## Decision

`BufferPoolPolicy::default()` and `BufferPoolConfig::default()` are now four-way. Direct placement stays
available as `BufferPoolPolicy::Direct` (`--cache-ways 1` in `idxbench`). A budget too small to give every
shard one four-way set (under 65 pages) keeps one slot per set, so every budget that opened before still opens.

## Consequences

Cloud VM, provisional: at 1M rows and 16 MiB, prefix and composite index reads 0.66 to 0.70x of their old
time, short ranges 0.76x, point lookups level, writes level. At 100k rows, where the data fits, reads and writes
are level. Point replays with data just over the cache, and possibly many concurrent readers on an
oversubscribed VM, lose a few percent. Physical power-loss testing was not done; nothing durable changed.
