# A closed database leaves its thread a few page buffers (provisional, cloud VM)

Dec 28, 2026. The owner picked "Faster first query".

**Where the first query went.** At `68ee1c5`, after a clean open, the 100k-row concbench point query
(unprepared) took 23-25 us against SQLite's 3.6 (SQLite's twin loads its schema in the open).
Measured with timers in the benchmark and in `ReadState::load_node`: about 7 us building the table
description from catalog rows already in memory, 16 us planning cold (5 us for the next statement),
and two page loads (an interior node and a leaf). Each load was 2.8-6 us reading, 0.5-1 us checksum,
0.6 us (leaf) or 1.35 us (interior) decode. With the shutdown memory release (ADR 0031) stubbed out,
the read part was 1.5-2.5 us: the rest was the system mapping in fresh memory for each new page
buffer, because a reopened database starts with no spare buffers.

**The change.** When a page cache is dropped, as at shutdown, it hands up to four unshared nodes'
8 KiB buffers to the dropping thread's spares (the existing per-thread pool, `SPARE_PAGES_KEPT` = 4),
before the release. The next open on that thread reads its first pages into them; the open's root
copy takes one too. At most 32 KiB per thread stays allocated, the same cap as while working.
Test: `a_closed_database_leaves_page_buffers_for_the_next_open_on_its_thread`.

**Result.** Page faults per open, first query and close (rusage over 400 cycles): 15.4-17.9 before, 6.3-15.8 after, 11.8 on average over five runs against 16.9.
Timing on this VM, which ran system calls about four times slower than the one `68ee1c5` was
measured on and varied a lot from run to run: 401 startup trials per run, six rounds alternating with
`68ee1c5` (`startup-ab-first-run.txt`), open to first row 128.6 to 118.1 us mean (faster 6/6), first
read 41.5 to 38.1. A later run of twelve rounds of 61 trials with SQLite (`startup-ab-second-run.txt`)
was too noisy to show it (faster 7/12, mean 131.5 to 126.9 us; SQLite 145.0 on this VM). concbench reads and writes level within that noise (`concbench-ab.txt`).

Not changed: the table description and cold planning, about 23 us of the first query, are CPU work
spread over many small steps with no single large cost.
