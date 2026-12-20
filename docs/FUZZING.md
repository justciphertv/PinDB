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
| `row_v3` | Row Format 3 decoder, strict validation and canonical re-encoding (not yet run for a campaign) |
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

## SQL targets (PinSQL, Phase 11.9)

`crates/pinfuzz` also runs five targets for the SQL frontend. They are in the same `--target` list,
so `--target all` runs them after the ten decoder targets.

| Target | Input | What it runs |
| --- | --- | --- |
| `sql_lex` | Arbitrary bytes | `tokenize_bytes`. Checks that token spans are in order and inside the input. |
| `sql_parse` | UTF-8, or lossy UTF-8 | `parse_script`. |
| `sql_bind` | Same | Parses, then binds each statement against a fixed catalog (`accounts`, `ledger`, `types_all` and `s.t`, covering every type). |
| `sql_plan` | Same | Parses, binds, then plans. |
| `sql_exec` | Same | Parses, then runs each statement through `Session` on a real `RelationalDatabase`. |

- Limits are tight: 64 KiB of SQL, 4,096 tokens, expression depth 64, 64 parameters, 256 list
  items and 64 rows per `INSERT`. Each input runs at most 32 statements.
- `sql_exec` keeps its database under `<out>/sql-exec-<pid>/gen-<n>/`. It recreates the database
  every 256 cases and deletes the old generation. Nine cases in ten run inside `BEGIN` and end with
  the session's rollback. The tenth runs in autocommit, so some writes are durable. Rolling back
  most cases avoids a durable commit (two flushes) per statement.
- The seed corpus is `crates/pinfuzz/src/sql_corpus.rs`: 41 valid scripts covering every supported
  statement and expression form, and 50 malformed ones (unterminated strings and blobs, invalid
  UTF-8, `$0`, `$99999999999`, literal overflow, deep nesting, long chains, huge literals and lists).
  All SQL targets share it. The file is pure data, so `crates/pinsql/tests/sql_corruption.rs`
  includes it too.
- Seeds are not checked for validity. Malformed seeds are supposed to be rejected. The fixed-seed
  suite checks that every valid seed parses.
- A panic, a hang (2 s watchdog) or an allocation over 64 MiB is a failure, as for the decoders.

### Regression suite

```sh
cargo test -p pinsql --test sql_corruption
```

Three tests. Every valid seed parses. Every seed runs through all four front-end targets without
panicking. 2,000 deterministic mutations per target (xorshift, seed `0x5eedc0de20261213`) do not
panic. It runs in the normal test gate, and in a debug build it finishes in well under 10 s.

### SQL campaign

Release build, one run per target, seed 20261213, 120 s each (10 minutes total). Raw summary:
`benchmarks/raw/sql-phase-11/fuzz-summary.csv`. The campaign used the Windows build on the D:
USB drive for `--out`.

```sh
cargo build --release -p pinfuzz
for t in sql_lex sql_parse sql_bind sql_plan sql_exec; do
  target/release/pinfuzz --target $t --seconds 120 --seed 20261213 --out D:/pinsql-fuzz
done
```

| Target | Seconds | Executions | Exec/s | Seeds | Panics | Hangs | Alloc failures |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| sql_lex | 120.00 | 47,680,267 | 397,335 | 91 | 0 | 0 | 0 |
| sql_parse | 120.00 | 24,812,865 | 206,774 | 91 | 0 | 0 | 0 |
| sql_bind | 120.00 | 23,448,001 | 195,400 | 91 | 0 | 0 | 0 |
| sql_plan | 120.00 | 24,765,948 | 206,383 | 91 | 0 | 0 | 0 |
| sql_exec | 120.20 | 2,923,772 | 24,324 | 91 | 0 | 0 | 0 |

Total: 123,630,853 executions in 600 s. No panics, hangs or allocation failures. The campaign was
not coverage guided. It does not report how many statements succeeded, and it does not show which
branches were reached. The high `sql_exec` cost per case comes from building each database
generation and from the transactions and statements inside each case.

### Reproducing

```sh
cargo build --release -p pinfuzz
target/release/pinfuzz --target sql_exec --seconds 120 --seed 20261213 --out D:/pinsql-fuzz
```

The same seed on the same binary replays the same mutation sequence. The wall-clock budget changes
how far the sequence goes, so reruns of different length are not identical. Failing inputs go to
`<out>/<target>/{panic,hang,alloc}-*.bin`. Turn each one into a test in `crates/pinsql/tests/`.

### Observations from the campaign

- No PinSQL panic was found, so no pinsql fix or new regression test came out of the campaign.
- Harness bugs found during development were fixed before the campaign: the exec fixture named a
  table in a schema that does not exist, and the seed corpus used `by` as a column name, which is a
  reserved word.
- Dropping a `RelationalDatabase` on the main thread while the process exits (through a
  thread-local destructor) made the process abort with `thread local panicked on drop`. The
  panic comes from the teardown path, not from a PinSQL call. `pinfuzz` keeps the last database
  alive with `ManuallyDrop` during that run. The coordinator shutdown fix removed the workaround. [Database lifecycle](DATABASE_LIFECYCLE.md)
