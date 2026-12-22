# Clean-close record: startup before and after

Cloud VM, 4 vCPUs, Linux, warm OS cache. `pinprofile startup` with `PINPROFILE_SIZES=10000,100000,1000000`
and `PINPROFILE_TRIALS=5`, release builds. `startup-before-4b77e11.csv` is main at 4b77e11, run first;
`startup-after.csv` is the clean-close build, run second, in separate work directories. One run each, not
alternated, so small differences (dirty rows, shutdown) are within noise. The after file has the extra
`fast_path` column.

Medians of five trials, in milliseconds:

| Rows | State | Open before | Open after | Shutdown before | Shutdown after |
|---:|---|---:|---:|---:|---:|
| 10k | clean | 1.11 | 0.22 | 0.53 | 1.71 |
| 100k | clean | 9.65 | 0.23 | 0.65 | 1.51 |
| 1M | clean | 103.44 | 0.31 | 0.85 | 1.82 |
| 10k | dirty | 37.63 | 34.76 | 13.94 | 13.92 |
| 100k | dirty | 38.65 | 39.23 | 9.30 | 10.98 |
| 1M | dirty | 182.73 | 174.87 | 12.82 | 12.85 |

`open` is the full `RelationalDatabase::open`. Every clean trial after the change took the fast path; no dirty
trial did. Shutdown gains about 1 ms for writing and syncing the record and its directory.

The gate's Startup row on the same VM (`concbench --rows 100000 --threads 1 --startup-trials 9`, p50 of
`startup_open`): before 27.0 ms (binary built from f83fde7), after 0.19 and 0.23 ms in two runs, SQLite 3.45.1
0.08 ms. First read after open: PinDB 54 to 67 µs, SQLite 6 µs. Provisional, like every cloud result.
