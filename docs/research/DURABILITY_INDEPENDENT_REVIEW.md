# Independent durability review

Baseline: `39d9b59e447488be8a33ae32f2c92f34afd14cbe`. This records the read-only audit for Opus. It does not modify or continue `wt-dur`. No persistence change is proposed for integration here.

## What must survive

1. **Redo first.** The coordinator selects/stages the group; the WAL appends framed batches and calls `sync_all` before returning the new durable tuple (`database.rs:1876–1921`, `wal_tree.rs:1103–1136`, `wal_file.rs:454–486,881–896`, all in `crates/pincore/src`). An append/sync error is ambiguous (`CommitUnknown`), not grounds for retry or tree publication. The guarantee assumes the storage stack honors sync.
2. **Independent witness second.** The boundary journal alternates checksummed slots and names the durable generation and tail. Buffered mode syncs the slot; Windows direct mode requests unbuffered write-through and remains experimental. A journal error forces reopen without tree publication (`recovery_boundary.rs:140–209,243–279`, `file_pages.rs:127–143`, `wal_tree.rs:1299–1318`). A surviving slot naming B detects a valid WAL prefix ending at A; the slot cannot reconstruct B. If both WAL and the slot revert and the tree is compatible with A, there is no local evidence that distinguishes “B was acknowledged” from “B never happened.” Existing model cases cover these distinctions (`wal_tree/crash_matrix.rs:1204–1258`).
3. **Publish and respond.** Under the history write gate the coordinator increments the publication count, invalidates cache entries, writes tree images (no foreground tree sync), and publishes sequence/pins before replying (`file_pager.rs:182–210`, `database.rs:1406–1429,1656–1695,2096–2194`). A reply can be missing despite a complete recoverable commit. Failure after persistence may return `OutcomeUnknown`, not a retryable failure.
4. **Reopen/retire.** Recovery validates identity, generation, exact journal boundary and extent before trim/replay. A valid complete newer batch may survive an ambiguous commit; recovery syncs WAL and the boundary before redo, syncs the tree and validates slots and reachability. Rotation orders tree sync, WAL checkpoint record, successor header sync, durable selector, then old WAL retirement (`wal_tree.rs:439–591,747–849`, `wal_file.rs:284–302,317–352,683–742`, `recovery_boundary.rs:283–410`).

## Six alternatives

| Candidate | Disposition |
|---|---|
| Optimized two-flush | Keep as control. Reduce byte volume and staging cost. LMDB and MDBX durable modes similarly order data before alternate metadata, although their metadata publishes COW roots rather than witnessing a WAL tail. |
| Single-flush WAL | Not contract-equivalent as a drop-in. SQLite FULL and PostgreSQL local synchronous commit make redo durable; ordinary WAL records cannot witness their own completely missing suffix. RocksDB v10.9.1's optional MANIFEST verification tracks synced closed WALs, not each live WAL sync. |
| WAL-first committed-page storage | In principle can defer tree writes, not simply delete them. SQLite resolves frames at a reader end mark. PinDB needs a bounded directory, atomic sequence publication, generation/snapshot-version correctness, protected redo anchors and safe retirement; keep the journal if retaining the detection contract. |
| Background checkpointing | Target maintenance tail latency, not singleton barrier latency. Prevent retirement until the tree cut is durable, preserve both generations while necessary, bound backlog, and specify overload behavior. Compare SQLite checkpoint/reset and PostgreSQL checkpoint pacing. |
| Adaptive grouping | Existing coordinator shares the two persistence operations across requests. Natural or demand-gated grouping can improve concurrent throughput; track singleton and eight-writer throughput, p99/p99.9, queue wait and FIFO maintenance boundaries. |
| Faster journal writes | Preserve ordering. A write-through operation might replace a separate flush syscall, but the device/bridge/filesystem must be qualified. The prior USB/NVMe timings and process-kill evidence are not physical qualification. |

## Failure coverage to add (P1, unexecuted)

- Inject short write, EIO, ENOSPC and errors after complete persistence at each barrier independently. Use two transactions in one group, a partial tree publication, and a cut between replies. Check API outcomes, whole recovered transactions and repeated reopen for both WAL revisions.
- Check first commit and parent directory entry durability separately, with shared and split tree/WAL parents. At this revision creation syncs the files but no explicit directory sync was found (`wal_tree.rs:369–408`); actual namespace loss has not been demonstrated. Also cut during recovery and after successor activation but before predecessor retirement.
- Run OS-crash and physical power-loss qualification with an external acknowledgment ledger and preserved pre-recovery file images. An intent-only record is not an acknowledgment (`crates/pinpower/src/workload.rs:204–214`). No physical test was performed here.

## Primary references

- [SQLite WAL §§2–3](https://sqlite.org/wal.html); [SQLite file format §4](https://www.sqlite.org/fileformat2.html).
- [LMDB 0.9.33 mdb.c](https://raw.githubusercontent.com/LMDB/lmdb/LMDB_0.9.33/libraries/liblmdb/mdb.c), lines 3726–3729, 3886–3959, 4016–4019, 4294–4297; [MDBX durable flags](https://raw.githubusercontent.com/erthink/libmdbx/master/mdbx.h), `MDBX_env_flags_t`.
- [RocksDB synchronous writes](https://github.com/meta/rocksdb/wiki/Basic-Operations); [WAL in MANIFEST](https://github.com/meta/rocksdb/wiki/Track-WAL-in-MANIFEST); [v10.9.1 options](https://raw.githubusercontent.com/facebook/rocksdb/v10.9.1/include/rocksdb/options.h), lines 662–696.
- [PostgreSQL 18 WAL](https://www.postgresql.org/docs/18/wal-intro.html), [settings](https://www.postgresql.org/docs/18/runtime-config-wal.html), [checkpointing](https://www.postgresql.org/docs/18/wal-configuration.html).
- [Microsoft CreateFileW caching behavior](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew); [Linux fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html).
