# ADR 0025. The commit thread starts with the first command

Status: accepted (Dec 24, 2026).

## Decision

`Database` used to start its coordinator thread (`pincore-transactions`) inside every open. It now keeps the
coordinator's state (the `WalTree`, the command queue's receiving end and its settings) until the first command that
needs the thread: a commit, checkpoint, WAL rotation or verify. That command starts the thread, and from then on
everything is as before.

- Reads never touch the coordinator, so a database that is only read never starts the thread.
- A shutdown that finds the thread never started runs the coordinator's shutdown on the calling thread: the final
  checkpoint (when the policy asks for one), the clean-close record, and releasing the files. It is the same code the
  thread would have run, fed the same `Final` command.
- Dropping a `Database` without `shutdown` drops the unstarted state on the dropping thread, which is what the thread
  did when its queue closed.
- The checkpoint counters that the thread publishes when it starts are published at open, so `stats` reads the same
  values before and after the first command.
- If the thread cannot be started, that first command fails and the coordinator's state is lost with it; every later
  command fails as closed. Before, the same failure failed the open.

No file or log format changes, and durability is unchanged: every commit still goes through the coordinator.

## Why

Starting a thread costs about 21 µs on the cloud VM, more than half of what was left of a clean open, and the thread's
start-up overlapped the first query. Opening to the first row went from 136 to 80 µs (SQLite 80 µs, cloud VM,
provisional; [raw results](../../benchmarks/raw/lazy-coordinator/README.md)).
