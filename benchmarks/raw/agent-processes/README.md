# Many agent processes writing to one database (provisional, cloud VM)

Question: if a local service owned the database so that many processes could write to it, would PinDB beat SQLite
(a) shared directly by those processes and (b) behind the same service? Throwaway harness, not part of the workspace.

PinDB `4c8d233`, SQLite 3.55.0 (amalgamation bundled in the `libsqlite3-sys` 0.41.0 crate), four rounds with the arm
order rotated and reversed in even rounds, one arm at a time. 4-CPU cloud VM, virtual disk: **provisional**. Durable
commits here take under 0.1 ms, so flushes are far cheaper than on the project's Windows NVMe drive and these ratios
must not be carried over to real hardware. Clients oversubscribe the CPUs from 8 agents up.

- `sqlite-direct`: every agent opens the file; WAL, `synchronous=FULL`, `BEGIN IMMEDIATE`, 60 s busy timeout.
- `sqlite-naive`: the same file settings, 5 s timeout, deferred transaction that reads first and does not retry.
- `sqlite-service`: one writer thread commits all waiting requests together (a savepoint each); reader per client.
- `pindb-service`: key format 2, row format 3, WAL 2. `pindb-defaults`: default formats. One session per client.

Both services use the same Unix socket protocol. 64 MiB cache in total per arm, 8 KiB pages, checkpoints near 64 MiB,
WAL file kept on close. A write inserts a 1 KB message and updates its session row in one durable transaction.
`sat` writes flat out; `paced` waits 50 to 150 ms between writes and reads the latest 20 messages; `hot` is `sat` with
every agent also updating one shared row; `bulk` is 8 paced agents beside an indexer inserting 2,000 rows a time.

Median writes per second:

| Cell | sqlite-direct | sqlite-service | pindb-service | pindb-defaults |
|---|---:|---:|---:|---:|
| sat, 1 | 9,856 | 4,269 | 2,011 | 1,708 |
| sat, 4 | 9,142 | 9,191 | 4,342 | 5,223 |
| sat, 8 | 7,916 | 10,911 | 7,150 | 7,027 |
| sat, 16 | 7,173 | 12,042 | 9,479 | 7,591 |
| sat, 32 | 6,129 | 14,069 | 11,193 | 8,866 |
| hot, 8 | 7,018 | 8,606 | 2,146 | 2,289 |

- SQLite behind the service won every saturated cell in every round against both PinDB arms.
- `sqlite-direct` starved agents: with 4 or more, at least one agent got a single write while the others ran, and the
  longest wait was about the length of the run (4.0 to 5.7 s). Paced, its longest wait was 80 ms and nothing failed.
- PinDB's p99 at 32 saturated agents was lower than `sqlite-service` (5.1 against 8.3 ms); its maximum was not.
- The shared row cost PinDB about 60,000 conflict retries per cell. The harness retries at once, without backoff; a
  service that queued such writers would do better.
- `sqlite-naive` had writes refused at every agent count above one, including the paced cells (median 420 refusals at 32).
- After each cell, row counts, per-agent counts and each engine's index checks matched the acknowledged writes. In
  `crash`, the service was killed with SIGKILL: no acknowledged write was lost in 12 kills. This is process
  termination only, not OS crash or power loss.

Reproduce: `SQLITE_AMALGAMATION=<dir> cargo build --release` in `harness/`, then `run.sh <binary> <work> <out> 4`.
