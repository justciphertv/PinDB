# Large-database read performance: 1M rows, 16 MiB

Revision `39d9b59e447488be8a33ae32f2c92f34afd14cbe`, defaults Key Format 1 / WAL v1 vs amalgamated SQLite 3.55.0, prepared owned SQL, one worker. Two independent process pairs (PinDB→SQLite, SQLite→PinDB), three recorded trials per process. Each process uses the same schema, deterministic inputs, transaction sizes, nominal 16 MiB budget, 8 KiB pages and checked results. Fixtures are checkpointed before read timing. PinDB uses its normal synchronous durability; SQLite explicitly uses WAL/FULL. The engines have different automatic checkpoint policies and cache budget accounting; incidental write timings are diagnostic only, not a matched write qualification. Database files were on the same C: Intel NVMe; code, build output and logs were on D:. The D: USB seed attempt was stopped before measurements because its setup rate was too low. All C: storage-sensitive results are provisional (about 3–4% free).

## Results

Each range below is the two process-level trial medians, in µs per operation (not the median of pooled latency samples).

| Workload | PinDB | SQLite | PinDB p99 | SQLite p99 |
|---|---:|---:|---:|---:|
| Random primary key | 11.75–12.09 | 9.57–9.75 | 28.2–30.1 | 22.6–22.7 |
| Non-covering unique lookup | 26.61–27.06 | 15.51–15.53 | 50.6–52.0 | 31.4 |
| Covering 32 rows | 22.03–23.22 | 8.30–8.64 | 47.8–56.8 | 10.4–17.3 |
| Covering 1,024 rows | 263.25–264.29 | 159.48–161.03 | 356.3–413.3 | 210.7–263.0 |

All four workloads lost in both orders. Even borrowed projection did not close the range gap (19.39–22.43 µs for 32 rows). No release minimum or target was changed. See [validated process summaries](../../benchmarks/raw/codex-engine-39d9b59/nvme/verified-summary.csv), [run order](../../benchmarks/raw/codex-engine-39d9b59/nvme/baseline-order.log) and adjacent CSV/stderr for individual trials and query plans.

## Coverage limits and next steps

- These are freshly seeded, engine-cache-active runs with no OS cache purge. Cache misses, physical disk reads and bytes physically read per query cannot be inferred from those timings. The existing matched harness emits mean/p50/p99, not p95/p99.9; those percentiles must be added before a wider matched claim. File-object diagnostics in the buffer-pool report are not SQL benchmarks.
- No matched SQLite concurrency, mixed workload, scan interference, 4–512 MiB sweep, or 10M SQL run was performed as part of this stage. Stage the next experiments around a reused read-only fixture, cache/stat deltas scoped to timed queries, and a volume with adequate free space. Match per-connection or total cache budgets explicitly for concurrent SQLite.
- Suspected P1 contributors are the larger working set and synchronous positioned read plus full page/node decode on each miss. Source and profiling belong in [buffer pool](BUFFER_POOL_OPTIMIZATION.md). Re-measure hot, cold-engine/warm-OS and explicitly cold-OS paths separately; qualify exact production candidates only.
