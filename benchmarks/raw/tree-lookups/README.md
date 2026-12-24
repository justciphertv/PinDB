# In-memory search index for B-tree nodes (rejected)

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Faster tree
lookups" on Dec 23, 2026, and chose to drop this change on the same evening, once the timings
below showed its cost. Nothing here was merged. `leaf-index.patch` is the change as last
measured, against 78f11f2. It changed no file or log format.

## What was tried

A point lookup walks three nodes and binary-searches each. At 78f11f2 each probe read the
record's slot, checked its key length and compared the key eight bytes at a time. Searches and
slot reads were about 2,000 of the 6,900 instructions of one `pk_lookups` read (callgrind,
`joinbench`, 200,000 orders).

The patch gave each decoded node an in-memory index, built lazily and dropped on any change
or clone:

- the length of the prefix all its keys share;
- per record, the next eight key bytes as a `u64`;
- per record, where its key sits in the page.

A probe then compares one integer and reads the rest of the key only on a tie. A first version
with four-byte words and slot reads on ties gained only 2%. Interior nodes span several tables'
key spaces, so most words tied.

## Results

**Instructions per lookup** (callgrind): `pk_lookups` 6,901 to 5,885 (−15%), `pk_join` −13%.
Full scan, grouping, top-k and left join were level.

**Leaves indexed from their sixteenth search, interior nodes from their second.**
Files: `joinbench-leaf-index.csv` and `sqlbench-leaf-index.csv`. The joinbench run was 6
rotating rounds against 78f11f2 and SQLite 3.45.1, with checksums matching. Medians, in µs:

| Workload | 78f11f2 | Index | Index / before | Index faster | Index / SQLite |
|---|---:|---:|---:|---:|---:|
| `pk_join` | 925 | 768 | 0.830 | 5 of 6 | 2.10 |
| `pk_lookups` | 1,010 | 823 | 0.830 | 5 of 6 | 0.53 |
| `left_join` | 3,312 | 3,062 | 0.900 | 5 of 6 | 2.33 |
| `group_join` | 3,448 | 3,241 | 0.981 | 4 of 6 | 2.65 |
| `full_scan` | 11,825 | 11,639 | 0.978 | 4 of 6 | 2.14 |

`sqlbench`, 8 alternating rounds: random point reads came out slower in every path. Prepared
SQL was 1.05x, raw read transaction 1.06x, raw autocommit 1.10x and typed relational 1.13x, with
the index faster in only 0 to 2 of 8 rounds. Ranges were 1.04x to 1.09x. Instruction counts for
the same runs were level, so the cost is in memory traffic, not work: the extra arrays per
leaf are touched on reads spread over many leaves.

Indexing leaves from their second search instead made raw point reads 1.4x slower, because
most of the leaves a reader decodes are searched only a few times and the index build is lost.

**Interior nodes only.** Files: `joinbench-interior-only.csv` and `sqlbench-interior-only.csv`.
Reads were level, and so were joins (`pk_join` 1.01x). The gain lives in the leaves.

## Why it was dropped

Single-thread point reads are about level with SQLite, so a change that slows them by 4–13% works
against the goal of matching or beating SQLite, even though it brings joins from about 2.3x to
2.1x SQLite. A leaf index would also add about 12 bytes per record that the page cache's byte
budget does not count.

**Correctness, for the record.** The patch's unit tests check the indexed search against a plain
binary search. The SQLite differential (`query` seeds 1 to 60, `base` and `indexed` 1 to 20)
and the pincore and pinsql suites passed with the patch applied.
