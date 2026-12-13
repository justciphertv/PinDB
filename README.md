# PinDB

PinDB is a from-scratch embedded SQL database under development by Hive Foundry LLC. The engine is written in Rust and designed to run in-process and offline.

## Prototype

The first storage increment provides typed storage identifiers, structured errors, a checksummed 8 KiB page codec, and a bounded memory pager. The workspace has two internal crates. `pindb-types` owns shared types, and `pincore` owns physical storage primitives and depends on `pindb-types`. Both use the Rust standard library and have no external dependencies.

The second increment adds slotted pages and a paged B+ tree in `pincore`. A slotted page stores variable-length records with a validated slot directory, free-space accounting and compaction. The B+ tree stores byte-string keys up to 1,024 bytes and values up to 2,048 bytes. It supports point lookups, upserts, deletes and ordered range scans with inclusive, exclusive or open bounds. Nodes split and the root grows in place. A structural validator checks every reachable page. Seeded randomized tests compare the tree with `std::collections::BTreeMap`.

The memory pager can free and reuse page slots. Reuse increments the allocation generation so old references cannot access the new contents. B+ tree deletion merges siblings when the combined records fit and the parent can remain valid. It frees merged pages for reuse and shrinks the root in place. Deleting the last record returns the tree to one empty root page. A full interior sibling can lend a child to repair a parent after a merge when the replacement separator fits. Overflow values, durable transactions, SQL, and the public database API are planned milestones.

A standalone file page store reads and writes checksummed pages under an exclusive lock. It supports reopening a page file and detects partial tails and corrupt page images. The standalone file pager records free slots on disk and rebuilds its free list on reopen. It verifies page generations before reading or reusing a slot. The B+ tree can use either pager. A dedicated tree file stores its root in the first slot and validates the entire tree on reopen.

The prototype WAL appends and syncs bounded batches of full-page images under an exclusive lock. Reopen checks batch integrity and sequence order against the expected generation. Tree mutations can also stage page changes in memory and produce ordered WAL frames. A newly created WAL-backed tree syncs its log and records the commit boundary in a separate journal before applying staged pages. A checkpoint syncs the tree file before its WAL history can be retired. Reopen validates the retained log against the journal, replays committed batches after the latest checkpoint, and verifies the restored tree. Explicit tail repair can remove an incomplete final WAL record after checking the recovery journal and complete log prefix. New trees can checkpoint and rotate between two reserved WAL files, reclaiming the retired log after the journal selects its successor. Older one-WAL trees remain usable with the original format. Ordered insert and delete batches share one private staged view and commit as a unit. A commit group keeps separate WAL records for ordered transactions and shares one WAL sync and one journal sync. Scoped write transactions can read and scan that private view, and use savepoints to roll back a group of changes before committing the transaction. An owned read snapshot copies committed entries up to a caller-specified limit and stays usable across later writes and WAL rotation. A write based on a snapshot can require that its committed revision still be current.

```sh
cargo test --workspace --locked --offline
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

The repository pins Rust 1.98.1 and the workspace currently requires Rust 1.98. Available toolchain components are listed in [rust-toolchain.toml](rust-toolchain.toml).

## PinBench storage baseline

Run the warm, single-threaded memory-pager benchmark in release mode.

```sh
cargo run --release -p pincore --example pinbench --locked --offline > pinbench.csv
```

The benchmark inserts and validates 16,384 entries with 4-byte keys and 64-byte values before warmup. It then records seven trials. Each trial includes 20,000 point lookups split evenly between hits and misses, and 2,000 ordered scans of 32 entries each. The seed and query order are fixed. Timed lookups and scans include allocation and consumption of the results through the normal B+ tree API.

CSV rows report elapsed time, operation count, and nearest-rank p50, p95, p99, and maximum operation latency. For range scans, an operation is one fully consumed scan. Calculate operations per second as `operations * 1e9 / elapsed_ns` and compare repeated trials on the same machine and build profile. Elapsed time includes per-operation clock sampling. Record the commit, `rustc -Vv`, OS, CPU, RAM, and power settings with saved results. This mode measures in-memory B+ tree reads.

Run the same read workload against a WAL-backed tree in the system temporary directory.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --wal > pinbench-wal.csv
```

The file-backed run warms reads before timing them. The operating system can serve those reads from its file cache. Two independently seeded trees then receive the same 100 replacements per trial. One commits each replacement individually, and the other commits ten replacements at a time as one atomic batch. Each commit returns after syncing the WAL and recovery journal and applying the tree pages. The tree file is synced at checkpoint. Setup, reopen checks, checkpoints, and WAL rotation run outside the timed operations. After each write trial, PinBench reopens the tree and verifies the updated values and commit sequence.

Write latency is measured per commit. Use `key_updates * 1e9 / elapsed_ns` to compare equivalent work across batch sizes. The sync timing columns report time spent inside each file's sync calls, both as trial totals and for the single slowest commit in that trial. Those three columns describe the same commit, so they can be compared with its `max_ns`. The tree sync columns are zero because checkpoint syncs are outside the timed commit. Regular writes do not collect these timings. Record the temporary directory's filesystem and storage device with saved results.

Run the automatic commit queue with one, two, and eight submitting threads.

```sh
cargo run --release -p pincore --example pinbench --locked --offline -- --queue > pinbench-queue.csv
```

Each producer waits for its preceding write before submitting another. Each trial issues the same 104 single-key transactions. The benchmark times request latency through acknowledgment and checks the persisted values and commit sequence after each trial. It rotates the writer-count order between trials and excludes worker startup, recovery checks, and checkpoints from the timed interval.

Pass `--smoke` after the argument separator to run the small fixture for any mode. CI checks all three modes without timing thresholds.

### Windows direct journal experiment

Build with `--features windows-direct-journal` to use aligned, unbuffered write-through updates to the recovery journal on Windows. The journal file layout and WAL ordering are unchanged. Journal creation and recovery still explicitly flush when needed. This experiment targets local NTFS and storage that honors write-through requests. The default build uses a buffered write followed by a flush.

```sh
cargo run --release -p pincore --example pinbench --locked --offline --features windows-direct-journal -- --queue
```

For the profiled WAL workload, the existing journal sync CSV columns measure the aligned slot write in this mode. They measure the explicit flush in the default mode.

## Design

- [Master engineering specification](pindb.md)
- [Product ecosystem](product-eco.md)
- [Prototype page layout](specs/prototype-page.md)
- [Prototype WAL batch layout](specs/wal-batch.md)
- [Slotted page and B+ tree node layout](specs/btree-node.md)
- [Storage foundation decision](docs/adr/0001-storage-foundation.md)
- [Page reclamation decision](docs/adr/0002-page-reclamation.md)

PinDB core is available under the [Mozilla Public License 2.0](LICENSE).
