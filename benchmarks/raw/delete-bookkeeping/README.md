# Cheaper delete bookkeeping in durable updates

Cloud VM, exact instruction counts under callgrind (`valgrind --tool=callgrind`, collection limited to the SQL
statement path and the commit worker's `commit_group`). idxbench, 100k rows, 16 MiB cache, key format 2, row format 3,
WAL v2, `--insert-batches 1`, once with `--update-ops 100` and once with `--update-ops 300`; the difference divided by 200
is the cost of one durable `UPDATE items SET score = $2 WHERE id = $1`.

| Build | 100 updates | 300 updates | Per update |
| --- | ---: | ---: | ---: |
| Before (43a793e) | 2,352,660,982 | 2,427,644,663 | 374,918 |
| After | 2,369,824,328 | 2,439,000,378 | 345,880 |

`callgrind-update-u*.log` are before, `callgrind-update-v*.log` after.

Changing an indexed value deletes the old index entry. Every delete checked whether the leaf could merge with a
sibling, and that check summed every slot's length in the leaf and its siblings one bounds-checked read at a time, and
first copied the parent page even though a merge almost never follows. The sum now reads the slot directory in whole
slots, and the parent is copied only once a merge or a borrow is certain. Results are unchanged.

The instruction cut is 7.7% of the CPU work of a durable update. On this VM most of a durable update's time is the two
disk flushes per commit (about 440 of 750 µs in the write-path profile), so wall-clock gains are within timing noise.
