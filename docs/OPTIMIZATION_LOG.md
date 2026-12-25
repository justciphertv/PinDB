# PinCore storage optimization log

The task started at report revision `1d2adff` with the previously measured 16-byte CRC32C change in the working tree. Commit `16f84d0` records that exact starting engine. All current deltas use it as the baseline unless marked historical. [Benchmark results](BENCHMARK_RESULTS.md)

| Revision | Change | Evidence |
| --- | --- | --- |
| `16f84d0` | Process CRC32C in 16-byte blocks | Existing bitwise reference, arbitrary split updates, page and WAL corruption tests. |
| `0d8c8de` | Cache validated read nodes and lend rows | Two-page lookups spent 10.44 µs in file access, 5.50 µs in CRC32C and 8.57 µs in node decode in the instrumented baseline. With the fixture resident, cached reads skip those repeated costs. |
| `0aa959c` | Pack ordered right-edge splits and elide identical-value writes | Ordered leaf occupancy rose from 50.2% to 88.8%. The file fell from 299 physical pages to 170. An identical write changed zero WAL or tree bytes. |
| `ac5abb2` | Pin the root, shard the node cache and borrow validated page payloads | The root no longer competes with data pages for a slot. File and staged traversal drop an intermediate payload allocation and copy. The four-reader runs exposed contention in the original single cache lock. |
| `00efc33` | Extend PinBench and SQLite reference measurement | Owned and borrowed reads, hit/miss and sequential workloads, variable scan bounds, concurrent readers, storage accounting, configurable fixture sizes, and checkpointed mixed cycles. |

## Experiments and limitations

- The chunked zero-space scan tested during the prior CRC32C work produced a small and inconsistent end-to-end benefit. The first changes retained the existing free-space validation. [Zero-scan experiment](../benchmarks/raw/storage-optimization)
- The first direct-mapped cache used one mutex and allowed collisions with the root. The latter was reproducible in a unit test. Root pinning and sharding helped concurrent point lookups. Single-reader trade-offs and larger-fixture miss rates are reported separately. [Read performance analysis](READ_PERFORMANCE_ANALYSIS.md)
- A 4 KiB page build failed the maximum-record invariant. The 16 KiB and 32 KiB scratch builds raised bytes per changed frame. The 8 KiB revision remains the supported layout. [Storage efficiency analysis](STORAGE_EFFICIENCY_ANALYSIS.md)
- The initial 10-million-row USB run spent too much time in 256-row setup commits. The retry uses larger durable setup batches. Read query sizes and the measurement loop are identical.
- Prefix compression and compact slots offer a smaller upside for this fixture than filling existing leaves. The work kept the current key size limits, raw binary ordering, and format revision. [Storage efficiency analysis](STORAGE_EFFICIENCY_ANALYSIS.md)

## Verification

Regression coverage includes scoped borrowing, cache eviction and invalidation, file and staged page generation checks, concurrent immutable reads, snapshot visibility, sequential splits, unchanged writes, and reopen. The existing reference-map and torn-write crash matrices ran in the local suites. [Verification data](../benchmarks/raw/storage-optimization) · [Storage format](STORAGE_FORMAT.md)

## Phase 7–8

| Revision | Change | Result |
| --- | --- | --- |
| `e6f9915` | Budgeted pools, positional page reads and runtime hardware CRC32C | Default one-million-row throughput rose 37.6%. The 128 MiB four-way experiment reached 1.07 million lookups/s. |
| `b0ce6ba` | Opt-in WAL deltas backed by full replay anchors | 180.72 amortized WAL bytes per hot 64-byte update including the full anchor. |
| Phase benchmark and validation commit | Group cap and timing observer, scale and SQLite workload comparisons | Direct cap 16 reached 4,074 tx/s at 2.43 ms p99 in the observed round. The buffered tail remained variable. |

The first 4 MiB sweep hit a full system drive. The repeated run used fresh scratch space. Four-way placement lost to direct mapping at equal 4 MiB budgets on the 100,000-row concurrent tests. The 256 and 512 MiB budgets did not improve the one-million-row hit rate above 128 MiB. Direct-journal compact p99 worsened in the controlled hot-page comparison despite lower WAL bytes. The earlier group-cap behavior remains the default. [Phase archive](../benchmarks/raw/phase-7-8/)

## Scan admission and queue phase follow-up

- Retain opt-in sibling admission bypass for known one-pass scans. The 500K-row sweep at 4 MiB delivered 2.56× hot point throughput, while a cache-resident repeated range favored normal admission by 4.22×. Default admission stays enabled.
- Extend the existing queue observer with same-drain persistence timers. The buffered tail often carried a prior group's sync stall. The direct tail included both WAL sync and journal write-through stalls. Preserve the queue drain policy until arrival-rate experiments can separate batching effects from persistence variance.
- This follow-up did not change the storage format or publication ordering. Random multipage write reduction and controlled device and scheduler telemetry remain separate work. [Follow-up data](BENCHMARK_RESULTS.md#follow-up-scan-admission-and-commit-profiling)

## Phase 9 transaction management

- Established the local `4f7322d` baseline and preserved the Phase 7–8 branch.
- Added the shared reader and commit manager with before-image versioning, queued first-committer-wins validation, and checkpoint barriers.
- Measured an initial per-page version gate cost. Cached the resolved root per snapshot, then measured both the raw engine and transactional entry points again. The initial historical path decoded on every lookup. Retaining validated decoded nodes moved that work to the writer once per displaced page.
- Reserved history before copying images and added explicit pressure errors. An oversized commit can proceed with temporarily paused admission only when it owns all current pins.
- Exercised mixed ratios, matched SQLite WAL snapshots, long-lived history pressure, structural reuse, and ambiguous publication recovery. [Phase 9 evidence](BENCHMARK_RESULTS.md#phase-9-transactional-storage)

## Snapshot admission follow-up

- Reproduced exclusive registry contention on the Phase 9 baseline and added a test that holds the version gate while another thread registers and releases a snapshot.
- Split the active transaction capacity across bounded registry shards. Keep the current pin count separately and move only live older boundaries into per-shard maps at publication.
- Preserved coherent group publication and checked the global cap under contention and reclamation across different shards. No storage encoding changes were needed. [Decision record](adr/0009-shard-snapshot-admission.md) · [Measurements](BENCHMARK_RESULTS.md#snapshot-admission-follow-up)

## Shared commit tail follow-up

- Added opt-in phase samples for the shared transaction coordinator and a PinBench capture mode. Samples include queueing, validation and staging, history work, persistence, visibility, and releasing snapshot pins.
- WAL and journal persistence were the largest timed components in slow groups. Repeated direct-journal controls qualify the uncertainty around the earlier snapshot-sharding comparison.
- Reverted the fresh-stage fork experiment after per-group staging timings failed to show consistent savings. The candidate's faster client run remains in the archive. [Latency analysis](TRANSACTION_LATENCY_ANALYSIS.md#shared-coordinator-commit-phases)

## Commit coalescing follow-up

- Compared immediate drains with short yielding and parked windows under concurrent durable writers. The controlled direct-journal repeat favored an 80 µs yielding window. Enabled it as an opt-in construction option with immediate draining as the default.
- Rejected an 80 µs parked wait after the measured formation tail reached about 15 ms. Archived its standalone reproduction patch.
- Measured CPU, mixed traffic, and low-width behavior. Preserved FIFO maintenance barriers and per-transaction WAL records. [Results](TRANSACTION_LATENCY_ANALYSIS.md#bounded-group-coalescing)

## Phase 10 relational foundation

| Revision | Change | Evidence |
| --- | --- | --- |
| `1b0f803` | Starting Phase 9 checkpoint | Archived raw and snapshot baselines |
| `c46556e` | Native value validation and versioned binary rows | Round trips, malformed frames, bounds, floats and projection |
| `5590208` | Namespaced catalog, DDL, typed CRUD and schema validation | Stale DML rejection, rollback, historical schema and torn-page replay |

The shared tree and immutable table descriptors reuse existing storage and avoid catalog lookup on every row access. Prepared primary keys avoid key encoding per operation. A separate tree per table, eager row migration and a process-wide metadata cache were evaluated as designs and deferred. [Performance and limitations](RELATIONAL_PERFORMANCE.md)

## Relational profile follow-up

Paired snapshot reads found that pool capacity dominated decoded projection on the million-account fixture. The same fixture attributed 17 MB to leaf row keys and measured 89.25% mean leaf occupancy. Single-INT64 typed lookup now avoids a heap allocation and improved the 16,384-row test 15.9%. The file format stays unchanged. [Method and evidence](RELATIONAL_PROFILE.md)

## Phase 11 PinSQL

| Revision | Change | Evidence |
| --- | --- | --- |
| `d8a6b1a` | Explicit-stack Pratt parser with bounded output depth | Small-stack tests exercise deep parentheses, unary operators and long binary chains. |
| `3db9ecd` | Primary-key point, prefix and range access paths | Generated predicates compare access results and residual filters with a full scan. |
| `19e7cb3` | Reused AST and plans with snapshot-aware schema guards | Tests cover old and new snapshots. Prepared point reads took 4.77 µs versus 10.27 µs unprepared on the warm fixture. |
| `4c27d17` | Execution through existing relational transactions | Storage tests cover statement rollback and key-changing updates. Row sources materialize, and write scans page through key space. |
| `84f908e` | Measured SQL against raw and typed operations | Published timings, fuzz results and SQLite differential data. |

Prepared and unprepared timings include parameter checks and schema validation. Each timing
measures an end-to-end call. [SQL benchmark methods](SQL_BENCHMARKS.md)

## Phase 12G contiguous query results

| Change | Evidence |
| --- | --- |
| `QueryResult::Select` stores rows in contiguous 4,000-value chunks (`pinsql::Rows`); the point fast path adopts its row vector as the first chunk | Prepared 32-row range -15% Windows, -5% Linux; 1,024-row narrow result 168 → 102 µs, 1,040 → 17 allocations, drop 24 → 1.3 µs |
| `pinprofile results` | Five table shapes, 1–100,000 rows, owned and streamed paths, allocations, peak heap, drop and first-row time; compiles against both layouts |

Rejected: one growing vector per result (15–50% slower for wide 10,000–100,000-row results from
growth copies, up to 1.5× peak memory); 8,192-value chunks (fastest on Windows, but above glibc's
128 KiB mmap threshold, so each chunk was mapped and unmapped per result on Linux). Open: on
glibc, large results lose to the old layout when malloc trims freed chunks back to the OS; a
bounded per-thread chunk reuse cache would avoid the refaults at the cost of retained memory and
was not built. [Query memory](QUERY_MEMORY.md#result-layout-phase-12g)

## Phase 12H single-flush commit

| Change | Evidence |
| --- | --- |
| `pinprofile barrier` | Plain-file persistence sequences: one flush, sequential pair, write-through slot, parallel pair, mirrored record |
| `pinprofile commit` | Durable updates at 1–32 writers with group size, WAL-sync and journal phases, WAL bytes per commit, checkpoint and reopen time |
| Crash-matrix case for a lost journal write | Acknowledged commit survives; lost-tail detection for the newest commit lapses if the device also drops its flushed WAL bytes |

Stopped: single-barrier designs A and B cannot keep lost-tail detection. Rejected on
measurement: a mirrored two-file commit (parallel flushes do not overlap on NTFS; no gain over
the direct journal). Kept: two-flush default; `windows-direct-journal` stays opt-in.
[Unified commit WAL research](research/UNIFIED_COMMIT_WAL.md#phase-12h-single-flush-qualification-2026-12-15)

## Phase 12 stabilization

| Change | Evidence |
| --- | --- |
| Bounded result-chunk cache: up to four emptied 125 KiB chunks per thread, 512 KiB per thread and 16 MiB per process by allocation capacity, configurable and disableable through `Limits`, `trim_result_cache()` | Linux one-thread results of 10,000–100,000 rows that 12G made 16–54% slower than the original layout are now 5–24% faster than it; cache off restores 12G behavior within noise; point reads unchanged |
| `pinprofile workers`: 1–64 concurrent sessions, p50/p95/p99, CPU, minor faults, peak RSS and retained cache bytes per cell; `results` reports retained cache bytes and RSS | Windows and Linux matrices, one million rows on Linux |
| `Node::search` compares keys eight bytes at a time instead of calling `memcmp` per probe | Paired: point lookups −8% to −9%, range setup −8%, borrowed 32-row range −4.9% |
| Range cursors take ownership of the encoded upper bound | One allocation fewer per range scan; about −50 ns on setup |
| `tokenize` reserves about one token per three source bytes | Tokenize −33% (Windows) / −35% (Linux); parser allocations 12 → 10 |
| `pinpower` durability harness: deterministic transactions, independent acknowledgment ledger (file or TCP), WAL/journal and page validation, repeated recovery, process-kill cycles | 8 buffered and 6 direct-journal kill cycles on Windows and 20 on Linux passed; detects an injected lost acknowledgment |

Rejected or not pursued: binary search over reserved words (parse +12.7%); inline small-string
identifiers and boxed binary-expression pairs in the public AST (about 2% of an unprepared
read, about 120 call sites); a database-scoped or hybrid chunk pool (per-chunk synchronization
without a measured need); holding the snapshot history lock across descent and cross-statement
leaf hints (correctness cost under concurrent writers and page reuse). The 12% single-row TEXT
difference reported after 12G was not reproducible in fifteen paired rounds on either platform.
[Phase 12 report](PHASE12_PERFORMANCE_REPORT.md) · [Query memory](QUERY_MEMORY.md#result-chunk-cache-phase-12-stabilization)

## Three-stream CRC32C (Dec 2026)

The x86-64 and AArch64 CRC32C now runs three independent 512-byte streams per round and combines them with
precomputed zero-byte shift tables, which hides the CRC instruction's latency. Results are bit-for-bit the same (the
bitwise reference test now covers lengths across the round boundaries). On the cloud VM an 8 KiB page checksum went
from 941 to 359 ns, durable indexed updates from 502 to 476 µs and indexed inserts from 9.83 to 9.01 µs per row.
AArch64 was compiled and linted but not run. [Raw results](../benchmarks/raw/crc-interleave/README.md).

## WAL space reuse on by default (Dec 2026)

The owner approved making `reuse_wal_space` the default ([ADR 0021](adr/0021-wal-space-reuse-default.md)). At the
default 64 MiB checkpoint threshold a durable indexed update went from 427 to 346 µs at the median once both logs
had been filled; SQLite took 122 µs. Commit 40de5ed first made a clean shutdown cut the old log bytes, so reuse
databases keep the clean-close fast open. [Raw results](../benchmarks/raw/wal-reuse-default/README.md).

## In-memory node search index: rejected (Dec 2026)

A per-node in-memory index (shared key prefix, an eight-byte word per record, cached key positions; no format change)
cut a point lookup's instructions by about 15%. It brought the primary-key join to 0.83 of its time (2.1 times
SQLite's, from about 2.3), but random point reads in `sqlbench` ran 4–13% slower in time with level instruction
counts. Indexing interior nodes alone gave joins nothing. The owner chose to drop it.
[Write-up and patch](../benchmarks/raw/tree-lookups/README.md).

## Join probes reuse visited leaves (Dec 2026)

An index nested loop probing a primary key on a read snapshot opens the right table once and reads through
`ReadTable::probe`, which keeps up to 64 visited leaves with their separators and searches only the one covering a
later key. `joinbench pk_join` went from 6,846 to 5,587 instructions per joined row and to 0.77 of its time, 1.85
times SQLite's (from about 2.4); point reads are level. [Raw results](../benchmarks/raw/join-probe/README.md).

## Range-end check once per leaf (Dec 2026)

The B-tree cursor checks a scan's upper bound against a leaf's last key once and skips the per-entry comparison
for the rest of that leaf, and splits each record once. `joinbench full_scan` went from 709 to 650 instructions
per row (−8%); times on the VM were too noisy to read. [Raw results](../benchmarks/raw/scan-bound/README.md).

## Leaf-at-a-time scans (Dec 2026)

The SQL store's primary-key range visit reads rows through `RowCursor::visit_rows`, which hands out a leaf's rows
in one loop with the range end checked once per leaf. A full scan went from 650 to 580 instructions per row (571
with a BIGINT-first filter comparison; 709 the morning before). Whole-table grouping ran 0.93 of its time; full-scan
times were within this VM's noise. [Raw results](../benchmarks/raw/leaf-scan/README.md).

## Cheaper row decode (Dec 2026)

Row views hold their Row Format 3 sizes by reference (`RowRef` 152 to 128 bytes, no `memcpy` per move), and the
read path builds its errors only when they happen (`ok_or_else`): an eagerly built `Error` was dropped on every
successful call. A scanned row went from 571 to 458 instructions. Full scans ran 0.86 of their time (1.5 times
SQLite's) and top-k 0.83 (2.1 times), each in 6 of 6 rounds. [Raw results](../benchmarks/raw/row-decode/README.md).

## Top-k checks rows before copying them (Dec 2026)

An `ORDER BY ... LIMIT` over a scan reads its sort keys from the borrowed row and compares them with the last kept
row before copying anything, so rows that cannot make the cut are never copied or evaluated twice. `joinbench top_k`
went from 1,036 to 564 instructions per row and to 0.35 of its time in 6 of 6 rounds, 0.92 of SQLite's (from about
2.1 times). Other paths do the same work. [Raw results](../benchmarks/raw/top-k-scan/README.md).

## Cheaper row fetches for index joins (Dec 2026)

Tree-page search reads the slots it probes without a range check, a `Result` or a `memcmp` call per step; operator
rows hand out their value views from a stack array; and joins copy a left row once per probe rather than once per
match. `joinbench left_join` did 13% less work and ran in 0.79 of its time (1.83 times SQLite's, from about 2.3 in
the same run), `group_join` 0.87 (1.99 times), `pk_join` 0.86 (1.51 times), and prepared point reads were faster on
every path. [Raw results](../benchmarks/raw/join-rows/README.md).

## Leaf records without per-record range checks (Dec 2026)

Cursors step through a leaf's records without a checked slot read or a `Result` per record. `joinbench full_scan`
went from 508 to 492 instructions per row (−3.1%), below this VM's timing noise.
[Raw results](../benchmarks/raw/scan-records/README.md).

## Row checks once per cached leaf (Dec 2026)

A primary-key scan checks a cached leaf's rows once per row layout and marks the leaf; later scans read marked
leaves without repeating the row check ([ADR 0024](adr/0024-row-checks-once-per-cached-leaf.md)). `joinbench
full_scan` did 11% less work and ran in 0.89 of its time (10 of 10 rounds), `top_k` 0.91.
[Raw results](../benchmarks/raw/row-check-once/README.md).


Dec 24, 2026. The per-thread reader cache default fell from 256 to 32 pages (about 256 KiB per reading thread). Peak
memory over the release-gate concurrency cells went from 83.8 to 55.3 MiB (SQLite 34.5); reads from 4 to 16 threads
stayed at 0.93 to 1.12 of before, still 1.4x to 2.3x SQLite, and single-thread reads were level across reruns.
[Raw results](../benchmarks/raw/reader-cache-32/README.md).

Dec 24, 2026. Loading a page checks its record layout without sorting record positions: two stack bitmaps mark where
records start and end, and one walk in byte order checks overlap and zero free space with the same verdicts. 1M-row
point reads with a 16 MiB cache ran at 0.86 to 0.87 of before (4 of 4 rounds), index range reads 0.94 to 1.00; they
are still 0.44 to 0.69 of SQLite's speed. [Raw results](../benchmarks/raw/page-check-bitmap/README.md).

Dec 24, 2026. The commit thread starts with the first commit, checkpoint, rotation or verify instead of at every open
([ADR 0025](adr/0025-coordinator-starts-with-first-command.md)); a database that is only read never starts it. Startup
benchmarks now also time opening through the first row. Clean open went from 99 to 55 µs (SQLite 75), the first read
from 36 to 26 µs (SQLite 5), and opening to the first row from 136 to 80 µs, level with SQLite's 80 (3 of 6 rounds
faster). [Raw results](../benchmarks/raw/lazy-coordinator/README.md).

Dec 24, 2026. Loading a page whose records are not packed checks record overlap and free space 64 bytes at a time (the
parity of record starts and ends gives which bytes are inside a record), with the same verdicts. At 1M rows with a
16 MiB cache: prefix_eq16 0.83 of before (8 of 8 rounds), range1024 0.94 (8 of 8), point reads 0.98 to 0.99;
insert_plain timed 1.12 of before for reasons not found (commit thread work was level). [Raw
results](../benchmarks/raw/overlap-words/README.md).

Dec 24, 2026. Reads load pages with lighter checks ([ADR 0026](adr/0026-lighter-page-checks-on-read.md)): checksum,
headers, directory, record bounds and record format, but not record overlap, free space or key order, which writes,
`verify` and `check_pages_on_read` still check; each placed record's key is checked against its neighbours. At 1M rows
with a 16 MiB cache: pk_point 0.86 of before (6 of 6 rounds), unique_point 0.87, prefix_eq16 0.79, range32 0.90; writes
level by exact counts. [Raw results](../benchmarks/raw/lighter-read-checks/README.md).

Dec 24, 2026. A page that a read snapshot loads is read into a heap buffer that the decoded node keeps, instead of a
zeroed stack buffer whose area was then copied into the node. At 1M rows with a 16 MiB cache: pk_point and
unique_point 0.89 of before (9 of 12 rounds), prefix_eq16 0.95, ranges and writes level (commit-thread instruction
counts level). [Raw results](../benchmarks/raw/page-copy-once/README.md).

Dec 24, 2026. An equality on every column of a unique index reads the entry by its exact key and then
its row, instead of opening an index cursor over the range. `unique_point` work per operation: 18%
fewer instructions with a warm cache, 7% with a 1 MiB cache; 100k rows 0.84 of before (17 of 20
paired rounds), about SQLite's speed; 1M rows level, where page misses dominate. A larger per-thread
copy cache for interior pages (64, 128 pages) was tried and was no faster.
[Raw results](../benchmarks/raw/unique-point-reads/README.md).

Dec 25, 2026. A reading thread's private copy of an interior node is displaced only by a node higher
in the tree, instead of by every node that misses in its slot: at 1M rows most lookups had copied an
8 KiB interior page and discarded another. 1M-row `unique_point` 5.3% fewer instructions; timing
0.89 (paired, 10 rounds) and 0.98 (8 rounds, noisier VM); inserts level.
[Raw results](../benchmarks/raw/reader-cache-keeps-interior/README.md).

Dec 25, 2026. Gate runs at 2fc02ac (two, 4 rounds each) on a VM that ran SQLite 20-55% slower than for the 792ebea
run: 15-16 passed, 10-13 unresolved, 15-17 failed of 43 (792ebea: 24, 1, 18). The startup cells look worse but
792ebea is just as slow on the same machine. unique_point at 1M 0.56x to 0.75x SQLite, pk_point at 1M 0.72x to 0.89x.
[Raw results](../benchmarks/raw/gate-cloud-2fc02ac/README.md).

Dec 25, 2026. A bound table and the prepared statement's table guards share the table's schema and name instead of
copying them, and the name lookup borrows them: 12 fewer allocations and 3.1% fewer instructions per unprepared
point-plus-range pair. Unprepared point reads 0.95 of before (7 of 8 rounds), first read after open 0.96 (5 of 8).
[Raw results](../benchmarks/raw/plan-shared-names/README.md).
