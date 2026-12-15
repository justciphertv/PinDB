# PinSQL execution watchdog investigation

The original Windows TLS teardown abort was reproduced, fixed and committed independently in
`93914f0`. This investigation covers the separate two-second `sql_exec` watchdog reports.
[Database lifecycle](DATABASE_LIFECYCLE.md)

## Original findings

Replaying the mutation sequence with seed `20261213`, 91 seeds and a 16 KiB mutation limit
located each saved input exactly once in eight million cases.

| Engine | Saved case | Mutation-loop case | Accepted input | Generation | Case in generation |
| --- | --- | ---: | ---: | ---: | ---: |
| `7b9cb5d` baseline | `3f625b719fc44197` | 42,915 | 1,025 | 4 | 1 |
| Teardown fix under test | `997d0fb584ef498e` | 4,145,421 | 96,513 | 377 | 1 |

The first statement was `INSERT INTO accounts (id, name, balance) VALUES ($1, $2, $7)`.
Unbound numbered parameter slots stop it before a mutation. The second was
`SELECT id FROM accounts WHERE id > ? AND ? <= id`, followed by a long line comment. It
expects two parameters and the harness supplies three. Both inputs entered the harness on
fixture rollover. A rollover closes the previous database and creates a new one, including a
durable catalog bootstrap and two durable CREATE TABLE statements, before running the input.

The old watchdog read a timestamp before acquiring the current-case lock. If the overdue
case completed and the next one started before the watchdog acquired that lock, it could
report the next input using the previous input's deadline. The original notes recorded
neither an operation phase nor a case number. The recorded fixture directories and mutation
positions agree, but the notes do not identify which operation was running when time elapsed.

## Paired device measurements

A release diagnostic build ran 36 iterations per device with the same transaction settings,
the exact saved SELECT input and the same seeded fixture on each device. A separate raw
write probe used the existing commit-coordinator profiler on both devices. Snapshot
registration and expression timing are averages of 10,000 pin enter/leave pairs and
100,000 evaluations of the bound boolean predicate. The devices were an Intel
SSDPEKNW010T8 NVMe SSD on C: and a Seagate ST12000D USB HDD on D:.

| Phase | NVMe | USB |
| --- | ---: | ---: |
| Full rollover case, median | 11.66 ms | 383.43 ms |
| Full rollover case, maximum | 13.82 ms | 841.82 ms |
| Fixture create and bootstrap, median | 6.83 ms | 231.62 ms |
| Fixture DDL commit, median | 1.55 ms | 74.94 ms |
| SQL BEGIN, median | 2.45 µs | 6.10 µs |
| Snapshot acquisition and release, average | 53 ns | 52 ns |
| Snapshot registration and release, average | 26 ns | 26 ns |
| Writer queue wait, median | 25.05 µs | 24.90 µs |
| WAL sync, median | 0.62 ms | 32.86 ms |
| Journal persistence, median | 0.62 ms | 33.53 ms |
| SQL checkpoint, median | 1.32 ms | 66.51 ms |
| Previous fixture shutdown, median | 0.34 ms | 0.34 ms |
| Previous fixture files removed, median | 0.93 ms | 1.26 ms |
| Saved statement's parameter error, median | 42.85 µs | 63.00 µs |
| Valid prepared query over three rows, median | 5.50 µs | 4.55 µs |
| Predicate evaluation, average | 75 ns | 77 ns |

Storage I/O dominates measured fixture rollover, especially over USB. The same NVMe device
produced both historical timeouts. Neither device reproduced a two-second stall in the
controlled replay or the first traced 80-second campaign. The specific operation or system
condition responsible for the original threshold crossings remains unresolved. The evidence
does not establish an execution-engine deadlock or show that the watchdog race occurred in
those two runs. [Raw evidence](../benchmarks/raw/sql-stabilization/)

## Changes and verification

The watchdog now evaluates the current case's own start time while holding the case lock.
Exceeding two seconds still fails the run. A late completion saves an overrun even when the
watchdog did not poll in time. Timeout notes include the case number, seed, elapsed time and
SQL execution phase. Regression tests cover reassignment to a new case, true expiration,
completed cases, and the saved SELECT at a generation rollover with directory cleanup.

Native Windows tests cover the teardown fix. Miri is unavailable on the pinned Windows
toolchain. WSL distribution enumeration was denied in this environment. Native Linux and
macOS runtime checks remain open.

After the watchdog update, the four front-end targets ran for 12 seconds each on NVMe.
The SQL execution target ran for 80 seconds per device. Across those campaigns, 23,545,568
cases completed with zero reported panics, timeouts or allocation failures. Each SQL
execution run released its fixture directories. Formatting, Clippy with warnings denied,
537 default all-target tests, 538 all-features all-target tests, 538 direct-journal
all-target tests, and five doctests passed. [Campaign and timing data](../benchmarks/raw/sql-stabilization/)

## Linux recheck at 291ad1f (2026-12-15)

After the Phase 12 SQL changes (borrowed rows, catalog name hints, bound-table memo) the fuzz
driver ran on a Linux cloud VM: `sql_exec` for 900 s (168.7 million executions) and all 15
targets for 60 s each. Every target reported 0 panics, 0 hangs and 0 allocation failures, so
neither the relational teardown panic nor the `sql_exec` watchdog timeout reappeared on Linux.
This is the first campaign outside Windows. Summaries: [fuzz-linux-291ad1f](../benchmarks/raw/fuzz-linux-291ad1f/).
