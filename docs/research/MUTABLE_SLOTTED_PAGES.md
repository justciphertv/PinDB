# Research: mutable transaction-owned slotted pages, WAL volume and transaction capacity

Status: research only (Phase 13.5, 2026-12-17). Nothing here is implemented. No persistent
format change is proposed for the current cycle.

## Why this exists

After the Phase 13.5 staging work (95768ac, 878142c) indexed inserts cost 24.7 µs/row against
SQLite's 6.6 µs (100,000 rows, NVMe, 16 MiB cache; `benchmarks/raw/insert-remeasure-878142c`).
Full-page copies are gone except the copy-on-first-write of each committed page, which keeps
committed pages and older snapshots immutable. What remains per commit is proportional to the
number of distinct pages it changes:

| Cost per changed 8 KiB page | Measured |
|---|---:|
| Node encode into the staged image | ~1–2 µs |
| CRC32C (hardware) | ~0.6 µs |
| Debug-only full validation | 0 in release |
| WAL frame (full image) | 8 KiB of WAL bytes |

A scattered 512-key commit changes about 580 pages: ~4.5 ms of staging and ~3.5 MB of WAL.
SQLite writes the same logical change in fewer, smaller units because its row format and
index entries are denser (varints, no per-record namespace) and its pages are mutated in place
in its page cache.

## What a mutable slotted page would change

Today a staged page is a decoded `Node` (records in a `SlottedPage` byte area) that is
re-encoded as a whole when the batch is flushed. The alternative keeps the transaction's copy
of each page as the encoded image itself and edits it in place:

- **Incremental mutation**: insert/update/delete edit the slot directory and the record heap of
  the image directly; no decode on first touch, no full re-encode on flush.
- **Free space**: track a contiguous-free-space counter and a fragmentation counter in the
  page header; compact only when an insert does not fit contiguous space but fits total space.
- **Checksums**: still computed once per page per commit, at flush. An incremental CRC would
  have to be recomputed over moved bytes after compaction, so it saves little; the cost is
  bounded by pages, not records.
- **Splits and merges**: unchanged algorithms (including the run-end packing added in
  be4a29f), operating on images instead of nodes.
- **Before-images and snapshots**: unchanged. The copy-on-first-write of a committed page stays
  (it is what historical snapshots read); only the transaction's private copy becomes mutable.
- **WAL and recovery**: unchanged if frames remain full page images. Recovery replays images,
  so in-place editing is invisible to it.
- **Memory safety**: edits are bounds-checked slice operations; no `unsafe` is needed.

### Expected benefit and its limit

The decode/encode share is roughly 30–40% of staging time for scattered commits. Removing it
would bring indexed inserts to roughly 15–17 µs/row, not to SQLite's 6.6 µs. The rest of the
gap is page count: PinDB's records are larger (fixed-width integers, a namespace prefix on
every key, a primary-key suffix on every index entry), so the same rows touch more pages and
write more WAL. Closing that needs a denser row and index-entry encoding, which is a persistent
format change and out of scope here.

## WAL amplification

Measured (Stage E, `benchmarks/raw/staging-write-path`): scattered commits change nearly full
pages, so eliding zero bytes saves only 9–10% of WAL bytes. Options, in increasing risk:

1. **Compressed page images** (per-frame LZ-style): helps half-full pages most; costs CPU on
   the commit path and a frame-format version. Recovery stays image-based.
2. **Bounded page deltas**: a frame stores the changed byte ranges against the page's previous
   committed image, with a full image every N deltas per page. Recovery must reconstruct from
   the last full image, so the WAL can no longer be truncated past a page's last full image
   until a checkpoint rewrites it. Reduces scattered-commit WAL volume most.
3. **Logical records** (key/value operations): smallest WAL, but recovery must re-run the tree
   algorithm, which couples recovery to B+ tree code and is the largest correctness risk.

Recommendation: none of these before the dual-flush protocol is power-loss qualified on real
hardware; if one is pursued, option 2 with a mandatory periodic full image.

## Transaction capacity

Current limits (`TransactionConfig::default`): 4,096 distinct keys and 1 MiB of writes per
transaction; a WAL batch is limited to 1,024 pages (`MAX_BATCH_PAGES`). A scattered 2,000-key
commit already exceeds 1,024 changed pages. Larger atomic transactions and bulk imports need:

- **Spill of the write overlay** to a temporary file when it exceeds memory, keeping the
  conflict-check key set in memory.
- **Multi-batch commits** whose WAL records carry a group marker so recovery applies all or
  none, or a bulk-load path that writes to fresh pages and publishes one root switch.
- **Reservations**: a commit reserves its page and history budget before staging, so it fails
  before any WAL write rather than during publication.

## Startup and allocation metadata

Opening a database rebuilds the free list by walking the reachable tree. Persistent allocation
metadata (a free-page bitmap written at checkpoint) would make opening proportional to the
bitmap, not the tree, at the cost of a new page kind and a checkpoint-time write. Startup has
not been profiled at 1M+ rows in this cycle; that measurement comes first.

## Not in scope

Promoting the single-flush commit, changing the persistent format, or dropping the free-list
reservation that keeps publication infallible.
