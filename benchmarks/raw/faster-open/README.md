# A clean open reads the root page once and builds less (provisional, cloud VM)

Dec 28, 2026, 4-CPU cloud VM. The owner picked "Faster open".

**Where the open went.** At `2945461` a clean open of the 100k-row concbench database took 51-56 us
(SQLite 51). strace and gdb showed the root page read three times (its checksum for the clean-close
check, `check_root`, then the first snapshot read), the journal's selected slot read twice, and two
default 512-page node caches built and thrown away (the `WalTree`'s own pool, replaced when a shared
database takes the tree) besides the configured one. The 2,048-slot staging cache was filled at open.
The shutdown memory release (ADR 0031) also makes the next open in the same process fault its fresh
allocations in again: with `malloc_trim` stubbed out the open was 8-15 us faster. That is kept; the
cuts below shrink what an open allocates.

**The change.** No format change.
- The clean-close check's root image is decoded with the full checks for `check_root` and handed to
  the shared pool as its root (`SharedReadParts::root`), unless a page was written or the pager failed
  in between (`the_fast_open_hands_its_checked_root_to_the_shared_pool`).
- The journal keeps the checksum of the slot it opened until it writes a record.
- A `WalTree` builds its own read pool on first use; the staging cache fills its slots on the first
  admission.

**Result.** `openab.sh`, 61 startup trials per run, six rounds alternating with the gate binary at
`58661b1` and SQLite: clean open 50.8-56.4 to 38.2-41.4 us (6/6 faster; SQLite 51.1-51.8), first read
level (23-25 us; SQLite 3.6), open to first row 74.6-82.5 to 61.6-65.6 us (SQLite 54.7-55.6: 0.67-0.74x
to 0.85-0.89x). concbench reads and writes level within noise (`concbench-ab.txt`). Single-thread
readers were 1.0-1.5% slower in wall time against a base built the same way (`readers-same-build.txt`);
callgrind counts the same instructions per read (base 1.331G, change 1.330G for 200k extra reads), and
a build without the root hand-off showed the same dip, so it is code placement, not work.
