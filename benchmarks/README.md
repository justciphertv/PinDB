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

PinBench writes CSV to stdout, and WAL mode writes cumulative read-cache counts to stderr for warmup and timed reads together. Percentiles use nearest rank. Calculate throughput per trial from operation count divided by elapsed seconds, then aggregate trials by median. Write latency uses a transaction as its unit. A mixed cycle includes a durable update, a point lookup, a scan, and WAL rotation after every 50 commits. Setup and final reopen are outside its timed cycles.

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

`benchmarks/measure-windows.py OUTPUT_PREFIX PROGRAM [ARGS...]` captures process peak working set, user and kernel CPU time, logical I/O and stdout. Measurements include process setup and cleanup. Keep benchmark runs isolated before interpreting small throughput differences. [Archived runs](raw/storage-optimization/)
