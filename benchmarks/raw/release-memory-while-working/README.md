# Releasing freed memory while writing (ADR 0031 addendum), provisional, cloud VM

Dec 27, 2026, 4-CPU cloud VM. `fix-*` is `cb1064d` (release at shutdown only), `per-*` adds the release at
most once a second after a commit on the calling thread. Where the memory went:
[investigation.md](investigation.md).

- `fix-r*`, `per-r*`: concbench at the gate's settings (`--rows 100000 --threads 1,4,8,16 --read-ops 20000
  --update-ops 200 --startup-trials 9 --cache-mib 16 --key-format 2 --row-format 3 --wal 2`), three rounds
  each, run at different times, so their durable write rates are not comparable. Highest cell 67.8 MiB and
  58.2 MiB; 16 threads mixed 67.1 and 48.0 (medians); readers at 8 threads 47.5 and 38.2. SQLite: 35.1.
- `nt-*`: `--threads 1,4,16 --update-ops 2000 --startup-trials 1`, fsync replaced by a no-op, five rounds.
  Highest cell 81.1 and 59.1 MiB. Rates, new over old (medians): 0.91-1.24, none consistent.
- `ix-*`: idxbench at the gate's 100k settings with fsync replaced by a no-op, six rounds alternating. New
  over old: reads 0.97-1.00, indexed update 0.96, indexed insert 0.99, plain insert 0.98.
