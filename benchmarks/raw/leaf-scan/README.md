# Leaf-at-a-time scans

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose to build this on
Dec 24, 2026 ("Build it"). Two commits, with no change to the file format, the log format or
the commit protocol. Point reads do not use the scan path.

- The leaf-scan commit: `Cursor::visit_entries` hands a leaf's in-range entries to the caller in
  one loop, checking the range end once per leaf when the leaf's last key is in range.
  `ReadCursor::visit_entries` and `RowCursor::visit_rows` carry it up to rows. The SQL store's
  primary-key range visit (full scans, ranges, and the scans under sorts, grouping and joins)
  reads through it instead of calling `next_row` per row. A visit that breaks resumes after the
  entry that broke.
- The filter commit: a residual filter that compares a BIGINT column with an integer takes that
  case first.

**Instructions per row** (callgrind, `joinbench full_scan`, 200,000 orders, a filter that
matches no row): 709 at 6e2c56e^ (this morning), 650 at e734247, 580 with the leaf scan and 571
with the filter change too. Total work per run of the other workloads against e734247:
`top_k` −6%, `group_scan` −4%, `pk_join` −1.5%, and `sqlbench` reads −5%. Under cachegrind
the scan also takes about a third fewer first-level data-cache misses per row.

**Time.** Timings on this VM are noisy today: 12 rounds of the same binary against itself
(`full_scan-a-a` in `joinbench-ab.csv`) gave a median ratio of 1.02, with single rounds from
0.66 to 1.42. Against e734247, alternating rounds of `--trials 5` or `--trials 9`:

| Workload | Rounds | After / before | After faster |
|---|---:|---:|---:|
| `group_scan` | 16 | 0.928 | 12 of 16 |
| `top_k` | 16 | 0.994 | 9 of 16 |
| `full_scan` | 20 | 1.017 | 9 of 20 |

`sqlbench-ab.csv`, 8 rounds: the SQL range visits that use the new path ran 0.88 to 0.98, with
the new build faster in 5 to 7 of 8 rounds. The raw and typed paths do not use it, and their
numbers show the VM's noise. The `full_scan` time does not show its 12% instruction cut in this
run. The three-way run (`joinbench-three-way.csv`) is too noisy to read.

**Correctness.** New pincore tests check that leaf-at-a-time visits, broken off at random points
and resumed by more visits or by entry-by-entry reads, see the same entries as a plain scan,
under random inclusive, exclusive and unbounded ends. The pincore and pinsql suites pass, and so
does the SQLite differential (`query` seeds 1 to 60, `base` and `indexed` 1 to 20).
