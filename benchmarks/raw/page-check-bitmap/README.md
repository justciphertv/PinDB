# Page layout check without sorting

Cloud VM, provisional. Commit 43a793e against 1f79cac, SQLite 3.45.1, release-gate idxbench flags
(`--ops 3000 --trials 3 --update-ops 30 --insert-batches 4 --cache-mib 16`, PinDB formats `--key-format 2
--row-format 3 --wal 2`), four alternating rounds (`run.sh`, `summary.txt`). Prepared path, median ns per operation:

| 1M rows | Before | After | After/before | Rounds faster | SQLite | Speed vs SQLite (SQLite ns / after ns) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| pk_point | 6,612 | 5,764 | 0.87 | 4/4 | 3,993 | 0.69 |
| unique_point | 14,224 | 12,180 | 0.86 | 4/4 | 6,452 | 0.53 |
| prefix_eq16 | 9,837 | 9,230 | 0.94 | 4/4 | 4,278 | 0.46 |
| composite_eq_range | 7,832 | 7,476 | 0.95 | 3/4 | 3,295 | 0.44 |
| range32 | 10,870 | 10,849 | 1.00 | 2/4 | 6,174 | 0.57 |
| range1024 | 133,120 | 126,150 | 0.95 | 3/4 | 135,392 | 1.07 |

At 100k rows (few loads) the same run timed reads at 1.02 to 1.16 of before, but exact instruction counts under
callgrind for the 100k-row, 16 MiB read loop are level (686.3M before, 687.0M after:
`callgrind-100k-16mib-*.log`), so that is VM noise. With a 1 MiB cache at 100k rows, where most reads load a page as at
1M rows with 16 MiB, the read loop went from 1,631.7M to 1,355.2M instructions (`callgrind-100k-1mib-*.log`; the
"after" count also includes reading the slot directory in whole slots, part of the same commit).

Where the time went: at 1M rows most point reads load a leaf (`pool,` lines in the logs: about 0.77 leaf loads per
pk_point read). Loading a page checks its layout: every record inside the heap, no two overlapping, every other byte
zero. For leaves filled by random inserts that sorted every record's position first. A throwaway build with the layout
checks switched off ran 1M-row reads at 0.61 to 0.79 of before, which bounds what cheaper checks can give; it changes
what damage is caught, so it is not part of this change.

A per-thread reusable 8 KiB read buffer (instead of a zeroed one per load) was tried in the same session and made no
difference; it was not kept.
