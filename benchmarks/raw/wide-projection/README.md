# Stage 4B: wide SELECT allocations (Phase 13.5)

Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:, 94-95% full; see the Phase 13.5 report on
benchmark reliability). Baseline ae357b2. Harness `pinprofile projection` (identical source in
both builds); `sqlbench` is the benchmark of record.

## Shipped
1. `QueryResult::Select.columns` is `Arc<[ResultColumn]>` shared with the prepared statement:
   each execution no longer clones every column name (width+1 allocations per query).
2. Point lookups inside row visits read the row borrowed (`Store::visit_point`) instead of
   copying the whole row: streamed point reads 20.3 -> 1.0 allocations, -30..-53% time.

`sqlbench`, 100k rows, 8 alternating rounds (`sqlbench/`), median ns/op:

| path | ae357b2 | 4B | delta |
|---|---:|---:|---:|
| point_read sql_prepared | 1,573 | 1,378 | -12.4% (8/8 rounds) |
| range_read sql_prepared | 9,175 | 8,916 | -2.8% |
| range_read sql_visit_ref | 5,708 | 5,668 | -0.7% |
| range_read sql_visit | 8,006 | 8,118 | +1.4% |
| point_read sql_unprepared | 5,356 | 5,450 | +1.8% |
| raw paths (untouched code) | | | -1.9..+3.2% (noise floor) |

Profiler, 20k rows, 8 rounds (`z*-*.csv`, `summ2.py z final`): owned point reads -4% (1 col)
to -50% (64 cols); allocations per owned point read 100.7 -> 35.7 at 64 columns. Narrow
(1-8 column) ranges measured +2..+10% in this profiler, but each shipped change alone measured
within +-1% (`bis*`: `vpoint`, `varc`), neither touches per-row range code, and `sqlbench`
range paths are within noise. Treated as code-layout sensitivity, not a per-row cost.

## Rejected
Building rows wider than 16 columns without a per-row allocation (a 64-slot stack buffer, then
a heap buffer reused across rows, then a separate wide scan closure). Wide streamed rows went
from 1 allocation per row to ~5 per query and 32-64-column ranges got 3-7% faster, but every
variant slowed narrow ranges by 4-10% (`bis*`: `vwide` alone +4..+7%). Narrow ranges are the
common case, so rows over 16 columns still allocate once each.

`first-full-matrix/` is the first 4-round, 100k-row run (six schemas, widths 1-64) of the
64-slot stack buffer variant, kept as evidence.
