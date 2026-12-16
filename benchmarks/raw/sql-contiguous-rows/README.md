# Phase 12G: contiguous QueryResult storage (2026-12-15)

Baseline: `1977d6c` with the new `pinprofile results` mode copied in (the mode compiles against
both result layouts). Candidate: the Phase 12G tree, `Rows` with 4,000-value chunks.

Hosts: Windows 11 (10.0.26200), i9-9900K, scratch on the internal NVMe (C:). Linux: boxd
`pindb-linux`, Ubuntu 24.04.5, 4 vCPU AMD EPYC, glibc malloc, virtual disk (`linux/env.txt`).
Reads are warm and in memory, so the drive does not matter for these numbers.

`pinprofile results`: five 100,000-row tables (narrow, wide 16 columns, texts, blobs,
nullable), result sizes 1 (point fast path) to 100,000 rows. "Total" is the call plus reading
every value plus dropping the result, median of three alternating rounds per build.

## Final results

| Table | Rows | Windows (NVMe host) | Linux (boxd VM) | Allocations per result | Peak heap |
|---|---:|---:|---:|---:|---:|
| narrow | 1 | 2.0 µs → 2.1 µs (+4%) | 1.6 µs → 2.0 µs (+23%) | 6 → 6 | 251 → 251 B |
| narrow | 32 | 8.3 µs → 5.9 µs (-29%) | 6.8 µs → 6.1 µs (-10%) | 43 → 12 | 2,947 → 2,275 B |
| narrow | 128 | 24.9 µs → 15.2 µs (-39%) | 21.6 µs → 18.2 µs (-16%) | 141 → 14 | 11,395 → 8,419 B |
| narrow | 1,024 | 168.3 µs → 102.3 µs (-39%) | 146.7 µs → 111.1 µs (-24%) | 1,040 → 17 | 90,243 → 65,763 B |
| narrow | 10,000 | 1.7 ms → 947.4 µs (-43%) | 1.7 ms → 1.1 ms (-36%) | 10,020 → 23 | 1,033,347 → 640,323 B |
| narrow | 100,000 | 23.1 ms → 12.7 ms (-45%) | 16.0 ms → 14.3 ms (-11%) | 100,023 → 71 | 9,545,859 → 6,401,667 B |
| wide | 1 | 4.5 µs → 4.7 µs (+5%) | 3.5 µs → 4.1 µs (+17%) | 23 → 23 | 1,118 → 1,118 B |
| wide | 32 | 19.1 µs → 17.3 µs (-10%) | 20.6 µs → 20.7 µs (+0%) | 57 → 26 | 17,766 → 17,094 B |
| wide | 128 | 65.7 µs → 60.3 µs (-8%) | 73.6 µs → 68.3 µs (-7%) | 155 → 28 | 69,222 → 66,246 B |
| wide | 1,024 | 494.0 µs → 434.7 µs (-12%) | 547.1 µs → 550.1 µs (+1%) | 1,054 → 34 | 549,478 → 640,806 B |
| wide | 10,000 | 6.8 ms → 6.8 ms (-1%) | 5.5 ms → 7.5 ms (+35%) | 10,034 → 72 | 5,513,830 → 5,122,150 B |
| wide | 100,000 | 72.3 ms → 83.5 ms (+16%) | 85.3 ms → 82.3 ms (-3%) | 100,037 → 435 | 54,346,342 → 51,212,902 B |
| texts | 1 | 2.6 µs → 3.0 µs (+15%) | 2.8 µs → 2.5 µs (-11%) | 10 → 10 | 344 → 344 B |
| texts | 32 | 14.1 µs → 12.8 µs (-9%) | 10.5 µs → 10.4 µs (-1%) | 108 → 77 | 5,924 → 5,252 B |
| texts | 128 | 49.1 µs → 41.2 µs (-16%) | 34.2 µs → 32.4 µs (-5%) | 398 → 271 | 23,204 → 20,228 B |
| texts | 1,024 | 375.4 µs → 324.0 µs (-14%) | 228.9 µs → 230.6 µs (+1%) | 3,089 → 2,066 | 184,484 → 160,004 B |
| texts | 10,000 | 4.0 ms → 3.1 ms (-21%) | 2.4 ms → 2.1 ms (-13%) | 30,021 → 20,027 | 1,953,380 → 1,624,100 B |
| texts | 100,000 | 47.9 ms → 44.4 ms (-7%) | 26.4 ms → 22.0 ms (-17%) | 300,024 → 200,099 | 18,745,892 → 15,728,804 B |
| blobs | 1 | 6.6 µs → 7.4 µs (+12%) | 5.2 µs → 5.3 µs (+2%) | 9 → 9 | 513 → 513 B |
| blobs | 32 | 13.3 µs → 11.7 µs (-12%) | 13.2 µs → 11.7 µs (-11%) | 75 → 44 | 11,145 → 10,473 B |
| blobs | 128 | 41.5 µs → 33.6 µs (-19%) | 38.9 µs → 33.7 µs (-13%) | 269 → 142 | 44,169 → 41,193 B |
| blobs | 1,024 | 303.2 µs → 249.8 µs (-18%) | 253.2 µs → 267.5 µs (+6%) | 2,064 → 1,041 | 352,393 → 327,913 B |
| blobs | 10,000 | 3.2 ms → 2.5 ms (-22%) | 2.8 ms → 3.9 ms (+36%) | 20,020 → 10,023 | 3,593,353 → 3,200,329 B |
| blobs | 100,000 | 39.2 ms → 27.1 ms (-31%) | 39.1 ms → 46.4 ms (+19%) | 200,023 → 100,071 | 35,145,865 → 32,001,673 B |
| nullable | 1 | 2.1 µs → 2.2 µs (+4%) | 1.9 µs → 2.0 µs (+2%) | 8 → 8 | 284 → 284 B |
| nullable | 32 | 10.5 µs → 8.8 µs (-17%) | 7.9 µs → 7.5 µs (-6%) | 65 → 34 | 4,130 → 3,458 B |
| nullable | 128 | 35.2 µs → 25.6 µs (-27%) | 25.3 µs → 22.1 µs (-13%) | 227 → 100 | 16,040 → 13,064 B |
| nullable | 1,024 | 251.4 µs → 178.8 µs (-29%) | 180.5 µs → 164.5 µs (-9%) | 1,724 → 701 | 127,142 → 102,662 B |
| nullable | 10,000 | 2.7 ms → 1.8 ms (-34%) | 1.8 ms → 1.6 ms (-10%) | 16,688 → 6,694 | 1,393,382 → 1,064,102 B |
| nullable | 100,000 | 30.3 ms → 17.6 ms (-42%) | 19.8 ms → 22.1 ms (+12%) | 166,690 → 66,765 | 13,138,484 → 10,121,396 B |

## Files

| Path | Content |
|---|---|
| `windows/fin{1,2,3}-{before,final}.csv` | final A/B, all tables and sizes, `owned` and `stream` paths |
| `windows/finsql{1,2,3}-{before,final}.csv` | `sqlbench --update-ops 20 --trials 5` on the same builds |
| `windows/memory-{before,final}.csv` | `pinprofile memory` (100,000-row SELECT peak heap) |
| `windows/nvme{1,2,3}-{before,singlevec}.csv` | first candidate: one growing vector (rejected) |
| `windows/c{1,2,3}-{before,chunked}.csv` | 2,048-value chunks |
| `windows/k{1,2}-{before,c2k,c8k}.csv`, `w4k{1,2}-{before,c8k,c4000}.csv` | chunk-size sweeps |
| `linux/f{1,2,3}-{before,final}.csv`, `linux/fsql*` | final A/B on Linux |
| `linux/ck{1,2}-*.csv` | Linux chunk-size sweep (`after` = 8,192, `c2048`, `c4000`) |
| `linux/tr{1,2}-{before,after}-{plain,notrim}.csv` (`after` = 8,192) | glibc trim experiment (`MALLOC_TRIM_THRESHOLD_` and `MALLOC_MMAP_THRESHOLD_` raised) |
| `windows/summarize.py` | medians: `python summarize.py <prefix> <candidate-suffix>` |

## Notes

- Single-row results go through the point fast path, whose only change is adopting the row
  vector as the first chunk. Allocation counts are identical. The pinprofile 1-row deltas
  (+4% to +15% Windows, -11% to +23% Linux) move in both directions and are matched by
  similar swings in the unchanged `stream` path in the same runs; `sqlbench` prepared point
  reads are flat on both systems (Windows 1.71 → 1.70 µs, Linux 1.35 → 1.40 µs median).
- Wide 100,000-row results varied between runs on Windows: -13% (sweep `w4k`) and +16%
  (final), with per-round spread of 68–85 ms. Treat it as neutral.
- Linux large results (blobs and wide at 10,000 rows, blobs and nullable at 100,000) are slower
  under default glibc settings. With trimming and mmap disabled, the chunked layout is faster
  in every case (`tr*`): freed chunks are returned to the OS and the next query faults them
  back in. See `docs/QUERY_MEMORY.md`.
