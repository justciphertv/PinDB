# WAL representation prototype (Phase 13.6B, 2026-12-18)

Isolated prototype; nothing here is used by the engine. Analysis:
[HYBRID_WAL_ARCHITECTURE.md](../../../docs/research/HYBRID_WAL_ARCHITECTURE.md).

## How it was measured

`pinprofile walproto` (`crates/pinprofile/src/walproto.rs`) loads a tree through the production
engine with `CheckpointPolicy::MANUAL`, runs 40 measured commits, shuts down, then streams the
production full-page WAL back and re-encodes every measured frame as a compact image, a byte
delta and slot operations. Every encoding is replayed and compared byte for byte with the logged
image; any mismatch fails the run (slot operations that replay to different bytes are counted,
not used). Columns are documented at the top of the source file. `hybrid` lists
`rule@N=bytes_per_commit/compact_frames_used` for checkpoints simulated every N commits.

- Host: Windows 11, i9-9900K, 24 GB RAM. Scratch for the prototype runs: D: (Seagate
  ST12000DM0007 USB HDD, NTFS, 41% used); only byte counts and CPU times come from those runs.
- `appendsync-nvme-*.csv`: append-and-fsync of one buffer of each size, 40 rounds after 5 warm-up
  rounds, three runs, on C: (Intel SSDPEKNW010T8 NVMe, NTFS, 98% full: **provisional**).
- `compress-100k.csv`: zlib (deflate level 1 and 6) per compact frame in Python 3, from frames
  dumped by a separate run (`PINPROFILE_DUMP`) of five workloads; same byte counts as the main
  run.
- `sqlite/walbytes-100k.csv`: SQLite 3.40.1 (Python's bundled build), journal_mode=WAL,
  synchronous=FULL, page_size=8192, wal_autocheckpoint=0, the same workloads and SQL schema.

## Files

| File | Content |
|---|---|
| `walproto-100k.csv` / `.log` | All eleven workloads, 100k rows (binary built with the word-wise encoder) |
| `walproto-1m-raw.csv` / `.log` | The nine raw key-value workloads at 1M rows (earlier binary, same byte encodings; no word-wise column). The log ends with the SQL workload failing: an 800-row load commit exceeded the 1,024-page WAL batch limit; later runs load in 200-row commits |
| `compress-100k.csv` | Compression ratios and times |
| `appendsync-nvme-{1,2,3}.csv` | Append + sync time by WAL bytes per commit |
| `sqlite/` | SQLite WAL bytes per commit and its script |
| `run.sh`, `run2.sh`, `compress.py`, `appendsync.py` | Scripts as run |
| `disk.txt` | Free space at the start |

## Not measured

- **SQL workloads at 1M rows and anything at 10M rows.** The 1M SQL load writes a 15 GB WAL under
  `MANUAL` (5,000 load commits); the first attempt read it whole into memory, grew the Windows
  page file on C: and was stopped. The reader now streams the WAL, but the rerun was stopped by a
  free-space watchdog when C: fell below 10 GB from causes outside the prototype, and was not
  repeated.
- SQLite at 1M rows (stopped with the above).
- End-to-end commit latency with a v2 WAL: that needs integration, which awaits owner approval.
