# Contributing to PinDB

PinDB is pre-alpha ([known limitations](docs/LIMITATIONS.md)). Issues, bug reports and focused pull requests are
welcome. For anything larger than a small fix, open an issue first so the design can be agreed before you write it.
Report security problems privately, as [SECURITY.md](SECURITY.md) describes, never in a public issue.

## Build and test

Use [rustup](https://rustup.rs/); [rust-toolchain.toml](rust-toolchain.toml) pins the toolchain (Rust 1.101.0,
with `rustfmt` and Clippy). From the repository root:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo test --workspace --all-targets --all-features --locked
cargo test --workspace --doc --locked
cargo run -p pinsql --example quickstart --locked
```

`--all-features` also runs the whole suite on the original on-disk formats (`test-legacy-formats`) and with the
portable checksum (`force-portable-crc32c`). On Windows, also run the tests with
`--features pincore/windows-direct-journal`. [CI](.github/workflows/ci.yml) runs all of this on Linux, macOS and
Windows, and a pull request needs it green. `scripts/gate.sh` runs every CI step locally, plus Clippy for the Windows
and macOS targets (`rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin`).

## What a change needs

- **Tests with the change**, including the failure paths. A change to anything that is persisted needs
  deterministic crash tests. [Fuzzing](docs/FUZZING.md) covers the decoders and the SQL front end.
- **Safe Rust.** `unsafe` is denied across the workspace. A new use needs a measured benefit that safe code cannot
  reach, written invariants next to it, focused tests and an independent review.
- **No silent format change.** A new or changed on-disk format needs a written specification, a version number,
  compatibility and migration rules, corruption checks and the maintainer's approval before it becomes a default.
  Existing files are never reinterpreted.
- **Durability is not traded for speed.** Never remove a flush or other persistence barrier, and never acknowledge a
  commit before its data is durable. Experimental modes stay opt-in and documented.
- **An ADR for an architecture change** in [docs/adr](docs/adr): the alternatives, the decision, invariants, tests
  and the way back.
- **Evidence for a performance change:** before and after numbers from paired runs in alternating order, with the
  raw results under `benchmarks/raw/`, losses included. Comparisons with SQLite use matched schemas, seeds, cache
  sizes and durability (`synchronous=FULL`); see [docs/benchmarking.md](docs/benchmarking.md).
- **No hidden engine.** SQLite is used only for benchmarks and differential tests, and its code is never copied.

[AGENTS.md](AGENTS.md) has the full set of engineering rules, which apply to people and agents alike.

## Commits and pull requests

- One coherent change per commit, small enough to review on its own. Write the subject as a plain sentence about
  what changes ("Skip the whole-file checks when opening after a clean shutdown").
- Keep benchmark numbers honest: say when they are provisional and on what hardware they ran.
- Contributions are distributed under the [Mozilla Public License 2.0](LICENSE). New source files carry the SPDX
  header used throughout the tree. Whether contributions will need a DCO sign-off or a contributor agreement has
  not been decided yet.
