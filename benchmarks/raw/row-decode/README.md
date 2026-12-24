# Cheaper row decode

Cloud VM, 4 vCPUs, Linux, latency profile. **Provisional.** The owner chose "Cheaper row
decode" on Dec 24, 2026. Two commits, with no change to the file format, the log format or the
commit protocol. Every check a row read makes is kept, in the same order and with the same
messages.

- 4936be2: a Row Format 3 row view held a copy of its version's sizes, so every `RowRef` was 152
  bytes and each move through a scan's callbacks was a `memcpy`. It now holds them by
  reference, with the version stored in them, and `RowRef` is 128 bytes.
- The commit after it: row decode, column reads, key decoding and index reads built their error
  values eagerly with `ok_or`. `Error` owns heap data in some variants, so each successful call
  dropped an unused error through drop glue. They now use `ok_or_else`.

**Instructions** (callgrind, `joinbench`, 200,000 orders): a scanned row went from 571 to 555
to 458 (−20%). Whole runs against bee35a3: `top_k` −16%, `full_scan` −13%, `group_scan` −6%,
`pk_join` −6%, `left_join` −4%, `group_join` −2%, `pk_lookups` level, and all `sqlbench` reads
−6%.

**joinbench, three-way.** `joinbench-three-way.csv`: 6 rotating rounds of `--trials 5`,
bee35a3 against both commits and SQLite 3.45.1. Checksums match in every round. The VM ran
slower than on earlier days (SQLite's `full_scan` took 9,019 µs, against 4,885 µs on Dec 23),
so read the ratios, which compare engines within the same rounds:

| Workload | After / before | After faster | After / SQLite |
|---|---:|---:|---:|
| `full_scan` | 0.857 | 6 of 6 | 1.52 |
| `top_k` | 0.834 | 6 of 6 | 2.09 |
| `group_join` | 0.901 | 5 of 6 | 2.53 |
| `group_scan` | 0.958 | 5 of 6 | 0.55 |
| `left_join` | 0.952 | 4 of 6 | 2.50 |
| `pk_join` | 1.039 | 2 of 6 | 1.73 |
| `pk_lookups` | 1.038 | 3 of 6 | 0.61 |

`pk_join` and `pk_lookups` changed by 6% or less in instructions, within this VM's noise.

**sqlbench.** `sqlbench-ab.csv` has two runs of 8 alternating rounds, and they disagree. In the
second run, SQL range reads were 0.83 to 0.87 (8 of 8 rounds faster) and the prepared point read
was 0.85. In the first, they were 1.13 to 1.20. The unprepared point and range reads came out
1.14 and 1.04 to 1.20 slower in both runs, in only 2 to 4 of 8 rounds, though instruction counts
fell overall. That is worth rechecking on steadier hardware.

**Recheck** (Dec 24, at the owner's request; `sqlbench-recheck.csv`):

- *Exact work.* callgrind on `sqlbench --rows 100000 --ops 4000`, bee35a3 against 400ce4b:
  the unprepared statement path (`Session::execute`) went from 501.96M to 474.46M
  instructions (−5.5%), the prepared path (`execute_prepared`) from 296.5M to 274.4M (−7.5%),
  and the whole run fell 2.0%. No read path does more work.
- *Noise control.* 8 alternating rounds of bee35a3 against itself came out between 0.80 and
  1.41 per path. `raw_autocommit`, the first path in each run, read 1.19 and 1.41.
- *Longer timing.* 12 alternating rounds against 400ce4b: unprepared point reads 0.857 (faster
  in 9 of 12) and unprepared ranges 0.811 (8 of 12). Every path fell inside the same-build
  spread.

The slower unprepared reads in the first two runs were this VM's noise, not a regression.

**Correctness.** The pincore and pinsql suites pass, including the Row Format 3 tests under
`test-row-format-3`, and so does the SQLite differential (`query` seeds 1 to 60, `base` and
`indexed` 1 to 20).
