# Commit staging phase profile (Phase 13.6B, before any change)

`pinprofile batch` built with `--features pincore/staging-profile` at 703a85b, three rounds,
Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:, 97% full: write and flush times are
provisional), 100,000 preloaded 80-byte keys, 20 commits per cell. All times are per commit.

Scattered 512-key commit (median of 3 rounds):

| Phase | µs | Share of commit |
|---|---:|---:|
| B+ tree mutation (`tree_us`: descent, slot edits, splits, copy-on-first-write) | 1,545 | 8% |
| Encoding and checksumming 578 changed pages into staged images (`flush_us`) | 1,234 | 7% |
| Building WAL frames from those pages (`frames_us`) | 1,075 | 6% |
| Page reads during staging (`read_us`) | 56 | 0.3% |
| WAL append, 3.5 MB (`wal_append_us`) | 5,140 | 27% |
| WAL sync (`wal_sync_us`) | 3,929 | 21% |
| Journal (`journal_us`) | 713 | 4% |
| Publication (`publication_us`) | 2,649 | 14% |
| Commit total | 18,843 | |

Finding: a scattered commit changes about 578 pages and writes each one whole to the WAL. In-place
page editing (the Stage B plan) can remove only part of the encode cost, about 7% of the commit.
About half the commit is writing and syncing 3.5 MB of full page images. Reducing that needs
smaller WAL records, which is a WAL format change.

Columns: see `crates/pinprofile/src/batch.rs`. `tree_us` = `stage_us` − `read_us` −
`flush_us` − `alloc_us`.
