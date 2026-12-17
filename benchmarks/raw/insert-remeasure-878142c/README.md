# Stage 1D: idxbench re-measure after shared staging nodes

Host: Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:), 16 MiB cache.
Fixture: `idxbench --rows 100000 --trials 3 --ops 10000 --update-ops 50 --insert-batches 3`
(three indexes; inserts commit 500 rows per durable transaction).
Builds: `6b2e457` (before Phase 13.5–13.7 storage work), `878142c` (HEAD),
SQLite 3.43.2 (`sqlite-idxbench`). Three rounds, order alternated (`idx-ab.sh`).
Values are medians of the three round means, µs/op.

| Workload | 6b2e457 | 878142c | Δ | SQLite |
|---|---:|---:|---:|---:|
| insert, 3 indexes (per row) | 27.76 | 24.67 | −11.1% | 6.58 |
| insert, no index (per row) | 9.20 | 8.63 | −6.2% | 2.52 |
| durable indexed update | 1864 | 1860 | −0.2% | 825 |
| PK point (prepared) | 4.49 | 4.49 | 0% | 4.19 |
| unique-index point, non-covering | 12.50 | 12.70 | +1.6% | 5.14 |
| 16-row prefix, covering | 9.45 | 9.39 | −0.6% | 6.38 |
| 32-row range, covering | 10.89 | 10.89 | 0% | 9.00 |
| 1,024-row range, covering | 218.5 | 215.6 | −1.4% | 181.9 |

Targets not met: indexed insert ≤ 15 µs (24.7), plain insert ≤ 5 µs (8.6),
non-covering lookup ≤ 5 µs (12.7). Reads are unchanged, as expected: the
staging change only touches the commit path.

Read latencies on this day are 5–10% above the Phase 13 covering run
(`benchmarks/raw/index-bench/covering/`); compare within this table only.

A first attempt overlapped a second copy of the script and was discarded;
these files come from the clean rerun.
