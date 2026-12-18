# Automatic checkpoint qualification (Phase 13.6A)

- `r1.csv`–`r3.csv`: `pinprofile checkpoint`, three rounds, Windows 11, i9-9900K, Intel
  SSDPEKNW010T8 NVMe (C:), 100,000 rows, 10 s per cell, 2 readers. Script: `run.sh`.
- `kill-cycles.txt`: `pinpower kill-cycles --cycles 25 --writers 8 --checkpoint-mib 1`, same
  machine, PASS. A 4-second uninterrupted run with the same options made 51 automatic
  checkpoints, so kills land inside checkpoints and rotations.
- `df-start.txt`, `df-end.txt`: free space. C: was 97% full (32–36 GB free), so every write
  and flush number here is **provisional**.

Summary and interpretation: `docs/CHECKPOINT_ARCHITECTURE.md`, "Measured foreground cost".
