# Decoder fuzzing

PinDB decodes pages, rows, keys, catalog records and WAL data from files it does not fully trust. Malformed input must produce an `Error`, not a panic, out-of-bounds access, unbounded allocation or a hang. This document records the harness and the runs that have been done so far.

## Harness

- `crates/pincore/src/fuzzing.rs` (feature `fuzzing`) defines ten targets, built-in seed inputs taken from valid encoded records, and a shared mutator.
- `crates/pinfuzz` is a standalone driver. It is not coverage guided: it mutates seeds randomly (bit flips, byte overwrites, truncation, extension, length-field and integer boundary values, splices). It does not need `cargo-fuzz` or a nightly toolchain.
- Every case runs under `catch_unwind`. A watchdog flags any single case that takes longer than 2 s as a hang. A counting allocator fails any single allocation over the limit (default 64 MiB).
- Failing inputs are written to `<out>/<target>/{panic,hang,alloc}-*.bin` so they can be turned into regression tests.

| Target | Decoder exercised |
| --- | --- |
| `page` | Page header, checksum and format version |
| `slotted` | Slotted-page header, slot directory and offsets |
| `btree_node` | B+ tree internal and leaf pages, child references |
| `row` | Binary row decoder (formats 1 and 2) against fixed layouts |
| `value` | Single stored values of every native type, including UTF-8 text |
| `primary_key` | Single and composite primary-key encodings |
| `catalog_table` | Catalog table and schema definition records |
| `wal_batch` | WAL record and batch decoding |
| `wal_compact` | Compact WAL reconstruction |
| `wal_file` | Whole WAL file scan and recovery boundary |

Mutation covers malformed lengths, invalid offsets, integer overflow boundaries, truncated records, invalid UTF-8, corrupted metadata bytes, unsupported format versions and oversized length fields that would request large allocations.

## Running

```sh
cargo build --release -p pinfuzz
target/release/pinfuzz --target all --seconds 1200 --seed <n> --out <dir>
cargo test -p pincore --features fuzzing --test decoder_corruption
```

`--seconds` is the total budget split evenly across the targets. `decoder_corruption` is the fixed-seed regression suite: every built-in seed must decode, then 2,000 deterministic mutations per target must not panic. It runs with the normal test gate.

## Results

All runs were in release mode on Windows 11 (Intel NVMe system, output on the D: USB drive). Raw summary: `benchmarks/raw/fuzzing/`.

**Smoke run**, 2026-12-13, seed 1, 120 s total (12 s per target): no panics, hangs or allocation failures.

**Campaign**, 2026-12-14, seed 20261213, 120 s per target (20 min total):

| Target | Executions | Exec/s | Seeds | Panics | Hangs | Alloc failures |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| page | 80,801,439 | 673,345 | 5 | 0 | 0 | 0 |
| slotted | 87,647,794 | 730,398 | 4 | 0 | 0 | 0 |
| btree_node | 40,900,004 | 340,833 | 5 | 0 | 0 | 0 |
| row | 156,681,803 | 1,305,682 | 15 | 0 | 0 | 0 |
| value | 173,510,118 | 1,445,918 | 10 | 0 | 0 | 0 |
| primary_key | 41,557,185 | 346,310 | 3 | 0 | 0 | 0 |
| catalog_table | 204,270,314 | 1,702,253 | 5 | 0 | 0 | 0 |
| wal_batch | 34,615,915 | 288,466 | 3 | 0 | 0 | 0 |
| wal_compact | 53,736,892 | 447,807 | 3 | 0 | 0 | 0 |
| wal_file | 11,022 | 92 | 3 | 0 | 0 | 0 |

About 773 million executions in total. No decoder failures were found, so no decoder fixes or crash-derived regression tests were needed. Four bugs found during development were in the harness itself, not in PinDB.

## Limits

These are short, non-coverage-guided runs. They show that the decoders handle a large volume of random corruption of valid inputs without panicking. They are **not** comprehensive security validation.

- `wal_file` goes through the file system and runs at about 92 exec/s, so it got only 11,022 cases. It needs much longer runs.
- Page and WAL batch targets recompute checksums for part of the inputs (chosen by the first input byte) so mutations reach the fields behind the checksum. Without coverage guidance, deep paths are still reached by chance. Coverage-guided fuzzing (`cargo-fuzz`/libFuzzer on Linux) is the next step.
- `--paranoid` writes each input to `pending.bin` before running it, so a process-killing failure (for example a stack overflow, which `catch_unwind` cannot catch) leaves the input behind. The campaign above ran without it.
- Historical corruption fixtures from the crash matrix are not yet loaded as seeds. Add them under `crates/pinfuzz/corpus/<target>/`.
- Recommended before production: multi-hour runs per target, coverage-guided fuzzing on Linux, and sanitizer builds.
