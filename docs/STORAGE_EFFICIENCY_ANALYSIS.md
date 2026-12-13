# PinCore storage efficiency analysis

PinCore's historical checkpointed file set used 2,474,036 bytes. SQLite's used 1,449,984 bytes, including its shared-memory file. The baseline PinCore tree consisted of a binding page, one interior page, and 297 leaves. It contained no free slots, overflow pages, or fragmented bytes. The original ordered split policy left nearly every completed leaf half empty.

| Checkpointed tree component | Baseline bytes | Optimized bytes |
| --- | ---: | ---: |
| Leaf keys and values | 1,114,112 | 1,114,112 |
| Slot directory | 66,720 | 66,204 |
| Record length metadata | 33,360 | 33,102 |
| Interior separator keys and child references | 5,920 | 3,340 |
| Fixed node, slot-area and page headers | 19,072 | 10,816 |
| WAL binding page | 8,192 | 8,192 |
| Contiguous unused page bytes | 1,202,032 | 156,874 |
| Fragmented or free-slot bytes | 0 | 0 |
| **Tree file** | **2,449,408** | **1,392,640** |
| **Checkpointed file set including WAL header and journal** | **2,474,036** | **1,417,268** |

The baseline gap to SQLite was 1,024,052 bytes. PinCore's contiguous gaps alone used 1,202,032 bytes. Other file-format and sidecar differences offset part of that gap. The optimized file set is **42.7% smaller** than the baseline and **97.7%** of SQLite's file set on this ordered fixture. The measured difference is logical file length. Filesystem allocation and device-level amplification were not attributed. [Baseline occupancy](../benchmarks/raw/storage-optimization/baseline-storage.csv) · [Optimized occupancy](../benchmarks/raw/storage-optimization/final-occupancy-ordered.csv) · [SQLite resource runs](../benchmarks/raw/storage-optimization)

| Variable | Baseline ordered | Optimized ordered | Random insertion, both engine revisions |
| --- | ---: | ---: | ---: |
| Physical pages including binding | 299 | 170 | 220 |
| Leaf pages | 297 | 168 | 218 |
| Interior pages | 1 | 1 | 1 |
| Tree depth | 2 | 2 | 2 |
| Average leaf fill | 50.22% | 88.79% | 68.42% |
| Minimum leaf fill | 50.07% | 16.39% | 50.07% |
| Maximum leaf fill | 94.69% | 89.22% | 99.24% |
| Free or overflow pages | 0 | 0 | 0 |

The optimized fixture ends with one partially filled rightmost leaf. Completed leaves have 98 records at the selected split point. Random insertion preserves the existing balanced policy in this seeded workload and occupies 1,802,240 tree bytes. PinCore still uses 4-byte slots and a 2-byte leaf key-length field. Even removal of every interior key would save only 668 bytes in the updated ordered fixture. Prefix compression on broader key distributions needs a separate size and decode study before changing the format. [Random occupancy runs](../benchmarks/raw/storage-optimization)

## Write amplification

PinBench used 64 seed transactions of up to 256 records and then 100 individual replacements, 100 identical repeats and 100 deletes. Each frame adds an 8,192-byte page image and an 8-byte page ID. Each WAL batch adds 72 bytes. The tree write estimate below counts the full page images the publisher requests. It excludes journal-slot writes, filesystem work, sync metadata and device traffic.

| Ordered workload | Baseline frames | Optimized frames | Baseline WAL bytes | Optimized WAL bytes |
| --- | ---: | ---: | ---: | ---: |
| Seed 16,384 rows | 424 | 295 | 3,481,408 | 2,423,608 |
| Replace 100 existing values | 100 | 100 | 827,200 | 827,200 |
| Repeat 100 identical upserts | 100 | 0 | 827,200 | 0 |
| Delete 100 existing keys | 300 | 200 | 2,467,200 | 1,647,200 |

Ordered seeding wrote **30.4% fewer WAL bytes** and **30.4% fewer tree images**. Ordered delete WAL bytes fell **33.2%**. A changed single-key replacement still writes one 8,272-byte WAL batch and one 8,192-byte tree image, plus recovery journal traffic. Its WAL alone is 129.25× the 64-byte value. Random seed batches still touched 5,905 pages across 64 transactions, yielding 48,425,608 WAL bytes on both revisions. Cache and copy improvements reduce CPU work, while page-level WAL and cross-transaction rewrites set the remaining byte cost. [Baseline storage workload](../benchmarks/raw/storage-optimization/baseline-storage-ordered.csv) · [Optimized storage workload](../benchmarks/raw/storage-optimization/final-storage-ordered.csv)

The allocator already reuses free slots and raises their generations. Snapshots own their rows and cursors borrow the tree, so a commit cannot reuse a slot while a cursor lends its contents. The current file retains reusable trailing slots on disk. Shrinking or compacting the file requires a crash-consistent extent transition. Staging already keeps the final image for each dirty page in a transaction, and group commit publishes one final tree image per modified ID while preserving each transaction's WAL record.

## Page sizes

These builds changed the compile-time constant in isolated scratch checkouts. They do not add file-format negotiation. Values in this table are observed for ordered 16,384-row fixtures. Queue and checkpoint timings are exploratory because sync latency varied substantially between runs.

| Page size | Tree bytes | Seed WAL frames | Seed WAL bytes | WAL bytes for one changed value | Borrowed lookup / scan p50 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4 KiB | Compile-time split invariant rejects the existing maximum record sizes | — | — | — | — |
| 8 KiB | 1,392,640 | 295 | 2,423,608 | 8,272 | 0.30 / 1.00 µs |
| 16 KiB | 1,392,640 | 210 | 3,446,928 | 16,464 | 0.50 / 2.30 µs |
| 32 KiB | 1,441,792 | 168 | 5,510,976 | 32,848 | 0.40 / 1.70 µs |

Peak working set in the exploratory 16 KiB and 32 KiB process runs was 6,717,440 and 7,507,968 bytes, respectively. The optimized 8 KiB read process measured 6,590,464 bytes.

The larger pages reduced the frame count and increased the bytes per frame. None reduced the WAL byte cost for this fixture. The 8 KiB format keeps the current record size bounds, allocation generation checks, checksums and recovery path. [Page-size experiments](../benchmarks/raw/storage-optimization) · [Storage format](STORAGE_FORMAT.md)

The next storage increment should profile random batches and checkpoint traffic across realistic workloads. Evaluate redo deltas or an explicitly versioned compact WAL only if they preserve replay validation, independent commit boundaries and corruption detection. Test trailing extent reclamation against retained checkpoints before adding file truncation to the allocator.

## Phase 7–8 follow-up

Phase 7–8 leaves the page layout and ordered split policy intact. An opt-in compact WAL reduces log bytes on repeated eligible single-page updates. Random seed batches still produce the same frame count, and tree image publication remains full-page. [Phase 7–8 write amplification](WRITE_AMPLIFICATION_ANALYSIS.md)
