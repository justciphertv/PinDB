# Record overlap checked 64 bytes at a time

Cloud VM, provisional. Release-gate idxbench flags at 1M rows (`--ops 3000 --trials 3 --update-ops 30
--insert-batches 4 --cache-mib 16`, PinDB `--key-format 2 --row-format 3 --wal 2`), eight alternating rounds of 9bad1c3
(before) and this change (after): rounds 1-4 ran before first, 5-8 after first. SQLite 3.45.1 from three rounds of the
same flags in the same session. Prepared path, median of per-round p50 ns (`summary.txt`):

| 1M rows | Before | After | After/before | Rounds faster | SQLite | Speed vs SQLite |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| pk_point | 5,531 | 5,440 | 0.98 | 6/8 | 3,470 | 0.64 |
| unique_point | 11,660 | 11,566 | 0.99 | 5/8 | 5,588 | 0.48 |
| prefix_eq16 | 11,194 | 9,323 | 0.83 | 8/8 | 3,934 | 0.42 |
| composite_eq_range | 4,532 | 4,370 | 0.96 | 7/8 | 3,030 | 0.69 |
| range32 | 8,216 | 7,921 | 0.96 | 6/8 | 5,899 | 0.74 |
| range1024 | 141,372 | 133,436 | 0.94 | 8/8 | 146,481 | 1.10 |
| update_indexed | 342,847 | 294,995 | 0.86 | 5/8 | 174,007 | 0.59 |
| insert_indexed | 6,022 | 5,864 | 0.97 | 5/8 | 3,413 | 0.58 |
| insert_plain | 1,732 | 1,933 | 1.12 | 1/8 | 1,106 | 0.57 |

Why: a sampling profile of the 1M-row reads (`perf`, cpu-clock) put 11.4% of read time in the old record walk, which
found each record's start and end bit by bit. The new check computes, for 64 bytes at once, which bytes lie inside a
record (the parity of starts and ends at or before each byte) and tests where starts and ends may fall. It gives the
same verdicts as sorting the records (the existing randomized test, also run for 400,000 rounds in release).

`insert_plain` was slower in 7 of 8 rounds, all of it in commit time, which is mostly the two flushes. Exact counts
under callgrind for the commit thread do not show more work: 8,250 instructions per inserted row before and 7,535 after
in one paired run, and run-to-run allocator variance of about 10% between earlier runs of the same build. The cause is
not known; it is listed here so the next scoreboard can confirm or rule it out.
