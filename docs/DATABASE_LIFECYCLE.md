# PinDB database lifecycle

`Database` and `RelationalDatabase` are cloneable handles. Each read or write transaction
also holds a reference to the shared coordinator. Dropping public handles leaves active
transactions usable. Dropping a write transaction abandons its private overlay. Dropping a
read snapshot releases its history pin. Lending row cursors borrow their transaction, so
Rust requires the cursor to end before the transaction that backs it.

Dropping the last handle or transaction closes command admission and wakes the coordinator.
The coordinator owns the files, drains accepted commands and releases its files as it exits.
Ordinary drop returns before that exit can be observed. Use `shutdown()` to wait before
reopening, deleting or moving the files. `shutdown()` consumes its handle and returns
`InUse` while another handle or transaction owns a reference. Failed relational initialization
waits for the coordinator before returning the initialization error so the files can be reopened.

Commit acknowledgment follows WAL persistence, recovery-boundary persistence, and publication.
Worker shutdown adds no durability step to an acknowledged commit. A checkpoint or WAL rotation
is still a FIFO maintenance command. A snapshot opened before either operation retains its
historical view.

Since Phase 13.6A the commit worker checkpoints and rotates the WAL on its own once 64 MiB of
WAL has accumulated since the last checkpoint, and `shutdown()` checkpoints before joining, so a
reopen after a graceful shutdown replays nothing. `TransactionConfig::checkpoint` changes the
thresholds; `CheckpointPolicy::MANUAL` restores the earlier behaviour, in which committed
batches stay in the WAL until the application calls `checkpoint()` and every open replays them
(Phase 13.5: about 0.5–1 ms per 50-update batch on NVMe). See
[CHECKPOINT_ARCHITECTURE.md](CHECKPOINT_ARCHITECTURE.md). Every open still scans every page
slot and validates the whole tree, so a clean open grows linearly with the file (373 ms at 1M
rows, 3.4 s at 10M on Windows NVMe). [Startup profile](../benchmarks/raw/startup-memory/)

## Windows process-exit regression

PinDB previously joined the coordinator in `Shared::drop`. During Windows process exit the OS
can terminate the worker before running the exiting thread's TLS destructors. A database held
in TLS then entered Rust's `JoinHandle::join` with no worker result. The then-pinned Rust 1.98.1
runtime reported `threads should not terminate unexpectedly` and aborted because the panic
occurred inside a TLS destructor. The failure reproduces with a database handle alone.
[Windows process exit](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-exitprocess) ·
[Rust TLS platform behavior](https://doc.rust-lang.org/std/thread/struct.LocalKey.html#platform-specific-behavior)

The coordinator parks outside the bounded command channel. Sending a request or closing
admission unparks it. This keeps the channel's blocking receive registration out of the
destruction path. Only explicit shutdown joins. The SQL fuzz harness closes each generation
through the normal API and also closes the final generation on exit.

The Windows regression starts a child process, commits relational rows, stores the last
handle in TLS, and exits. The parent checks the status and reopens the files to verify the
acknowledged rows. A second test varies handle drop order, leaves transactions alive after
the last public handle, exercises conflict and maintenance, and verifies release and recovery.

[Separate SQL execution watchdog investigation and device timing](FUZZING_REPORT.md)
