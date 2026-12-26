# Opt-in one-flush commit (ADR 0028), cloud VM, provisional

Measured at `2d25788` on Dec 26, 2026, about 12:40-1:00 PM US Central, on the same 4-CPU cloud VM and in the same
hour as [gate-cloud-b7434a5](../gate-cloud-b7434a5/README.md). System SQLite 3.45.1, a virtual disk: every number
here is provisional. The owner asked for this mode ("One flush per commit"). It is opt-in; the default commit is
unchanged.

## Paired runs (`paired/`)

`idxbench` at 100k rows, 10 alternating rounds of the two-flush commit (`--commit-flushes 2`, files `f2-*`), the
one-flush commit (`--commit-flushes 1`, `f1-*`) and SQLite (`s-*`), same binaries as the gate run, `--ops 300
--trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16`, PinDB with `--key-format 2 --row-format 3 --wal
2`. Medians of the per-round means:

| Workload | Two flushes | One flush | One / two | Rounds one flush won | SQLite | PinDB advantage, two → one |
|---|---:|---:|---:|---|---:|---|
| insert_plain (per row, 500-row commits) | 3.30 µs | 2.85 µs | 0.86 | 8/10 | 1.60 µs | 0.49x → 0.56x |
| insert_indexed (per row) | 7.92 µs | 7.25 µs | 0.92 | 7/10 | 4.19 µs | 0.53x → 0.58x |
| update_indexed (durable, one row) | 606 µs | 481 µs | 0.79 | 8/10 | 264 µs | 0.44x → 0.55x |

`concbench` (files `c2-*`, `c1-*`), 4 alternating rounds, 100k rows, 200 updates per thread, medians in commits per
second:

| Cell | Two flushes | One flush | One / two |
|---|---:|---:|---:|
| writers, 1 thread | 1,468 | 1,744 | 1.19 |
| writers, 4 threads | 2,962 | 3,556 | 1.20 |
| writers, 16 threads | 6,080 | 6,810 | 1.12 |
| mixed_writes, 4 threads | 2,812 | 3,520 | 1.25 |
| mixed_writes, 16 threads | 4,651 | 6,198 | 1.33 |

## Gate run (`gate-run/`)

`GATE_PINDB_FORMATS="--key-format 2 --row-format 3 --wal 2 --commit-flushes 1" benchmarks/gate/run.sh <dir> 4`:
17 passed, 9 unresolved, 17 failed of 43 ([scoreboard.md](gate-run/scoreboard.md)). The write rows against
SQLite: insert_plain 0.62-0.63x, insert_indexed 0.57x, update_indexed 0.60-0.69x, writers 1.57-3.03x, mixed
writes 1.20-2.13x. The two b7434a5 runs an hour earlier with two flushes had 0.50-0.57x, 0.53-0.58x, 0.50-0.66x,
1.33-3.39x and 1.02-1.97x. The read rows do not use the option and moved with the machine.

## Reading

One flush takes 8-21% off the single-writer write cells and adds 12-33% to concurrent writes, as expected from
removing the journal sync. It does not close the gap: with one flush each, PinDB's durable update still takes about
1.8 times SQLite's time and an insert row about 1.7-1.8 times. What is left is the WAL flush itself and CPU outside
the flushes. [commit-flush-cost](../commit-flush-cost/README.md) measured, on this kind of VM, a flush of a WAL that
grows at 319 µs against 95 µs for one that overwrites space already written, and its engine profile put 359 µs of a
697 µs insert commit in the WAL flush.
