# Where PinDB's write time goes (cloud VM, provisional)

Dec 26, 2026, about 2:00-3:00 PM US Central, at `b84ea0c` plus the `idxbench` change in the same commit as this
directory (commit phases for `update_indexed`, and queue wait and drain time in every `commit_phases` line; the
CSV headers say `commit=unknown` because the binaries ran outside the repository). Same 4-CPU cloud VM as
[one-flush-commit](../one-flush-commit/README.md), system SQLite 3.45.1, virtual disk: every number is
provisional. The owner asked for this profile ("Profile the writes"). Nothing in the engine changed.

## Method

- `idxbench` at 100k rows, 6 alternating rounds, `--ops 300 --trials 3 --update-ops 300 --insert-batches 20
  --cache-mib 16`, PinDB `--key-format 2 --row-format 3 --wal 2`, with `PINBENCH_COMMIT_SAMPLES=1` for the
  coordinator's phase times. Files in `no-flush/`: `f2` two flushes, `f1` one flush, `sq` SQLite.
- The same runs with [nosync.c](nosync.c) preloaded (`LD_PRELOAD`; `fsync` and `fdatasync` return at once), files
  `f2n`, `f1n`, `sqn`. Both engines then do the same work minus the device flush, which separates processor time
  from flush time. The shim is a measuring tool only.
- `callgrind` instruction counts at 10k rows with the shim (`callgrind/`), two run lengths each, so the difference
  is per update or per pair of 500-row insert commits.
- An experiment (`handoff-spin/`, [patch](handoff-spin/spin-experiment.patch), not committed): the commit worker
  and the committing thread each poll for up to 200 µs before sleeping, to size what the hand-off between them
  costs.

## Results, medians

| Workload | PinDB two flushes | PinDB one flush | SQLite | PinDB one flush, no flush | SQLite, no flush |
|---|---:|---:|---:|---:|---:|
| update_indexed (µs) | 301 | 244 | 178 | 82 | 23 |
| insert_plain (µs per row) | 1.63 | 1.57 | 0.96 | 0.89 | 0.51 |
| insert_indexed (µs per row) | 4.56 | 4.58 | 2.75 | 3.73 | 1.78 |

With one flush, PinDB's flush costs about what SQLite's does: an update spends 163 µs more with the flush than
without, SQLite 155; an indexed insert row 0.85 µs, SQLite 0.98. Plain inserts are the exception, 0.68 µs per row
against 0.45. **Most of the remaining gap is processor time**: 59 of the 66 µs on an update, 1.95 of 1.83 µs on an
indexed insert row, 0.37 of 0.61 µs on a plain insert row.

### Durable update, without the flush: 82 µs (SQLite 23)

- **Hand-off to the commit worker and back, about 32 µs.** A request waits 12.7 µs (median) for the parked worker
  to wake, and the committing thread waits again to be woken for the reply. Polling before sleeping took the
  update from 83 to 51 µs without the flush, and from 289 to 233 µs with one flush (6 rounds each). SQLite commits
  on the calling thread.
- **Worker, 45 µs:** staging 23 (the row and two index changes, each a copied 8 KiB page), publication 7, WAL
  encoding 3, the rest history and replies. About 232,000 instructions, of which zeroing a fresh 8 KiB buffer for
  every page written is 41,000, WAL v2's comparison of each page with its base image about 47,000, allocation about
  37,000, and recounting a page's live bytes 18,000.
- **Statement, about 12 µs** on the calling thread (about 73,000 instructions).

### 500-row inserts, without the flush

Per 1,000 rows (500 indexed, 500 plain): 21 million instructions, 12.9 on the calling thread and 8.1 on the worker.
Each row is handled twice. The statement encodes it and its index entries into a write set, an ordered map of
allocated keys and values (map inserts 2.3 million, index entries 2.7 million, encoding 1.7 million, the primary
key check 1.4 million), and the worker then inserts every entry into the tree again (6.1 million). Staging is 1.56
µs per indexed row on the worker, and the statement side about 1.8 µs; each alone is close to SQLite's whole 1.78.
The hand-off is one per 500 rows here, so polling changed nothing (`handoff-spin/`).

## What would close it, largest first

1. **Commit on the calling thread** when no other commit is running, keeping the worker for groups and
   maintenance: up to about 32 µs per single-row commit (the polling experiment's gain, without its spinning).
   Updates only; inserts unchanged.
2. **Write each changed page once**: build the new page image straight into the buffer the WAL frame and the tree
   use, without zeroing it first, and keep the live-byte count with the page. Worker instructions per update about
   a third lower by count; time not measured.
3. **A lighter write set**: entries in one growing buffer, sorted at commit, instead of an ordered map of
   separately allocated keys and values. Aims at the 2.3 + 2.7 million map and entry instructions per 1,000 rows.
   The second handling of each row stays: staging rows at statement time was looked at on Dec 22 and rejected at
   design.
