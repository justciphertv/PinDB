# ADR 0001. Storage foundation

Status: implemented for the memory prototype.

## Decision

Use a Cargo workspace. Start with shared types in `pindb-types` and physical storage in `pincore`. Add query, security, and application-facing crates when their first working interfaces can be tested. Keep the initial prototype dependency-free and forbid unsafe code in both crates.

Use fixed 8 KiB page images, one-based nonzero identifiers, and a separate allocation generation. Store opaque bytes behind a versioned header and a CRC32C checksum. Encode fields explicitly in little-endian order and zero unused bytes. Reserve pager capacity once with a fallible allocation. Allocate identifiers in order. [ADR 0002](0002-page-reclamation.md) adds reuse of freed identifiers. References are scoped to their issuing pager.

## Alternatives

- Variable-size pages and multiple page sizes would increase the number of cases to validate. Evaluate 4 KiB and 16 KiB alongside 8 KiB when representative storage benchmarks are available.
- Persisting native Rust structs would couple the layout to compiler and platform choices. Explicit byte encoding allows exact fixtures and cross-platform validation.
- A lazily growing pager would reduce startup allocation. Fixed capacity gives this prototype a straightforward reservation and failure model.

## Invariants and verification

The decoder validates page size, version, checksum, identity, allocation generation, payload length, and padding before giving the caller a borrowed view. Invalid inputs cannot grow the pager or allocate from a claimed payload size. An invalid write leaves the stored page intact. Tests pin the encoded layout and cover corruption, stale references, capacity, and failed writes.

## Follow-on and compatibility

The page layout is an internal prototype described in [the page specification](../../specs/prototype-page.md). There are no persisted database files to migrate. The next storage increment can introduce slotted records and compare ordered operations with a reference map. File I/O, ownership locks, and deterministic fault injection need an explicit filesystem contract before WAL and recovery can claim durability.
