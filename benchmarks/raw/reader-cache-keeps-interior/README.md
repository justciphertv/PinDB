# Per-thread page copies: a slot keeps its copy unless a higher node misses there

Cloud VM, provisional. Each reading thread keeps private copies of up to 32 tree nodes so its hits
touch no shared memory (see `crates/pincore/src/database/reader_cache.rs`). A slot used to take a
copy of every interior node that missed there. At 1M rows the shared tree has more interior nodes
than slots, so most lookups copied an 8 KiB page and threw another away: counting inserts during
the read workloads (`copy-counts-before-*.log`) gave about 0.9 interior copies per `unique_point`
lookup and 0.44 per `pk_point` lookup, nearly all displacing a different page.

Now a slot keeps the copy it holds unless the node that misses there is higher in the tree; a leaf
(copied on its second miss in a row, as before) displaces only another leaf. Copies still all go at
the next commit, so the kept set starts over with each committed state. Same slot count and memory.

Exact counts under callgrind at 1M rows, 16 MiB cache, 3000 `unique_point` operations on each read
path (`callgrind-*.log`; Collected / 6000):

| build | instructions per lookup | shared-cache hits |
| --- | ---: | ---: |
| 0d6e839 | 21,219 | 4,460 |
| this change | 20,102 (-5.3%) | 4,037 |
| variant: same-level node displaces on its second miss | 20,505 (-3.4%) | 4,078 |

Inserts are unchanged: statement side 13,809 to 13,537 instructions per inserted row, commit
thread 8,862 to 8,868 (100k rows, `callgrind-insert-*.log`).

Timing at 1M rows, idxbench gate reads (`--ops 3000 --trials 3 --cache-mib 16`), prepared path,
p50 ns, alternating which build ran first:

| run | pk_point | unique_point | prefix_eq16 | composite_eq_range | range32 | range1024 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 10 rounds, builds with line tables (`debug-10/`), paired median | 0.98 | 0.89 | 0.89 | 0.83 | 0.84 | 0.83 |
| 10 rounds, rounds faster | 8/10 | 9/10 | 7/10 | 9/10 | 8/10 | 9/10 |
| 8 rounds, release builds (`release-8/`), paired median | 0.97 | 0.98 | 1.02 | 0.91 | 1.01 | 0.99 |
| 8 rounds, rounds faster | 4/8 | 5/8 | 3/8 | 5/8 | 4/8 | 4/8 |

The VM slowed and grew noisier between the two runs (SQLite's own pk_point read 3.6 us earlier in
the day and 4.9 us in `release-8/`), so the timing gain is uncertain; the instruction counts are the
firm figure.
