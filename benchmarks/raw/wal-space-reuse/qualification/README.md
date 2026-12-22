# WAL space reuse: longer qualification runs

Engine `a12b3b4`, reuse on through the opt-in `reuse_wal_space` option. This covers what the
[specification](../../../../docs/research/WAL_SPACE_REUSE.md) still listed as due, except physical power loss,
which is **not tested**. The option stays off by default.

## Crash inside a truncation

Three new tests in `wal_tree/crash_matrix/reuse.rs` stop each truncation at sampled file lengths, then reopen:

| Truncation | Required result |
|---|---|
| Old bytes behind a clean end of log | Same commits; the next open finishes the cut |
| Torn record, removed by repair | Strict open succeeds or refuses with `IncompleteTail` and changes nothing; repair finishes the cut |
| Retired log | Same commits; later rotations still work with reuse on or off |

The first two fail when recovery's truncation is disabled. The third fails when an unsalted generation no longer
empties the file before writing its header. These model an interrupted length change in file contents; they do
not test what a real file system leaves after losing power.

## Fuzzing and process kills

**Fuzzing.** The `wal_reuse` target ran nine 15-minute workers: seven on Windows (seeds 1001-1007, 255.4 million
cases) and two on Linux (seeds 3001-3002, 73.7 million). No panic, hang or allocation failure. The fuzzer has no
coverage feedback, so a high case count is not proof of coverage.

**Process kills.** Four writers are killed at random moments, then every acknowledged commit is checked. No run
lost an acknowledged commit. Killing a process does not test power loss: the operating system still writes out
what it holds.

| Run | Reuse | Cycles | Torn last records | Result |
|---|---|---:|---:|---|
| Windows, strict open | on | 2,000 | 0 | Pass, 4 runs of 500 |
| Linux, strict open | on | 323 of 2,000 planned | 4 | All 4 runs stopped at a torn record |
| Linux, continued after repair | on | 900 | 13 | All repaired |
| Linux, continued after repair | off | 900 | 23 | All repaired |

- **Strict runs on Linux stopped early**, after 42, 121, 114 and 46 cycles. The kill had cut off the last log
  record, and strict open refuses such a log by design. Repair on copies of all four databases kept every
  acknowledged commit.
- **The continued runs** go past a torn record only if repair succeeds and finds every acknowledged commit. They
  cover both record revisions, 450 cycles each with reuse on and off. Torn records also occur with reuse off.
- **Two of the continued runs also stopped early**, with revision 2: reuse off after 216 cycles and reuse on after
  286. The kill came after 407 and 623 ms, before any writer had a commit acknowledged, and the harness treats a
  cycle without progress as a failure. Copies of both databases passed verification. The missing 234 and 164
  cycles ran on new databases with kills no earlier than 800 ms (`*-extra.log`).

## Speed on the current engine

Linux VM (4 CPUs, ext4 on virtio), 12 rounds, WAL record revision 2, 64 MiB checkpoints, 100,000 rows, 16 MiB
cache, prepared statements, 500-row insert commits, both flushes kept. SQLite 3.55.0 with `synchronous=FULL` and
the same checkpoint budget. The binary was built from the prototype of `a12b3b4`; the sources differ only in
test code. `off` and `same` are identical, so their ratio is noise. Ratios are medians of paired per-round means,
with rounds won in brackets. Tables: `python ../default-threshold/summary.py linux w2`.

| Workload | Off | On | On / off | On / same | Same / off | SQLite | On / SQLite | Off / SQLite |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Plain insert, µs/row | 2.39 | **1.84** | 0.743 (12/12) | 0.775 (12/12) | 0.935 (8/12) | 0.95 | 1.89 | 2.58 |
| Indexed update, µs | 569 | 533 | 0.948 (10/12) | 0.928 (7/12) | 0.990 (7/12) | 367 | 1.48 | 1.57 |
| Indexed insert, µs/row | 9.91 | 9.38 | 0.928 (8/12) | 0.917 (10/12) | 0.970 (7/12) | 4.40 | 2.11 | 2.22 |

p99, on / off: plain insert 0.856 (9/12, control 0.935), update 0.911 (10/12, control 0.972), indexed insert 0.943
(9/12, control 0.956).

- **Plain inserts gain in every round.** They ran after indexed inserts that had already rotated the log five times;
  a new database gains nothing until both log files have filled, about 128 MiB of log.
- Updates and indexed inserts lean faster but are not a confirmed gain. The updates never rotated the log.
- **SQLite won all three workloads in every round.**
- Windows was not timed again. Earlier runs found no useful gain there.
