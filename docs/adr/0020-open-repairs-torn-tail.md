# ADR 0020. Plain open repairs an unacknowledged torn WAL tail

Status: accepted by the owner on Dec 22, 2026.

## Decision

`WalTree::open`, `Database::open` and therefore `RelationalDatabase::open` now cut off an incomplete final WAL
record, under exactly the rules `open_repairing_tail` already used: the generation header, every complete record
and the commit recorded by the journal must validate, the torn bytes must come after them, and the WAL is
truncated and synced before anything else is written. `open_repairing_tail` stays as the same call. The new
`WalTree::open_strict` and `Database::open_strict` keep the old refusal (`IncompleteTail`, no file changed).

## Why

On Linux a process killed during a commit can leave the start of a WAL record that was never acknowledged. The
commit worker writes each group with one `write` call, and the kernel can stop a buffered `write` between pages
when the process gets SIGKILL. `pinpower kill-cycles` hit this in roughly one cycle in fifteen on the cloud VM, on
both 4b77e11 and 937e1bf. In every case repair kept every acknowledged commit. Before this change a server killed
by the OOM killer or a container stop timeout would not start again with a plain open.

## Alternatives

- Keep strict open as the default and change only the harness: applications would still fail to restart after
  a kill unless they knew to call `open_repairing_tail`.
- Write each group so a kill cannot tear it: a buffered `write` larger than a page has no such guarantee, and
  the record format already tells a torn tail from damage.

## Consequences

- Opening after a kill may truncate the WAL file. `Database::cut_tail`, `RelationalDatabase::cut_tail` and
  `WalTreeOpenTimings::cut_tail` report the offset, the byte count and whether the bytes began a record of this log
  (`torn_record`), so an application can log the repair.
- `open_strict` changes no file when it refuses. It is not a read-only open: when it succeeds it recovers like
  `open`. With WAL space reuse, on by default since [ADR 0021](0021-wal-space-reuse-default.md), that includes
  cutting off bytes that carry no valid record header, because an append cut inside its header cannot be told from
  what an older log left there. To examine files without changing them, open a copy.
- The repair relies on the device honoring flushes. If it lost both the journal update and the end of the log, the
  torn record may have been acknowledged, and open cannot tell. `torn_record` is then the only sign, and with space
  reuse the loss can also look like ordinary old bytes. If the whole record is gone there is no sign at all.
- A cut inside a record the journal marked as committed, or damage inside a complete record, is still refused.
- `pinpower kill-cycles` accepts a repaired torn tail and reports `repaired_cycles`; any other strict-open failure
  still fails the run. See [PHYSICAL_DURABILITY_TESTING.md](../PHYSICAL_DURABILITY_TESTING.md).

## Amendment, Dec 26, 2026: unwritten space

A power cut can leave zeros where a file system had allocated space for an append that never reached the disk:
zeros where the next record header would start, or a record header followed by a body of zeros. Open now treats
both like a torn record when every byte from that point to the end of the file is zero, under the same rules: the
commit the journal recorded must come before it, `open_strict` still refuses with `IncompleteTail`, and the cut is
reported in `cut_tail`. A body with any written byte, or a record the journal marked as committed, is still
refused. Before this, such an end was reported as corruption, for a new database until its first rotation and for
any database with WAL space reuse off.
