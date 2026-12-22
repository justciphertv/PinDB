# Staging a single row without a temporary map

A single-row `insert` into a table with no secondary indexes or foreign keys used to build a one-entry map, search the transaction's overlay twice, and copy the row key for the savepoint undo log. It now goes through `WriteTransaction::apply_row`, which makes one overlay search. Undo keys are appended to one reused buffer instead of being allocated one by one; every overlay write uses that buffer. Base is `f4dfe1d`; the candidate is `cand`.

## Why it is safe

- The first insert into a table in a transaction still takes the general path, which registers the table's schema key for the commit-time conflict check. Later ones only confirm it is registered.
- Write limits, byte charges, conflict checks and undo order are the same. File formats and both durable flushes are untouched.
- `single_row_apply_matches_apply` runs random rows, deletes, colliding check keys and tight limits through both paths, inside and outside savepoints, and requires identical refusals and identical overlays. Six deliberate faults (key limit, byte limit, charge for a checked key, distinct-key count, lost prior value, missing undo key) each make it fail. The first version of the test missed the key-limit fault, so it now runs with each limit binding in turn.
- The undo key buffer keeps at most 64 KiB once the outermost savepoint closes.

## Results

Rust 1.98.1, key 2, row 3, WAL 2, 100,000 rows, 500 inserts per transaction. `same` is a byte-identical copy of the base, so its ratio shows the noise. Ratios are medians of paired per-round ratios, with rounds won. Windows durable timings are **provisional** (NVMe about 2% free).

| µs per row (`pinprofile writepath`) | Linux base | same | cand | Windows base | same | cand |
|---|---:|---:|---:|---:|---:|---:|
| Prepared plain, statements | 1.001 | 0.958 (6/9) | **0.687 (9/9)** | 1.292 | 1.001 (3/6) | **0.650 (5/6)** |
| Prepared plain, with commit | 3.088 | 0.894 (7/9) | 0.798 (8/9) | 5.082 | 0.990 (4/6) | 0.907 (5/6) |
| Native plain, statements | 0.696 | 1.084 (3/9) | **0.694 (9/9)** | 0.995 | 1.015 (2/6) | **0.683 (5/6)** |
| Native plain, with commit | 2.745 | 1.053 (4/9) | 0.861 (8/9) | 4.637 | 1.009 (3/6) | 1.150 (2/6) |
| Scattered keys, statements | 4.672 | 1.023 (3/9) | 0.965 (6/9) | 8.522 | 0.979 (4/6) | 0.843 (6/6) |
| Scattered keys, with commit | 16.648 | 1.056 (4/9) | 0.995 (5/9) | 25.062 | 1.028 (2/6) | 0.952 (5/6) |
| Prepared indexed, statements | 2.933 | 0.991 (6/9) | 0.939 (6/9) | 3.371 | 1.005 (3/6) | 0.947 (6/6) |
| Prepared indexed, with commit | 8.974 | 0.946 (6/9) | 0.903 (6/9) | 10.979 | 1.000 (3/6) | 1.011 (3/6) |

Sources: `linux-profile`, `windows`. Allocations per prepared plain row fell from 7.48 to 4.48, and bytes from 1,891 to 1,325.

- Statement time for plain inserts falls by about a third on both systems, roughly 0.3 to 0.45 µs per row.
- Commit code did not change. Linux commit times moved in the candidate's favour, and moved for the control too, so the Linux totals overstate the gain.
- Native plain inserts were 15% slower on Windows including commit, because commits took longer in most rounds. A longer run (`windows-native`, 200 commits) did not repeat it: 0.877 with commit (8/10) against 0.982 (6/10) for the control, statements 0.628 (10/10). That run hit its time limit after ten complete rounds of twelve, before its prepared case; the partial eleventh round is kept but not counted.

### The end-to-end benchmark does not resolve it

`idxbench` on Linux shows no reliable gain for plain inserts: 0.993 (6/12) with 300 batches against 1.049 (3/12) for the control (`linux-inserts`), and 0.985 (3/6) in the SQLite run. Indexed inserts were 1.057 (5/12; control 1.073) and 1.081 (2/6, no control), and indexed updates 1.064 (2/6, no control). Two copies of one binary differ by 5 to 7% here, so neither a small gain nor a small loss can be excluded.

## Against SQLite

SQLite 3.55.0, WAL, `synchronous=FULL`, 8,168 checkpoint frames, same VM, six rounds in all six orders (`linux-sqlite`). Medians, µs.

| Workload | Base | Candidate | SQLite |
|---|---:|---:|---:|
| insert_plain | 2.708 | 2.663 | 0.892 |
| insert_indexed | 7.613 | 8.177 | 3.617 |
| update_indexed | 602.5 | 676.1 | 397.8 |

**SQLite won every workload in every round, reads included.** Plain inserts take about 3 times its time in this run. Statement execution is now a quarter of a profiled plain insert on Linux (0.64 of 2.53 µs), so the rest of the gap is mostly in commit.

After these runs, a trim of the undo buffer was added on rollback as well as on release. Committing inserts do not reach it.
