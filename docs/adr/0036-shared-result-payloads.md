# ADR 0036. A result's text and blobs live in shared buffers, and rows are read as views

**Status: Accepted.** The owner chose it on Jan 1, 2027 ("Share the text buffer"), including the change to the row
API, after the gate's prepared SQL range reads stayed at 0.72 to 0.74x SQLite. No file format change.

## Context

A materialized `SELECT` (`pinsql::exec::Rows`, behind `pindb::Rows`) stored each value as a `Value`, so every TEXT
and BLOB value was its own heap allocation, made when the row was copied in and freed when the result was dropped.
Streaming the same 32-row range through `visit_prepared_ref` already beat SQLite; collecting it cost 1.7 us more
(cloud VM). A probe of the two paths found 1.3 us in copying rows into the result, about 320 instructions a row,
and 0.25 us in setting up and dropping the result. A first build that only moved payloads to shared buffers
gained 3%, because its row copy still did per-value checks and lookups; it was set aside. With the copy rewritten
as one reserved write per row, the same storage gained 21%.

## Decision

1. `Rows` stores 16-byte cells. A cell holds a scalar, or where a TEXT or BLOB payload sits in one of the result's
   append-only payload buffers (512 bytes first, doubling to 1 MiB, never grown past their first capacity, so a
   payload never moves; a longer value gets a buffer of its own).
2. A row is copied in with one reserved write of its cells; a text value that fits the current buffer takes no
   other call.
3. Rows are read as `RowView`s: `get(j)` and `iter()` give `ValueRef`s borrowed from the result, `to_vec()` copies
   them out. `Rows::to_vecs`, `into_vecs`, `for row in rows` and comparison with `Vec<Vec<Value>>` still give owned
   values. Indexing (`rows[i][j]`) is removed.
4. `pindb::Row::value` returns a `ValueRef` and `Row::values` an iterator of them; `Row::get::<T>` converts through
   the new provided method `FromValue::from_value_ref`, which copies only the text or blob it returns.
5. A thread keeps one emptied text buffer of at most 16 KiB from a dropped result, beside the small first chunk of
   `475c9ef`, within the result-chunk cache's process bound (`docs/QUERY_MEMORY.md`).

## Consequences

Cloud VM, provisional, 100,000-row `sqlbench`, 32-row ranges, ten alternating rounds against `475c9ef`: prepared
range reads 6.45 to 5.10 us (0.79x), unprepared 9.36 to 8.22 us; point reads and the typed and streaming paths
level. Six further rounds beside SQLite 3.45.1: prepared range 5.23 against 4.87 us (0.93x SQLite, was 0.73x),
unprepared 7.97 against 7.39 us (0.93x). A result's values now share its lifetime, so code that kept a `&Value`
from a row keeps a `ValueRef` or copies the value out.
