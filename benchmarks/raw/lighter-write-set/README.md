# Lighter write set (provisional, cloud VM)

Compares the build with the grouped write set (`d07a881`, "new", files `*-n*`) with the
build before it (`0d27262`, "old", files `*-o*`) and SQLite (`*-sq*`). Cloud VM, shared
hardware, numbers provisional. Physical power-loss testing was not done.

All PinDB runs: `--key-format 2 --row-format 3 --wal 2`, examples built with `--profile latency`.

## idxbench, 100k rows, 8 alternating rounds

`--rows 100000 --ops 300 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16`.
Files: `idx-o`/`idx-n` one flush per commit (`--commit-flushes 1`), `idx-on`/`idx-nn` the same
with fdatasync replaced by a no-op (LD_PRELOAD shim, processor work only), `idx-o2`/`idx-n2`
two flushes (the default), `idx-sq` SQLite (`--checkpoint-frames 8168`). Medians; inserts in ns
per row, updates in ns per commit; "wins" counts rounds where new beat old.

| case | old | new | new/old | wins | SQLite | SQLite/new |
|---|---|---|---|---|---|---|
| insert plain, one flush | 1756 | 1522 | 0.87 | 7/8 | 1443 | 0.95 |
| insert indexed, one flush | 5340 | 4723 | 0.88 | 8/8 | 3996 | 0.85 |
| update indexed, one flush | 255867 | 273346 | 1.07 | 2/8 | 204537 | 0.75 |
| insert plain, no flush | 1035 | 855 | 0.83 | 8/8 | | |
| insert indexed, no flush | 4343 | 3592 | 0.83 | 8/8 | | |
| update indexed, no flush | 58314 | 58451 | 1.00 | 5/8 | | |
| insert plain, two flushes | 1859 | 1597 | 0.86 | 6/8 | | |
| insert indexed, two flushes | 5507 | 4709 | 0.86 | 8/8 | | |
| update indexed, two flushes | 266150 | 264769 | 0.99 | 4/8 | | |

The one-flush update row swings 185-290 us between rounds on this VM. A separate 16-round
update-only run (`upd-o`/`upd-n`, `--ops 1 --insert-batches 1`, one flush) gave old 204 us,
new 198 us median, new faster in 6 of 16: level within noise. Processor work for updates
is level too (below).

## Instruction counts (callgrind)

`callgrind/`: totals for `--rows 10000 --ops 1 --trials 1 --cache-mib 16`, one flush, with
`--update-ops 1000/3000 --insert-batches 1` and `--update-ops 1 --insert-batches 10/30`.
Differences give per-operation counts: ("m" is the new build)

- one 500-row insert batch: old 21.03M, new 18.06M instructions (-14.1%)
- one single-row update commit: old 300.3k, new 301.1k (+0.3%)

## concbench, 100k rows, 6 alternating rounds

`conc-o`/`conc-n`: `--threads 1,4,8,16 --read-ops 5000 --update-ops 200 --cache-mib 16`, two
flushes. Write throughput medians, new/old: writers 0.98/1.05/1.06/0.95 at 1/4/8/16 threads,
mixed writes 1.08/1.04/1.01 at 4/8/16. Reads do not use the write set; their spread on this
VM (0.65x to 2.15x at 8 and 16 threads) is noise.
