# PinDB

PinDB is a from-scratch embedded SQL database under development by Hive Foundry LLC. The engine is written in Rust and designed to run in-process and offline.

## Prototype

The first storage increment provides typed storage identifiers, structured errors, a checksummed 8 KiB page codec, and a bounded memory pager. The workspace has two internal crates. `pindb-types` owns shared types, and `pincore` owns physical storage primitives and depends on `pindb-types`. Both use the Rust standard library and have no external dependencies.

Today the pager holds opaque payloads in memory until it is dropped. File-backed storage, durability, transactions, SQL, and the public database API are planned milestones.

```sh
cargo test --workspace --locked --offline
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

The repository pins Rust 1.98.1 and the workspace currently requires Rust 1.98. Available toolchain components are listed in [rust-toolchain.toml](rust-toolchain.toml).

## Design

- [Master engineering specification](pindb.md)
- [Product ecosystem](product-eco.md)
- [Prototype page layout](specs/prototype-page.md)
- [Storage foundation decision](docs/adr/0001-storage-foundation.md)

PinDB core is available under the [Mozilla Public License 2.0](LICENSE).
