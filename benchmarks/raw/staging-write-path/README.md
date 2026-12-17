# Staging write path: validated rewrites, in-place encoding, in-place group WAL records

Phase 13.5, stages B to D. Baseline `6b2e457`; `b` adds validated rewrites and in-place
page encoding; `c` also encodes group WAL records in place. Windows 11, i9-9900K, Intel
SSDPEKNW010T8 NVMe (C:), rustc 1.98.1, release builds. `pinprofile batch`, 100,000
preloaded keys (8-byte keys, 80-byte values), 20 commits per cell, 16 MiB buffer pool,
three rounds alternating build order; tables are medians (`bsum.py`).

Reproduce: `PINBENCH_WORK_DIR=<dir on the measured drive> PINPROFILE_ROWS=100000
PINPROFILE_COMMITS=20 PINPROFILE_BATCHES=1,16,128,512,2000 PINPROFILE_LAYOUTS=... pinprofile batch`.

## Staging time per commit (µs), baseline → b → c

| Layout | Keys | 6b2e457 | b | c | Change |
|---|---:|---:|---:|---:|---:|
| scattered | 128 | 2,564 | 1,580 | 1,123 | −56% |
| scattered | 512 | 8,996 | 6,111 | 4,482 | −50% |
| clustered | 512 | 2,411 | 1,654 | 1,513 | −37% |
| mixed | 512 | 5,255 | 3,333 | 2,827 | −46% |
| sequential | 2,000 | 3,662 | 3,606 | — | −2% |

(b and c are separate A/B runs; the b column of the c table is the run's own control.)
Whole-commit time is dominated by the two durable flushes and changes within ±10% noise
for small batches; scattered 512-key commits fell from 25.0 to 20.3 ms (−19%) across both
steps. WAL bytes are byte-identical (3,504,752 per scattered 512-key commit).

## Counters (per scattered 512-key commit, build b and c)

Committed-page re-reads made only to check a reference before rewriting it: 0 (baseline:
one per rewritten unstaged page, about 412). Checks skipped because the stage had already
validated the reference: 412. Committed-page reads: 4.8.

## Limits found

- A 10,000-key transaction exceeds the default write-key limit (`WriteLimit`).
- A scattered 2,000-key commit touches more than 1,024 pages, the WAL's per-commit frame
  limit (`MAX_BATCH_PAGES`), and fails with `LimitExceeded`. Sequential 2,000-key commits fit.
