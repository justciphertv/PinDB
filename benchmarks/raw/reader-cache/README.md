# Per-thread reader cache: reads before and after

Cloud VM, 4 vCPUs, Linux. `concbench --rows 100000 --threads 1,2,4,8 --read-ops 200000 --update-ops 50
--startup-trials 1`, `latency` profile. Three rounds, each running main at 211ae89, then this change, then SQLite
3.45.1 (`sqlite-concbench` built at f83fde7). `concbench-ab.csv` columns: build, round, mode, threads, ops/s, p50 µs,
peak RSS KiB. Provisional, like every cloud result.

Median reads per second:

| Mode | Threads | main | reader cache | SQLite |
|---|---:|---:|---:|---:|
| readers | 1 | 497k | 544k | 667k |
| readers | 2 | 443k | 812k | 297k |
| readers | 4 | 527k | 1,132k | 615k |
| readers | 8 | 548k | 1,024k | 881k |
| mixed reads | 4 | 519k | 692k | 284k |
| mixed reads | 8 | 555k | 824k | 717k |

Mixed-mode writes stayed at 2k to 4k per second for every build. Peak RSS during the readers runs, median: 21, 33
and 52 MiB for main at 1, 4 and 8 threads; 24, 43 and 68 MiB with the cache (about 2 MiB per reading thread, the
default 256 pages); SQLite 17, 34 and 54 MiB.

## Leaf admission (follow-up)

`leaf-admission-ab.csv` (build, round, threads, reads/s): nine alternating rounds of d339982 (`d33`, every node
copied on its first miss), interior nodes only (`int`), leaves copied on their second miss (`st`) and SQLite, readers
only, `--read-ops 150000`. Medians: 1 thread 507k, 634k, 572k and 711k; 4 threads 959k, 876k, 993k and 656k;
8 threads 995k, 904k, 997k and 965k. The second-miss rule was kept.

## Recent tables (follow-up)

`recent-tables-ab.csv` (build, round, threads, reads/s): six alternating rounds of d339982 (`d33`), the leaf rule
alone (`st`), the leaf rule plus recent tables (`new3`) and SQLite, readers only. Medians: 1 thread 511k, 635k,
764k and 713k; 4 threads 874k, 975k, 1,630k and 731k; 8 threads 886k, 1,107k, 1,598k and 949k.

`recent-tables-mixed.csv` (build, round, mode, threads, ops/s, peak RSS KiB): three rounds with `--update-ops 50`.
Medians for `new3` against SQLite: readers 451k and 454k at 1 thread (a noisier run than the one above), 1,494k and
753k at 4, 1,500k and 1,201k at 8; mixed reads 856k and 296k at 4, 1,227k and 825k at 8. Writes stayed within noise
of d339982 (1.1k to 3.8k per second). Peak RSS for readers: 23, 36 and 54 MiB at 1, 4 and 8 threads, SQLite 17, 25
and 36 MiB.
