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

### Interleaved paired runs

The sequential runs above measured each policy in a separate process, so drift between runs could hide or invert small differences. `--relational-cache-compare` seeds one fixture, then opens it once per policy in each trial with a fresh engine cache. Policy order alternates by trial, and the mode requires an even trial count so each policy runs first equally often. Each open times a pool-cold first pass and then a replay of the same 20,000 lookups. Every pass must find the same number of rows. The fixture is written just before the trials, so the first pass is cold only in the engine pool, not in the Windows filesystem cache. Each case used eight trials on one million accounts. Throughput is the median of each policy. The paired gain is the median of the per-trial four-way change, with the trial range in brackets.

| Workload | Pass | Direct lookups/s | Four-way lookups/s | Paired gain [range] | Direct misses | Four-way misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 16 MiB mixed | First pass | 94,258 | 98,801 | +5.0% [−0.0, +18.7] | 16,733 | 15,867 |
| 16 MiB mixed | Replay | 100,451 | 103,680 | +3.9% [+0.7, +9.9] | 16,183 | 15,494 |
| 64 MiB mixed | First pass | 141,533 | 148,110 | +4.4% [+2.0, +10.1] | 8,439 | 8,128 |
| 64 MiB mixed | Replay | 525,056 | 453,998 | −14.7% [−37.2, −2.5] | 1,266 | 1,741 |
| 16 MiB hot/cold | First pass | 487,434 | 503,626 | +3.1% [−1.3, +8.1] | 2,153 | 2,013 |
| 16 MiB hot/cold | Replay | 758,810 | 830,303 | +8.7% [+4.9, +13.0] | 1,199 | 988 |
| 64 MiB hot/cold | First pass | 489,233 | 500,053 | +2.3% [−3.8, +9.1] | 2,017 | 1,947 |
| 64 MiB hot/cold | Replay | 1,477,176 | 1,648,373 | +11.2% [−0.7, +36.7] | 136 | 5 |

The interleaved runs agree with the sequential ones. Four-way is faster whenever the working set overflows the pool, mostly because it keeps internal nodes resident. It lost every 64 MiB mixed replay trial, with 37.5% more misses. At 64 MiB hot/cold it kept nearly the whole hot set resident, but the per-trial range crosses zero. Four-way also had about 1.6% fewer slots under the same budget because each shard rounds down to whole sets, so its gains are slightly understated. The 64 MiB mixed regression still rules it out as the general default, so direct mapping stays the default.

```powershell
target/release/examples/pinbench.exe --relational-cache-compare --rows 1000000 --seed-batch-rows 1024 --trials 8 --cache-mib 16
```

Use `--cache-mib 64` or `--point-pattern hot-cold` for the other cases. Timings go to stdout and per-pass pool counters go to stderr. [Paired timings and counters](../benchmarks/raw/relational-cache-paired)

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

The contiguous free-space subtotal consists of 7,469,839 bytes in leaves and 333,202 bytes in interior nodes. The account fixture has exactly 17 key bytes and 39 value bytes per row under row format 1 (31 under format 2; see below). [Page-space breakdown](../benchmarks/raw/relational-cache-policy/accounts-1m-page-space.csv)

The report attributes the extra bytes without changing the on-disk format. Removing the repeated account ID would require reconstructing that column from the key during row access. Shortening namespaces would change ordered key bytes and needs a separately versioned design. The occupancy result supports prioritizing payload and key layout over changing the ordered split policy for this fixture.

## Row format 2: primary-key elision

Row format 2 omits leading fixed-width primary-key columns from the stored row and rebuilds them from the tree key on read. Format 1 rows remain readable, and tables whose first key column is text or binary still write format 1. The account row shrinks from 39 to 31 encoded bytes. The one-million-row main file drops from 70,696,960 to 61,276,160 bytes (−13.3%).

Four alternating baseline/format-2 process pairs ran at 16 MiB with one trial each. Gains are paired medians per operation.

| Workload | Format 1 ns/op | Format 2 ns/op | Paired gain [range] |
|---|---:|---:|---:|
| Typed projection | 10,084 | 9,870 | +2.1% [+1.7, +2.4] |
| Prepared projection | 10,005 | 9,873 | +2.5% [−0.5, +3.1] |
| Decoded projection, same snapshot | 9,757 | 9,597 | +2.0% [+0.2, +3.3] |
| Owned point | 9,972 | 10,025 | +1.0% [−5.1, +3.9] |
| 32-row range projection | 14,380 | 14,378 | +0.1% [−1.5, +6.1] |
| Open table | 1,956 | 2,193 | −11.7% [−22.1, −9.3] |

Pool misses on the same-snapshot replay fell from 16,183 to 15,203 (−6.1%), and leaf loads fell from 15,516 to 14,692. The open-table regression, about 240 ns per open, comes from computing the elided-column offsets when the layout is built. Durable updates are dominated by fsync and are unchanged within noise. [Raw A/B runs](../benchmarks/raw/row-format-v2)

The A/B work directory was on a USB-attached 12 TB hard drive, so its durable-update latency (about 75 ms p50) reflects that device's flush cost, not the commit path. Each commit issues two flushes, one for the WAL and one for the recovery journal. On 2026-12-13 the same build ran the 100,000-row fixture twice per drive. Durable updates measured 1.49 and 1.50 ms p50 (2.22 and 2.14 ms p99) on the internal NVMe SSD, and 66.7 and 74.7 ms p50 on the USB hard drive. The SSD result matches the 1.37–1.63 ms p50 range in the Phase 10 runs. Compare durable latency only between runs on the same device.

## Table descriptor cache

`open_table` used to decode the table's catalog record and rebuild its row layout, including the format 2 elided-column offsets, on every call. A per-database descriptor cache now keeps validated, immutable `Arc<Table>` descriptors keyed by table ID. A lookup hits only when the catalog record bytes in the caller's snapshot exactly match the cached bytes, so renames, column additions and older snapshots each get the descriptor their own snapshot implies, and nothing needs invalidating. Each table keeps at most four versions, and the cache holds at most 1,024 entries. The on-disk format is unchanged.

A write transaction also keeps the last four tables it opened, so writing the next row needs no catalog read at all. Its snapshot is fixed, so only its own catalog writes can change a name. `WriteTransaction` counts those, savepoint rollbacks included, and a kept table is used only while the count is unchanged. See the [measurements](../benchmarks/raw/resolved-tables/README.md).

It also remembers the snapshot leaf its last single-row insert searched for a duplicate key, with the separators around it. The next key is searched there directly when it falls between them, and from the root otherwise. See the [measurements](../benchmarks/raw/nearby-leaf/README.md).

A single-row insert into a table with no secondary indexes or foreign keys stages its row with one overlay search and no temporary map. See the [measurements](../benchmarks/raw/single-row-overlay/README.md). With secondary indexes, the row and its index entries are staged the same way, one search per key. See the [measurements](../benchmarks/raw/direct-index-entries/README.md).

Four alternating baseline/cache process pairs, three trials each (12 samples per side), were measured on 100,000 rows with a 16 MiB pool on the internal NVMe drive (`env.csv` records the device). The baseline is `65ed75d`. Values are medians per operation.

| Workload | Baseline ns/op | Cached ns/op | Change |
|---|---:|---:|---:|
| Open table | 2,032 | 1,084 | **−46.6%** |
| Typed projection | 639 | 633 | −1.0% |
| Prepared projection | 678 | 648 | −4.3% |
| Decoded projection, same snapshot | 632 | 625 | −1.0% |
| Owned point | 727 | 732 | +0.7% |
| 32-row range projection | 3,297 | 3,343 | +1.4% |
| Durable update | 1,643,412 | 1,550,688 | −5.6% (fsync noise) |

Open table saves about 950 ns per call, more than the 240 ns that row format 2 added. Changes below about 5% on the other workloads are within run-to-run variation. The cached build also checks returned values, row identities and scan order inside the timed loops, which the baseline harness didn't, so its numbers are slightly conservative. [Raw runs](../benchmarks/raw/descriptor-cache)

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
