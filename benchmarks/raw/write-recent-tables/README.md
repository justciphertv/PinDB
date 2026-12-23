# Write transactions reuse recently validated tables

Cloud VM, 4 vCPUs, Linux; `main` is db716a9. `pinprofile writepath` (staging-profile build, 8 MiB checkpoints,
1,500 durable indexed updates), three alternating rounds: the `sql_validate` phase, which reopens the table for
the prepared statement's schema check, took 28.0, 21.6 and 25.7 µs per update on main and 2.0, 1.6 and 1.8 µs
with the change. Wall time per update was 733/599/661 µs against 631/490/527 µs on a VM that was slower than usual
during these runs (its journal flush alone took 118 µs instead of about 40).

`idxbench-ab.csv` (build, round, workload, path, rows, ops, mean ns, p50 ns, p99 ns): five alternating rounds,
`--checkpoint-mib 8`. Median p50: durable indexed update 419 to 412 µs, indexed insert 10.41 to 9.77 µs per row;
plain inserts and point reads within noise. Provisional, like every cloud result.
