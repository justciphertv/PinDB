# The committing thread frees its own write set

Cloud VM, 4 vCPUs, Linux; `main` is a8c67e0. `idxbench-ab.csv` (build, round, workload, path, rows, ops, mean ns,
p50 ns, p99 ns): six alternating rounds, `--insert-batches 30 --update-ops 300`, default configuration. Median p50
per row: plain insert 3.72 to 3.27 µs, indexed insert 10.84 to 9.61 µs; every round of the change was faster than
the median of main for both. The VM ran slower than in earlier sessions (plain inserts measured about 2.5 µs then),
so compare within this file only. Updates (300 per round, no log reuse yet) were too noisy to read.

A first experiment that never freed the write set on the worker gave indexed inserts 10.23 to 9.44 µs and no change
to plain ones; perf showed the worker's frees waiting on the allocator lock of the committing thread
(`__lll_lock_wait_private`, about 3% of samples).
