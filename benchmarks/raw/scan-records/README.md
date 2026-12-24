# Leaf records read without per-record range checks

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Faster full scans"
on Dec 24, 2026. One commit (88fc7f7), with no change to the file format, the log format or the
commit protocol.

**Where a scanned row's work goes** (callgrind, `joinbench full_scan`, 1,000,000 rows, d349dc4):
508 instructions per row. Row decode, which checks every row's header, null bits and offsets,
takes about 130; reading the filtered column about 90; the filter about 80; stepping through the
leaf about 60; the rest is the visit plumbing.

The cursor read each record through a checked `SlottedPage::get` and split it through a
`Result`-returning helper. It only reads slots below the leaf's count, so it now reads them
directly and splits them without building an error; a record that does not split reads as empty,
as before.

**Instructions:** `full_scan` 508 to 492 per row (−3.1%), `group_scan` −1.8%, `left_join` −0.4%.

**joinbench, three-way.** `joinbench.csv`: 6 rotating rounds of `--trials 3`, d349dc4 against
88fc7f7 and SQLite 3.45.1. Checksums match. A 3% change is below this VM's noise: `full_scan`
read 1.02 (3 of 6 rounds faster) and SQLite's own `full_scan` time moved by a fifth between
runs today.

The rest of the scan cost is spread thinly. The largest single part is the per-row check in row
decode, which runs every time a row is read, also when the same cached page was checked before.
