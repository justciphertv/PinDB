# Slotted page free-space check (2026-12-15)

## Finding

A Linux `perf` profile of `pinprofile rows` (boxd VM, 4 vCPU) first suggested that page
validation dominated range scans. A delayed recording (`perf record --delay=15000`, which skips
fixture setup) showed that was wrong: in the steady-state 32-row borrowed range scan, page decode
does not appear at all. The buffer pool reported 330,621 hits, 947 warm-up misses, 0 collisions
and 0 evictions. Steady-state time is spread over borrowed column access (`ScanRow::value`, 25%),
row framing (`RowCursor::next_row`, 13%), the B-tree cursor (11%) and the scan descent (14%).

The page validation cost is real, but it is paid on page loads: bulk writes and cache misses.
`SlottedPage::decode` checked that every byte of free space is zero with an early-exit byte loop,
which the compiler cannot vectorize. On the setup path it was 49% of benchmark-thread samples.

## Change

`all_zero` ORs the region in 16-byte chunks without early exit. The validation is identical
(same regions, same `nonzero slotted free space` error); only the loop shape changed.

## Measurement

`setup-wall.csv`: wall time of `pinprofile rows` with `PINPROFILE_STAGE=typed_open
PINPROFILE_TRIALS=1`, which is dominated by loading 100k raw rows and 100k relational rows and
reopening. Windows, i9-9900K, NVMe scratch, four alternating rounds, same tree except
`crates/pincore/src/slotted.rs`.

| Build | Median wall time |
|---|---:|
| byte loop | 4,932 ms |
| chunked OR | 4,040 ms |

About 18% less. Warm range scans are unchanged.

## Ruled out

`#[inline]` on `RowRef::get`, `decode_value` and `ScanRow::value` (to avoid the cross-crate
call and the stack round trip of `Result<ValueRef>`) showed no difference beyond run-to-run noise
in three alternating rounds, and was not kept.
