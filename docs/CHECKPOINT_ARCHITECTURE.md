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

## Not done yet

- **Background checkpointing.** Maintenance blocks writers for a tree sync plus a WAL sync. Its
  cost under sustained load (commit p99 spikes) has not been measured; a background design would
  need the tree file sync to run while new commits append to the next generation.
- **Process termination during an automatic checkpoint** under `pinpower`, storage exhaustion
  during checkpoint, and cancellation. Recovery after a partial checkpoint is covered only by
  the existing modeled crash matrix.
- **Default thresholds** are a starting point, not tuned: 64 MiB has not been measured against
  replay time or foreground commit latency.
