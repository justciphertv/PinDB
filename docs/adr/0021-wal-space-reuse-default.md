# ADR 0021. WAL space reuse is on by default

Status: accepted by the owner on Dec 22, 2026 (America/Chicago).

## Decision

`TransactionConfig::default()` now sets `reuse_wal_space: true`, so every `Database` and `RelationalDatabase`
writes each new WAL generation over the retired log instead of truncating it. Both flushes of a durable commit
stay. `WalTree` used on its own still leaves reuse off unless `set_wal_space_reuse` is called. The benchmark
tools follow the new default: `idxbench --wal-reuse` defaults to 1, `PINPROFILE_WAL_REUSE` to 1, and `pinpower`
turns reuse on unless `--no-wal-reuse` is given.

## Why

Growing the log file is most of the commit flush on Linux. With reuse on, a durable indexed update on the cloud
VM took 302 µs at the median instead of 476 µs, with the same two flushes
([raw results](../../benchmarks/raw/crc-interleave/README.md)). The design, its format and its qualification
are in [WAL_SPACE_REUSE.md](../research/WAL_SPACE_REUSE.md): items 1 to 7 are covered, including 329 million
fuzz cases and 3,223 kill cycles without a lost acknowledged commit.

## Consequences

- After a database's first rotation with reuse on, builds older than the option stop at open without changing
  anything. Before that rotation the files are unchanged. To go back, follow the downgrade steps in
  WAL_SPACE_REUSE.md (turn the option off, rotate, commit at least once, shut down).
- Up to two full logs stay on disk, about 128 MiB at the default 64 MiB threshold, instead of one.
- Deleted data stays readable in the retired log until it is overwritten. Setting the option to `false` keeps
  today's truncation.
- The gain starts only once both log files have been filled once.
- Each record checksum of a salted generation is computed twice on commit and read twice on open.
- A clean shutdown cuts the old bytes behind the active log, so the clean-close fast open still applies
  (commit 40de5ed).
- Physical power loss is not tested for this design, as for the log before it.
- Windows showed no useful gain in the earlier engine runs; it is on there too, for one behaviour everywhere.
