# ADR 0035. Committed pages are decoded once and shared by the writer and readers

**Status: Accepted.** The owner chose it on Jan 1, 2027 ("Share rewritten pages"), after the 100 ms release
interval of the [ADR 0031](0031-release-freed-memory-on-shutdown.md) addendum left peak memory at about 1.25x
SQLite's. No file format change.

## Context

A commit rewrites pages as decoded nodes. The writer kept up to 2,048 of them after the commit
(`STAGING_CACHE_PAGES`), so the next transaction could change them without reading the file. Readers could not see
that cache: after the commit invalidated the old versions in the shared read cache (`History::cache`), the first
reader of each rewritten page read it from the file and decoded a second copy. A hot page was held twice, and the
writer's copies were one of the two largest parts of PinDB's own heap (about 7.8 MB in the gate's concurrency
cells). Shrinking the writer's cache to 256 pages saved about 6 MiB but made durable updates at 100,000 rows 12 to
18% slower.

## Decision

1. At publication, still under the history write lock that invalidated the old versions, the nodes a commit wrote
   are admitted to the read cache (`NodeCache::admit_published`). A node only takes a free way of its set, never
   evicting what readers loaded; the way the page's old version held is usually free again.
2. The writer's cache holds a weak reference to the read state (`CommittedNodes`). On a miss it asks the read
   cache, without counting a lookup there, and takes the node only if it was decoded with the full page checks
   (`Node::fully_checked`). Nodes a reader loaded with the lighter checks of
   [ADR 0026](0026-lighter-page-checks-on-read.md) are refused, so writers keep working only from fully checked
   pages, as before.
3. When that source is set, a commit no longer keeps its nodes in the writer's cache: the read cache holds them,
   and readers may evict them. `STAGING_CACHE_PAGES` is 256 (was 2,048); it now holds only the nodes a writer
   loaded itself.
4. A failed database answers no shared lookups. The raw key-value API without a read state, and the pager tests,
   keep the old behaviour.

## Consequences

Cloud VM, provisional, gate settings (`concbench`, highest cell, three alternating runs): peak 43.7 to 45.6 MiB
before, 36.4 to 38.3 after (SQLite 34.5). Durable indexed updates at 100,000 rows take about 12% fewer
instructions (Cachegrind, 303,000 to 266,000 per update). Timings swung 20% either way on the VM that night, so
the timing runs only say no large change: durable updates 0.78x and 1.25x of before in two runs, inserts 0.91 to
1.15x, reads 0.82 to 1.05x. Read cache misses at 1,000,000 rows are within 5% of before (the first build, which let
published nodes evict readers' pages, missed up to 70% more on covering scans; that is why rule 1 takes only free
ways).

Readers now see a rewritten page without reading the file, and the writer finds pages that readers loaded with
full checks. A reader's eviction can push a just-written page out, so the writer may read it from the file again;
this is the case the 256-page cache still covers.
