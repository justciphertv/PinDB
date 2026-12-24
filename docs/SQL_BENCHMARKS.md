# PinSQL benchmarks

`crates/pinsql/examples/sqlbench.rs` measures the same three operations on one table through five
access paths. It sits in `pinsql`'s examples, not `pincore`'s, so `pinbench` keeps measuring storage
only and the crate graph has no cycle (see [SQL_ARCHITECTURE.md](SQL_ARCHITECTURE.md)).

## Fixture

One table, built fresh for each path so no path sees another path's writes:

```sql
CREATE TABLE accounts (id BIGINT PRIMARY KEY, name TEXT, balance BIGINT)
```

- Rows: `id` from 0 to `rows - 1`, default `rows = 100000`. Keys are dense.
- `name` is `acct-<id zero-padded to 8 digits>`, so every row's identity is checkable from its key.
- `balance` is `(id * 37) mod 100003`, a deterministic value.
- The raw `pincore` path stores the same logical row as bytes: the id (8 bytes, big-endian),
  the balance (8 bytes, little-endian), then the name. The key is the id as 8 big-endian bytes.

## Workloads and paths

| Workload | Operation |
| --- | --- |
| `point_read` | One row by primary key. |
| `range_read` | 32 consecutive rows by primary key (`id >= s AND id < s + 32`). |
| `update_one` | One row by primary key sets `balance` to a unique value. |

| Path | What it measures |
| --- | --- |
| `raw_autocommit` | pincore `Database`: one `begin_read` (reads) or `begin_write` + `put` + `commit` (updates) per operation. |
| `raw_read_txn` | pincore `Database`: one read transaction held for the whole trial. Reads only. Updates would need a write transaction per commit, which is `raw_autocommit`. |
| `relational_typed` | `RelationalDatabase` typed API: one read or write transaction per operation, `open_table`, `get`, `scan`, `update`. |
| `sql_unprepared` | `Session::execute` with the SQL text built for each operation. Autocommit. |
| `sql_prepared` | `Session::prepare` once, then `execute_prepared` per operation. Autocommit. |

`raw_read_txn` has no update row, because a raw write transaction is one commit by construction
and the two raw update paths would be identical.

## Correctness checks

Every operation checks what it returned:

- Reads verify the row's identity (its id, or its key for raw) and its values (name and balance)
  inside the timed loop. A range verifies that it returns exactly 32 rows, in order, with the
  expected ids. A missing row fails the run.
- Updates are verified after the timed section: each updated row is read back and must hold the
  value just written. An update that reports the wrong affected count fails the run.
- Each path builds its own fixture, so the read workloads always see the original balances (the
  update workload runs last on each fixture).

A failed check stops the run with an error. Results from a run that errored are not reported.

## Output

stdout: `#` header lines, then the CSV

```
workload,path,rows,ops,ns_per_op,p50_ns,p99_ns
```

Each value is the median over trials: `ns_per_op` is the median of per-trial mean latency, `p50_ns`
and `p99_ns` the median of per-trial nearest-rank percentiles. `ops` is operations per trial.

stderr: the same columns for every trial, prefixed by `trial,<workload>,<path>,<trial index>`.

Header comment lines record the commit (`git rev-parse --short HEAD`), OS and architecture, the
work directory and its drive letter, the device label passed with `--device-label`, the cache size
and the run parameters.

## Running

The work directory comes only from `PINBENCH_WORK_DIR`. The example refuses to run without it. Run
the device check first and keep its output with the results:

```powershell
pwsh -NoProfile -File benchmarks/bench-env.ps1 -WorkDir D:/pinsql-bench -MinFreeGiB 2 > benchmarks/raw/sql-phase-11/env.csv
cargo build --release -p pinsql --example sqlbench --locked --offline
$env:PINBENCH_WORK_DIR = "D:/pinsql-bench"
target/release/examples/sqlbench.exe --rows 100000 --trials 3 --device-label "D: USB HDD (see env.csv)" > benchmarks/raw/sql-phase-11/sqlbench.csv 2> benchmarks/raw/sql-phase-11/sqlbench-trials.csv
```

Options:

| Flag | Default | Meaning |
| --- | --- | --- |
| `--rows N` | 100000 | Fixture rows. |
| `--trials N` | 3 | Trials per workload and path. |
| `--ops N` | 10000 | Operations per read trial (point and range). |
| `--update-ops N` | 300 | Operations per update trial. |
| `--cache-mib N` | 16 | Buffer-pool budget for each fixture. |
| `--device-label TEXT` | unspecified | Written to the header. Use the device name from `env.csv`. |

`bench-env.ps1` records drive, filesystem, model, bus, media type, free space, OS and CPU, and it
exits with code 2 if the volume has less free space than `-MinFreeGiB`. The example does not check
free space itself. It prints the work directory and its drive letter so the output can be matched to
the `env.csv` row.

The example creates one uniquely named directory under `PINBENCH_WORK_DIR` and removes it at the end
of the run.

## Device rules

- Durable writes are dominated by flush cost. Compare `update_one` numbers only between runs on the
  same device class. [benchmarking.md](benchmarking.md) records 1.49 to 1.50 ms p50 for a durable
  update on the internal NVMe drive and 66.7 to 74.7 ms on a USB hard drive.
- Results from D: are from a USB hard drive. They are not comparable to NVMe numbers in other
  documents, in either direction. Read and CPU-bound workloads are much less sensitive to the device.
- The OS page cache is warm after fixture construction. Reads measure buffer-pool and decoding cost,
  not disk reads.

## Results

Run on 2026-12-14 at commit `4c27d17`, release build, 100,000 rows, 16 MiB buffer pool, 3 trials
(10,000 read operations and 300 update operations per trial). Raw files:
[benchmarks/raw/sql-phase-11/](../benchmarks/raw/sql-phase-11/) (`sqlbench.csv`,
`sqlbench-trials.csv`, `env.csv`).

**Device: D: is a Seagate ST12000D on a USB bus (`env.csv`: bus `USB`, media `Unspecified`,
NTFS).** Update rows are durable commits on that USB drive. They are not comparable to the NVMe
numbers in [benchmarking.md](benchmarking.md) or [RELATIONAL_PERFORMANCE.md](RELATIONAL_PERFORMANCE.md).

Medians across the three trials. `ns_per_op` is the median of per-trial mean latency. `p50` and
`p99` are the median of per-trial nearest-rank percentiles.

| Workload | Path | ns/op | p50 (ns) | p99 (ns) |
| --- | --- | ---: | ---: | ---: |
| point_read | raw_autocommit | 1,010 | 900 | 2,800 |
| point_read | raw_read_txn | 723 | 700 | 1,200 |
| point_read | relational_typed | 2,262 | 2,200 | 3,200 |
| point_read | sql_prepared | 4,774 | 4,600 | 6,500 |
| point_read | sql_unprepared | 10,268 | 9,900 | 20,200 |
| range_read (32 rows) | raw_autocommit | 6,423 | 6,300 | 8,000 |
| range_read (32 rows) | raw_read_txn | 6,317 | 6,200 | 7,600 |
| range_read (32 rows) | relational_typed | 14,011 | 13,700 | 19,100 |
| range_read (32 rows) | sql_prepared | 22,871 | 22,400 | 29,800 |
| range_read (32 rows) | sql_unprepared | 29,415 | 28,800 | 55,500 |
| update_one | raw_autocommit | 73,362,101 | 66,692,900 | 108,361,600 |
| update_one | relational_typed | 73,891,547 | 66,678,200 | 108,750,100 |
| update_one | sql_prepared | 73,675,414 | 66,688,300 | 124,950,800 |
| update_one | sql_unprepared | 73,381,728 | 66,721,300 | 108,272,100 |

What the table shows, read with the caveats below:

- Reads: the pincore paths are the fastest. PinSQL point reads cost about 4.7 µs prepared and
  10.3 µs unprepared, against 2.3 µs for the typed API and 1.0 µs for the raw autocommit path.
  The prepared path avoids parsing and binding, and the gap between prepared and unprepared
  (about 5.5 µs per point read) is that work.
- Ranges: 32 rows cost about 22.9 µs prepared and 29.4 µs unprepared on PinSQL, against 14.0 µs
  typed and 6.4 µs raw. The range rows are materialized before `LIMIT` applies, which adds per-row
  cost that the raw path does not pay.
- Updates: every update path is within 1% of the others at the mean, and all are dominated by the
  durable commit (about 67 ms p50 on this device). The numbers say the device is the bottleneck,
  not the SQL layer. Do not read differences in the update rows as engine differences.

## SQLite comparison (2026-12-15)

`benchmarks/sqlite-sqlbench.c` runs the same fixture, seeds, operation counts, row checks and CSV
columns against SQLite, so its rows join with `sqlbench` rows on `(workload, rows, ops)`. SQLite is
the Windows system library `winsqlite3` (3.43.2), opened with `journal_mode=WAL`,
`synchronous=FULL`, `page_size=8192` and a 16 MiB cache, in autocommit mode. `sqlite_prepared`
binds and resets statements prepared once. `sqlite_unprepared` prepares and finalizes the SQL text
per operation. PinDB is commit fc7e7e1. Build and run:

```sh
gcc -O2 -std=c17 -Wall -Wextra -Werror -I<dir containing winsqlite/winsqlite3.h> \
    benchmarks/sqlite-sqlbench.c "<Windows SDK>/Lib/<version>/um/x64/winsqlite3.lib" -o sqlite-sqlbench.exe
PINBENCH_WORK_DIR=<dir on the measured volume> sqlite-sqlbench.exe --trials 3 --update-ops 300
```

Copy only `winsqlite3.h` into the include directory: the rest of the Windows SDK headers conflict
with MinGW's. Three alternating PinDB/SQLite pairs ran on the NVMe drive (Intel SSDPEKNW010T8,
i9-9900K) and one pair on the USB HDD with 100 updates per trial. Values are the median of the three
NVMe runs, each itself a median over three trials of 10,000 reads or 300 updates (mean ns/op).

| Workload | PinDB path | PinDB | SQLite path | SQLite | Ratio |
|---|---|---:|---|---:|---|
| point_read | sql_prepared | 3,257 ns | sqlite_prepared | 4,178 ns | PinDB 1.28x faster |
| point_read | relational_typed | 2,220 ns | sqlite_prepared | 4,178 ns | PinDB 1.88x faster |
| point_read | sql_unprepared | 8,352 ns | sqlite_unprepared | 7,311 ns | SQLite 1.14x faster |
| range_read (32 rows) | sql_prepared | 19,654 ns | sqlite_prepared | 11,013 ns | SQLite 1.78x faster |
| range_read (32 rows) | sql_visit | 15,097 ns | sqlite_prepared | 11,013 ns | SQLite 1.37x faster |
| range_read (32 rows) | sql_unprepared | 24,904 ns | sqlite_unprepared | 15,377 ns | SQLite 1.62x faster |
| update_one | sql_prepared | 1.53 ms | sqlite_prepared | 0.74 ms | SQLite 2.07x faster |
| update_one | sql_unprepared | 1.62 ms | sqlite_unprepared | 0.79 ms | SQLite 2.05x faster |

On the USB HDD, prepared updates took 78.9 ms (PinDB, p50 75.0 ms) against 35.5 ms (SQLite, p50
33.5 ms). Reads on the HDD match NVMe within noise, because both fixtures are cache resident.

- **Point reads:** the prepared fast path beats SQLite's prepared statement. Unprepared PinSQL
  loses because parsing and binding cost more than SQLite's `prepare_v2`.
- **Range reads:** SQLite is faster per row. PinSQL decodes each row into owned `Value`s, and the
  owned path also collects a `Vec` of rows. The cheapest PinDB path (`sql_visit`) still pays about
  3.6 µs more per 32-row range than SQLite. Per-row decoding is the next thing to profile.
- **Updates:** a PinDB commit flushes twice (WAL, then journal), SQLite's WAL commit flushes once.
  The roughly 2x gap on both devices matches that flush count, so the difference is commit
  protocol, not SQL execution. Do not compare update rows across devices.

Not measured: concurrency, cold caches, SQLite's own checkpoint cost during updates, and newer
SQLite releases. Raw data: [sqlite-sqlbench](../benchmarks/raw/sqlite-sqlbench/).

## Phase 12A: borrowed rows (2026-12-15)

Phase 12A (commit 20e016f) added `visit_prepared_ref`, positional projection and a remembered
catalog name resolution. It also found a harness bias in the run above: `sqlbench` formatted the
expected name into a new `String` for every row it checked, while `sqlite-sqlbench` used a stack
buffer. Both harnesses now compare the name digit by digit without allocating. The fix changes
both sides, so the table above is superseded by this one.

To separate the harness fix from the engine change, three binaries ran in three alternating rounds
on the NVMe drive (Intel SSDPEKNW010T8, i9-9900K): `base` is the b71315c engine with the fixed
harness (built from a worktree, without the new `sql_visit_ref` path), `12A` is commit 20e016f, and
SQLite is 3.43.2 with the fixed harness. Values are medians of the three rounds, each a median of
three trials (mean ns/op, 100,000 rows, 10,000 reads, 300 updates).

| Workload | Path | base | 12A | Change | SQLite prepared | 12A vs SQLite |
|---|---|---:|---:|---:|---:|---|
| point_read | relational_typed | 2,055 | 1,380 | -33% | 3,954 | PinDB 2.87x faster |
| point_read | sql_prepared | 2,981 | 1,676 | -44% | 3,954 | PinDB 2.36x faster |
| point_read | sql_unprepared | 8,304 | 6,058 | -27% | 6,844 (unprepared) | PinDB 1.13x faster |
| range_read (32 rows) | sql_prepared | 14,822 | 10,059 | -32% | 8,643 | SQLite 1.16x faster |
| range_read (32 rows) | sql_visit | 10,039 | 7,678 | -24% | 8,643 | PinDB 1.13x faster |
| range_read (32 rows) | sql_visit_ref | n/a | 5,209 | new | 8,643 | PinDB 1.66x faster |
| range_read (32 rows) | sql_unprepared | 19,457 | 15,579 | -20% | 12,916 (unprepared) | SQLite 1.21x faster |
| update_one | sql_prepared | 1.92 ms | 1.56 ms | unchanged | 0.77 ms | SQLite 2.03x faster |

Every 12A read row beat every base round for the same path; the per-round values are in the raw
CSVs. One base update round measured 6.1 ms and is an outlier; the commit path did not change in
12A, and the 12A update rounds were 1.560-1.563 ms.

- **What the harness fix changed:** comparing the old table with `base`, PinDB prepared range
  reads went from 19.7 to 14.8 µs and SQLite's from 11.0 to 8.6 µs. Roughly 30% of the range
  gap reported earlier (8.7 µs, now 6.2 µs on these binaries) was the PinDB harness, not the engine.
- **Borrowed rows:** `sql_visit_ref` is the comparable path to SQLite's `sqlite3_column_*`,
  which also hands out values that are valid until the next step. It is 1.66x faster than SQLite
  on the 32-row range. The owned `sql_prepared` result still trails SQLite by 1.16x, because it
  allocates one `Vec` per row and one `String` per TEXT value that the caller keeps.
- **Point reads:** typed opens no longer allocate (cached name resolution), and the prepared fast
  path shares that.
- **Unprepared reads:** PinDB point reads now beat SQLite's prepare-per-call; ranges do not.
  A follow-up memoized bound tables, cutting bind allocations from 22 to 12 and end-to-end
  unprepared point-read time by about 9% in `pinprofile frontend`
  ([profile](../benchmarks/raw/sql-frontend/)); it is not in the sqlbench table above.
- **Updates:** still two flushes against SQLite's one. See
  [unified commit WAL research](research/UNIFIED_COMMIT_WAL.md).

Raw data: [sql-borrowed-rows](../benchmarks/raw/sql-borrowed-rows/).

## Phase 12G: contiguous result rows (2026-12-15)

`QueryResult::Select` now stores rows in contiguous chunks ([query memory](QUERY_MEMORY.md#result-layout-phase-12g))
instead of one `Vec` per row. Same harness, `1977d6c` against the Phase 12G build, three
alternating rounds, median of rounds (each a median of five trials, ns/op, 100,000 rows).
Windows used the NVMe drive; Linux is the boxd VM (4 vCPU EPYC, glibc).

| Workload | Path | Windows before | Windows 12G | Linux before | Linux 12G |
|---|---|---:|---:|---:|---:|
| point_read | sql_prepared | 1,706 | 1,697 | 1,351 | 1,402 |
| point_read | sql_unprepared | 6,024 | 6,077 | 4,647 | 4,515 |
| range_read (32 rows) | sql_prepared | 10,602 | 9,043 (-15%) | 8,381 | 7,968 (-5%) |
| range_read (32 rows) | sql_unprepared | 15,507 | 13,900 (-10%) | 11,801 | 11,118 (-6%) |
| range_read (32 rows) | sql_visit | 8,208 | 7,679 | 7,176 | 6,568 |
| range_read (32 rows) | sql_visit_ref | 5,640 | 5,560 | 5,741 | 5,826 |

Point reads and the streaming paths do not use `Rows` and stayed within noise. Against the 12A
SQLite figure (8,643 ns), the owned prepared range moved from 1.16x behind to about 1.05x behind
on Windows; an earlier round of the same comparison with 8,192-value chunks measured 8,599 ns.
Phase 12 targets: prepared point read ≤2.75 µs (1.70 µs), prepared 32-row range ≤12 µs
(9.04 µs), streamed 32-row range ≤10 µs (5.56 µs borrowed, 7.68 µs owned rows).

The broader matrix (five table shapes, 1 to 100,000 rows, allocations, peak heap, drop time,
first-row latency) is in [query memory](QUERY_MEMORY.md#result-layout-phase-12g) and
[sql-contiguous-rows](../benchmarks/raw/sql-contiguous-rows/). The dialect has no aggregates or
joins, so those rows of the Phase 12G benchmark plan could not be measured.

## Phase 12 stabilization (2026-12-16)

**Regression check.** `sqlbench` at `ff45346` against the stabilization build (result-chunk
cache, owned range upper bound, pre-sized token vector), Windows NVMe, three alternating
rounds, median ns/op. Nothing moved outside run-to-run noise; point reads did not regress.
Raw data: [sqlbench-ab](../benchmarks/raw/phase12-stabilization/sqlbench-ab/).

| Workload | Path | `ff45346` | Stabilization |
|---|---|---:|---:|
| point_read | sql_prepared | 1,594 | 1,619 (+1.5%) |
| point_read | sql_unprepared | 5,393 | 5,340 (-1.0%) |
| point_read | relational_typed | 1,266 | 1,302 (+2.9%) |
| range_read (32 rows) | sql_prepared | 8,264 | 8,302 (+0.5%) |
| range_read (32 rows) | sql_visit_ref | 5,169 | 5,039 (-2.5%) |
| update_one | sql_prepared | 1,447,610 | 1,479,880 (+2.2%) |

**Single-row TEXT query (Phase 12G follow-up).** One profiler run had shown the 12G build about
12% slower on `SELECT * FROM texts WHERE id = ?`. Fifteen paired rounds per platform, with the
build order reversed every other round, compared `1977d6c`, `ae8674c` (12G) and the
stabilization build, both with the counting allocator (`pinprofile results`) and without it
(`pinprofile workers`, one worker). Mean paired difference against `1977d6c`, with a 95%
confidence interval:

| Platform | Build | Counted call | Uncounted p50 | Uncounted ops/s | Allocations |
|---|---|---:|---:|---:|---:|
| Windows | 12G | +1.6% [-1.8, +4.9] | -0.2% [-3.6, +3.3] | +1.8% [-2.5, +6.0] | 9.6 = 9.6 |
| Windows | stabilization | +1.7% [-2.4, +5.8] | -2.1% [-5.2, +1.1] | +3.5% [-1.4, +8.3] | 9.6 = 9.6 |
| Linux VM | 12G | +0.7% [-5.7, +7.1] | +5.5% [-3.4, +14.4] | -3.1% [-10.0, +3.8] | 9.6 = 9.6 |
| Linux VM | stabilization | -3.4% [-11.8, +5.0] | +0.0% [-9.3, +9.3] | +1.9% [-6.2, +10.0] | 9.6 = 9.6 |

Every interval includes zero, the slower build wins about half of the rounds, and allocation
counts are identical. The 12% figure was one unpaired run; the difference is within normal
variability, and the point fast path's only 12G change (adopting the row vector as the result's
first chunk) adds no work. Raw data:
[text-single-row](../benchmarks/raw/phase12-stabilization/text-single-row/).

**Range start-up (B+ tree).** New `pinprofile rows` stages split the fixed cost of a 32-row
range (Windows NVMe, warm pool, ns/op): read snapshot 134; snapshot plus root-to-leaf descent and
leaf search (`raw_get`) 678; `begin_read` plus `open_table` 533; typed point lookup 1,136; typed
scan up to its first row 1,400 of the 5,698 ns borrowed 32-row visit (about 24%, as the earlier
profile found). A Linux `perf` profile of `raw_get` put 26% in `Node::search` (binary search),
7% in slot decoding, about 10% in unresolved libc code consistent with `memcmp`, 15% in node-cache and snapshot page resolution and
7% in snapshot pin entry and exit. Two changes were kept:

* `Node::search` compares keys eight bytes at a time as big-endian integers (the same order as
  their bytes) instead of calling `memcmp` per probe. Paired, five rounds each, Windows:
  raw point lookup −8.9% (641 → 591 ns), typed point lookup −8.1%, typed scan setup −8.0%,
  borrowed 32-row visit −4.9%; every round improved. A test checks the comparison against byte
  order on generated keys with long shared prefixes.
* `ReadTable::scan` moves its encoded upper bound into the B+ tree cursor instead of copying it:
  one allocation fewer per range (3 → 2), about −50 ns on scan setup, not measurable on the
  32-row visit.

Not changed: holding the snapshot's history lock across the descent (it would delay commit
publication), caching a leaf hint across statements (a freed and reused page would need version
checks in every snapshot), and node-cache locking, which is shared with point reads and already
uncontended. Raw data: [range-start](../benchmarks/raw/phase12-stabilization/range-start/) ·
[profiles](../benchmarks/raw/phase12-stabilization/linux-profiles/).

**Unprepared frontend.** `pinsql::tokenize` now reserves about one token per three source bytes
(capped at 1,024) instead of growing from four. `pinprofile frontend` on `SELECT id, name,
balance FROM accounts WHERE id = 42`:

| Stage | Before | After |
|---|---:|---:|
| tokenize, Windows | 695 ns, 3 allocations | 465 ns, 1 |
| tokenize, Linux VM | 602 ns, 3 | 393 ns, 1 |
| parse (tokenize + AST), Windows | 1,639 ns, 12 | 1,638 ns, 10 |
| parse, Linux VM | 1,290 ns, 12 | 1,042 ns, 10 |

(The harness's own SQL string adds one allocation to every row above; it is excluded here.)
The remaining ten parser allocations are the token vector, the select-list vector, five
identifier `String`s and two `Box<Expr>` for the comparison. Removing the identifier and box
allocations would need inline small-string storage and a different binary-expression shape in
the public AST (`Ident::name`, `Expr::Binary`), about 120 call sites, for an estimated 100–150 ns
(about 2% of an unprepared point read). That was judged marginal and not done; the 5–8
allocation target was therefore not reached.

A `perf` profile of `parse` showed 13% in `Keyword::from_ident`, which matches the upper-cased
word against the reserved words with one `match`. A binary search over a sorted keyword table
made `parse` 12.7% slower (paired, five rounds), so the existing `match` stays. It was
reverted.

## Joins, aggregates and top-k (Phase 14D, provisional)

`examples/joinbench.rs` and `benchmarks/sqlite-joinbench.c` run the same two-table fixture
(10,000 customers, 200,000 orders, an index on `orders(cid)`) and the same prepared statements:
a 1,000-row primary-key join, the same rows read as one range plus 1,000 point reads, a LEFT
join and a grouped join over 100 customers, a whole-table `GROUP BY`, a top-10 `ORDER BY` and a
full scan. Both print the sum of every integer they read, so a run checks itself. On the cloud
VM (6 alternating rounds, SQLite 3.45.1), PinDB was faster at the point-read loop (0.61x) and the
whole-table `GROUP BY` (0.84x) and slower at the joins (2.5x to 2.7x), top-k (3.8x) and the plain
full scan (3.5x). Details and raw rows:
[benchmarks/raw/phase14d-joins](../benchmarks/raw/phase14d-joins/README.md).

After the scan work that followed (ee6e369), the plain full scan runs in 0.615 of its earlier
time, 1.95 times SQLite's, and top-k in 0.94; the joins are unchanged
([benchmarks/raw/scan-speed](../benchmarks/raw/scan-speed/README.md)). Copying only the columns a
query reads then brought top-k to 0.68 of its time (2.7 times SQLite's) and whole-table grouping
to 0.81 (0.62 times SQLite's); joins moved to 2.2 to 2.4 times SQLite's
([benchmarks/raw/copy-fewer-columns](../benchmarks/raw/copy-fewer-columns/README.md)). An
in-memory search index for tree nodes made the primary-key join 0.83 of its time (2.1 times
SQLite's) but slowed random point reads by 4–13%. It was not merged
([benchmarks/raw/tree-lookups](../benchmarks/raw/tree-lookups/README.md)).
Opening a join's right table once and letting its probes reuse the leaves they visited then
brought the primary-key join to 0.77 of its time, 1.85 times SQLite's, with point reads level
([benchmarks/raw/join-probe](../benchmarks/raw/join-probe/README.md)).
Scanning a leaf at a time and cheaper row decode then brought a full scan to about 1.5 times
SQLite's time and top-k to about 2.1 times; whole-table grouping runs at 0.55 of SQLite's
([benchmarks/raw/leaf-scan](../benchmarks/raw/leaf-scan/README.md),
[benchmarks/raw/row-decode](../benchmarks/raw/row-decode/README.md)).
Checking each scanned row against the kept rows before copying it then brought top-k to 0.35 of
its time, 0.92 of SQLite's ([benchmarks/raw/top-k-scan](../benchmarks/raw/top-k-scan/README.md)).
A cheaper search inside tree pages and fewer copies per joined row then brought the LEFT join to
1.83 times SQLite's time, the grouped join to 1.99 and the primary-key join to 1.51
([benchmarks/raw/join-rows](../benchmarks/raw/join-rows/README.md)).
Checking a cached leaf's rows once per row layout instead of on every read then brought full
scans to 0.89 of their time and top-k to 0.91
([benchmarks/raw/row-check-once](../benchmarks/raw/row-check-once/README.md)).

## What these numbers do not show

- **Device.** The update rows measure a durable commit on a USB hard drive. They say nothing about
  NVMe or other hardware. Read rows are CPU and cache bound and are much less sensitive to the device.
- **Concurrency.** Every path is single-threaded. There is no contention, no group commit and no
  reader and writer mix.
- **SQLite.** The run above is PinSQL only. The SQLite comparison is in the next section.
- **Cold cache.** The OS page cache is warm after fixture construction and the engine cache is not
  dropped, so reads measure buffer-pool and decoding cost, not disk reads.
- **Fixture size and shape.** One table, 100,000 rows, dense integer keys, 32-row ranges. Larger
  tables, wider rows, random keys, and other query shapes are not measured.
- **Query features.** No `ORDER BY`, joins, aggregates or filters beyond the primary key. Every
  workload hits the primary-key access path. `joinbench` (previous section) covers joins,
  aggregates and top-k.
- **Setup costs.** Fixture build, checkpoint and reopen are outside the timed loops.
