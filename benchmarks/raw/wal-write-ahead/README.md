# WAL written ahead with zeros (ADR 0032)

Cloud VM (Linux, ext4 on a virtual disk, 2.80 GHz Xeon), Dec 29, 2026. Provisional, like every cloud number:
not a qualifying run, and physical power loss is not tested.

## Why: the cost of flushing a file that grows

`flush-model.c` writes PinDB's pattern for one commit (24 KiB WAL append, two journal slots rewritten in place,
five tree pages), 300 commits, with the WAL file either growing or already filled with zeros. Output in
`flush-model.txt`, two rounds:

| WAL file | WAL flush | journal flush |
|---|---|---|
| grows | 108-178 µs | 38-57 µs |
| written over zeros | 37-73 µs | 30-60 µs |

## Result: `idxbench`, 100k rows, 20 rounds

`ab.sh 20 rounds-20.txt` runs three binaries per round in a rotating order: `base` (the gate build of 9aadfd1,
the same storage code as d90188f), `ahead` (this change) and SQLite. Columns: round, engine, workload, ns per
operation, p99 ns. Medians of 20 rounds, flush on (two flushes per commit, the default):

| workload | before | after | after faster | p99 before → after | SQLite |
|---|---|---|---|---|---|
| durable 1-row update | 301,658 | 166,171 | 20/20 | 637,612 → 326,663 | 206,925 |
| insert, 500-row batch, indexed (per row) | 4,540 | 4,359 | 12/20 | 5,354 → 9,740 | 3,616 |
| insert, 500-row batch, plain (per row) | 1,623 | 1,315 | 20/20 | 2,038 → 1,778 | 1,354 |
| primary key point read | 1,153 | 1,128 | 15/20 | | 1,751 |
| range of 32 | 5,505 | 5,535 | 10/20 | | 6,493 |

The indexed insert's p99 is the slowest of its 20 batches: the commit that extends the file also flushes
4 MiB of zeros.

## Step size

`step-4mib-vs-1mib.txt`: 14 alternating rounds of the same build with the step set by a temporary
environment override (not committed). Medians:

| workload | 4 MiB | 1 MiB |
|---|---|---|
| durable 1-row update | 167,364 (p99 298,778) | 185,233 (p99 573,014), faster 2/14 |
| indexed insert per row | 4,177 (p99 9,613) | 4,164 (p99 5,991), faster 5/14 |
| plain insert per row | 1,295 (p99 1,804) | 1,338 (p99 3,200), faster 3/14 |

## Crash checks

- Unit tests cut every append of a run inside the zeros, for WAL revisions 1 and 2, and every byte of a
  checkpoint record; a damaged record before zeros is still refused; a failed zero fill turns writing ahead off.
- `pinpower kill-cycles`, 150 cycles, 4 writers, 100-900 ms before each kill: PASS, 257,271 acknowledged commits, none lost, one torn tail repaired (`kill-cycles.txt`).
