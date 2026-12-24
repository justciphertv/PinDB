# Open and first read: cheaper page checks

Cloud VM, provisional. concbench startup cells (100k rows, 16 MiB cache, key format 2, row format 3, WAL v2; each trial
reopens after a clean shutdown, times the open, then the first `SELECT id, score FROM items WHERE id = $1`), 15 trials
per run, six alternating rounds of 7ba7c50 (before), 61e8344 (after) and SQLite 3.45.1 (`*-r*.csv`, `summary.txt`):

| Cell | Before | After | After/before | Rounds faster | SQLite |
| --- | ---: | ---: | ---: | ---: | ---: |
| Open | 167.2 µs | 157.5 µs | 0.94 | 6/6 | 75.1 µs |
| First read | 54.9 µs | 53.2 µs | 0.97 | 4/6 | 5.0 µs |

Exact instruction counts under callgrind (startup trials 30 minus 10, divided by 20):

| Step | Before | After padding check (e65cd77) | After packed check (61e8344) |
| --- | ---: | ---: | ---: |
| Open (`callgrind-o*`, `callgrind-p*`) | 555,661 | 403,016 | (not rerun) |
| First read (`callgrind-q*` is e65cd77, `callgrind-r*` 61e8344) | 150,458 | 150,458 | 136,808 |

Where the time goes after these changes: the first read loads five pages (catalog and table, interior and leaf) and
checks each one's layout and key order as it loads (about 12,000 instructions a page), and prepares the statement
(about 47,000, most of it reading the table's catalog entry). SQLite reads its schema page and parses its pages lazily,
without a whole-page check on load.
