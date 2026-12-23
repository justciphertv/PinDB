# Linux performance investigation at 8c8716b

The release gate remains open. This is a targeted study of the insert and covering scan paths. The raw CSV headers identify the base commit. The build labels below distinguish local changes. Rust 1.98.1, x86-64 Linux, 4 CPU quota, cloud overlay storage with over 50 GiB free, system SQLite 3.46.1. These results do not replace the Windows SQLite 3.55.0 results.

## Isolated changes

- [Insert experiments](../benchmarks/raw/linux-slot-gap/). Release builds with key format 2, row format 1 and WAL 1. The only engine change from base to fast is the slotted page capacity check. A contiguous gap can always be used. Only when it is too small do we need to sum the live slot lengths to account for fragments. This removes a linear scan per ordinary insertion, including each insertion while rebuilding split pages. The random test now predicts fit independently from model lengths.
- Four rounds in order base/fast/sql, sql/fast/base, fast/base/sql, sql/base/fast. Same flags as below except two trials and default checkpoints. Median of eight trial means for indexed inserts fell from 19.19 to 15.05 µs/row. Paired round changes were −21%, −30%, −32%, +7%. Fixture load improved in all four rounds (2.6–3.0 to 1.9–2.2 s). Plain insert changed from 5.43 to 5.22 µs/row with mixed results. Read timings varied substantially, especially cold points. No read improvement attributed to this change.
- [Covering scans](../benchmarks/raw/linux-cover/). Same formats, 20k rows, 2,500 operations, 3 trials, 5 updates, 3 insert batches. Four pairs reversing order each round. Rejected caching up to two decoded index components in IndexEntry (read vs fast). All four prepared 1,024-row medians regressed. In a separate comparison, Thin LTO with one codegen unit (ltothin vs ltofast) improved 32-row scans from 11.14 to 10.43 µs and 1,024-row scans from 298.40 to 272.14 µs across 12 trials. Durable update medians rose from 804 to 874 µs in this small sample. Keep the profile opt-in.
- [Initial compact comparison](../benchmarks/raw/linux-latency/) used SQLite's default 1,000-frame checkpoint vs PinDB's 64 MiB. Do not use those write timings for qualification.

## Reproduce the corrected comparison

With SQLite development headers installed, run from the repository root with an empty output directory. Both harnesses check returned rows. Each engine uses a 16 MiB cache budget, 8 KiB pages and the same device. SQLite uses WAL and FULL sync. 8,168 frames of 8,216 bytes plus a 32-byte header approximate PinDB's 64 MiB WAL threshold within 544 bytes. SQLite checkpoints passively in the hook. PinDB checks after commit groups. This matches the budget, though the scheduling and physical persistence behavior differ.

```bash
set -eu
cargo build --locked --offline --profile latency --example idxbench
out=$(mktemp -d)
export PINBENCH_WORK_DIR="$out"
benchmarks/bench-env.sh "$out" 4 >"$out/env.csv"
gcc -O2 -std=c17 -Wall -Wextra -Werror benchmarks/sqlite-idxbench.c -lsqlite3 -o "$out/sql"
for round in 1 2 3 4; do
  order="sql latency"
  if [ $((round % 2)) = 0 ]; then order="latency sql"; fi
  for engine in $order; do
    set -- "$out/sql" --checkpoint-frames 8168
    if [ "$engine" = latency ]; then
      set -- target/latency/examples/idxbench --key-format 2 --row-format 3 --wal 2
    fi
    "$@" --rows 100000 --ops 3000 --trials 3 --update-ops 40 --insert-batches 20 --cache-mib 16 \
      >"$out/$engine$round.csv" 2>"$out/$engine$round.log"
  done
done
echo "$out"
```

These counts reproduce the corrected runs below. Later studies changed them, for example to 300 or 1,000 updates and 120 insert batches; each records its counts in the `# rows=` line of every CSV and, where it has one, in its README or run script. Use those counts to reproduce a later study.

[Corrected runs](../benchmarks/raw/linux-matched/). Median of 12 per-trial means from the prepared paths in the logs, µs per operation or per inserted row. Each insert transaction holds 500 rows. The harness times result collection, sorting and verification too. PinDB also runs a borrowed path between prepared trials, so cache warmth can differ.

| Workload | PinDB latency profile, compact formats | SQLite |
|---|---:|---:|
| pk_point | 1.571 | 1.457 |
| unique_point | 2.979 | 2.044 |
| prefix_eq16 | 7.258 | 3.410 |
| composite_eq_range | 4.736 | 2.432 |
| range32 | 11.345 | 5.574 |
| range1024 | 280.377 | 153.786 |
| update_indexed | 765.124 | 324.818 |
| insert_indexed | 14.652 | 3.330 |
| insert_plain | 5.205 | 1.468 |

SQLite was faster in all nine medians. PinDB's database took 21,037,056 bytes vs 17,055,744 (+23%). WAL bytes per indexed commit were 135,854–136,091 vs 310,839 (about 56% less). Plain commits used 31,574 vs 53,267. This excludes tree writes, journal writes and device-level amplification. These formats remain opt-in. The combined configuration cannot isolate the contribution of each format.

## Remaining work in priority order

1. **Indexed writes.** The [instrumented write profile](../benchmarks/raw/linux-slot-gap/writepath.csv) used release with pincore/staging-profile and pinprofile writepath defaults, key 2 and WAL 1. Prepared indexed inserts allocated 42.6 times per row. History reservation and capture together took 6.94 µs/row and commit selection 3.31 µs/row in that run. Instrumentation and scheduling inflate these values. Repeat with 0, 1 and 4 pinned readers before changing database.rs. Separate snapshot retention from conflict-key tracking. Verify reader admission races, stale writers and reclamation under pressure before adopting any bypass.
2. **Plain writes.** SQL evaluation and validation cost 1.35 µs/row in the profile. Trace prepared guards, table opens and owned parameter copies in pinsql alongside relational/write.rs. Compare the existing native batch path with prepared execution. Preserve error order, constraint checks and statement rollback.
3. **Durable latency.** WAL sync plus journal took 454 of 731 µs per profiled update. Cutting WAL size alone cannot remove that cost. Measure group commit with competing writers and p99 under backpressure. Keep both durability barriers. This Linux study establishes no physical power-loss or Windows guarantees.
4. **Reads and storage.** Isolate iterator, decoding and projection costs in relational/index.rs and pinsql/exec/store.rs. Separate cold and warm passes, then repeat at 1M rows with page-miss counts, decode time and resident bytes. More aggressive record packing needs a separate format review.
5. **Outstanding release evidence.** Repeat against the target SQLite version on identified hardware. Add matched concurrent readers and writers, mixed loads, startup, memory, total bytes written, unprepared SQL and primary ranges. Follow the [release criteria](COMPETITIVE_PERFORMANCE_REQUIREMENTS.md) before claiming a win.

## Follow-up

[Publication, SQL insert and group commit results](../benchmarks/raw/linux-history/README.md) compare this build with the next changes using the same corrected checkpoint budgets. The new engine avoids retaining history when only the committing group can see it and borrows simple SQL insert values. Both insert paths improved in four paired rounds. SQLite still leads the measured workloads.

[Leaf packing and index decoding](../benchmarks/raw/linux-tree/README.md) reduced the compact fixture size by 5.9% and the median 1,024-row scan time by 11.5% relative to the publication and SQL build. The write latency gap remains.

[Adjacent inserts and single-pass covering scans](../benchmarks/raw/linux-adjacent/README.md) reduced allocations per indexed row from 32.22 to 23.03 in the write profiler and 1,024-row covering scans from 242.75 to 171.01 µs in the matched comparison. Write latency was inconsistent and the longer update check showed higher p99. No change to default group timing or durability.

[Overlay and result accounting](../benchmarks/raw/linux-overlay/README.md) reduced prepared indexed allocations to 19.01 per row. The new profiler measures phases for the same slowest groups. WAL sync and the journal dominated their service time on this machine. The density experiment was rejected.

[WAL and group staging](../benchmarks/raw/linux-wal-stage/README.md) reduced allocated bytes per indexed update by 6.2% in the WAL 2 profiler. Prepared indexed insert timing was mixed. The offline compression estimate applies only to the synthetic fixtures. SQLite still leads on writes.

[Committed node reuse](../benchmarks/raw/linux-reuse/README.md) cut history capture time in the profiler but lost all four longer insert comparisons. The experiment was removed. Correlate journal, sync and capture timings with the actual slow operations in idxbench next.

[Deferred history decoding](../benchmarks/raw/deferred-history-decode/README.md) roughly halves capture time by leaving replaced pages undecoded until a snapshot reads them. Prepared indexed inserts took about 7% less time end to end on Linux and Windows. SQLite was not rerun.

[Resolved tables](../benchmarks/raw/resolved-tables/README.md) stops write transactions from looking up the same table twice per row. Prepared plain inserts took about 30% less time on Linux and 15% less on Windows. SQLite 3.55.0 was rerun on the same VM and still wins every workload; plain inserts are now at 2.1 times its time, from 2.7.

[Nearby leaf](../benchmarks/raw/nearby-leaf/README.md) lets a duplicate-key check reuse the leaf it searched last. Prepared plain insert statements took 16–19% less time for keys inserted in order; commit time did not change. Scattered keys gained nothing. SQLite still wins every workload; plain inserts took 2.6 times its time in this run.

[Single-row overlay](../benchmarks/raw/single-row-overlay/README.md) stages a plain row without a temporary map. Plain insert statements took about a third less time, but the end-to-end benchmark did not resolve a gain. SQLite still wins every workload; plain inserts took about 3 times its time in this run.

[Commit flush cost](../benchmarks/raw/commit-flush-cost/README.md) finds that growing the WAL file accounts for most of its flush on this VM: overwriting written space cut the modelled commit I/O by 56%, with both flushes kept. That is a file-level probe, not an engine result, and using it needs a WAL tail specification. A buffered-split experiment was rejected. No engine code changed.

[WAL space reuse](../benchmarks/raw/wal-space-reuse/engine/README.md) is an opt-in prototype that writes each new log over the retired one, with both flushes kept. On this VM plain inserts took 19% and indexed updates 30% less time; indexed inserts did not change measurably, and neither did anything on Windows. SQLite 3.55.0 still won all three write workloads in every round; plain inserts took 2.0 times its time with the option on and 2.5 times without. Those runs used 8 MiB checkpoints; [at the default 64 MiB](../benchmarks/raw/wal-space-reuse/default-threshold/README.md) with record revision 1, plain inserts took 19% and indexed updates 39% less time once logs had rotated, and SQLite again won every round (2.1 and 2.2 times its time with the option on). It changes the log format and stays off by default.

[Skipping unseen history](../benchmarks/raw/skip-unseen-history/README.md) reads the pages a commit replaces only when another snapshot can need them. On this VM prepared indexed inserts and indexed updates took about 6% less time end to end; plain inserts did not change measurably. SQLite 3.55.0 still won every write workload in every round: indexed inserts took 2.0 times its time, plain inserts 2.7 and indexed updates 1.7.

A [parent-page shortcut](../benchmarks/raw/parent-page-shortcut/README.md) for sorted inserts was rejected: applying keys to the tree got cheaper, but no end-to-end gain for indexed inserts was repeatable. SQLite was not rerun and no engine code changed.

[Joining consecutive page writes](../benchmarks/raw/page-run-writes/README.md) more than halves the write requests of an insert commit. It gained nothing end to end on this VM and is off on Linux; on Windows prepared indexed inserts took about 2% less time (provisional). SQLite was not rerun.

[Handing cached pages to the commit](../benchmarks/raw/cached-page-handover/README.md) instead of copying them was rejected: indexed inserts allocated about 20% fewer bytes, but no end-to-end gain was confirmed and native indexed inserts leaned slower on this VM. SQLite was not rerun and no engine code changed.

[Sharing page images with the log's delta bases](../benchmarks/raw/shared-log-base/README.md) was rejected for the same reason: indexed inserts allocated about 20% fewer bytes, but no end-to-end gain was confirmed over 60 rounds. SQLite was not rerun and no engine code changed.

[Staging index entries directly](../benchmarks/raw/direct-index-entries/README.md) puts a new row and its index entries into the pending changes without a temporary map. Prepared indexed inserts took about 7% less time end to end on this VM. SQLite 3.55.0 was rerun and still won every write workload in every round: indexed inserts took 1.4 times its time, plain inserts 2.6 and indexed updates 1.4.

[WAL space reuse was requalified](../benchmarks/raw/wal-space-reuse/qualification/README.md) on that engine with record revision 2 and 64 MiB checkpoints. With the option on, plain inserts took 26% less time once logs had rotated (12 of 12 rounds); updates and indexed inserts leaned faster without a confirmed gain. SQLite 3.55.0 still won every write workload in every round: plain inserts took 1.9 times its time with the option on and 2.6 without. The option stays off by default and physical power loss is not tested.

[Decoding integer index entries directly](../benchmarks/raw/integer-index-entries/README.md) cut fully cached covering scans by 14 to 30% on this VM. Against SQLite 3.55.0 at 100,000 rows, prepared 1,024-row scans now take 0.92 of its time, 32-row scans 1.08, and prefix and composite scans are level. At one million rows with a 16 MiB cache SQLite won every read before this change; that case was not rerun.
