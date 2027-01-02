# Release-gate runs after sharing committed pages (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` three times at `56cd818` from a clean tree, Jan 1, 2027 about 7 PM US Central.
Scoreboards: [run1](run1/scoreboard.md), [run2](run2/scoreboard.md), [run3](run3/scoreboard.md). Provisional
(system SQLite 3.45.1, a virtual disk, 8 and 16 threads oversubscribe 4 CPUs); no status in
docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes. Same 2.10 GHz Xeon model as `0610f96`, but another host.
Right after, one run each of `0610f96`, `1cad486` and `0f60e7e` on the same machine
([same-hour-0610f96](same-hour-0610f96/scoreboard.md), [same-hour-1cad486](same-hour-1cad486/scoreboard.md),
[same-hour-0f60e7e](same-hour-0f60e7e/scoreboard.md)).

**Workloads of 43:** run 1 23 passed, 9 unresolved, 11 failed; run 2 23, 15, 5; run 3 20, 18, 5. At `0610f96` on
Dec 31: 24, 11, 8; 21, 18, 4; 26, 14, 3.

PinDB advantage, runs 1/2/3 (`0610f96` on Dec 31 in brackets):

- **Memory:** 0.97/1.00/0.97x (0.70/0.68/0.67x), within 3% of SQLite but still unresolved rather than passing:
  ADR 0031's 100 ms release and ADR 0035's shared pages. Same hour, `0610f96` measured 0.70x and `0f60e7e` 0.80x.
- **Startup:** first read after open 0.16/0.11/0.12x (0.21/0.31/0.23x), open to first row 0.70/0.59/0.63x
  (0.87/1.28/0.95x), clean open 0.95/0.79/0.89x. Same hour, `0610f96` measured 0.10x, 0.52x and 0.73x: the
  machine, not the code.
- **SQL range reads, 100k:** prepared 0.72-0.74x (0.92-1.13x), visit_ref 1.07-1.15x (1.48-1.99x). Same hour,
  `0610f96` measured 0.80x and 1.30x; five alternating runs of the `sqlbench` binaries of `1cad486`, `0f60e7e`
  and `56cd818` gave prepared medians 7.76, 7.60 and 7.66 us, visit_ref 5.18, 5.02 and 5.07 us: level.
- **1M reads:** pk 0.70/0.96/0.98x, prefix 0.82/0.95/0.83x, composite 0.86/0.89/0.86x, range32 0.84/0.89/0.81x,
  range1024 1.04/1.06/1.09x, unique 0.78/0.81/0.75x; same hour `0610f96` 0.86-0.89x on the index scans and 0.82x
  on unique.
- **Writes:** indexed inserts 100k 0.80/0.80/0.81x, 1M 0.73/0.93/0.79x (same hour `0610f96` 0.79x and 0.93x);
  durable updates 100k 1.35/1.39/1.39x, 1M 1.04/1.13/1.16x.
- **100k covering scans:** prefix 1.46/1.00/1.07x, composite 1.51/1.08/1.12x, range32 1.45/1.01/0.97x.
- **File size, write volume, concurrency cells:** unchanged, all passing.
