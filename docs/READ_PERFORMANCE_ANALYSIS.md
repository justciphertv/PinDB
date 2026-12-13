# PinCore read performance analysis

The historical Windows run measured 36,122 mixed lookups/s at 26.40 µs p50 and 25,706 32-row scans/s at 42.05 µs. The matched rerun started from `16f84d0`, which includes the previous checkout's 16-byte CRC32C change. It measured 39,216 lookups/s at 24.50 µs and 27,921 scans/s at 38.85 µs. The fixture was a two-level WAL-backed tree with 16,384 rows, half-hit point queries and a warmed OS file cache. [Historical results](BENCHMARK_RESULTS.md) · [Raw runs](../benchmarks/raw/storage-optimization)

## Where the lookup time went

One baseline lookup loaded the root and a leaf. Timers covered seven trials. Rows are means per operation and nested spans overlap. For example, traversal includes the first page accesses, and a file access includes lock acquisition, seek, and the exact read. Instrumentation increases total latency, especially in the supplemental run that counts allocations and comparisons.

| Baseline phase | Point lookup | 32-row scan |
| --- | ---: | ---: |
| Page loads | 2.00 | 2.55 |
| Traversal to leaf, including initial page reads | 25.74 µs | 25.82 µs |
| All page loads, including validation | 25.38 µs | 32.04 µs |
| File access | 10.44 µs | 13.56 µs |
| Page CRC32C | 5.50 µs | 7.04 µs |
| Node decode and validation | 8.57 µs | 10.35 µs |
| Binary search | 0.23 µs | 0.23 µs |
| Owned point value copy, averaged over hits and misses | 0.05 µs | — |
| Owned scan leaf buffering and row materialization | — | 2.79 µs |

In the supplemental point probe, file lock acquisition accounted for 0.07 µs, seeking for 1.27 µs, and the exact reads for 8.26 µs. Slotted validation accounted for 7.07 µs within node decoding. The two searches averaged 13.68 binary comparisons. This workload had two file-lock acquisitions and two seek/read pairs per point lookup. It ran synchronously with no thread messages or writer-queue submission. The baseline engine had no node cache. [Raw read phase timings](../benchmarks/raw/storage-optimization/baseline-read-profile.csv) · [Supplemental counters](../benchmarks/raw/storage-optimization/supplemental-read-profile.csv)

The instrumented point path averaged 22.51 allocation or growth requests at the tracked sites, and explicitly copied 32,624 bytes. The scan averaged 98.72 requests and 43,798 copied bytes. Counts include vector growth, leaf buffers, slot validation buffers and owned results, and exclude allocator internals and compiler-dependent moves. Point queries averaged half a 64-byte value copy per operation. Scans averaged 13.21 binary comparisons and 33.00 upper-bound comparisons. [Supplemental counters](../benchmarks/raw/storage-optimization/supplemental-read-profile.csv)

The baseline's wait was repeated work on unchanged pages. The first useful change was to validate the immutable node once per cache fill. Cached traversal keeps the current node instead of building a write path. The cursor pins a leaf, lends key and value slices, and follows the checked sibling links. An owned scan allocates only the entries the caller consumes. A borrowed lookup allocates no row on a hit. A borrowed bounded scan copies the upper bound once and lends all rows from their leaves. A committed miss reads into the file pager image and decodes it without allocating a second full payload buffer. Staged reads also borrow after-images directly.

## Warm working set

Each row below aggregates 14 trials. Each lookup trial had 20,000 queries and each scan trial had 2,000 queries.

| API and workload | Ops/s | p50 µs | p95 µs | p99 µs | p99.9 µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Baseline owned lookup | 39,216 | 24.50 | 30.20 | 40.40 | 62.35 |
| Optimized owned lookup | 2,564,084 | 0.30 | 0.40 | 0.50 | 0.80 |
| Optimized borrowed lookup | 2,781,661 | 0.30 | 0.40 | 0.55 | 0.80 |
| SQLite 3.55.0 borrowed lookup | 225,212 | 4.05 | 6.75 | 8.25 | 15.75 |
| Baseline owned 32-row scan | 27,921 | 38.85 | 44.60 | 53.00 | 85.65 |
| Optimized owned 32-row scan | 274,899 | 3.50 | 3.85 | 4.30 | 6.80 |
| Optimized borrowed 32-row scan | 913,403 | 1.00 | 1.30 | 1.65 | 3.15 |
| SQLite 3.55.0 borrowed 32-row scan | 103,533 | 9.25 | 10.75 | 16.00 | 25.80 |

Owned throughput rose **65.4×** for lookups and **9.85×** for scans. Borrowed reads at this fixture size measured **12.35×** and **8.82×** the standalone SQLite throughput respectively. SQLite evaluated prepared SQL with comparable result ownership. PinCore used the direct ordered storage API. SQLite native and forced-copy variants appear in the benchmark report. [Benchmark comparison](BENCHMARK_RESULTS.md) · [Raw data](../benchmarks/raw/storage-optimization)

The 169 live tree nodes fit within the 513-node cache including its dedicated root. That run recorded no misses during warmup and reads after seed verification had populated the cache. The cold-engine-cache experiment recorded 169 misses after reopening. Full-file reopen validation can warm the OS cache, and the engine cache warms during the first trial.

| Fixture rows | Baseline owned point ops/s | Optimized borrowed point ops/s | Optimized point p50 / p99 µs | Optimized scan ops/s | Optimized scan p50 / p99 µs | Cache hit rate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 100,000 | 25,023 | 130,158 | 11.60 / 27.20 | 93,091 | 12.70 / 38.50 | 82.6% |
| 1,000,000 | 23,621 | 63,058 | 13.20 / 39.00 | 48,824 | 16.60 / 45.50 | 63.9% |
| 10,000,000 | — | 39,899 | 26.40 / 51.90 | 32,440 | 28.80 / 60.50 | 57.5% |

Larger fixtures reflect misses and more tree levels. The 10-million-row run used the USB volume. The smaller fixtures used the NVMe system drive. Cache rates include warmup plus measured operations. The standalone reference measured 79,932 lookups/s at one million rows and 59,218 lookups/s at 10 million rows. [Scale comparison](BENCHMARK_RESULTS.md#scale-comparison)

The portable Windows process probe recorded 361,706 read operations for the baseline and 592 for the optimized run, including seeding, reopen, and validation. Process peak working set rose from 5,505,024 to 6,590,464 bytes, about 1.04 MiB or 19.7%. User plus kernel CPU time fell from 5.672 s to 0.609 s in those process runs. The reference SQLite standalone process peaked at 7,135,232 bytes. These are process counters, which include OS-cache reads and page faults. No CPU-cache or branch-misprediction rates are inferred from them. [Process counters](../benchmarks/raw/storage-optimization)

## Concurrency and remaining work

PinCore allows multiple threads to borrow the committed tree concurrently without routing lookups through the writer queue. A shared borrow excludes publication, and an owned snapshot can survive later mutations. Queue-owned writers still own the tree, so this prototype does not offer a concurrent shared read handle into that worker.

The first cache put all readers behind one mutex. In the four-reader comparison, throughput rose from 3.00M to 6.74M point lookups/s after sharding and pinning the root, and from 1.50M to 1.88M scans/s. Single-reader borrowed throughput in the same rounds dropped from 3.22M to 2.78M point lookups/s and from 1.12M to 0.91M scans/s. This comparison includes the read-node representation and page-copy changes. [Cache experiment rounds](../benchmarks/raw/storage-optimization)

Direct indexing minimizes cache bookkeeping and keeps warm hits predictable. The pinned root removes the known collision hot spot. Clock-based policies were considered for skewed workloads, but uniform random misses at one million rows are mainly a capacity issue. Larger-cache, immutable positional reads, and a separate cold-OS-cache protocol are the next read work. Runtime hardware CRC acceleration and SIMD search remain candidates after a miss-path sample isolates the benefit. Safe portable CRC32C remains in use. [Cache ADR](adr/0003-committed-read-cache.md)

## Phase 7–8 follow-up

The fixed-cache baseline was profiled again against one million rows. More capacity cut miss frequency. Positional reads and hardware CRC32C cut the cost of remaining misses. See the separate impact estimates, full cache-budget sweep, four-reader trade-off and SQLite comparison in [large-database performance](LARGE_DATABASE_PERFORMANCE.md).
