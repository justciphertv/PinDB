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
