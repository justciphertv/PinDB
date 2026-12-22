# Reusing the last leaf for duplicate-key checks

A single-row insert first checks that its key is free. That check walked the snapshot's B+ tree from the root for every row, about 15% of CPU samples in a plain insert ([profile](../resolved-tables/linux-perf/memo.txt)). A write transaction now remembers the leaf it searched last, with the separator on each side. A key between those separators is searched in that leaf directly. Base is `5a88728`; the candidate is `leaf`.

## Why it is safe

- A write transaction's snapshot never changes, so a leaf and its separators stay correct for the whole transaction, whatever is committed later. The transaction's own changes are consulted first, as before.
- An engine failure is still checked on every call. Commit-time conflict checks, file formats and both durable flushes are unchanged.
- A transaction keeps at most three decoded nodes alive this way, outside the buffer pool's control, and drops them before it waits for its commit.
- A new test compares the check with a full lookup over forward and backward runs, jumps, both tree edges, staged writes and deletes, savepoint rollback, and later commits that split and shrink the tree. Removing the lower bound, making the upper bound inclusive, or ignoring staged deletes each makes it fail.

Only single-row `insert` uses it. Batch inserts, unique-index checks, updates and reads do not.

## Results

Rust 1.98.1, key 2, row 3, WAL 2, 100,000 rows, 500 inserts per transaction. `same` is a byte-identical copy of the base, so its ratio shows the noise. Ratios are medians of paired per-round ratios, with rounds won. Windows durable timings are **provisional** (NVMe about 2% free).

| µs per row (`pinprofile writepath`) | Linux base | same | leaf | Windows base | same | leaf |
|---|---:|---:|---:|---:|---:|---:|
| Prepared plain, statements | 1.259 | 1.014 (4/9) | **0.724 (7/9)** | 1.565 | 1.007 (2/6) | **0.801 (6/6)** |
| Prepared plain, with commit | 3.120 | 0.981 (5/9) | 0.956 (7/9) | 5.286 | 1.007 (3/6) | 0.947 (4/6) |
| Prepared indexed, statements | 3.202 | 0.915 (6/9) | 0.829 (6/9) | 3.635 | 1.004 (3/6) | 0.908 (6/6) |
| Scattered keys, statements | 5.411 | 0.891 (7/9) | 0.937 (5/9) | 8.140 | 0.929 (4/6) | 1.044 (2/6) |
| Scattered keys, with commit | 17.303 | 0.872 (7/9) | 0.952 (5/9) | 24.736 | 1.004 (3/6) | 1.012 (3/6) |

Sources: `linux-profile`, `windows`. `windows-first` is an earlier Windows run without the scattered case; it agrees (plain statements 0.807, 6/6; with commit 0.933, 6/6). In `linux-first` plain statements were 0.797 (8/8) and the total 0.964 (4/8).

- Statement time falls by about 20–28% for keys inserted in order. Commit time is unchanged, so the whole insert improves by about 5%.
- Scattered keys gain nothing. Windows statement time was 4% higher, within the spread of the control.
- `idxbench` on Linux does not resolve a 5% change. Plain insert ratios were 0.800 (5/8, `linux-first`), 0.872 (6/8, `linux-writes`, control 0.921) and 0.996 (3/6, `linux-sqlite`).
- `native_indexed_batch` was slower on Linux (1.211, 2/9; control 1.143) and faster on Windows (0.968, 5/6). It does not use the new code.

## Committed form

The remembered leaf made `WriteTransaction` large enough for clippy to reject the enum that holds it, so the committed code boxes the transaction (`boxed`), one allocation per transaction. Only this section measures the committed form; all others used `leaf`. Six rounds each, ratios to base (`linux-boxed`, `windows-boxed`):

| | Linux leaf | Linux boxed | Windows leaf | Windows boxed |
|---|---:|---:|---:|---:|
| Prepared plain, statements | 0.748 (5/6) | 0.807 (6/6) | 0.815 (6/6) | 0.841 (6/6) |
| Prepared plain, with commit | 0.804 (5/6) | 0.863 (4/6) | 0.874 (5/6) | 0.866 (5/6) |
| Prepared indexed, statements | 0.869 (5/6) | 1.124 (2/6) | 0.919 (6/6) | 0.913 (6/6) |
| Scattered keys, statements | 0.934 (4/6) | 0.895 (4/6) | 0.950 (6/6) | 0.957 (5/6) |
| Indexed update | 0.885 (4/6) | 0.943 (4/6) | 0.936 (4/6) | 0.969 (4/6) |

The committed form cuts plain insert statement time by 16-19%. Its Linux indexed insert result was worse than base in this run and better on Windows, so no indexed gain is claimed. Commit time also varied in the base's disfavour here, so the totals overstate the gain.

## Reads

No read code changed. On this VM two copies of one binary differ by up to about 15% per workload (`linux-reads`, `linux-pinned`), so read differences below that are not evidence.

The 4.6% slower 32-row scan recorded for [resolved tables](../resolved-tables/README.md) did not repeat: `5a88728` against its parent `753e89b` (`old`) was 2% faster, 4 of 8 rounds each way. Prepared 1,024-row scans were slower with `leaf` in two sets (1.099, 2/8; 1.207, 0/12) but not in the third (0.994, 3/6), and a second copy of the same `leaf` binary measured 1.094 (5/12) against 1.086 for the control. A small effect cannot be excluded.

## Against SQLite

SQLite 3.55.0, WAL, `synchronous=FULL`, 8,168 checkpoint frames, same VM, six rounds in all six orders (`linux-sqlite`). Medians, µs.

| Workload | Base | Leaf | SQLite |
|---|---:|---:|---:|
| insert_plain | 2.909 | 2.569 | 0.983 |
| insert_indexed | 7.726 | 7.649 | 3.976 |
| update_indexed | 623.8 | 616.1 | 387.1 |

**SQLite won every workload in every round, reads included.** Plain inserts take 2.6 times its time in this run. The earlier 2.1 came from a run with half as many insert batches, in which SQLite itself was slower (1.326), so the two are not directly comparable.
