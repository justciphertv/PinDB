# Less page work at commit (provisional, cloud VM)

The owner picked "Write each page once" (Dec 26, 2026, US Central evening). Commit `fdd0b67`
("new", files `*-n*`) against `0b158a3` ("old", `*-o*`) and SQLite (`*-sq*`). Same shared cloud
VM as the earlier write runs; every number is provisional. Physical power-loss testing was not
done. All PinDB runs use `--key-format 2 --row-format 3 --wal 2`, examples built with
`--profile latency`.

## What changed

The write profile (`write-profile-b84ea0c`) listed four kinds of whole-page work in a commit:
zeroing each fresh 8 KiB image, WAL v2 comparing each changed page with its base word by word,
recounting a page's live bytes, and allocation. Instruction counts overstate the first:
callgrind counts each byte of `rep stosb` as an instruction, and zeroing a page takes well under
a microsecond. Two changes were made, neither touching page bytes, WAL records or the file:

- A slotted page keeps the sum of its record lengths, counted during the load checks that
  already walk the directory and kept by insert, update and delete. Debug builds recount and
  compare on every use.
- The WAL v2 delta encoder skips equal 64-byte blocks before comparing single words. The runs
  it emits are the same.

Building the page image in the node's own buffer was not done: the node stays in the staging
cache after its image is written, so the two need separate buffers, and the saving would be the
zeroing alone.

## Results

Instruction counts (`callgrind/`, 10k rows, one flush, differences of two run lengths):

- single-row update commit: old 301.7k, new 267.5k instructions (-11.3%)
- 500-row insert batch: old 18.07M, new 18.04M (level)

Update timing without the device flush (`upd-o`/`upd-n`, nosync shim, 16 alternating rounds,
`--rows 100000 --ops 1 --trials 3 --update-ops 600 --insert-batches 1 --cache-mib 16
--commit-flushes 1`, `PINBENCH_COMMIT_SAMPLES=1`): median 55.4 to 52.0 us (0.94x, new faster in
12 of 16); commit service 36.6 to 33.9 us, staging 23.6 to 20.8 us.

idxbench, 100k rows, 8 alternating rounds (`idx-*`; `--ops 300 --trials 3 --update-ops 300
--insert-batches 20 --cache-mib 16`; `idx-o`/`idx-n` one flush, `idx-on`/`idx-nn` no flush,
`idx-sq` SQLite). Medians, inserts ns per row, updates ns per commit; this VM was noisier than
in earlier runs (SQLite's update median 307 us against about 200 before):

| case | old | new | new/old | wins |
|---|---|---|---|---|
| insert plain, one flush | 1760 | 1686 | 0.96 | 5/8 |
| insert indexed, one flush | 4974 | 5043 | 1.01 | 3/8 |
| update indexed, one flush | 331839 | 295546 | 0.89 | 5/8 |
| insert plain, no flush | 747 | 750 | 1.00 | 3/8 |
| insert indexed, no flush | 3333 | 3295 | 0.99 | 4/8 |
| update indexed, no flush | 56883 | 56770 | 1.00 | 5/8 |

Read as: updates about 3 us faster before the flush, inserts unchanged, everything with the
flush inside this VM's noise.

## Found while profiling, not built

Every delete from a non-root leaf loads its siblings to see whether the two would fit in one
page (`plan_merge`), and with a cold sibling that is a file read and a page check. An update
deletes one index entry, so it pays this every time, although merges are rare. A prototype
that tries a merge only when the leaf is less than half full ([patch](merge-only-when-half-empty.patch),
files `merge-exp-x` against `merge-exp-n`, 12 rounds, no flush) took the update from 49.7 to
45.9 us (staging 19.6 to 17.7 us). It changes the merge rule written in
`docs/specs/btree-node.md` (deletion tries the siblings every time), so trees can keep more
half-empty pages after deletes; it is left for the owner to decide.
