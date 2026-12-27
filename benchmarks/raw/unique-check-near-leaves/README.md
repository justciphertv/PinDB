# Unique-index checks reuse the leaves earlier checks searched (provisional, cloud VM)

Dec 27, 2026, 4-CPU cloud VM. The owner picked "Faster indexed inserts".

**Where indexed inserts spend their time.** `pinprofile writepath` at `cd9cfb9` (key format 2, WAL 2,
fsync replaced by a no-op, `--features pincore/staging-profile`; [writepath/](writepath/)): 2.4 us per row in
the statement and 2.5 us in the commit, with the instrumentation's overhead. No phase dominates: overlay
0.55 us, index entries 0.48, duplicate checks 0.42 (0.13 without the unique index), tree work at commit about
1.5 us for four entries, WAL frames 0.26. idxbench without fsync: PinDB 3.0-3.2 us per row, SQLite 2.2-2.5.
A change that kept run-end splits from packing leaves inside one index made no difference and wrote 20% more
WAL; it was dropped.

**The change.** A row's unique-index check searched the snapshot tree from the root every time. It now
uses the transaction's set of searched leaves (`LeafSet`, at most 64), which the primary-key check already
used for one leaf, so nearby values in a run of inserts search a leaf they already have. The overlay is
still checked first; the snapshot never changes during the transaction.

**Result.** `n-base-*` is `cd9cfb9`, `n-near-*` the change; idxbench at the gate's 100k settings, fsync
replaced by a no-op, twelve rounds alternating. Indexed inserts 3178 to 2996 ns per row (0.943x, faster in
10 of 12); plain inserts 767 and 774 (1.009x, 4 of 12); updates and reads level within noise.
