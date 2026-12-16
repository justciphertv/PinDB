# Index benchmark raw data (Phase 13)

Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (scratch on C:), SQLite 3.43.2 (winsqlite3).
Summary and interpretation: docs/INDEX_BENCHMARKS.md.

* `baseline/r{100000,1000000}-{1,2}-{pindb,sqlite}.csv` - before covering scans (9a92bc5 plus
  the benchmark), 16 MiB cache, two alternating rounds per size.
* `covering/c16-*-{base,cover,sqlite}.csv` - 100k rows, 16 MiB: before covering (`base`), with
  covering scans (`cover`), SQLite.
* `covering/c512-*-{cover,sqlite}.csv` - 100k rows, 512 MiB cache (whole database cached).

Each CSV begins with `#` lines (configuration, load time, the plan of every workload), then
`workload,path,rows,ops,ns_per_op,p50_ns,p99_ns`.
