# PinCore hardware acceleration

PinCore dispatches CRC32C to SSE4.2 on x86 and x86-64 and to the CRC extension on AArch64 when runtime detection reports the feature. Other CPUs use the existing portable slicing-by-16 implementation. Inputs are loaded from byte arrays in little-endian order, so unaligned buffers use the same code. CRC state can continue across multiple calls, preserving the page-header and payload calculation.

Target-feature calls live in one private module with a narrow unsafe-code allowance. The wrappers check the feature before invoking those functions. The Rust compiler intrinsics do not require typed or aligned memory reads here. The byte format and checksum polynomial are unchanged. [Rust SSE4.2 intrinsic](https://doc.rust-lang.org/core/arch/x86_64/fn._mm_crc32_u64.html) · [Rust AArch64 CRC intrinsic](https://doc.rust-lang.org/core/arch/aarch64/fn.__crc32cd.html)

| Workload | Forced portable | Hardware dispatch |
| --- | ---: | ---: |
| Unaligned 8 KiB checksums/s | 377,141 | 1,430,533 |
| Unaligned 8 KiB checksum p50 | 2.60 µs | 0.70 µs |
| 100,000-row point lookups/s, same I/O and cache | 143,129 | 184,126 |

The isolated throughput improvement was 3.79×, while the 100,000-row warmed benchmark improved 28.6%. The software comparison used `force-portable-crc32c`; run it with `--checksum` in PinBench. CPU dispatch and the forced portable path both ran on Windows x86-64. The bitwise reference tests, incremental splits, boundary lengths and unaligned offsets cover checksum equivalence. AArch64 execution awaits platform verification on the new branch. [Raw checksum and read data](../benchmarks/raw/phase-7-8/)

Buffered page reads use `FileExt::read_exact_at` on Unix and an explicit-offset retry loop around `FileExt::seek_read` on Windows. No shared file-position mutex is needed for those reads. The Windows method affects the file cursor, but tree writes use an exclusive Rust borrow and seek before use. Aligned direct-journal I/O and the cursor-based fallback keep their existing transfer path. [Rust Unix FileExt](https://doc.rust-lang.org/std/os/unix/fs/trait.FileExt.html) · [Rust Windows FileExt](https://doc.rust-lang.org/std/os/windows/fs/trait.FileExt.html)

Existing exact-read failure tests and the Windows short-transfer and interrupted-operation tests protect offset and truncation handling. Binary key search remains scalar. The profiled cache miss cost justified prioritizing reads and checksums before SIMD key comparisons.

## Review of the unsafe code (Dec 31, 2026)

Reviewed at `6e07aa0` by Claude on the owner's request ("Review the checksum code"). Claude sessions also wrote
the module (Dec 16, and the three-stream rounds of `0a3f442` on Dec 23), so this review is not independent of the
authors. Verdict: **sound as written; no change needed**, with one optional hardening below.

- **What the `unsafe` covers.** Only calls to `#[target_feature]` functions (`x86`, `x86_serial`, `arm`,
  `arm_serial`) and the intrinsics inside them. Their one safety requirement is that the running CPU has the
  feature. No raw pointers, no casts and no unaligned loads are involved: input is split with `as_chunks` and
  `split_at` on lengths the code has already checked, and each word is built with `from_le_bytes`.
- **Feature checks.** `update` calls `x86` only after `is_x86_feature_detected!("sse4.2")` and `arm` only after
  `is_aarch64_feature_detected!("crc")`, both cached by the standard library. Inside a feature function, calls to
  another function with the same feature are covered by it. The shift tables (`x86_shifts`, `arm_shifts`) call the
  serial functions from closures in safe functions; that is sound only because their sole callers are `x86` and
  `arm`, after the check. They are private to the module.
- **Where it compiles.** The module exists only on x86, x86-64 and AArch64 and without the `force-portable-crc32c`
  feature, under one `#[allow(unsafe_code)]` on the module; every other CPU uses `update_crc_portable`. The
  three-stream code and its tables are x86-64 and AArch64 only, and 32-bit x86 uses a plain loop.
- **Correctness.** The streams start at the incoming register and at zero, and are combined by shifting the earlier
  two over the bytes after them, which holds because the raw CRC register is linear. The tests compare the result
  with a bit-by-bit CRC32C on lengths around every stream boundary (1,535 to 1,537, 3,072, a full page), eight
  offsets, three starting values and split updates, and with the standard check value. As an extra check for this
  review, a temporary test compared it with the portable code on about 27,000 inputs up to 70,000 bytes at five
  offsets (not committed); all matched. `--all-features` turns on `force-portable-crc32c`, so CI checks both paths.
- **Coverage gaps.** The AArch64 path runs only on the macOS CI runners, and 32-bit x86 is not built or tested
  anywhere.
- **Optional hardening.** A `debug_assert!` of the feature check at the top of `x86_shifts` and `arm_shifts` would
  make a future wrong caller fail in debug builds instead of relying on the comment.
