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
