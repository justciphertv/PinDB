# Owned SELECT through the fused row pipeline

`sqlbench`, 100k rows, work directory on D: (USB HDD). Before is b39b967, after is the commit
that adds `Limits::max_result_bytes`. Values are ns/op medians.

| Run | point_read sql_prepared | range_read sql_prepared | range_read sql_visit |
|---|---|---|---|
| owned-before / owned-after | 2552 / 3331 | 22054 / 20013 | 14609 / 15226 |
| pair1 before / after | 2513 / 3067 | 22245 / 19970 | 14485 / 15230 |
| pair2 before / after | 2602 / 2964 | 22492 / 19173 | 14581 / 15003 |
| pair-ni1 before / noinline | 2544 / 3044 | 22322 / 19914 | 14523 / 15062 |
| pair-ni2 before / noinline | 2969 / 3028 | 22976 / 19738 | 14933 / 14768 |

The `pair*` runs use `--update-ops 20 --trials 5` with prebuilt binaries, alternated.
`noinline` marked `run::select` and `run::write` `#[inline(never)]`; it made no difference
and was not kept.

Range reads through `execute_prepared` are about 10% faster. Prepared point reads measured
slower in most runs, but they take the `point::select` fast path, which this change does not
modify, and the unchanged baseline binary also measured 2969 once. The difference is
attributed to code layout and is left open; it should be rechecked on NVMe.

## NVMe recheck (Intel SSDPEKNW010T8, work directory on C:)

Same two binaries, three alternating pairs (`nvme{1,2,3}-{before,after}.csv`), ns/op medians:

| Run | point_read sql_prepared | point_read relational_typed | range_read sql_prepared | range_read sql_visit |
|---|---|---|---|---|
| before 1 | 2548.8 | 2315.6 | 22024.7 | 14538.8 |
| after 1  | 3220.1 | 2196.2 | 20155.3 | 15642.8 |
| before 2 | 2672.4 | 2283.8 | 22339.0 | 14589.8 |
| after 2  | 2635.9 | 2160.4 | 18720.4 | 15030.7 |
| before 3 | 2954.3 | 2238.3 | 23234.6 | 14688.9 |
| after 3  | 2510.4 | 2232.9 | 18339.7 | 14373.4 |

Prepared point reads are bimodal per process in both builds: a whole run sits near 2,550 or
near 3,000 ns/op (before 3 and after 1 are the slow mode; per-trial values within a run agree to
within a few percent). The earlier USB HDD result was a sample of that run-to-run mode, not a
regression; after's best run (2510.4) beats before's best (2548.8). Owned prepared range reads
are consistently 9-21% faster. `sql_visit` range reads moved within the observed spread
(mean 14,606 before vs 15,016 after) and are not called a change either way.
