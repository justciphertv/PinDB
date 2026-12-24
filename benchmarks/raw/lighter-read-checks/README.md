# Lighter page checks on read

Cloud VM, provisional. The owner chose "Lighter page checks" on Dec 24, 2026 ([ADR
0026](../../../docs/adr/0026-lighter-page-checks-on-read.md)). Release-gate idxbench flags at 1M rows (`--ops 3000
--trials 3 --update-ops 30 --insert-batches 4 --cache-mib 16`, PinDB `--key-format 2 --row-format 3 --wal 2`), six
rounds alternating which build ran first, 2faa44b (`before-*`) against this change (`after-*`), and three SQLite 3.45.1
rounds in the same session. Prepared path, median of per-round p50 ns (`summary.txt`):

| 1M rows | Before | After | After/before | Rounds faster | SQLite | Speed vs SQLite before | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pk_point | 5,181 | 4,459 | 0.86 | 6/6 | 3,563 | 0.69 | 0.80 |
| unique_point | 10,808 | 9,366 | 0.87 | 6/6 | 5,586 | 0.52 | 0.60 |
| prefix_eq16 | 8,658 | 6,880 | 0.79 | 5/6 | 4,174 | 0.48 | 0.61 |
| composite_eq_range | 4,166 | 3,865 | 0.93 | 6/6 | 3,084 | 0.74 | 0.80 |
| range32 | 7,910 | 7,112 | 0.90 | 5/6 | 6,401 | 0.81 | 0.90 |
| range1024 | 129,098 | 126,146 | 0.98 | 6/6 | 165,163 | 1.28 | 1.31 |
| update_indexed | 241,802 | 284,122 | 1.18 | 2/6 | 186,462 | 0.77 | 0.66 |
| insert_indexed | 5,751 | 6,042 | 1.05 | 2/6 | 4,233 | 0.74 | 0.70 |
| insert_plain | 1,854 | 1,852 | 1.00 | 3/6 | 1,408 | 0.76 | 0.76 |

The update row is noise: single trials ranged from 136,000 to 439,000 ns in both builds. A rerun with 300 updates per
trial (`updates-300/`, four rounds) put the median of the twelve trials at about 342,000 ns before and 328,000 after,
and exact counts under callgrind for the commit thread over 200 updates are 294,136 instructions per update before and
281,451 after (`callgrind-updates-*.log`). Inserts in that rerun were also level or faster.

The startup cells (`startup/`, four rounds, a noisier hour than the earlier startup runs) put opening to the first row
at 0.76 to 0.91 of 9bad1c3.

Choosing what to keep: a first build that kept the key-order check on read and skipped only the overlap and free-space
checks gave 1.00 to 1.03 for point reads and 0.85 for prefix_eq16; skipping the key-order check too gave the gains
above. A whole-node key-order check when every node is written cost the commit thread about 75,000 instructions per
update, so writes check only the neighbours of each record they place.
