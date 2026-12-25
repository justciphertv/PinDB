# Planning a query: table names shared instead of copied

Cloud VM, provisional. Binding a statement copied a table's schema and name into several new strings: the bound
table taken from the per-thread memo, each table guard of the prepared statement, and the name lookup itself. The
bound table and its guards now share the names (`Arc<str>`), and the lookup borrows them from the parsed statement.
No behaviour or format change.

Exact counts under callgrind, sqlbench at 100k rows, `Session::execute` of one unprepared point read and one
unprepared 32-row range read (`callgrind-*.log`, 3000 minus 1000 operations, divided by 2000):

| build | instructions per pair | allocations per pair |
| --- | ---: | ---: |
| 3e58576 | 111,278 | 244 |
| this change | 107,855 (-3.1%) | 232 |

About 30 allocations per statement are left in planning, mostly structural: one string per identifier in the
parsed statement, a box per expression node in the parsed and bound trees, and the first allocation of each list.

Timing, 8 rounds alternating which build ran first (`timing/`, p50 ns; SQLite from the same session, 4 rounds):

| workload | before | after | paired median | rounds faster |
| --- | ---: | ---: | ---: | ---: |
| point_read sql_unprepared | 4,394 | 3,551 | 0.95 | 7/8 |
| range_read sql_unprepared | 10,190 | 9,604 | 0.98 | 7/8 |
| point_read sql_prepared | 1,130 | 1,146 | 1.04 | 2/8 |
| startup first read | 55,444 | 53,974 | 0.96 | 5/8 |
| startup open to first row | 142,808 | 146,688 | 0.97 | 5/8 |

SQLite's first read after open on this machine at the same hour: 7.1 µs (p50). The first read is mostly the same
code running on cold CPU caches after the open; allocations are a small part of it.
