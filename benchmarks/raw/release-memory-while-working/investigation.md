# Where PinDB's remaining peak memory goes (cloud VM, provisional, Dec 27 2026)

Build cb1064d, concbench at the gate's settings (threads 1,4,8,16, 16 MiB cache). Highest cell: 66-70 MiB
(SQLite 35).

- One allocator heap for the whole process (MALLOC_ARENA_MAX=1, test only): 42 MiB, but reads at 8-16
  threads ~15% slower. So about 42 MiB is memory PinDB holds (16 MiB cache, pages waiting for a
  checkpoint, each thread's 32 copied interior pages) and ~24 MiB is freed memory left in glibc's
  per-thread heaps, mostly by writer threads, whose pages stay in the shared cache and pin the rest.
- Checkpointing at 16 or 4 MiB of WAL instead of 64: 69 -> 69 / 62 MiB. Little effect in these cells.
- Releasing free memory at most once a second after a commit on the calling thread (same malloc_trim
  call as ADR 0031; patch not applied): 66-70 -> 52-53 MiB at gate settings; with 2000 updates per
  thread and fsync off, 81 -> 53-61 MiB; rates level within noise (0.90-1.04 over five rounds).
