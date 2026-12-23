# Checkpoint architecture

Phase 13.6A. Covers when PinDB checkpoints, how that bounds WAL growth, and what it does and
does not guarantee. WAL record formats are in [WAL_ARCHITECTURE.md](WAL_ARCHITECTURE.md); handle
and worker lifetime in [DATABASE_LIFECYCLE.md](DATABASE_LIFECYCLE.md).

## Operations (unchanged)

- **Checkpoint** syncs the tree file, then appends and syncs a checkpoint record naming the last
  published commit. Reopen replays only batches after it, but still reads the whole active WAL
  generation to validate it.
- **Rotation** checkpoints, prepares the alternate WAL as the next generation, selects it in the
  recovery journal, switches to it and truncates the old file. This is what actually bounds the
  WAL on disk. Trees bound with the legacy single-WAL binding cannot rotate.
  With `reuse_wal_space`, on by default for `Database`, the old file is kept and the next generation is
  written over it; see [WAL_SPACE_REUSE.md](research/WAL_SPACE_REUSE.md).
- Both run on the commit worker as FIFO barriers between commit groups, so they never overlap a
  commit. Snapshots are unaffected: they read before-images in memory and the tree file, never
  the WAL, so active and long-lived readers keep their views through both operations.

## Policy (new)

`TransactionConfig::checkpoint: CheckpointPolicy`:

| Field | Default | Meaning |
|---|---|---|
| `wal_bytes` | `Some(64 MiB)` | WAL bytes appended since the last checkpoint that trigger one |
| `commits` | `None` | committed transactions since the last checkpoint that trigger one |
| `on_shutdown` | `true` | `shutdown()` checkpoints and rotates before joining the worker |

`CheckpointPolicy::MANUAL` restores the pre-13.6 behaviour (no automatic or shutdown
checkpoints). A zero threshold is rejected with `DatabaseError::InvalidCheckpointPolicy`.

After each commit group the worker updates its counts. When a threshold is reached and no other
command is already waiting behind the group, it rotates (or only checkpoints without an
alternate WAL) and resets the counts. Explicit `checkpoint()`/`rotate_wal()` calls reset them
too. `Database::stats().checkpoint` reports automatic and manual counts, failures, WAL bytes
since the last checkpoint, the active generation's size and commits since the last checkpoint.
The worker updates these after replying to a commit group and after the checkpoint it triggers,
so a read made right after a commit returns can trail it.

## Guarantees

- **Bounded WAL:** the active generation holds at most the byte threshold plus one commit group
  (a group is capped by the per-commit page limit). The alternate file is truncated on rotation.
- **Backpressure:** maintenance is synchronous on the worker, so writers that arrive during it
  queue behind it. There is no separate hard limit; the queue bound (`max_pending_writes`)
  applies as before.
- **Durability unchanged:** a commit is acknowledged before any checkpoint it triggers.
  Checkpoints never acknowledge anything and never remove a barrier from the commit path.
- **Failures are not silent:** a failed automatic checkpoint is counted in
  `CheckpointStats::failures` and closes the database exactly like a failed manual checkpoint,
  because tree sync or a journal change may have left the files uncertain. Every later call
  returns `Closed`; reopen recovers from the WAL. The commit that triggered it stays
  acknowledged and durable. A failed shutdown checkpoint is returned by `shutdown()` after the
  worker is joined.
- **Graceful shutdown leaves no replay work:** reopen after `shutdown()` replays 0 batches.

## Tests

In `crates/pincore/src/database/tests.rs`: zero thresholds rejected; commit threshold rotates
and a crash after rotation replays only the later commits; byte threshold keeps the WAL bounded
over 600 commits; shutdown checkpoint leaves zero replay over repeated open/write/close cycles
(and the manual policy accumulates replay, as before); automatic rotation under four writers
with four readers scanning a long-lived snapshot; injected automatic-checkpoint failure closes
the database without losing acknowledged commits; injected shutdown-checkpoint failure is
returned and recovers. The existing rotation crash matrix in `wal_tree` covers interruption
inside a rotation.

Added in the qualification step:

- **Storage exhaustion at every step.** A test-only fault hook in `WalTree` makes one step of a
  checkpoint or rotation fail with `StorageFull`: tree sync, checkpoint record, successor WAL
  preparation, journal activation, or retiring the old WAL. For each step, an automatic
  rotation and a shutdown checkpoint both fail, are counted in `stats().checkpoint.failures`,
  close the database, and a reopen recovers every acknowledged commit with a valid tree.
- **Repeated recovery.** Three cycles of write → failed automatic checkpoint → reopen, each
  overwriting keys from the cycle before; each reopen recovers everything acknowledged so far,
  and reopening twice gives the same state.
- **Process termination.** `pinpower kill-cycles --checkpoint-mib 1` kills the writer process
  at random points while it checkpoints about 13 times per second (51 automatic checkpoints in
  a 4-second run). 25 cycles on Windows NVMe: every acknowledged commit present, no torn
  transaction, and the relational index matches its rows after every recovery.

## Measured foreground cost

`pinprofile checkpoint`: 100,000 rows, writers committing one 100-byte update each, 2 readers,
policies `manual` and 16/32/64/128/256 MiB, 1–64 writers, median of 3 rounds, Windows NVMe.
**Provisional:** C: had 3% free space (32–36 GB of 953 GB), below the 15–20% required for
definitive write numbers. Raw data: `benchmarks/raw/checkpoint-policy/`.

| Writers | Manual tx/s | 64 MiB tx/s | Manual commit p99 | 64 MiB commit p99 | 16 MiB commit p99 |
|---:|---:|---:|---:|---:|---:|
| 1 | 654 | 637 | 2.6 ms | 3.5 ms | 2.9 ms |
| 8 | 2,758 | 2,745 | 6.5 ms | 7.2 ms | 6.2 ms |
| 16 | 5,951 | 5,254 | 6.8 ms | 8.5 ms | 20.9 ms |
| 32 | 6,411 | 5,684 | 13.2 ms | 17.6 ms | 65.6 ms |
| 64 | 6,537 | 5,844 | 26.1 ms | 61.7 ms | 83.1 ms |

- Each automatic checkpoint takes 60–140 ms here, and every writer waits for it. With the
  default 64 MiB threshold that costs up to 11% throughput and raises commit p99 at 64 writers
  from 26 to 62 ms. Small thresholds make it worse: 16 MiB at 32 writers raises p99 fivefold.
- In exchange, the WAL stays at the threshold (manual grew to 516 MB in a 10-second run) and
  recovery time stays roughly constant instead of growing with the WAL.
- Reads continue during checkpoints; read throughput fell 0–15% in most cells.

The default stays 64 MiB: it bounds WAL growth and replay time with the smallest foreground
cost of the thresholds measured. The p99 cost under many writers is a real limitation.

## Not done yet

- **Background checkpointing.** Maintenance blocks writers for a tree sync plus a WAL sync,
  measured above at 60–140 ms per checkpoint. Removing that pause needs the tree file sync to
  run while new commits append to the next generation. That is a design change to rotation and
  is not started.
- **Definitive numbers** need a drive with 15–20% free space; the table above is provisional.
- **Physical power loss** during a checkpoint is not tested; process kills are not a substitute.
