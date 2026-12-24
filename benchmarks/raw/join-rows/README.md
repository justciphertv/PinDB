# Cheaper row fetches for index joins

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Faster LEFT and
grouped joins" on Dec 24, 2026. Three commits, with no change to the file format, the log format,
the commit protocol or memory use.

A LEFT or grouped join through `orders(cid)` reads each matching order by its primary key. The
orders of one customer are spread across the table, so each fetch is a full descent and about
80% of the join's work was in storage, a quarter of it in the binary search inside each tree
page (about 137 instructions per comparison). Reusing visited leaves for these fetches was tried
earlier and was slower; these commits make each step cheaper instead.

- d75e96c: `Node::search` read each probed record through `SlottedPage::get` (a range check and
  a `Result`) and split it through a `Result`-returning helper, and compared key tails through a
  `memcmp` call. It now reads the slots it knows are there directly, takes the key without
  building an error, and compares tails in a short loop. This helps every tree read.
- 16e2d8c: the operator executor collected each delivered row's value views into a new `Vec`;
  rows up to 16 columns now use a stack array.
- bd59b6c: an index nested loop and a hash join rebuilt the combined row from the left values
  for every right row; the left part now stays in place, so a left `TEXT` value is cloned once
  per probe instead of once per match.

**Instructions** (callgrind, `joinbench`, the visits only, 60 operations): `left_join` 811M to
706M (−13%; −10% from the search, −3% from the views, −1% from the left row), `group_join` 930M
to 818M (−12%), `pk_lookups` 328M to 297M (−9%), `pk_join` −5% from the search alone. A
`sqlbench` update run does 3% less work in all.

**joinbench, three-way.** `joinbench.csv`: 6 rotating rounds of `--trials 3`, 584bf65 against
bd59b6c and SQLite 3.45.1. Checksums match in every round.

| Workload | After / before | After faster | After / SQLite |
|---|---:|---:|---:|
| `left_join` | 0.794 | 6 of 6 | 1.83 |
| `group_join` | 0.868 | 5 of 6 | 1.99 |
| `pk_join` | 0.855 | 6 of 6 | 1.51 |
| `pk_lookups` | 0.834 | 6 of 6 | 0.52 |
| `full_scan` | 0.983 | 3 of 6 | 1.41 |
| `top_k` | 1.032 | 1 of 6 | 0.92 |
| `group_scan` | 0.995 | 3 of 6 | 0.57 |

`full_scan`, `top_k` and `group_scan` do the same work as before.

**sqlbench.** `sqlbench.csv`: 8 alternating rounds of `--trials 5`. Point reads came out 0.86 to
0.96 on every path. Durable updates read 0.95 to 1.11; they are bound by the flush to disk and
do less work than before, so that spread is the device.

What is left of the join gap is mostly storage: one full descent per fetched row, each level
resolved through the reader's page cache, plus page cache misses for leaves outside it.
