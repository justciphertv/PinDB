# Unprepared point-read frontend profile

`pinprofile frontend` on the internal NVMe drive (i9-9900K, Windows), 100,000-row `accounts`
fixture, median of 5 trials of 10,000 operations. Each stage adds one step to the previous one;
see `crates/pinprofile/src/frontend.rs`. The counting allocator adds a few nanoseconds per
allocation, so compare rows with each other, not with `sqlbench`.

- `before.csv`: commit 20e016f.
- `after.csv`: bound tables memoized per storage descriptor, with shared column lists.

Bind (the `bind` row minus `begin_read`) went from 2.34 µs / 22 allocations to about 1.7 µs /
12 allocations; end-to-end `execute` from 7.05 µs / 54 allocations to about 6.4 µs / 44.
