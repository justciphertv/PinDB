# Phase 11 report

PinSQL adds an embedded SQL API over the native relational engine. The implemented subset
covers single-table SELECT, INSERT VALUES, UPDATE, DELETE, CREATE TABLE and DROP TABLE, with
scalar expressions and prepared parameters. Plans select primary-key point, prefix or range
access when possible and evaluate remaining predicates on the rows read. [SQL dialect](SQL_DIALECT.md) ·
[SQL architecture](SQL_ARCHITECTURE.md)

A session uses autocommit or an explicit BEGIN/COMMIT/ROLLBACK transaction. A failed statement
inside an explicit transaction rolls back its own changes. Named savepoint syntax returns
`Unsupported` at execution. Scans materialize rows and return them in primary-key order.
Prepared statements validate schema dependencies against the executing snapshot. [Prepared statements](PREPARED_STATEMENTS.md)

## Validation

- The Windows workspace passed 532 default tests and 533 with all features. Formatting and
  Clippy with warnings denied passed.
- The ten-minute randomized campaign ran 123,630,853 cases across five SQL targets with no
  reported panics, hangs or allocation failures. It collected no coverage metrics. [Fuzz campaign](FUZZING.md#sql-campaign)
- Five generated workloads of 3,000 statements each matched SQLite 3.40.1 within the shared
  subset. Comparison covers rows and broad error classes. [Differential scope](SQL_DIALECT.md#sqlite-differential-scope) ·
  [Raw transcripts](../benchmarks/raw/sql-phase-11/differential)

During harness development, dropping a relational database from a thread-local destructor
triggered a process-shutdown panic. The fuzz harness avoids that teardown path. The cause
remains open. [Campaign observations](FUZZING.md#observations-from-the-campaign)

## Performance

The warm 100,000-row fixture used a 16 MiB pool. Point reads took 1.01 µs through raw
autocommit, 2.26 µs through the typed API, 4.77 µs through prepared SQL, and 10.27 µs
through unprepared SQL. These are medians of trial means. Durable single-row updates took
about 73–74 ms across paths on the USB HDD. [Methods and raw data](SQL_BENCHMARKS.md)
