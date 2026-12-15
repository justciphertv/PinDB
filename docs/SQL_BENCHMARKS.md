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
  workload hits the primary-key access path.
- **Setup costs.** Fixture build, checkpoint and reopen are outside the timed loops.
