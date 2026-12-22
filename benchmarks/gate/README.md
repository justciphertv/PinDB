# Release-gate runner

One command measures every row of the [release gate](../../docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md)
against SQLite and writes one scoreboard. It does not change the gate's minimums or how a result
qualifies. It makes the full set repeatable, so that no row is left unmeasured.

```bash
SQLITE_AMALGAMATION=/path/to/sqlite-amalgamation-3550000 \
PINBENCH_WORK_DIR=/path/on/the/measured/device \
  benchmarks/gate/run.sh /path/to/empty/output 4
```

On Windows, with the pinned Rust toolchain, MinGW-w64 `gcc` and Python 3 on `PATH`:

```powershell
$env:SQLITE_AMALGAMATION = 'D:\sqlite-amalgamation-3550000'
$env:PINBENCH_WORK_DIR   = 'C:\pindb-gate-scratch'   # on the measured device
pwsh -NoProfile -File benchmarks/gate/run.ps1 -Out D:\pindb-build\gate-run -Rounds 4
```

Both runners build the PinDB harnesses (latency profile) and their SQLite twins, record the
machine in `env.txt`, and run every pair in alternating order for the given number of rounds:
PinDB first in odd rounds, SQLite first in even ones. Every step stops the run on failure. They
then call `summary.py`, which writes `scoreboard.md`.

`run.ps1` also saves `bench-env.ps1`'s `env.csv`, and refuses to start when the work volume has
less than `-MinFreeGiB` free (default 4). It needs the amalgamation, because the SDK's
`winsqlite3` is whatever version the operating system ships. It honors `CARGO_TARGET_DIR`.
Windows has no per-cell memory high-water mark, so `run.ps1` samples each `concbench`
process's peak working set every 50 ms, for both engines alike. The scoreboard's memory row then
compares whole processes, fixture load included, and says so.

Settings: `GATE_ROWS` (fixture sizes for `idxbench`, default `100000 1000000`), `GATE_THREADS`
(default `1,4,8,16`) and `GATE_PINDB_FORMATS` (default `--key-format 2 --row-format 3 --wal 2`).
`GATE_QUICK=1` uses tiny operation counts to check the script itself, and its output is never a
result.

## What each gate row is measured with

| Gate row | Harness pair | Workload |
|---|---|---|
| Prepared point reads | `idxbench` / `sqlite-idxbench.c` | `pk_point`, 100k and 1M |
| Unprepared SQL reads | `sqlbench` / `sqlite-sqlbench.c` | `point_read`, unprepared paths |
| Range scans | `sqlbench` / `sqlite-sqlbench.c` | `range_read` (32 rows): owned `sql_prepared` and streamed `sql_visit_ref` against `sqlite_prepared` |
| Covering index scans | `idxbench` | `prefix_eq16`, `composite_eq_range`, `range32`, `range1024` |
| Non-covering index lookups | `idxbench` | `unique_point` |
| Plain and indexed batch inserts | `idxbench` | `insert_plain`, `insert_indexed` (500-row commits, per row) |
| Single-writer durable transactions | `idxbench` | `update_indexed` |
| Concurrent durable transactions | `concbench` / `sqlite-concbench.c` | `writers`, 4 to 16 threads |
| Concurrent readers | `concbench` | `readers`, 4 to 16 threads |
| Mixed workloads | `concbench` | `mixed_reads` and `mixed_writes`, half the threads each |
| Startup | `concbench` | clean open of the checkpointed 100k fixture, and the first read after it |
| Memory consumption | `concbench` | highest `VmHWM` over the concurrency cells, 16 MiB cache |
| Database footprint | `idxbench` | file bytes after load and checkpoint |
| Write amplification | `idxbench` | WAL bytes per 500-row commit |

`sqlbench`'s durable `update_one` is not used. Its SQLite twin keeps SQLite's default 1,000-frame
checkpoint, which is not matched to PinDB's 64 MiB budget. `idxbench` and `concbench` use 8,168
frames on the SQLite side, as `docs/LINUX_SQLITE_COMPARISON.md` explains.

## Matching rules specific to `concbench`

- Every thread has its own SQLite connection, opened `SQLITE_OPEN_NOMUTEX` with a 30 s busy
  timeout. PinDB threads each have their own `Session` on one shared database handle.
- Updates use ids owned by their thread (`id % threads == thread`), so no two threads write the
  same row. SQLite still admits one writer at a time, and PinDB's optimistic commits see no
  conflicts. Any conflict or `SQLITE_BUSY` retry is counted in `conflicts`.
- The 16 MiB cache budget is split across a cell's SQLite connections by default
  (`--cache-split 1`), because PinDB has one shared buffer pool. `--cache-split 0` gives every
  connection the whole budget. The CSV header records which.
- SQLite's checkpoints run through `wal_autocheckpoint` on each connection, at the same 8,168
  frames, because the WAL hook that `sqlite-idxbench.c` uses is not thread-safe.
- Threads start on one barrier (POSIX barriers on Linux, synchronization barriers on Windows 8
  and later).

## Reading the scoreboard

Each value is PinDB's advantage over SQLite in the same round. Above 1 means PinDB is faster,
higher or smaller. The scoreboard gives the median of the paired rounds, a 95% bootstrap interval
and the rounds won. A workload passes only when the whole interval is above 1, and a gate row only
when every workload under it passes.

The scoreboard marks every status as provisional unless the run used SQLite 3.55.0 from an
amalgamation, a clean committed tree, at least 4 rounds and a volume with at least 20% free
space. It prints the reasons above the table. A provisional pass is not a pass. The competitive
column is shown for reference, and the script judges the minimum only.
