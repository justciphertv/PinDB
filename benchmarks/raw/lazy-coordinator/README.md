# Open to first row: the commit thread starts with the first command

Cloud VM, provisional. concbench startup cells (100k rows, 16 MiB cache, key format 2, row format 3, WAL v2; each trial
reopens after a clean shutdown, times the open, then the first `SELECT id, score FROM items WHERE id = $1`, and adds the
two as `startup_to_first_row`), 15 trials per run, six alternating rounds of 4627941 (before, `base-r*.csv`), the lazy
coordinator (after, `new-r*.csv`) and SQLite 3.45.1 (`sqlite-r*.csv`). Medians of the six per-run medians
(`summary.txt`):

| Cell | Before | After | After/before | Rounds faster | SQLite | Rounds faster than SQLite |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Open | 99.4 µs | 54.5 µs | 0.55 | 6/6 | 74.5 µs | 6/6 |
| First read | 36.1 µs | 26.0 µs | 0.72 | 5/6 | 5.2 µs | 0/6 |
| Open to first row | 136.0 µs | 80.0 µs | 0.59 | 6/6 | 79.9 µs | 3/6 |

Why: `strace` of the startup trials (`strace-startup5.txt` and `strace-startup25.txt`, 25 minus 5 trials) showed one
thread started per open (`clone3`), and `strace-one-trial-before.txt` is one whole trial. Starting a thread costs about
21 µs on this VM (a C `pthread_create` loop), and the new thread's start-up also overlapped the first read. Reads never
use the thread; it only serves commits, checkpoints, WAL rotation and verify. It now starts with the first of those
([ADR 0025](../../../docs/adr/0025-coordinator-starts-with-first-command.md)).

Still in the trial: 17 page reads, 5 of them repeats (the tree's first page is read four times at open, two pages
twice, one journal record twice), 7 file opens and 4 locks. The first read's time is mostly loading and checking five
pages and preparing the statement (about 47,000 instructions, most of it reading the table's catalog entry).
