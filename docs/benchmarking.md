# Reproducing the PinCore optimization measurements

Run PinBench from the repository root with the pinned Rust toolchain. The default fixture contains 16,384 distinct 4-byte keys, 64-byte values, and deterministic seed 91,731. Read trials run 20,000 point operations and 2,000 scans. The mixed point workload alternates guaranteed hits and misses. Each scan consumes every returned row.

```sh
cargo build --release -p pincore --example pinbench --locked --offline
cargo run --release -p pincore --example pinbench --locked --offline -- --wal
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --readers 4
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --cold-engine-cache
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --point-pattern sequential --scan-rows 256
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --rows 1000000 --trials 3 --seed-batch-rows 8192
cargo run --release -p pincore --example pinbench --locked --offline -- --queue
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue
cargo run --release -p pincore --example pinbench --locked --offline -- --mixed --trials 400
```

Set `PINBENCH_WORK_DIR` to an existing directory on the desired benchmark volume. The benchmark creates and removes its uniquely named scratch database there. Larger seed batches affect fixture construction only. Randomized insertion uses the default seed-batch limit. The cold-engine mode reopens before timing, so its node cache starts empty. OS file pages can still be warm after fixture construction and reopen validation.

## Benchmark integrity rules

These rules apply to every result reported from Phase 10 onward.

- **Record the device.** Run `pwsh -NoProfile -File benchmarks/bench-env.ps1 -WorkDir <dir> -MinFreeGiB <n> > env.csv` before each run and save the output next to the raw CSVs. The script records drive, filesystem, model, bus, media type, free space, OS and CPU. On Linux run `benchmarks/bench-env.sh <dir> <min-free-gib> > env.csv` instead. It also records the mount source, kernel, online CPUs, the cgroup CPU quota and the CPU frequency governor, and exits with code 2 below the floor in the same way.
- **Check free space first.** The script exits with code 2 when the volume has less free space than the floor. Size the floor to the run: a one-million-row relational file is about 61 MB plus WAL and scratch, and the paired cache mode keeps two copies.
- **Compare durable commits only on equivalent storage.** Each durable commit flushes twice (WAL, then recovery journal), so flush cost dominates. On this workstation the internal NVMe drive measured 1.49–1.50 ms p50 per durable update, and the USB hard drive measured 66.7–74.7 ms. Read and CPU-bound results are much less sensitive to the device.
- **Name the cache state precisely.** "Empty engine cache" means PinDB's node cache was emptied by a reopen. The OS page cache is still warm after fixture construction, so `first_pass` and `--cold-engine-cache` results measure pool misses and decoding, not disk reads. Don't call them "cold" without dropping the OS cache.
- **Verify results, not just counts.** Relational timed loops check returned values: point reads check the row's primary key and projected value, absent keys must return nothing, range scans check bounds and ascending order, and `open_table` checks the table ID. The checks run inside the timed loops, so they slightly lower reported throughput. When an A/B baseline predates these checks, say so.
- **Keep raw evidence.** Commit stdout CSV, stderr counters and `env.csv` under `benchmarks/raw/<study>/`, one file per trial or side.
- **Balance A/B order.** Alternate baseline and candidate runs, use an even number of trials in paired modes, and report paired medians. Direct-mapped caching remains the default; changing it needs paired evidence across 16 and 64 MiB and both point patterns.

PinBench writes CSV to stdout, and WAL mode writes cumulative read-cache counts to stderr for warmup and timed reads together. Percentiles use nearest rank. Calculate throughput per trial from operation count divided by elapsed seconds, then aggregate trials by median. Write latency uses a transaction as its unit. A mixed cycle includes a durable update, a point lookup, a scan, and WAL rotation after every 50 commits. Setup and final reopen are outside its timed cycles.

## Release-gate runner

`benchmarks/gate/run.sh <empty output dir> [rounds]` runs every release-gate row against SQLite
in alternating order: `idxbench`, `sqlbench`, and the concurrency, startup and memory pair
`concbench` / `benchmarks/sqlite-concbench.c`. It records the machine in `env.txt` and writes
`scoreboard.md` through `benchmarks/gate/summary.py`. `benchmarks/gate/run.ps1` is its Windows
twin. Set
`SQLITE_AMALGAMATION` to the SQLite 3.55.0 amalgamation, or every row is reported provisional.
Workload mapping and matching rules: [benchmarks/gate/README.md](../benchmarks/gate/README.md).

## Storage accounting

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --storage --capture-tree ordered.tree
cargo run --release -p pincore --example pinbench --locked --offline -- --storage --random-inserts --capture-tree random.tree
python benchmarks/inspect-tree.py ordered.tree
```

The capture path must be new. The inspection script accounts for every byte in the settled tree file. WAL growth and frame counts come from the known prototype frame layout and the number of transactions in each phase. Aligned tree bytes requested equal full page after-images times page size for the measured single-transaction batches. These file and process counters cannot attribute device-level writes.

## SQLite reference on Windows

Build from an x64 Visual Studio Developer Command Prompt. Run each mode with a fresh SQLite database path. The comparator uses prepared statements, an 8 KiB page size, WAL mode, FULL synchronous durability and deterministic data matching PinBench. Independent writers each use their own connection. Managed writers take FIFO tickets around a single shared connection and keep one transaction per request. Each writer trial verifies the data after reopen and checkpoints outside the timed interval.

```bat
cl /nologo /O2 /W4 /WX /std:c17 benchmarks\sqlite-reference.c winsqlite3.lib /Fe:sqlite-native.exe
sqlite-native.exe --reads native-borrowed.db
sqlite-native.exe --reads-owned native-owned.db
sqlite-native.exe --writers native-writers.db
sqlite-native.exe --writer-queue native-queued.db
sqlite-native.exe --resources native-footprint.db
sqlite-native.exe --reads native-large.db 100000
```

For the standalone comparison, obtain the official x64 SQLite 3.55.0 DLL ZIP and verify its SHA3-256 `5f7a30b2c16df8173222e9f2d32713ee894c0b8bc71e378d5880043ed3820a14`. Place the DLL next to the comparator executable. Build its import library with `lib /def:sqlite3.def /machine:x64 /out:sqlite3.lib` and link the same source against `sqlite3.lib`. Both versions print the source ID to stderr. [SQLite download catalogue](https://sqlite.org/download.html)

`benchmarks/measure-windows.py OUTPUT_PREFIX PROGRAM [ARGS...]` captures process peak working set, user and kernel CPU time, logical I/O and stdout. Measurements include process setup and cleanup. Keep benchmark runs isolated before interpreting small throughput differences. [Archived runs](../benchmarks/raw/storage-optimization)

## Phase 7–8 matrix

Run below from the repository root with the pinned toolchain. Benchmark outputs go to stdout. Cache or group-counters CSV goes to stderr for the relevant modes. Use the same host and fixture settings across revisions and capture `rustc -Vv` with the results.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --rows 1000000 --trials 3 --seed-batch-rows 8192 --cache-mib 128 --cache-associative
cargo run --release -p pincore --example pinbench --locked --offline -- --wal --borrowed --reads-only --rows 100000 --readers 4 --cache-mib 4 --point-pattern hot-cold
cargo run --release -p pincore --example pinbench --locked --offline -- --checksum --trials 5
cargo run --release -p pincore --example pinbench --locked --offline --features force-portable-crc32c -- --checksum --trials 5
cargo run --release -p pincore --example pinbench --locked --offline -- --delta-cycle --compact-wal
cargo run --release -p pincore --example pinbench --locked --offline -- --queue --queue-profile 16
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue --queue-profile 16
cargo run --release -p pincore --example pinbench --locked --offline -- --mixed --trials 400
```

Use cache budgets 4, 8, 16, 32, 64, 128, 256 and 512 MiB for the one-million-row sweep. Use reader counts 1, 2, 4, 8, 16, 32 and 64 on the warm small fixture. For the ten-million-row variant use `--rows 10000000 --seed-batch-rows 32768` and an existing directory on the recorded scratch volume through `PINBENCH_WORK_DIR`. A separate default run omits `--cache-mib` and `--cache-associative`. Omit `--compact-wal` to get full-image records for the same hot-page trace.

For the instrumented baseline, start from a disposable checkout of `0fae3a6`, apply `git apply --unidiff-zero /path/to/baseline-read-profile.patch`, then run the one-million-row workload with default cache settings. The probe writes phase totals to stderr. Keep the probe outside production timing runs. [Profile patch](../benchmarks/raw/phase-7-8/baseline-read-profile.patch)

Set `PINBENCH_SQLITE_CACHE_KIB=131072` for the one-million-row standalone SQLite process and pass `--reads fresh.db 1000000` to the SQLite reference driver. Its cache pragma is approximate and PinCore budgets account for their own resident nodes and metadata. [Raw phase files](../benchmarks/raw/phase-7-8/)

## Scan admission and commit phase reproduction

PinBench compares normal and bypass scan admission in the same process. `--scan-rows` is the number of rows per cold scan. Both variants run the same interleaved point trace after resetting each trial's pool. Use the same disk and build across trials. The benchmark writes scan metrics to stdout.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --scan-admission --rows 500000 --cache-mib 4 --scan-rows 100000 --trials 7 --seed-batch-rows 8192
cargo run --release -p pincore --example pinbench --locked --offline -- --scan-admission --rows 100000 --cache-mib 4 --scan-rows 8192 --trials 7 --seed-batch-rows 8192
cargo run --release -p pincore --example pinbench --locked --offline -- --queue --queue-profile 16 --trials 20
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue --queue-profile 16 --trials 20
```

Queue trial metrics go to stdout and the phase columns go to stderr. Capture them separately. Omit `--queue-profile 16` for the unprofiled queue with the same drain cap. Match group rows by producer count and trial. Within a trial the samples appear in worker processing order. A first transaction ID labels the group and does not imply contiguous transaction IDs. [Raw evidence](../benchmarks/raw/scan-commit-profiling/)

## Phase 9 transaction benchmarks

Start from the repository root. Raw comparisons use `--wal --borrowed --reads-only` while the shared transaction workloads use `--transactions`. Set the same cache and fixture options for both. The read-only transaction benchmark holds a single committed view during the timed point and scan workload. The acquisition rows measure acquisition and release separately. The touch variant performs one prepared-key storage lookup during each transaction to make the comparison more useful for SQLite.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --trials 5 --readers 4
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --rows 1000000 --cache-mib 128 --cache-associative --trials 3 --seed-batch-rows 8192
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --readers 8 --transaction-mix 10 --trials 3
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 100 --trials 9
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --transaction-scenarios
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --version-pressure
```

Set `--transaction-mix` to 1, 5, 10, 30 or 50 for the mixed matrix. The 100% write variant uses at most 104 writes per eight-producer trial. Mixed writes target distinct keys within each trial. The conflicting-update scenario includes one winning durable commit before each losing attempt. The retention case pins a pre-update snapshot, rotates partway through the run, stops at a configured 4 MiB history limit, then reclaims after releasing the snapshot. Stdout carries timings. Mode-specific counters go to stderr.

Build the standalone comparator as described above and use `--snapshot-reads fresh.db 1000000` for prepared SQL in an explicit WAL read transaction. Set `PINBENCH_SQLITE_CACHE_KIB=131072` for the one-million-row case. SQLite deferred BEGIN acquires a snapshot at the first read, so its short acquisition test includes that first point operation. [Raw evidence](../benchmarks/raw/phase-9/)

## Snapshot admission follow-up

Reproduce the short-transaction comparison with release builds at `8b6bc08` and the follow-up engine revision. Alternate two runs per revision in baseline–final–final–baseline order. Use the same fixture options. Repeat the reader command at 1, 4, 8, 16, 32, and 64 threads. The CSV includes separately timed acquire-and-release, acquire-touch-and-release, and already-open snapshot reads.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --trials 9 --readers 64
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --readers 8 --transaction-mix 50 --trials 5
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 100 --trials 15
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --version-pressure
```

Record stdout and stderr separately. Report the median trial throughput and median of each trial percentile. [Raw traces](../benchmarks/raw/snapshot-admission/)

## Shared coordinator timing

Capture client trial results on stdout and one timing row per drained group on stderr. Without the timing flag, stderr carries the ordinary transaction mix counters.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --readers 8 --transaction-mix 100 --trials 25 --transaction-profile
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 100 --trials 25 --transaction-profile
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 10 --trials 3 --transaction-profile
```

Compare client trials by taking the median throughput and median trial p99. For same-group attribution pool the recorded groups, rank by queue maximum plus service, and inspect the slowest 1% and their immediately preceding groups within each trial. The queue and service columns are worker-side measurements. [Raw evidence](../benchmarks/raw/shared-commit-tail/)

## Commit coalescing

The profiled client CSV goes to stdout and drain samples go to stderr. Compare the same journal mode and writer count. Alternate the run order and take medians over client trials. The `formation_ns` column starts when the coordinator dequeues the first request. The window starts only at the first eligible empty poll.

```sh
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 100 --trials 25 --transaction-profile
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --transactions --readers 8 --transaction-mix 100 --trials 25 --transaction-profile --transaction-coalesce-us 80
cargo run --release -p pincore --example pinbench --locked --offline -- --transactions --readers 8 --transaction-mix 10 --trials 3 --transaction-profile --transaction-coalesce-us 80
```

For the Windows CPU probe, omit `--transaction-profile`, use 100 trials, and wrap the release benchmark with `benchmarks/measure-windows.py`. Divide process user plus kernel time by the measured changed-transaction count. This includes fixture creation and WAL rotation. For the discarded parked comparison, apply the [archived experiment patch](../benchmarks/raw/commit-coalescing/parked-experiment.patch) with `git apply --unidiff-zero` in a disposable checkout. Build the release example and use `--transaction-park-us 80`. The matching yielding flag in that experiment is `--transaction-yield-us 80`. [Raw traces](../benchmarks/raw/commit-coalescing/)

## Phase 10 typed table workload

From the repository root, direct stdout to a CSV and stderr to a separate counters file. Use 16 MiB for 16,384 and 100,000 rows and 128 MiB for the one-million and ten-million runs. The smaller runs used seven trials and the larger ones used three.

```powershell
cargo build --release -p pincore --example pinbench --locked --offline
target/release/examples/pinbench.exe --relational --rows 16384 --cache-mib 16 --seed-batch-rows 1024 --trials 7
target/release/examples/pinbench.exe --relational --rows 16384 --cache-mib 16 --seed-batch-rows 1024 --trials 5 --readers 8
target/release/examples/pinbench.exe --relational --rows 1000000 --cache-mib 128 --seed-batch-rows 1024 --trials 3
```

Set `PINBENCH_WORK_DIR` to a directory on the measured volume. SQLite requires a fresh database path. Build the Windows C harness from a Visual Studio x64 developer command prompt. Set `SQLITE_SDK` to a directory containing the standalone import library and make the corresponding DLL available beside the executable. Windows SDK declarations can link to the standalone import library. With a standalone header, define `PINBENCH_STANDALONE_SQLITE` and add the header directory to the compiler include paths.

```bat
cl /nologo /O2 /W4 /WX /std:c17 benchmarks\sqlite-reference.c "%SQLITE_SDK%\sqlite3.lib" /Fe:sqlite-reference.exe
set PINBENCH_SQLITE_CACHE_KIB=16384
sqlite-reference.exe --relational C:\temp\fresh-accounts-reference.db 16384
```

Run the Phase 9 comparison commands on both revisions to reproduce the existing-path samples. Run them separately from the typed fixture.

```powershell
target/release/examples/pinbench.exe --wal --borrowed --reads-only
target/release/examples/pinbench.exe --transactions
target/release/examples/pinbench.exe --transactions --transaction-mix 100 --readers 8 --trials 11
```

The archived evidence includes fixture size and final checkpoint timing, resulting WAL length, per-trial latency distributions, and process CPU time snapshots. [Phase 10 data](../benchmarks/raw/phase-10) · [Performance report](RELATIONAL_PERFORMANCE.md)


## Phase 10 product and event fixtures

```powershell
target/release/examples/pinbench.exe --relational-fixtures --rows 16384 --cache-mib 16 --seed-batch-rows 1024 --trials 3
target/release/examples/pinbench.exe --relational-fixtures --rows 100000 --cache-mib 16 --seed-batch-rows 1024 --trials 3
target/release/examples/pinbench.exe --relational-fixtures --rows 1000000 --cache-mib 128 --seed-batch-rows 1024 --trials 3
```

This mode reports fixed-point price, nullable text, composite keys and variable-length BLOB workloads. Stdout uses the PinBench CSV schema. The variable-size fixtures use zero in the `value_bytes` column. Stderr records each fixture's exact encoded row bytes and checkpointed main-file bytes. Seed operations count committed batches. Each full-scan operation walks the whole table.
