# Four-way page cache by default (provisional, cloud VM)

The owner picked "Four-way cache default" (Dec 27, 2026, US Central morning); see ADR 0030. New build: this
directory's parent commit ("new", files `*n-*`, default four-way). Old build: `f055bc0` ("old", `*o-*`, default
direct). SQLite 3.45.1 (`*sq-*`). Same shared 4-CPU cloud VM; every number is provisional. Physical power-loss
testing was not done. PinDB runs use `--key-format 2 --row-format 3 --wal 2`, two flushes per commit (the
default), examples built with `--profile latency`.

## idxbench, 1M rows, 16 MiB cache, 6 alternating rounds (`m*`)

`--rows 1000000 --ops 3000 --trials 3 --update-ops 100 --insert-batches 10 --cache-mib 16`. Median p50 ns,
paired new/old ratio, rounds new was faster, and PinDB's speed against SQLite afterwards.

| workload | old | new | new/old | faster | SQLite | new vs SQLite |
|---|---:|---:|---:|---:|---:|---:|
| pk_point | 4,156 | 4,348 | 0.98 | 3/6 | 3,600 | 0.83x |
| unique_point | 8,078 | 8,274 | 0.94 | 3/6 | 5,710 | 0.69x |
| prefix_eq16 | 6,230 | 4,204 | 0.66 | 6/6 | 3,785 | 0.90x |
| composite_eq_range | 3,876 | 2,604 | 0.70 | 6/6 | 2,781 | 1.07x |
| range32 | 7,098 | 5,102 | 0.76 | 5/6 | 5,330 | 1.04x |
| range1024 | 115,850 | 113,262 | 0.99 | 3/6 | 129,324 | 1.14x |
| update_indexed | 277,137 | 225,252 | 0.92 | 4/6 | 228,344 | 1.01x |
| insert_indexed (per row) | 5,445 | 4,770 | 1.02 | 2/6 | 4,002 | 0.84x |
| insert_plain (per row) | 1,614 | 1,800 | 0.98 | 4/6 | 1,192 | 0.66x |

Writes are inside this VM's noise. A writes-only run (`writes-only/`, 8 rounds, fsync replaced by a no-op,
`--ops 1 --update-ops 300 --insert-batches 20 --commit-flushes 1`, `xd` direct against `xw` four-way in the
old build) gave update 0.975, indexed insert 0.979, plain insert 0.955 of direct's time.

## idxbench, 100k rows, 8 rounds (`k*`)

`--rows 100000 --ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16`: every workload within
0.90 to 1.07 of the old build by paired ratio, wins 2 to 6 of 8, no direction. pk_point 1.07 (2/8) here was
0.97 (7/10) in a 10-round reads-only run (`../1m-reads-cache-ways/100k-h*`).

## concbench, 100k rows, 6 rounds (`c*`)

`--threads 1,4,8,16 --read-ops 20000 --update-ops 200 --cache-mib 16`. Throughput new/old: readers 1.05,
0.98, 0.92, 0.94 at 1/4/8/16 threads (more in 3, 3, 1, 3 of 6); mixed reads 0.98, 1.05, 1.04; writers 1.14,
0.95, 1.05, 1.14; mixed writes 1.14, 1.00, 1.02. The VM has 4 CPUs, so 8 and 16 threads share them.

## pinbench storage point reads (`pinbench/`)

`pinbench --relational-cache-compare --rows 1000000 --seed-batch-rows 1024 --trials 8 --cache-mib M
--point-pattern P` on the old build (both policies in one process, order alternating). The tree is 56 MB.
Throughput change of four-way against direct, rounds won of 8:

| budget | pattern | first pass | replay |
|---|---|---:|---:|
| 16 MiB | mixed | -3.0% (3) | -1.0% (3) |
| 16 MiB | hot-cold | +4.1% (5) | +8.0% (6) |
| 32 MiB | mixed | +10.3% (6) | -6.2% (3) |
| 40 MiB | mixed | -1.7% (3) | -7.6% (2) |
| 48 MiB | mixed | -4.8% (1) / +1.5% (6) | -10.4% (0) / -5.6% (3) |
| 48 MiB | hits | -0.4% (4) | -10.3% (0) |
| 48 MiB | hot-cold | +6.7% (5) | +9.5% (7) |
| 56 MiB | mixed | -0.9% (3) | +4.0% (6) |
| 64 MiB | mixed | -0.8% (3) | -6.6% (3) |
| 64 MiB | hits | +2.0% (5) | +8.3% (6) |
| 64 MiB | hot-cold | +5.0% (6) | -0.3% (4) |

The 48 MiB mixed case ran twice (`pb-48-mixed`, `pm-48`). Replays with the data just over the cache are the
case ADR 0004 kept direct placement for; four-way misses 1 to 3% more there and runs 5 to 10% slower.
