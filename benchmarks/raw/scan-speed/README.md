# Faster scans (after Phase 14)

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional**: this VM ran about 30% slower overall
during these rounds than during the Phase 14D ones, so compare the builds within this run, not
with earlier files.

The owner chose this work on Dec 23, 2026 ("Faster scans"). Four commits, no change to the file
format, the log format or the commit protocol:

- 91b4f4d: a comparison of two plain operands reads them borrowed instead of copying each one.
- f627bbd: a scan's `WHERE` conjuncts are prepared once per execution; a column against a
  constant and `IS [NOT] NULL` are checked against the borrowed value without the general
  evaluator (`crates/pinsql/src/exec/filter.rs`).
- e1b53de: a row's null bitmap is checked with one AND per byte against precomputed masks.
- ee6e369: the per-row read accessors are inlined across the crate boundary.

**Where the time went.** A callgrind profile of `joinbench full_scan` (200,000 rows, a filter
that matches none) before these commits: about 1,090 instructions per row, of which about 450
evaluated the one comparison, 270 decoded and checked the row and 260 walked the tree. After:
about 765 per row. The tree walk and the row checks that remain are storage work that every read
path shares.

**joinbench, three-way.** `joinbench-three-way.csv`: 6 rounds of `--trials 5`, the three
programs in rotating order: PinDB at 6de3919 (before), PinDB at ee6e369 (after), and
`sqlite-joinbench` (SQLite 3.45.1). Checksums match in every round. Medians, microseconds per
statement:

| Workload | Before | After | After / before | After faster | After / SQLite |
|---|---:|---:|---:|---:|---:|
| `full_scan` | 21,799 | 13,565 | 0.615 | 6 of 6 | 1.95 |
| `top_k` | 49,943 | 41,242 | 0.941 | 5 of 6 | 3.08 |
| `group_scan` | 86,857 | 81,809 | 0.981 | 3 of 6 | 0.78 |
| `pk_join` | 1,160 | 952 | 0.871 | 4 of 6 | 2.62 |
| `pk_lookups` | 1,099 | 1,089 | 0.995 | 3 of 6 | 0.63 |
| `left_join` | 3,659 | 3,745 | 0.978 | 3 of 6 | 2.83 |
| `group_join` | 3,932 | 4,213 | 1.006 | 3 of 6 | 2.71 |

Only `full_scan` and `top_k` moved beyond this VM's noise; the join rows did not, which matches
the profile (their time is the tree walk of each probe).

**Read paths.** `sqlbench-ab.csv`: 8 alternating rounds of `sqlbench --trials 5`, 6de3919 against
ee6e369. No path is slower beyond noise: prepared point read 0.855, prepared 32-row range 0.886,
borrowed range visit 0.884, unprepared point read 0.949, the raw storage paths 0.97 to 1.04.

**Correctness.** `tests/filter.rs` checks each fast conjunct shape against its `NOT NOT (...)`
twin, which takes the general path, on fused, sorted, grouped and joined plans, with parameters
of other integer widths, inside a transaction and at the value-size limit. The SQLite
differential passes: `base` and `indexed` profiles seeds 1 to 20, `query` profile seeds 1 to 60.
