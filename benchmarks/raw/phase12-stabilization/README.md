# Phase 12 stabilization raw data (2026-12-16)

Builds: `1977d6c` (original one-`Vec`-per-row results), `ae8674c` (12G contiguous chunks, no
cache), and the stabilization tree (`cache` = result-chunk cache on, `off` = same binary with
`PINPROFILE_CACHE=off`). Baselines were built from `git archive` plus the current profiling
harness (`scripts/mkbase.py`); only `crates/pinprofile/src/cache_cfg.rs` differs per build.

| Directory | Contents |
|---|---|
| `windows/` | Windows NVMe: `pinprofile results` (`r{1..3}-{orig,contig,cache,off}.csv`, three alternating rounds) and `pinprofile workers` (`w1-*.csv`, one round); `*-summary.csv` from `scripts/summ.py` |
| `linux/` | Linux VM (boxd, 4 vCPU, glibc): results (three rounds), workers (two rounds), one million rows (`m-*.csv`) |
| `linux-rss/` | Linux, one thread: results with `rss_kib` after each row, three rounds |
| `text-single-row/` | Fifteen paired, order-alternating rounds of the single-row TEXT query (`res-*` counted allocator, `wrk-*` uncounted); `*-paired-summary.csv` from `scripts/text1.py` |
| `range-start/` | `pinprofile rows` stage A/Bs: owned upper bound (`rows-*`, `single.csv`), chunked key comparison (`cmp.csv`), keyword binary search (`kw.csv`, reverted) |
| `linux-profiles/` | `perf report` of `raw_get`, `typed_scan_setup`, `sql_visit_borrowed`, `parse` |
| `frontend/` | `pinprofile frontend` on Linux before (`cur`) and after (`cur2`) the token-vector change |
| `sqlbench-ab/` | `sqlbench` `ff45346` (`base`) against the stabilization build (`new`), Windows NVMe, three rounds |
| `sqldiff/` | SQLite 3.40.1 differential, seeds 1–3, 5,000 statements each |
| `linux-qualification/` | Final Linux tests, fuzzing (`sql_exec` 300 s; 15 targets × 30 s) and `pinpower kill-cycles` |
| `scripts/` | Run and summary scripts |

Conclusions: [Phase 12 report](../../../docs/PHASE12_PERFORMANCE_REPORT.md).
