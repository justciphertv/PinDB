# Top-k checks rows before copying them

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Faster top-k sorts"
on Dec 24, 2026. One commit, with no change to the file format, the log format or the commit
protocol.

An `ORDER BY ... LIMIT` already kept only its first rows and dropped a later row whose keys did
not beat the last kept row. But it dropped the row only after the scan had copied every column
the query reads into owned values and the sort had evaluated its keys on that copy: past the first
cut nearly every row was copied and thrown away. A top-k directly over a scan (or a filter over
one) now reads its keys from the borrowed row, compares them with the kept bound, and copies only
a row that may make the cut. Bare column keys are read in place; any other key is evaluated on
the borrowed row. Rows that pass go through the same path as before, so memory charges, ties
(input order) and NULL placement are unchanged. Comparisons now run on borrowed values
(`compare_refs`, `compare_key`), with the 64-bit integer pair first.

New test `top_k_over_a_scan_matches_the_full_sort_with_expressions_and_ties`: expression keys,
keys with many ties, filters, and LIMIT/OFFSET slices over 3,000 rows match the full sort. It
fails if the early check ignores direction or NULL placement.

**Instructions** (callgrind, `joinbench --only top_k`, the 200,000-row visits only): 1,036 to 564
per row (−46%), against 517 for a plain filtered full scan. `group_scan`, `pk_lookups` and
`left_join` are level (within 0.1%). `sqlbench` as a whole is level (+0.06%).

**joinbench, three-way.** `joinbench.csv`: 6 rotating rounds of `--trials 3`, 400ce4b against
this commit and SQLite 3.45.1. Checksums match in every round.

| Workload | After / before | After faster | After / SQLite |
|---|---:|---:|---:|
| `top_k` | 0.353 | 6 of 6 | 0.92 |
| `full_scan` | 0.828 | 4 of 6 | 1.62 |
| `pk_join` | 0.952 | 4 of 6 | 1.77 |
| `group_scan` | 1.157 | 2 of 6 | 0.64 |
| `pk_lookups` | 1.158 | 1 of 6 | 0.68 |

Only `top_k` runs the changed code; the other rows do the same work as before, so their spread is
this VM's noise (a same-build control spread 0.80 to 1.41 the same morning).

**sqlbench.** `sqlbench.csv`: 8 alternating rounds of `--trials 5`. No `sqlbench` path sorts.
Every path fell within the same-build spread; the raw storage paths, which do not run PinSQL at
all, read 1.07 to 1.15.
