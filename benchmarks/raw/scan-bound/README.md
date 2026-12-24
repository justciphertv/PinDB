# Range-end check once per leaf

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Faster full
scans" on Dec 24, 2026. This is one commit, with no change to the file format, the log format or
the commit protocol. It touches only the B-tree cursor that every range and scan reads through:

- The cursor compared every entry's key with the scan's upper bound. Now, when it reaches an
  entry, it also checks the leaf's last key. If that key is in range, the rest of the leaf needs
  no comparison, so the check runs about once per leaf instead of once per row.
- Each record is split into key and value once, not twice.

**Instructions per row** (callgrind, `joinbench full_scan`, 200,000 orders, a filter that
matches no row): 709 at ce10514 and 650 after (−8%). Point reads do not use the cursor.

**Time.** The VM was noisy for this run: SQLite's own `full_scan` took 7,066 µs, against
4,885 µs in the previous run. `full-scan-ab.csv` has 12 alternating rounds of
`joinbench --only full_scan --trials 5`. The median ratio was 0.948, with the new build faster
in 7 of 12 rounds, but single rounds ranged from 0.63 to 1.41. The three-way run
(`joinbench-three-way.csv`) and `sqlbench-ab.csv` swing just as widely in both directions,
on paths this change does and does not touch. Read the instruction counts, not these times.

**Correctness.** A new test checks scans with every upper bound, both inclusive and exclusive,
across leaf edges against a reference. The pincore and pinsql suites pass, and so does the SQLite
differential (`query` seeds 1 to 60, `base` and `indexed` 1 to 20).

**What the rest of a scanned row costs** (about 650 instructions): row header checks and
decode about 185, the cursor about 100, reading the filtered column about 100, scan glue about
150, and the filter about 70. The remaining gap to SQLite is spread across these. Closing it
would take a scan that works a leaf at a time, rather than more changes of this size.
