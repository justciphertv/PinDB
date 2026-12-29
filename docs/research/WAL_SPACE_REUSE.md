# WAL space reuse: specification

**Status: on by default since 2026-12-23**, approved by the owner ([ADR 0021](../adr/0021-wal-space-reuse-default.md)).
`TransactionConfig::reuse_wal_space` (default `true`) and `WalTree::set_wal_space_reuse` control it; `WalTree`
used directly still leaves it off. Set the option to `false` for files that an older build must open. [Engine results](../../benchmarks/raw/wal-space-reuse/engine/README.md): on Linux
plain inserts took 19% and indexed updates 30% less time; on Windows there was no useful gain.
[At the default 64 MiB threshold](../../benchmarks/raw/wal-space-reuse/default-threshold/README.md) the Linux
gain holds (19% and 39% with record revision 1), but only after the first logs have rotated.

## Why

On Linux a plain-insert commit of 500 rows takes about 697 µs, 359 µs of it the WAL flush
([profile](../../benchmarks/raw/commit-flush-cost/README.md)). Most of that flush pays for growing the file.
In a [file-level probe](../../benchmarks/raw/wal-space-reuse/README.md), overwriting space written earlier
cut the I/O of a commit to 0.45 of today's on Linux (12/12 rounds) and 0.92 on Windows (10/12, provisional,
control 1.03). Both flushes stay.

## Proposal

Rotation stops truncating the retired WAL. The next rotation writes the new generation over it.

1. `retire` leaves the file alone. A retired file longer than the checkpoint threshold plus one maximum
   commit group is truncated to that size.
2. `prepare_successor` overwrites the header in place, without `set_len(0)`, and syncs as today.
3. Appends, both flushes, the journal and checkpoint order are unchanged.

The first generation in each file still grows, so a database that has rotated fewer than two times, or
that was just reopened (see *Opening*), gains nothing yet.

## Two hazards that truncation prevents today

**Resurrected transactions.** A group writes records A and B together. A crash tears A but leaves B whole.
Recovery ends the log before A. A later commit writes a record the same length as A, with the same frame
count, and B again sits at the right offset with the right epoch, LSN and sequence. After another crash,
recovery would replay B, which was never acknowledged and was built on state that no longer exists.
*Rule:* recovery always truncates at the end of the log and syncs before the first append.

**Forged records.** Old log bytes contain page images, and those contain values chosen by applications. A
value could hold bytes that form a valid record for a later epoch. Epochs and positions are predictable and
CRC32C has no key. If those bytes sit exactly where the log ends, recovery would replay them.
*Rule:* each generation gets a salt that did not exist when the old bytes were written.

## Format

WAL generation header, version 2, 68 bytes, little-endian:

| Offset | Bytes | Field |
|---:|---:|---|
| 0 | 48 | As version 1, with version `2` |
| 48 | 16 | Salt from the operating system's random source, new for every generation |
| 64 | 4 | CRC32C of bytes 0–63 |

In a version 2 generation, every record checksum (batch header, commit marker, checkpoint record) starts
with salt bytes before the record bytes: header and checkpoint checksums use bytes 0–7, commit markers use
bytes 8–15. Record layouts and lengths do not change. Page checksums do not change. If no random bytes are
available, rotation fails before activation; it never falls back to a fixed salt.

The salt comes from `getrandom`, which calls the documented random source of each system: `getrandom(2)` on
Linux and `ProcessPrng` on Windows. See [ADR 0018](../adr/0018-os-random-source.md). The first prototype
hashed constants under the standard library's `RandomState` keys, whose seeding is not a documented guarantee.
Only the way the bytes are drawn changed, so files written by it stay valid.

The journal must name the salt as well as the epoch, so that a header from another history of the same
database is rejected. This adds 16 bytes to the journal's generation fields, distinguished by payload length
as the existing extension is. A zero salt is invalid.

## Finding the end of the log

Only for version 2 generations. At the offset after the last good record:

| Bytes found | Meaning |
|---|---|
| End of file | End of log |
| Header checksum fails | End of log |
| Valid header, exact next position, body or marker fails | Torn record: cut off by `open`, `IncompleteTail` from `open_strict` |
| Valid header, any other position | Corruption |
| Valid record | Continue |

The journal check does not change: the exact batch it names must be in the accepted prefix, or open fails
and no file is modified. Damage to an acknowledged commit is therefore still detected.

What gets weaker: damage to a complete but **unacknowledged** record past the journal's boundary is reported
as corruption today and would now look like the end of the log or a torn record. No acknowledged commit is
affected. A lost checkpoint record at the end only means more replay, because the tree was synced first.

## Opening

After all current checks pass, open truncates the active file at the end of the log and syncs, before the
journal advances or the tree is written. That gives up the active file's spare space until it is next
reused. Keeping it would require proving that no record of the current generation lies beyond the end.

In a version 2 generation every open, `open_strict` included, trims bytes after a clean end of log. `open` also
cuts off a torn record that was never acknowledged ([ADR 0020](../adr/0020-open-repairs-torn-tail.md));
`open_strict` refuses one with `IncompleteTail` and changes no file. An append cut inside its header cannot be
told from old bytes, so it counts as a clean end, while in a version 1 generation `open_strict` refuses that case
too. `WalTreeOpenTimings::cut_tail` reports what was removed, with `torn_record` false for bytes that carry no
valid record header.

A clean shutdown makes the same cut before it writes the clean-close record, so the next open finds nothing to
trim and can take the fast path ([CLEAN_CLOSE_RECORD.md](CLEAN_CLOSE_RECORD.md)).

## Compatibility

- This build reads both header versions. Version 1 generations keep today's rules exactly.
- Existing files are not rewritten. With the option on, which is the default, the next rotation creates a
  version 2 generation. Until then an existing database stays readable by older builds.
- Older builds stop at open because the journal record is longer than they know, and change nothing. They
  report corruption rather than an unsupported version. Checked with a build of 252e785.
- Downgrade: turn the option off, rotate, **commit at least once**, and shut down. The rotation alone is not
  enough: the journal's other slot still names the salted generation until the next commit replaces it, and
  older builds reject either slot.

## Costs

- No benefit until both alternating log files have been filled once, about 128 MiB of log by default.
- Up to two full log files stay on disk, about 128 MiB at the default threshold, instead of one.
- Deleted data stays readable in the retired log until it is overwritten. An option to truncate must remain.
- Open reads each record checksum of a version 2 generation twice, and each commit computes it twice.
- Copy-on-write filesystems probably gain nothing.

## Alternative: write zeros ahead

Zeroing 1 MiB ahead as the log grows needs no salt, because no old bytes are ever exposed, and helps from
the first commit. It still needs the truncation and end-of-log rules. The probe gave 0.51 on Linux, but every
log byte is written twice, p99 rose from 762 to 1,273 µs, and Windows gained nothing. Reuse is preferred.

Reuse only starts after the first rotation, though, and the first generation still grows. Since Dec 28, 2026
the active file is also written ahead with zeros on Linux, 4 MiB at a time, for that first pass and for any
growth past the retired log ([ADR 0032](../adr/0032-wal-written-ahead-with-zeros.md)).

## Qualification

Items 1 to 4 and 7 are covered, item 7 at both 8 and 64 MiB checkpoints. Item 4 models an interrupted
truncation as a file of any length between the old and new ones. Item 5 covers downgrade, mixed record
revisions and rejection by an older build; version 1 fixtures run only with the option off. Item 6
is covered by 329 million fuzz cases and 3,223 kill cycles with reuse on, without a lost acknowledged commit;
[details](../../benchmarks/raw/wal-space-reuse/qualification/README.md).

1. Crash matrix with old-generation bytes behind the log: cuts at every header byte, each frame boundary and
   the marker, for WAL revisions 1 and 2, groups, checkpoint records and both rotation directions.
2. One test per hazard above, each shown to fail when its rule is disabled.
3. Every acknowledged commit damaged in turn: open must fail and leave the files unchanged.
4. Interrupted rotation at each step, interrupted truncation at open, and repeated recovery.
5. Version 1 fixtures, mixed versions, downgrade, and rejection by an older build.
6. A fuzz target for stale bytes, and `pinpower kill-cycles` on Windows and Linux.
7. Paired engine benchmarks on both systems, over enough commits to reuse both files, including p99.

Physical power loss is **not tested** for today's log or for this design.
