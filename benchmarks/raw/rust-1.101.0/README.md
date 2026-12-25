# Rust 1.101.0 against 1.98.1

The owner chose the switch on 2026-12-25. Both compilers built the same source, `9063f3d`, without
the four lint fixes that the switch commit adds. Those fixes are not timed here.

- Machine: Linux VM `pindb-linux`, 4 CPUs, x86-64. Its virtual disk cannot qualify flush barriers.
- Builds: `old` is 1.98.1, `sam` is a copy of the same 1.98.1 binaries (noise control), `new` is 1.101.0.
- Rounds: 18, rotating through all six orders. The CSV headers say `commit=unknown` because the
  source was unpacked from an archive.
- [time.sh](time.sh) runs the rounds, [summary.py](summary.py) computes the paired ratios, and
  [summary.txt](summary.txt) holds every workload. Raw rows are in [linux/](linux/).

Geometric mean over 22 workloads, median over rounds, with 95% bootstrap intervals:

| Comparison | Time ratio | Interval | Rounds faster |
|---|---|---|---|
| `new` / `old` | 0.973 | 0.925 to 1.021 | 11 of 18 |
| `new` / `sam` | 0.936 | 0.910 to 0.975 | 16 of 18 |
| `sam` / `old` | 1.020 | 1.002 to 1.079 | 5 of 18 |

`joinbench` full scans are the only gain that holds against both copies with a clear margin (0.903
and 0.885). No workload was clearly slower, but identical builds differ by several percent on most
rows and more on some lookups, so a small regression could be hidden. No overall speedup is claimed.

Not measured: Windows timings, concurrent readers, SQLite.

[status.txt](status.txt) is the Linux test run on `9063f3d` with 1.101.0. Clippy failed there on four
lints (two deprecated `fetch_update` calls, two `needless_range_loop`), which the switch commit fixes.
