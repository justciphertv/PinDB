# Buffer pool and cache-miss investigation

Baseline `39d9b59e447488be8a33ae32f2c92f34afd14cbe`. This is a read-path investigation; it does not change cache defaults, publication, checkpoints, integrity checks, or any format.

## Path and invariants

`SnapshotPager::load` (`crates/pincore/src/database.rs:847–904`) checks visibility, takes one of 64 hashed load gates after a cache miss, and rechecks before I/O. It reads and decodes outside the history lock, reacquires the lock, and admits the immutable node only if publication did not overlap. It can use a retained version instead, and the bounded locked fallback maintains progress. `ImageReader::read_with` (`:970–980`) checks physical id and generation, checksum and framing before the B-tree decoder. Replacement in `NodeCache::admit_loaded` (`crates/pincore/src/btree.rs:1014–1067`) is separate from visibility and invalidation. Hits, coalesced loads, collisions, evictions and pinned bypasses are distinct; an engine file read is not proof of physical I/O. Direct placement is default. Four-way FIFO with internal-page preference is already opt-in (`btree.rs:781–787,857–865`). Lending scans can already suppress cold sibling admission.

## Measured (P1): miss work and Windows file-object scaling

`miss_cost_breakdown` on Windows measured 3.182 µs/page for I/O plus CRC/header (0.620 µs CRC alone), 2.268 µs for node decode including slot checks, and 5.850 µs end to end. That microbenchmark sampled two warm-OS pages, so these costs are diagnostic, not a breakdown of the 1M SQL result. [Raw output](../../benchmarks/raw/codex-engine-39d9b59/miss-cost.stderr).

`SnapshotFile` duplicates one synchronous file handle (`crates/pincore/src/file_pages.rs:75–103,186–191,302–310`). In an isolated 256 MiB warm-OS file, single-thread reads were similar with duplicated versus independently opened handles. At high concurrency, they differed substantially. The probe validated every returned page and alternated handle configurations across three rounds. Median operations/s and p99 below:

| Workers | Duplicate ops/s | Separate opens ops/s | Duplicate p99 | Separate opens p99 |
|---:|---:|---:|---:|---:|
| 1 | 175,781 | 180,547 | 16.0 µs | 13.9 µs |
| 4 | 144,083 | 258,016 | 539.3 µs | 53.4 µs |
| 16 | 97,978 | 262,643 | 4.05 ms | 342.4 µs |
| 64 | 128,818 | 334,245 | 13.38 ms | 1.08 ms |

This isolates a shared-file-object bottleneck without the buffer pool, history gate, or decoder. It does not quantify how much of engine p99 it explains. The separate-open candidate was rejected: a companion probe reproduced Windows `ERROR_LOCK_VIOLATION` (33) on a positioned read through an independent open while the owner held the existing exclusive lock. The owner's clone could read, and the independent handle could read after unlock, consistent with [Microsoft's LockFileEx semantics](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-lockfileex). Do not weaken or move the lock to obtain the timing improvement. [Raw timings and p95/p99.9](../../benchmarks/raw/codex-engine-39d9b59/positioned-windows.csv) · [lock check](../../benchmarks/raw/codex-engine-39d9b59/positioned-lock-windows.log).

On the Linux qualification VM the same synthetic probe did not reproduce the duplicate-handle collapse: duplicate `read_at` rose from 698k ops/s at one worker to 2.32M at 64, versus independent opens at 682k and 2.25M respectively. At 64 workers the within-host p99 values were 2.37 and 2.33 µs. The Linux lock still rejected a second lock but allowed a positioned read by the distinct handle, consistent with this runtime's advisory exclusion. These are within-host comparisons on different systems; do not read absolute Windows/Linux ratios as an engine or hardware comparison. [Linux I/O data](../../benchmarks/raw/codex-engine-39d9b59/linux/positioned-linux.csv) · [Linux lock check](../../benchmarks/raw/codex-engine-39d9b59/linux/positioned-lock-linux.log).

The 1M/16 MiB `pinprofile lookup` non-covering stage measured 25.64 µs/query mean, 24.5 µs p50, 11.13 pool hits and 1.88 misses/query, and 12.64 allocations/query (16,584 allocated bytes/query). The counting allocator and layout scope differ from `idxbench`; use these as diagnostics, not as an attribution by subtraction. [Raw profile](../../benchmarks/raw/codex-engine-39d9b59/lookup-1m.stdout).

## Small independent cache change: select the existing four-way policy

The first cache experiment was configuration-only: test the existing opt-in policy instead of introducing another eviction algorithm. `pinbench --wal --borrowed --reads-only --cold-engine-cache` ran on a distinct 1M-key, 64-byte-value fixture, 16 MiB, with a fresh engine cache and warm OS. Two reversed-order pairs per worker count shared seed and operations. This is the direct WalTree read API, not matched SQL or a snapshot-publication stress test. The effective capacities are 2,017 pages (direct) and 1,985 (four-way) from set rounding at the same nominal budget.

| Workers | Direct → four-way point kops/s | Direct → four-way 32-row range kops/s |
|---:|---:|---:|
| 1 | 103.65 → 105.63 | 84.51 → 81.94 |
| 4 | 87.45 → 88.80 | 72.76 → 74.59 |
| 16 | 85.44 → 85.62 | 67.84 → 68.83 |
| 64 | 86.10 → 88.07 | 64.76 → 66.40 |

At one worker, internal loads fell from 350 to 37 but total misses only fell from 18,973 to 18,568; point improved modestly and range regressed in both orders. The 16-worker point results changed direction between orders. At 64 workers point throughput remains below one worker for both policies. Do not change the default. Keep the existing opt-in unchanged; no new production candidate was retained. See the `pool-w*` logs in [raw evidence](../../benchmarks/raw/codex-engine-39d9b59/).

## Disposition

Prioritize a Windows read-concurrency design only after proving that lock exclusion, partial/short reads, read-vs-publication version checks, page reuse, concurrent recovery/shutdown and bounded memory still hold. An overlapped I/O design is a research candidate, not a landed change. Do not bypass or move the existing lock to get better numbers. Test cache placement/admission separately; changing cache policy cannot remove the cost of misses that still reach the shared handle. Profile striped gate wait, duplicate lookups, admission lock duration and physical I/O separately before changing loader counts or replacement policy. Do not treat improvement on unlocked synthetic files as a qualified production improvement.
