# ADR 0032. The active WAL file is extended with zeros ahead of the log

**Status: Accepted.** The owner chose it on Dec 28, 2026 ("Allocate log space ahead"), as their OK to change
what the WAL file holds past the end of the log. No record or header format changes. Measurements:
[wal-write-ahead](../../benchmarks/raw/wal-write-ahead/README.md).

## Context

In the release benchmarks the first WAL generation only grows: the 64 MiB checkpoint is never reached, and
the first generation in each file is unsalted, so [WAL space reuse](0021-wal-space-reuse-default.md) never
starts. On the cloud VM's ext4 a flush of a file that grew costs 108-178 µs, against 37-73 µs for a flush
of bytes written over space the file already held (C probe, `benchmarks/raw/wal-write-ahead`; 280-360 against
80-110 µs on Dec 28, when the VM's system calls were slower). Each commit
pays that once for the WAL; the recovery journal is rewritten in place and is already cheap.

## Decision

On Linux, when an append would end past the file's length, `WalFile` first writes zeros from the end of the
file to 4 MiB past the end of the record, then writes the record over them. The zeros are flushed with the
record. If the zeros cannot be written the log stops writing ahead and the append goes on as before. Other
platforms do not write ahead: an earlier probe gained nothing on Windows, and macOS is unmeasured. `pincore`'s
own unit tests turn it on only where they test it.

The file can now hold zeros past the log, so the scanner's end-of-log rules become:

1. Zeros from a record boundary to the end of the file hold no record. Both opens end the log there, cut
   nothing and report no cut. An append that never wrote a byte was never acknowledged.
2. A record that fails to decode, whose last bytes and everything after it to the end of the file are zeros,
   is an append torn after writing only the rest. It is judged as the short record it would have been in a
   file that ended at its last written byte: a written header prefix must still validate, the strict open
   refuses it as `IncompleteTail`, and the plain open cuts it under [ADR 0020](0020-open-repairs-torn-tail.md)
   only if the journal does not name it.
3. A record whose own last byte was written and that fails its checksum is damage, as before.

A clean close cuts the zeros (`trim_old_bytes`, already used for space reuse), so the clean open after it
reads nothing past the log. After a crash they stay and later appends write over them.

## Alternatives

- `fallocate` reserves space without writing it, but a write into reserved space still changes the file's
  extent map at the flush; it gave part of the gain and needs another `unsafe` call.
- A lower default checkpoint (8 MiB) made durable updates as fast, by reaching space reuse sooner, but did
  not help inserts and makes every database checkpoint eight times as often.
- Writing zeros 1 MiB ahead: smaller pauses, but durable updates were slower in 12 of 14 rounds.

## Consequences

- Durable 1-row updates went from 302 to 166 µs (SQLite 207) and 500-row plain inserts from 1,623 to 1,315
  ns per row (SQLite 1,354), faster in 20 of 20 rounds each; indexed inserts 4% faster in 12 of 20, reads level.
- Every byte of the first generation is written twice, once as zeros. The commit that extends the file also
  flushes 4 MiB of zeros, so the slowest of 20 indexed insert batches rose from 5.4 to 9.7 ms.
- A WAL file can be up to 4 MiB longer than its log while a database is open or after a crash.
- Rule 2 also applies to a file that was not written ahead: a final record whose last bytes are zeros, at the
  end of a file that grew, is now a torn tail rather than damage. A record whose flush completed decodes, so
  rule 2 cuts only an append that was interrupted, unless the device lost flushed bytes (ADR 0020), and never
  a record the journal names.
- An append whose later bytes reached the disk before its earlier ones still reads as damage, as it did
  in a growing file. Physical power loss is not tested.

## Addendum: any damage to the final record after the recorded commit (Dec 29, 2026)

Finding 42 of an external review: a database could still refuse to open when part of its last, unacknowledged
record reached the disk in another shape than a prefix, for example a later sector before an earlier one. A fourth
rule now covers it, in an unsalted generation:

4. A record that fails to decode after the last commit the recovery journal recorded, with nothing but zeros
   after it, or whose header fails to decode, is the final append and is judged as a torn tail like rule 2. A
   damaged record before that commit, or one with more bytes after it, is still refused.

With the two-flush commit nothing after the recorded commit was acknowledged. With the one-flush commit
(ADR 0028) it can be, on a device that loses flushed data; ADR 0028's correction describes that case.
