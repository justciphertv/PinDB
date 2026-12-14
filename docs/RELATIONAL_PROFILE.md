# Relational projection and storage profile

Baseline engine revision: `3edf228`. These Windows x86-64 runs used the same Core i9-9900K, NTFS NVMe volume and Rust 1.98.1 release toolchain as the [Phase 10 report](RELATIONAL_PERFORMANCE.md). PinBench seeded the same ordered accounts fixture and sampled 20,000 half-hit point lookups per trial.

## Same-snapshot projection

PinBench now alternates a raw point read and a decoded owner projection over the same prepared keys, buffer pool and warmed raw snapshot. The decoded callback runs the production row decoder. It bypasses the typed key encoder and table handle. This comparison isolates the cost of projection more closely than comparing the earlier typed benchmark with a separately reopened raw snapshot.

| One million accounts | Raw lookups/s | Decoded projections/s | Engine node misses per trial |
| --- | ---: | ---: | ---: |
| 128 MiB pool | 789,437 | 791,249 | 0 of 40,000 |
| 16 MiB pool | 90,628 | 95,457 | 16,183 of 40,000 |

At 16 MiB, 15,516 loads per trial were leaves and 667 were internal nodes. The counters measure engine cache activity. Physical storage reads and the Windows filesystem cache were outside the measurement. The decoded and raw results were close within each pool size, while reducing the cache budget lowered raw throughput 8.7×. The small advantage for decoded projection in individual runs does not establish that decoding improves throughput.

## Same-budget placement comparison

PinBench compared the default direct-mapped cache and the existing experimental four-way policy on one million accounts at revision `69d9c3d`. Each run seeded a fresh database with the same ordered fixture. The paired policies used the same logical workload and configured budget. The mixed workload used 20,000 half-hit lookups per trial. The hot/cold workload used successful lookups, with 90% sampled from the first 1% of rows and the remainder from the whole table. Results are medians across five warmed trials in each run. Placement order was reversed in the mixed repeats. Windows filesystem cache state was uncontrolled.

| Workload | Placement | Raw lookups/s | p99 | Pool misses | Leaf loads | Internal loads |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 16 MiB mixed | Direct | 103,586 | 25.70 µs | 16,183 | 15,516 | 667 |
| 16 MiB mixed | Four-way | 107,596 | 21.70 µs | 15,494 | 15,494 | 0 |
| 16 MiB mixed repeat | Four-way | 107,639 | 22.00 µs | 15,494 | 15,494 | 0 |
| 16 MiB mixed repeat | Direct | 100,782 | 26.10 µs | 16,183 | 15,516 | 667 |
| 64 MiB mixed | Four-way | 509,518 | 13.60 µs | 1,741 | 1,741 | 0 |
| 64 MiB mixed | Direct | 427,201 | 17.60 µs | 1,266 | 1,242 | 24 |
| 64 MiB mixed read-only repeat | Direct | 585,504 | 12.70 µs | 1,266 | 1,242 | 24 |
| 64 MiB mixed read-only repeat | Four-way | 517,554 | 13.30 µs | 1,741 | 1,741 | 0 |
| 16 MiB hot/cold | Four-way | 848,331 | 13.40 µs | 988 | 988 | 0 |
| 16 MiB hot/cold | Direct | 777,548 | 14.60 µs | 1,199 | 1,127 | 72 |

At 16 MiB, four-way improved mixed-lookups throughput by 3.9% and 6.8% across the two runs. It cut mixed pool misses by 4.3%, with most of that reduction in internal loads. The single hot/cold pair improved throughput by 9.1% and reduced pool misses by 17.6%. At 64 MiB, four-way incurred 37.5% more misses in both runs. Its throughput advantage reversed in the read-only repeat. Four-way changes set placement and the eviction rule together, and these timings do not isolate their individual effects or the cost of each miss. The results support keeping direct mapping as the general default.

The read-only runs reported 2,017 direct slots and 1,985 four-way slots at 16 MiB. At 64 MiB they reported 8,097 and 8,065 slots, respectively.

The new `--relational --reads-only` combination skips timed updates and mixed read/write trials. Fixture creation and verification still run. `projection_pool` reports the policy, actual page slots and accounted bytes before the raw benchmark. A configured budget can round down to a different slot count for the two policies.

```powershell
target/release/examples/pinbench.exe --relational --reads-only --rows 1000000 --seed-batch-rows 1024 --trials 5 --cache-mib 16
target/release/examples/pinbench.exe --relational --reads-only --rows 1000000 --seed-batch-rows 1024 --trials 5 --cache-mib 16 --cache-associative
```

Use `--cache-mib 64` to reproduce the larger budget or `--point-pattern hot-cold` for skewed reads. Omit `--reads-only` to reproduce the initial mixed-key phase with timed updates before the raw reopen. [Cache-policy measurements and verification](../benchmarks/raw/relational-cache-policy)

## Small-table typed lookup

A table with a single INT64 primary key now uses a 17-byte stack buffer in borrowed typed reads. Both the generic and specialized paths share the signed-integer encoding. Prepared key identity checks, other key types, and all writes retain their existing behavior and byte format.

The 16,384-row test ran the baseline, candidate, candidate, then baseline, with nine trials per run. The mean of the two per-run medians rose from 1,938,340 to 2,246,691 typed lookups/s (+15.9%). The prepared-key control fell from 2,162,274 to 2,125,842/s (−1.7%). At one million rows and 128 MiB, the typed result rose from 847,131 to 864,913/s (+2.1%), while the other measurements varied more than that. The large-fixture result does not establish a speedup.

## Main-file byte attribution

The captured one-million-account tree has 8,630 physical pages, including the binding page, 8,547 leaves and 82 interior nodes. Average leaf occupancy was 89.25%. The tree contained zero free pages and zero fragmented bytes in this ordered fixture.

| Component | Bytes |
| --- | ---: |
| Encoded row values, including the repeated 8-byte account ID | 39,000,000 |
| Table namespace prefixes | 9,000,000 |
| Encoded primary-key fields in leaf keys | 8,000,000 |
| Contiguous unused space across leaves and interior pages | 7,803,041 |
| Slot entries and key-length prefixes | 6,051,300 |
| File binding, node headers, interior separators and child references, leaf catalog keys and values | 842,619 |
| Total main file | 70,696,960 |

The contiguous free-space subtotal consists of 7,469,839 bytes in leaves and 333,202 bytes in interior nodes. The account fixture has exactly 17 key bytes and 39 value bytes per row. [Page-space breakdown](../benchmarks/raw/relational-cache-policy/accounts-1m-page-space.csv)

The report attributes the extra bytes without changing the on-disk format. Removing the repeated account ID would require reconstructing that column from the key during row access. Shortening namespaces would change ordered key bytes and needs a separately versioned design. The occupancy result supports prioritizing payload and key layout over changing the ordered split policy for this fixture.

## Reproduction

Run from the repository root using a new output path for each capture. PinBench writes timings to stdout and fixture, WAL and projection-cache counters to stderr. Counter fields are `workload,trial,hits,misses,leaf_loads,internal_loads`. Only the density CSV is archived from the captured database.

```powershell
cargo build --release -p pincore --example pinbench
target/release/examples/pinbench.exe --relational --rows 1000000 --cache-mib 128 --seed-batch-rows 1024 --trials 7 --capture-tree accounts.tree
python benchmarks/inspect-tree.py accounts.tree --relational
target/release/examples/pinbench.exe --relational --rows 1000000 --cache-mib 16 --seed-batch-rows 1024 --trials 7
target/release/examples/pinbench.exe --relational --rows 16384 --cache-mib 16 --seed-batch-rows 1024 --trials 9
```

[Raw timings, cache counters, density and verification](../benchmarks/raw/relational-profile) · [Row format](ROW_FORMAT.md) · [Primary-key encoding](KEY_ENCODING.md)
