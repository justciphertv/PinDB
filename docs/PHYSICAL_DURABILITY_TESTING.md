# Physical durability qualification

Status (2026-12-16): the qualification package below is ready. **No physical
power-interruption run has been done.** PinDB's durable-commit guarantees are qualified
against process termination and simulated storage failures only. The experimental
`windows-direct-journal` commit path stays opt-in until the physical procedure in this
document passes on the hardware it will ship on.

## 1. What each failure method can establish

| Method | How it is produced | What it can establish | What it cannot establish |
|---|---|---|---|
| Process termination | `pinpower kill-cycles` kills the writer process (`TerminateProcess` / `SIGKILL`) at random moments | Crash consistency against process death: no acknowledged commit lost, no torn transaction, strict reopen or repair of only a torn final record, stable repeated recovery. The OS page cache survives, so every page that `write` copied is kept; on Linux a kill can stop one `write` part way, so an unacknowledged group can be left torn. | Anything about flushes. A build that never called `fsync` would also pass. |
| Operating-system crash | Kernel panic or forced reset on a disposable machine while `pinpower run` is writing (`echo c > /proc/sysrq-trigger` on Linux, a bug-check tool on Windows), then `pinpower verify` | That data PinDB flushed reached the layer below the OS; that unflushed OS-cached writes may be lost without breaking recovery. | Device-level behavior: the drive's own volatile cache is untouched by an OS crash. |
| Simulated storage failure | `crates/pincore/src/wal_tree/crash_matrix.rs` and the fault-injection tests: crash images built from real synced runs, with torn page writes, torn journal slots, torn WAL records, lost journal writes, interrupted checkpoint and WAL rotation | Recovery logic is correct for every modeled cut point and torn-write shape, deterministically and in CI. | Whether a real device produces only the modeled shapes, or acknowledges a flush it has not persisted. |
| Physical power interruption | Removing power from the storage device (and host) under load, per section 4 | Whether the *device* honors the flush and write-through barriers PinDB depends on. This is the only method that tests the assumption `fsync`/`FlushFileBuffers`/`FILE_FLAG_WRITE_THROUGH` returned ⇒ data is persistent. | Other devices, firmware versions, controllers or USB bridges than the one tested. |

Two further points:

* A VM whose virtual disk is backed by a host page cache, or a USB bridge, can acknowledge a
  flush that only reached volatile memory. Phase 12H measured exactly this on the USB HDD
  (`benchmarks/raw/single-flush-commit/`): a write-through journal slot completed in 0.5 ms
  while the drive's next real flush took 33–41 ms. Such a stack can fail physical testing
  while every other method passes.
* The cloud VM used for Linux testing (boxd) cannot qualify barriers: its disk is virtual.

## 2. The harness: `crates/pinpower`

`pinpower` is a standalone binary that depends only on `pincore`.

```text
pinpower init          --db DIR
pinpower run           --db DIR (--ledger FILE | --ledger-tcp HOST:PORT) [--writers N] [--seconds S]
pinpower verify        --db DIR --ledger FILE [--cycles K]
pinpower ledger-server --listen ADDR --ledger FILE
pinpower kill-cycles   --db DIR --ledger FILE [--cycles N] [--writers N] [--min-ms MS] [--max-ms MS] [--seed S]
                      [--wal v1|v2] [--checkpoint-mib MIB]
```

Build the buffered (default) journal with `cargo build --release -p pinpower`. Build the
experimental direct journal with `cargo build --release -p pinpower --features
windows-direct-journal` (Windows only; on other systems the feature changes nothing). Every
command prints `journal=buffered` or `journal=direct` so a log cannot be attributed to the
wrong build.

### Deterministic transactions

Writer `w` commits transactions `seq = 1, 2, 3, ...` in order. Transaction `(w, seq)` inserts a
`txlog(writer, seq, a, b, payload)` row (200-byte BLOB) and upserts the writer's
`heads(writer, last_seq, total)` row in one transaction. Every value is a pure function of
`(w, seq)`. A writer resumes after its committed head, so `run` can be restarted after any
failure.

### Acknowledgment ledger

Before a commit starts, `run` records `I w seq` (intent). After `commit` returns success it
records `A w seq` (acknowledged). Each record is durable before the writer continues: the file
sink calls `sync_data`; the TCP sink waits for the server's `ok`, which the server sends only
after its own `sync_data`.

The ledger must not share fate with the device under test:

* `--ledger FILE` refuses a file on the same device as the database (compares `st_dev` on
  Unix, the volume prefix on Windows) unless `--allow-same-device` is given. That flag is
  for process-termination tests only.
* For physical power interruption of the whole machine, use `pinpower ledger-server` on a
  second machine and `--ledger-tcp`. A local second disk loses power together with the
  device under test and is not independent.

A final ledger line without a newline is ignored (the ledger's own writer may have been cut
mid-line); any other malformed line fails verification.

### Verification

`pinpower verify` reports `key=value` lines and `verdict=PASS|FAIL`:

1. **WAL and journal**: `WalTree::open_strict` validates the whole WAL and the
   recovery journal against the database identity and replays batches after the last
   checkpoint. A strict rejection is reported (`storage.open=strict-rejected`), then
   `WalTree::open` is tried; it repairs only an incomplete final record that is provably
   unacknowledged (`storage.open=tail-repaired`). Unrecoverable storage fails.
2. **Database integrity**: `WalTree::validate` walks every reachable page: decoding, key order,
   separator bounds, uniform leaf depth, no page reachable twice, sibling chain order, root
   entry count.
3. **Transaction consistency** per writer: `txlog` holds exactly `1..=L` with the derived
   values (no gaps, no wrong bytes); `heads` equals `(L, sum(a))`, so a torn transaction fails.
4. **Durability** per writer: `acked <= L <= intended`. `L < acked` is reported as
   `LOST ACKNOWLEDGED COMMITS`. `L > acked` is legal (the process died between commit and
   ledger record) and is counted as `unacknowledged_but_durable`.
5. **Repeated recovery**: the database is checkpointed, closed and reopened `--cycles` times
   (default 3) and checks 3–4 repeated.

`pinpower verify` exits non-zero on FAIL. The harness was checked to fail on an injected lost
acknowledgment and to pass on a torn ledger tail.

For process-termination runs, each kill cycle must produce new acknowledgments before its
recovery results count toward a passing verdict. The harness checks the child's termination
status and requires strict reopen before counting a cycle, except that an incomplete final WAL
record may be rejected and then repaired. Linux can stop a killed process's `write` part way
through a commit group that was never acknowledged, so this is expected there: 20 of 20 single
256 MiB writes killed after 2 to 10 ms were cut short at a 4 KiB boundary on the cloud VM. Such
cycles are reported as `storage.open=tail-repaired` and counted in `repaired_cycles`; every other
check still applies to them. An early writer exit, failed process kill or any other strict-open
rejection fails the run. Writers retry transaction conflicts and temporary
queue, snapshot, or history
pressure only while their committed head still matches the previous head. Other transaction
errors, including an unknown commit outcome, stop the workload and surface the error. Failed
commit attempts produce no acknowledgment.

## 3. Results so far (process termination only)

Windows 11, i9-9900K, NVMe (Intel SSDPEKNW010T8), 2026-12-16, 4 writers, kills at random
300–1,500 ms into each run:

| Build | Cycles | Acknowledged commits at end | Strict opens | Lost acknowledged | Torn transactions | Verdict |
|---|---:|---:|---:|---:|---:|---|
| buffered journal (default) | 8 | 3,495 | 8/8 | 0 | 0 | PASS |
| `windows-direct-journal` | 6 | 2,704 | 6/6 | 0 | 0 | PASS |

1–3 transactions per kill were durable but unacknowledged, as expected.

These results say nothing about power loss; see section 1.

## 4. Physical power-interruption procedure (pending)

**Do not run this on a development machine or on any drive that holds data you need.** Power
cuts can corrupt file systems and, on some consumer drives, firmware metadata.

### Hardware

* A dedicated test machine (or an external enclosure with its own switchable power for the
  device under test) and a disposable, backed-up device under test. Record the exact model,
  firmware, capacity, interface, controller/bridge and the OS write-cache setting.
* A switched power source the operator controls: a smart PDU, a relay, or a power strip with
  a switch. Interrupt mains to the PSU, or the device's own power if it is external.
* A second machine on the network for `ledger-server`. Its ledger file sits on its own
  storage.
* Optional: a UPS-free path; a UPS on the test machine defeats the test.

### Environment

* Test file system: NTFS (Windows) or ext4/XFS (Linux) with default mount options; do **not**
  use `nobarrier`, `data=writeback` without journaling, or `cache=unsafe` virtual disks.
* Windows: note whether "Enable write caching on the device" and "Turn off Windows write-cache
  buffer flushing" are set (the second must be **off**).
* Linux: record `hdparm -W` / `cat /sys/block/<dev>/queue/write_cache`.

### Procedure, per build (buffered, then direct)

1. On the ledger machine: `pinpower ledger-server --listen 0.0.0.0:47019 --ledger ack-<build>.txt`.
2. On the test machine: `pinpower init --db <DUT>/pindb` (once per build, fresh directory).
3. Start `pinpower run --db <DUT>/pindb --ledger-tcp <ledger-host>:47019 --writers 4`.
4. After a randomized 5–60 s, cut power. Vary the moment: during steady commits, during a
   checkpoint (run with a small WAL so rotation happens), and during WAL rotation.
5. Restore power, boot, and **before running anything else** copy
   `ack-<build>.txt` from the ledger machine (stop the server first so the file is complete).
6. `pinpower verify --db <DUT>/pindb --ledger ack-<build>.txt --cycles 3 > cycle-<n>.txt`.
7. On PASS, go to step 1 with the same database (the run resumes). On FAIL, stop, preserve the
   database directory and ledger byte-for-byte, and file the report.

### Acceptance

* At least 50 power cuts per build per device, of which at least 10 during checkpoints or
  WAL rotation, with zero `LOST ACKNOWLEDGED COMMITS`, zero torn transactions, zero integrity
  failures and zero unrecoverable opens.
* Every `storage.open=tail-repaired` is investigated and explained.
* Results are recorded with the hardware identification above. A pass qualifies that device
  stack only.
* The direct journal may be proposed as a default for a device class only after it passes on
  representative devices of that class **and** the project owner approves. Simulated and
  process-termination results are not sufficient.
