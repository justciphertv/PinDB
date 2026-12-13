# Large-database read performance

PinBench measured borrowed point lookups with a 50% hit ratio and borrowed 32-row scans. The small, 100,000-row, and one-million-row fixtures used the Windows NTFS NVMe volume. At ten million rows the engine used an NTFS USB volume and 32,768-row setup batches. The timed read workload did not include seeding or database reopen. Rates are medians of three trial rates. The ten-million-row baseline is historical. [Raw data](../benchmarks/raw/phase-7-8/) · [Reproduction](benchmarking.md#phase-78-matrix)

| Rows | Cache configuration | Baseline point/s | Updated point/s | Updated scan/s | Point p50 / p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| 16,384 | Default | 2,771,503 | 2,795,639 | 1,023,489 | 0.30 / 0.40 µs |
| 100,000 | Default | 140,673 | 179,485 | 125,709 | 8.10 / 20.40 µs |
| 1,000,000 | Default | 59,696 | 82,128 | 60,955 | 10.20 / 30.30 µs |
| 1,000,000 | 128 MiB four-way | 59,696 | 1,072,242 | 417,615 | 0.90 / 1.60 µs |
| 10,000,000 | 128 MiB four-way | 39,899 | 105,974 | 77,739 | 10.50 / 27.80 µs |

| One-million-row budget | Aggregate cache hit rate | Point/s | 32-row scans/s |
| --- | ---: | ---: | ---: |
| 4 MiB | 67.34% | 97,050 | 73,835 |
| 8 MiB | 69.06% | 96,702 | 73,004 |
| 16 MiB | 72.39% | 103,570 | 74,789 |
| 32 MiB | 78.75% | 131,828 | 95,410 |
| 64 MiB | 89.35% | 260,594 | 202,957 |
| 128 MiB | 96.57% | 1,072,242 | 417,615 |
| 256 MiB | 96.57% | 1,069,816 | 423,720 |
| 512 MiB | 96.57% | 1,023,301 | 398,629 |

The hit rate includes warmup. Above 128 MiB the one-million-row fixture gains no measured hit-rate benefit. The 128 MiB ten-million-row run used a pool with 16,193 accounted slots, recorded 14,931 resident nodes, and reached 80.74% cache hits. A separate one-million-row Windows process probe with 128 MiB configured reached 85,098,496 bytes peak working set, including setup and recovery verification. Budget is a capacity ceiling for accounted cache storage. Peak working set measures resident memory across the process. [Process probe](../benchmarks/raw/phase-7-8/optimized-1m-process.process.csv)

| Four-reader workload, 100,000 rows and 4 MiB | Direct point/s | Four-way point/s |
| --- | ---: | ---: |
| Mixed | 165,491 | 152,954 |
| Hot/cold | 1,427,429 | 1,385,061 |
| Sequential | 5,670,702 | 5,289,326 |

In a paired small-cache repeat at 16,384 rows, four-reader throughput fell 4.9%, from 7,360,654/s to 7,002,312/s. The 8 million/s milestone was not met in that repeat.

The hot/cold workload sends 90% of lookups to the first 1% of keys. The remaining requests sample the whole fixture. This is a two-region workload. A parameterized Zipf distribution, asynchronous prefetch, and a controlled cold OS cache remain follow-up work. The 100-million-row fixture was outside this run.

Standalone SQLite 3.55.0 with a 128 MiB page-cache setting measured 201,066 prepared point queries/s and 96,147 prepared range queries/s at one million rows. The warmed PinCore storage API was 5.33× and 4.34× those rates under its separately reported budget. Storage calls and prepared SQL have different execution costs. The archival SQLite ten-million-row result was 59,218 point queries/s and 39,741 range queries/s on the USB volume. [SQLite matched-budget data](../benchmarks/raw/phase-7-8/sqlite-128m-1m.csv) · [Historical comparisons](BENCHMARK_RESULTS.md)

## Cache-miss profile

An instrumented run at baseline revision `0fae3a6` used the one-million-row fixture. The means below are per point lookup, including hits. The scopes overlap. For example, CRC and node decoding are inside the cache-load span. The instrumented run averaged 1.06 nonroot loads and two resident lookups per point query.

| Baseline span | Mean per point lookup |
| --- | ---: |
| Resident lookup and shard lock | 0.11 µs |
| Nonroot load, I/O plus validation | 15.12 µs |
| File cursor lock acquisition | 0.04 µs |
| Seek | 0.71 µs |
| Exact file read | 6.76 µs |
| CRC32C | 2.97 µs |
| Node decode | 3.68 µs |

On the updated default one-million-row run, the cache recorded 9,817 internal and 86,377 leaf loads. The corresponding three-trial hit rate remained 63.91%, while lookup throughput rose 37.6%. Positional I/O and CRC dispatch target miss cost. A larger pool targets miss frequency. The probe counts engine file reads, including reads served by the kernel cache. It cannot infer physical reads or hardware branch misses. [Instrumented timings](../benchmarks/raw/phase-7-8/profile-baseline-phases.csv)
