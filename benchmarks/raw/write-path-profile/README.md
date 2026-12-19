# Write-path profile raw data (revision 93aa3a5 + uncommitted instrumentation)

Produced by `pinprofile writepath` (`crates/pinprofile/src/writepath.rs`) built with
`--features pincore/staging-profile` (profiled build) and without it (plain build, wall time only).
Analysis: [docs/WRITE_PATH_PROFILE.md](../../../docs/WRITE_PATH_PROFILE.md).

- `run.sh`: matrix runner. 3 rounds; each round runs {key format 1, 2} × {WAL v1, v2} in a rotated order,
  profiled then plain build; then one `history` run (key format 2, WAL v1). One process at a time.
- `pw-prof-kf{1,2}-wal{1,2}-r{1,2,3}.csv`: profiled runs. Columns `workload,keyfmt,wal,kind,name,value`;
  kinds `scalar`, `phase_us` / `phase_allocs` / `phase_entries` (per row), `counter` (per commit), `sample_us`
  (median coordinator phase per commit, µs).
- `pw-plain-*.csv`: same workloads without instrumentation (the honest wall time).
- `hist-kf2-wal1-r{1,2,3}.csv`: version-history runs (0, 1 and 4 snapshots held).
- `summary.csv`: median over rounds (`summarize.py`); `tables.py` / `tables-kf2-wal1.txt`: grouped breakdown.
- `d-drive-usb/`: a first full matrix on `D:` (USB HDD, ~45 ms fsync): CPU phases usable, sync phases NOT
  representative. Kept as a losing/superseded run; history runs there failed with `HistoryFull` (see doc).

Setup: 100,000 preloaded rows (`items` with 3 secondary indexes, `plain` without), 16 MiB cache, 500 rows per
insert commit, 12 measured commits after 2 warm-up commits, 300 measured durable updates after 20 warm-up.
Timed runs used `C:/Users/ciphe/AppData/Local/Temp/pindb-wp` on the Intel NVMe with a watchdog (abort below 1.5 GB
free; ≥ 35 GB were free at start). **All timings are provisional**: C: was 97% full (drive-full rule,
AGENTS.md). Phase timers cost ~0.1 µs per scope switch (≈8–15 switches per row on indexed inserts), so profiled
wall time is 2–4 µs/row above the plain build; read the phase columns as proportions.
