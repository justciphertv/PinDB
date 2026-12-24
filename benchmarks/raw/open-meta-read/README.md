# Open: one catalog-marker read, through the snapshot

Cloud VM, provisional. Same concbench startup cells as [lazy-coordinator](../lazy-coordinator/README.md) (100k rows,
16 MiB cache, key format 2, row format 3, WAL v2, 15 trials per run), six alternating rounds of 26a49fd (before,
`base-r*.csv`), this change (after, `new-r*.csv`) and SQLite 3.45.1. Medians of the six per-run medians (`summary.txt`):

| Cell | Before | After | After/before | Rounds faster | SQLite | Rounds faster than SQLite |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Open | 53.9 µs | 44.5 µs | 0.83 | 6/6 | 74.2 µs | 6/6 |
| First read | 26.4 µs | 24.8 µs | 0.94 | 3/6 | 5.2 µs | 0/6 |
| Open to first row | 80.7 µs | 69.3 µs | 0.86 | 6/6 | 79.1 µs | 6/6 |

Opening a database looked up the catalog marker key through the `WalTree`'s own page cache, which `Database` then
throws away, and the relational layer then looked it up again through the snapshot. The first lookup loaded and
checked three pages (about 82,000 instructions, callgrind). `Database` now does that lookup once through the
snapshot pager, so the pages stay in the shared cache for the relational check and for the first query, which start
from the same top pages of the tree.
