# WAL v1 historical fixtures

Written by the pre-WAL-v2 build at commit `9f2e8fe` (Phase 13.6B), with a throwaway generator
that is not part of the repository. Each directory is a closed database: tree, WAL, recovery
journal (`db.wal.boundary`) and an empty alternate WAL.

- `plain/`: revision-1 batches only.
- `pnwd/`: revision-1 batches plus the experimental `PNWD` single-page delta records
  (ADR 0005).

Workload, identical in both: 24 single-key inserts of `k0`..`k23` (250 bytes of the key byte),
a checkpoint, one batch that rewrites `k0`..`k5` to 1,800 bytes of `0xee` and deletes
`k18`..`k20`, then five revisions of `kz` (40 bytes of 0..4). The WAL keeps every batch after
the checkpoint, so opening replays them. Database id `[0x5a; 16]`, epoch 3, first LSN 5,
first commit sequence 2, 64 pages.

`tests/wal_v1_fixtures.rs` opens copies of these files with the current build, checks the
contents, keeps writing with WAL v2 and reopens. Never modify these files.
