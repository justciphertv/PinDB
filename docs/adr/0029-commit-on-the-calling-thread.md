# ADR 0029. An idle database commits on the calling thread

**Status: Accepted.** The owner chose it on Dec 26, 2026 ("Commit on calling thread") from the write profile in
[write-profile-b84ea0c](../../benchmarks/raw/write-profile-b84ea0c/README.md). No file or format changes.

## Context

Every commit was handed to the commit worker thread and its outcome handed back. With the worker parked, that is
two thread wake-ups per commit: the request waited a median 12.7 µs for the worker, and the reply about as long.
On the cloud VM the hand-off was about 32 µs of a durable single-row update that SQLite finishes in 23 µs of
processor time. SQLite commits on the calling thread.

## Decision

The worker's state (the `WalTree`, the checkpoint tracker, the history limit and the sample channel) sits in a
`Mutex<Option<Coordinator>>` shared by the worker and the database handle.

- A committing thread first tries to take the lock without waiting. It commits its own request there, exactly
  as the worker commits a group of one (`serve_group`), when the worker holds nothing, no command is queued
  (an atomic count of sent and not yet received commands, checked before and after taking the lock), and no
  automatic checkpoint is due. Otherwise it queues the request as before.
- The worker takes the lock only while it serves a command, so queued commands keep their order and still form
  groups. Concurrent writers that find the lock taken queue, and the worker groups them as before.
- Checkpoints, rotations, shutdown and the one-flush commit's delayed journal record stay on the worker. A
  thread whose commit made a checkpoint due, or left a journal record waiting for the first time, wakes the
  worker. While a checkpoint is due no thread commits on its own, and the worker runs it before its next group:
  the order it would have had right after that commit.
- When the worker stops it empties the shared state, which closes the files as before.

Results, conflicts, durability and recovery are unchanged: the same code commits the request, on another
thread. `TransactionStats::caller_commits` counts commits made this way.

## Evidence

[commit-on-calling-thread](../../benchmarks/raw/commit-on-calling-thread/README.md) (cloud VM, provisional), the
new tests in `database/tests.rs` (commits on the calling thread, conflicts, threshold checkpoints with four threads
committing, the journal record a caller-made commit leaves), and `pinpower kill-cycles` in both commit modes.

## Costs

A thread that commits on its own does the commit's work, flushes included, on its own time instead of sleeping
through it. Lock contention falls back to the queue, so a busy database behaves as before.
