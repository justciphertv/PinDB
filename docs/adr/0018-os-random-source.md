# ADR 0018. Operating-system random source

Status: accepted for WAL space reuse, which is on by default since ADR 0021.

## Decision

Draw WAL salts with the `getrandom` crate, version 0.4.3 in `Cargo.lock`. It is the first third-party
dependency of the engine. If it returns an error, the rotation fails before the successor log is written, the
active generation stays selected, and the open database can commit and retry. There is no fallback source.

Section 19.2 of [the specification](../pindb.md) exempts operating-system bindings from the from-scratch
engine rule and asks for this review:

| Point | Finding |
|---|---|
| License | MIT or Apache-2.0, as are the crates it links |
| Transitive crates | `cfg-if` everywhere, `libc` on Unix. `r-efi` is in the lockfile but only built for UEFI |
| Unsafe code | The system calls only. PinDB adds none |
| Source on Windows | `ProcessPrng`, with its result checked (since 0.4.2) |
| Source on Linux | `getrandom(2)`, or `/dev/urandom` where the call is missing |
| Performance | One 16-byte call per rotation with reuse on, none otherwise |

## Alternatives

- `RandomState` from the standard library, as in the first prototype. Its keys come from the system today, but
  the library does not promise that, and a weaker seed would silently remove the protection the salt gives.
- Our own bindings. They need `unsafe` for each system, which the project avoids where a safe route exists.
- Reading `/dev/urandom` needs no `unsafe` but does not exist on Windows.

## Consequences

A build needs the crates in its Cargo cache or a vendor directory. CI fetches them once from the lockfile and
then keeps building with `--offline`. Release packages must include the notices of the linked crates.
