# Peak memory after the Dec 26 commit change (cloud VM, provisional, Dec 27 2026)

concbench --rows 100000 --cache-mib 16 (gate settings), peak RSS per cell, KiB:

| build | 1 thread readers | 16 threads, highest cell |
|---|---|---|
| 55054a7 (commit worker only) | 12,252 | 47,056 |
| 33bada6 (commit on calling thread) | 44,036 | 80,056 |
| 33bada6, allocator trimmed every 100 ms (LD_PRELOAD test) | 46,344 (trim not yet run) | 36,184 |

What happens: concbench loads 100k rows on its main thread, shuts the database down, reopens it and
reads and writes from other threads. Since 55bac53 the load's commits run on the main thread, so
the pages and buffers they allocate (up to 35 MB in use, glibc stats) come from the main thread's
heap. At shutdown all of it is freed (0.86 MB left in use) but glibc keeps the 31-35 MB: the reopened
database's small allocations land in the freed region, and glibc only hands back memory at the top
of the main heap. Before 55bac53 the same memory sat in the worker thread's heap, which glibc
deletes outright once it is empty.

Tried, no effect: dropping this thread's reader-cache copies and spare page buffers at close;
reusing one WAL group buffer across commits; MALLOC_TRIM_THRESHOLD_/MALLOC_MMAP_THRESHOLD_.
Partial: checkpointing at 16 MiB of WAL instead of 64 (pages wait in memory until a checkpoint):
main-thread heap peak 35 -> 18 MB, concbench peak 80 -> 75 MiB.
Works: malloc_trim(0) (0.6-1.2 ms on a 35 MB heap). Sending commits over 1,024 writes to the
worker: memory back, but indexed inserts 21% and updates 12% slower.

In a database that stays open, the same memory stays with whichever thread loaded it in both
designs; the regression shows because the benchmark closes the database after loading.
