# Relational projection and storage profile

Baseline engine revision: `3edf228`. These Windows x86-64 runs used the same Core i9-9900K, NTFS NVMe volume and Rust 1.98.1 release toolchain as the [Phase 10 report](RELATIONAL_PERFORMANCE.md). PinBench seeded the same ordered accounts fixture and sampled 20,000 half-hit point lookups per trial.

## Same-snapshot projection

PinBench now alternates a raw point read and a decoded owner projection over the same prepared keys, buffer pool and warmed raw snapshot. The decoded callback runs the production row decoder. It bypasses the typed key encoder and table handle. This comparison isolates the cost of projection more closely than comparing the earlier typed benchmark with a separately reopened raw snapshot.

| One million accounts | Raw lookups/s | Decoded projections/s | Engine node misses per trial |
| --- | ---: | ---: | ---: |
| 128 MiB pool | 789,437 | 791,249 | 0 of 40,000 |
| 16 MiB pool | 90,628 | 95,457 | 16,183 of 40,000 |

At 16 MiB, 15,516 loads per trial were leaves and 667 were internal nodes. The counters measure engine cache activity. Physical storage reads and the Windows filesystem cache were outside the measurement. The decoded and raw results were close within each pool size, while reducing the cache budget lowered raw throughput 8.7×. The small advantage for decoded projection in individual runs does not establish that decoding improves throughput.

## Small-table typed lookup

A table with a single INT64 primary key now uses a 17-byte stack buffer in borrowed typed reads. Both the generic and specialized paths share the signed-integer encoding. Prepared key identity checks, other key types, and all writes retain their existing behavior and byte format.

The 16,384-row test ran the baseline, candidate, candidate, then baseline, with nine trials per run. The mean of the two per-run medians rose from 1,938,340 to 2,246,691 typed lookups/s (+15.9%). The prepared-key control fell from 2,162,274 to 2,125,842/s (−1.7%). At one million rows and 128 MiB, the typed result rose from 847,131 to 864,913/s (+2.1%), while the other measurements varied more than that. The large-fixture result does not establish a speedup.

## Main-file byte attribution

The captured one-million-account tree has 8,630 physical pages, including 8,547 leaves and 82 interior nodes. Average leaf occupancy was 89.25%. The tree contained zero free pages and zero fragmented bytes in this ordered fixture.

| Component | Bytes |
| --- | ---: |
| Encoded row values, including the repeated 8-byte account ID | 39,000,000 |
| Table namespace prefixes | 9,000,000 |
| Encoded primary-key fields in leaf keys | 8,000,000 |
| Contiguous unused page space | 7,803,041 |
| Slot entries and record length headers | 6,051,300 |
| File binding, node headers, interior separators and child references, leaf catalog keys and values | 842,619 |
| Total main file | 70,696,960 |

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
