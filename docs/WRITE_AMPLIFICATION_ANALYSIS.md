# PinCore write amplification

The hot-page workload performs 100 successive committed writes of a 64-byte value on a page whose logical size is stable. Each trial starts after WAL rotation. The compact run includes the first full-page anchor. The journal budget uses one 8 KiB slot write per commit. Values are bytes requested or serialized by the engine. They exclude filesystem metadata, writeback behavior and actual device amplification.

| Bytes per update | Full-page WAL | Compact WAL, amortized |
| --- | ---: | ---: |
| Logical value supplied | 64 | 64 |
| WAL records including anchor | 8,272 | 180.72 |
| Tree image publication | 8,192 | 8,192 |
| Recovery journal slot | 8,192 | 8,192 |
| Engine bytes before journal | 16,464 | 8,372.72 |
| Engine bytes including journal | 24,656 | 16,564.72 |

WAL bytes fell **97.8%** for this workload, from 827,200 to 18,072 bytes per 100 commits. Including tree and journal traffic, engine-requested bytes fell **32.8%**, from about 385.3× the supplied value size to 258.8×. The full anchor begins every trial, so isolated updates after rotation still cost a full frame. [Buffered full](../benchmarks/raw/phase-7-8/buffered-full-wal.csv) · [Buffered compact](../benchmarks/raw/phase-7-8/buffered-compact-wal.csv)

Median buffered checkpoint and rotation time increased from 20.93 ms to 25.60 ms, while reopen and recovery time moved from 3.64 ms to 3.35 ms. Direct-journal medians were 23.02 ms versus 22.93 ms for checkpoint and rotation, and 3.23 ms versus 3.20 ms for reopen and recovery. These small-fixture timings include the anchor and do not characterize recovery after prolonged WAL growth.

Random insertion of 16,384 rows touched 5,905 frames across 64 transactions in both builds. The run produced 48,425,608 WAL bytes and requested 48,373,760 tree image bytes. The current compact policy falls back on multipage transactions. The single observed seed run took 0.936 s on the baseline and 0.638 s on the new engine, with the same page count. Existing transaction order, page accounting and occupancy were preserved. [Baseline random storage](../benchmarks/raw/phase-7-8/baseline-random.csv) · [Optimized random storage](../benchmarks/raw/phase-7-8/optimized-random.csv)

Deferring tree writes would require a bounded committed after-image store that serves reads ahead of the tree file. Eviction would have to persist a dirty page or keep it recoverable from the live WAL. The checkpoint would need to drain those images before publishing an extent or retiring the log. Current publication and rotation continue to write and sync the tree at their existing boundaries. Random multipage amplification, dirty-image retention and checkpoint write coalescing are open work. [WAL architecture](WAL_ARCHITECTURE.md)
