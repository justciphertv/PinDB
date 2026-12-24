# Release-gate run after the Dec 23–24 read work (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` at `889dbf6`, from a clean tree, on the same kind of 4-CPU cloud
VM as [gate-cloud-f83fde7](../gate-cloud-f83fde7/README.md) (Dec 22), on Dec 24, 2026. The
scoreboard is [scoreboard.md](scoreboard.md); the machine record is [env.txt](env.txt); every
CSV and log is here. The owner asked for this run ("Fresh scoreboard vs SQLite").

**Everything here is provisional**, for the same reasons as on Dec 22: system SQLite 3.45.1, not
3.55.0; a virtual disk; 4 CPUs, so the 8- and 16-thread cells oversubscribe the machine. No
status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes because of this run.

**Workloads:** 20 passed, 5 unresolved and 17 failed, against 11, 4 and 27 on Dec 22. Gate rows:
write amplification, concurrent durable transactions and concurrent readers pass; mixed
workloads are unresolved; the other eleven fail.

What changed since Dec 22:

- **Concurrent readers** went from 0.71–1.07x to 1.74–2.42x SQLite's rate (per-thread reader
  cache, d339982), and **mixed reads** from 0.81–0.85x to 1.65–2.04x.
- **100k single-thread reads** now pass: prepared point reads 1.62x, covering prefix and
  composite scans 1.10x and 1.16x, 32-row ranges 1.06x. Unique-index point reads are level
  (0.92x, interval includes 1).
- **Startup:** a clean open went from 18.8 ms to 0.22 ms (clean-close record, 937e1bf); SQLite
  takes 0.10 ms. The first read after it still takes 65 µs against 7 µs.
- **Memory got worse:** peak RSS over the concurrency cells rose from 49.5 to 81.0 MiB (SQLite
  34.5 MiB). Each reading thread now keeps up to 256 pages of its own, about 2 MiB, and the
  16-thread cells run 16 of them.
- **Unchanged in kind:** reads of the 1M fixture with a 16 MiB cache (0.40–0.60x), batch
  inserts (0.47–0.62x), durable single-writer updates (0.57–0.76x) and file size (0.86x) still
  fail.

The gate measures PinDB with Row Format 3 (`--row-format 3`), which ADR 0024's once-per-leaf
row check does not cover; `joinbench` uses the default formats.

**joinbench, three-way** (`joinbench-three-way.csv`): 6 rotating rounds of `--trials 3`, 88fc7f7
against 889dbf6 and SQLite 3.45.1, same session. PinDB time over SQLite's at 889dbf6: whole-table
`GROUP BY` 0.62, 1,000 point reads in a loop 0.53, top-k 0.97, full scan 1.55, primary-key join
1.57, grouped join 2.18, LEFT join 2.28. SQLite ran faster in this session than in the runs
earlier today (its LEFT join 1,004 µs against 1,119 to 1,527 µs), so the join ratios are higher
than those measured beside each change. On Dec 23, before this work, the joins were 2.5–2.7x,
top-k 3.8x and the full scan 3.5x.
