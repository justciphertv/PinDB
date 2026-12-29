# Clean-close record: fast open after a clean shutdown

Status: implemented, the default. The owner approved the guarantee change in section 3 on Dec 22, 2026
([ADR 0019](../adr/0019-clean-close-record.md)). Code: `crates/pincore/src/clean_close.rs`, the fast path at the
end of `WalTree::open_inner` and the write in the commit worker's `Command::Final`.

## 1. Problem

A clean open read and checked the whole tree file twice: `FilePager::from_store` scanned every slot to rebuild the
free list, then `BTree::validate` walked every reachable page. On the cloud VM that was 90 to 99% of a clean open:
1.1 ms at 10k rows, 9.7 ms at 100k and 103 ms at 1M, against SQLite's 0.08 ms. The cost is CPU, about 8 µs per
page, and grows with the file. [STARTUP_OPTIMIZATION.md](STARTUP_OPTIMIZATION.md) measured the same on Windows.

## 2. Goal and non-goals

Goal: after a clean `shutdown()`, the next open does work independent of file size, with no change to recovery
after a crash and no change to the tree, WAL or journal formats.

Non-goals: faster recovery after a crash (WAL replay is unchanged); removing per-page checks on read; changing
the default two-flush commit.

## 3. What changes about the guarantees

| Check | Before | Now, by default |
|---|---|---|
| Page checksum, slot identity and allocation generation on every read | Yes | Yes, unchanged |
| Full slot scan and tree validation at open after a crash | Yes | Yes, unchanged |
| Full slot scan and tree validation at open after a clean shutdown | Yes | **No**: the record is checked against the files instead |
| Full checks on demand | No API | `Database::verify()` and `WalTree::verify()` |
| Keep the old behavior | n/a | `TransactionConfig::verify_on_open = VerifyOnOpen::Always` |

After a clean shutdown the open no longer catches, at open time:
- a tree that is structurally wrong while every page's checksum is valid, which only a bug can produce;
- live pages that nothing references (a space leak, not data loss);
- damage to pages that no query reads afterwards.

`verify()` catches all three, as does any open after a crash. A damaged page also fails its first read, as before.

## 4. The record

### 4.1 Where

A separate file next to the tree, `<tree path>.clean`, so the tree, WAL and journal formats stay unchanged. Builds
that predate it never read it, and the journal's strict record-length check is not touched. The record is
advisory: deleting it, or losing it in a crash, only sends the next open down the full path. Nothing in it can
make an open fail.

### 4.2 Format (revision 1, little-endian)

| Field | Size | Meaning |
|---|---:|---|
| magic `PNCC` | 4 | Identifies the file |
| revision | 4 | 1. Any other value: the record is ignored |
| database_id | 16 | The database's `WalIdentity::database_id` |
| journal_generation | 8 | `PageGeneration` of the journal record selected at shutdown |
| journal_slot_crc | 4 | CRC32C of that journal slot's whole page image |
| wal_epoch, wal_first_lsn, wal_commit_sequence | 24 | The active WAL generation's `WalStart` |
| wal_salt | 16 | The generation's salt, zero when it has none |
| wal_end | 8 | End of the active WAL's valid records |
| checkpoint_sequence | 8 | Commit sequence of the WAL's last checkpoint, zero when it has none |
| tree_page_count | 8 | Physical slots in the tree file |
| live_pages | 8 | Live slots, the binding page included |
| root_crc | 4 | CRC32C of the root page's whole slot image |
| free_count | 8 | Number of free-list entries that follow |
| free entries | 16 each | `(page id, generation)`, in ascending page order |
| crc32c | 4 | Over every byte before it |

The root's identity is fixed (page 2, first generation), so the record keeps a checksum of its image instead of its
reference. At most 1,048,576 free entries; with more, shutdown removes any old record and writes none.

Changes from the draft: `wal_end` added, `root_crc` instead of the root reference, free entries in ascending order
(the order a slot scan produces, so both opens hand out the same slots).

### 4.3 Writing it

Only `Database::shutdown()` with `checkpoint.on_shutdown = true` writes the record, in the commit worker, after the
final checkpoint or rotation (`Command::Final`) succeeds:

1. Encode the record from the in-memory allocator, the journal's selected record and the WAL state.
2. Write `<tree>.clean.tmp`, sync it, rename it over `<tree>.clean`, and sync the directory on Unix.
3. A failure removes the temporary file and adds one to `CheckpointStats::clean_close_failures`. It does not
   fail the shutdown, because the database is already durable.

A dropped handle, a failed checkpoint or a failed database writes nothing and leaves any older record in place. The
draft removed it there; that is not needed, because an older record cannot match files that have changed since
(4.5), and leaving it avoids an extra file operation on paths that are already failing.
`WalTree::create` removes a record at its path, so a new database never meets one left by an earlier one.

A file at `<tree>.clean` or `<tree>.clean.tmp` that is not a record is never removed or replaced: one longer
than a record, or one that neither begins with the record's magic nor holds only zeros, belongs to something
else, such as another database whose tree file is named `<tree>.clean`. The write then fails and the next open
takes the full path. Create and open also refuse a WAL whose name, once `..` and symbolic links are resolved
(and case is ignored on Windows and macOS), is one of the tree's clean-close names.

### 4.4 Using it

The open takes the fast path only when all of these hold, and otherwise runs the full path unchanged:

1. `verify_on_open` is `AfterUncleanShutdown` (the default).
2. `<tree>.clean` exists, is within the size limit, has revision 1 and a valid CRC32C.
3. `database_id`, `journal_generation` and `journal_slot_crc` match the journal record that the open selected.
4. The active WAL generation's start and salt, `wal_end` and `checkpoint_sequence` match; the WAL has no batch
   after its last checkpoint; there is no torn WAL tail and no partial tree tail.
5. The tree file's slot count equals `tree_page_count`, and the root image's CRC32C equals `root_crc`.
6. Free entries are strictly ascending, inside the file, not the binding or root page, each reusable, and
   `live_pages + free_count == tree_page_count`. Until Dec 29, 2026 this was `<=`, which let a live count
   that was too low through: the open then refused the healthy database at the root's height check, or
   scans reported damage (finding 44 of an external review). A file with a slot whose generations are used
   up, neither live nor reusable, now takes the full path.

On the fast path the open builds the allocator from the record, reads and checks the root (its checksum and
generation, its height against the live page count, and that a root leaf has no sibling), and sets
`WalTreeOpenTimings::fast_path`. It skips the slot scan, the tree walk, the journal re-sync and the tree sync after
replay, since there is nothing to replay and the record was written only after all three files were synced. The
relational layer's catalog check runs as before.

Allocation still rereads each reused slot from disk and refuses a slot that is not free with the same generation,
so a wrong free entry stops a write with a corruption error instead of overwriting a live page.

### 4.5 Why a stale record never matches

The tree file changes in two places: publication after a commit, which comes after the WAL append and
`RecoveryJournal::advance`, and replay at open, which needs a batch after the checkpoint. Checkpoint and rotation
sync the tree; a checkpoint appends a record to the WAL and a rotation writes a new journal record. So any change to
the files after the shutdown that wrote the record changes the journal record (item 3), leaves a batch after the
checkpoint, or moves `wal_end` or `checkpoint_sequence` (item 4). Older builds ignore the record, but their commits
and rotations do the same.

The draft asked for a test that every path writing tree slots runs only after a journal write or during replay. That
is covered by behavior instead: the tests below reopen after commits on a fast-opened database, after a crash, and
after an older build's clean close that left an old record in place, and every one takes the full path.

## 5. Compatibility and migration

- No existing format changes. The tree, WAL and journal are byte-identical to before.
- Older builds ignore `<tree>.clean`. Their writes make the record stale through 4.5.
- A newer build ignores a record with an unknown revision.
- No upgrade or downgrade step. The first clean shutdown writes the record.
- With `reuse_wal_space` on, a rotation that writes over a retired log leaves its older bytes behind the new one.
  The next open would have to trim them and take the full path, so a clean shutdown now cuts them and syncs the
  WAL before it writes the record, exactly as open would. Only bytes past the end of the last record of the active
  generation are cut, after the shutdown checkpoint, under the WAL lock. If the cut fails, no record is written.
  Tested over five shutdowns, each after two reuse rotations: every reopen took the fast path and matched a full
  open. Before this, the first reopen was fast and the next three were not.
- Copying a database should copy or drop the record. A copied record only matches identical files.

## 6. Tests

In `crates/pincore/src/database/tests.rs` and `clean_close.rs`:
- the allocator and contents from the fast path equal a full scan's, over six random workloads with frees, and
  again after more work on a fast-opened database;
- no record without `shutdown`, or with `on_shutdown` off;
- a record from before later commits, a crash, or an older build's clean close is never used;
- an empty, truncated or bit-flipped record, or only a leftover temporary file, falls back;
- `Always` never takes the fast path; a tree file one slot longer is caught;
- a damaged page fails the full open, and on a fast open `verify()` reports it;
- a checksum-valid leaked page fails the full open, and on a fast open `verify()` reports it;
- format round trip, every flipped byte and every truncation rejected, unknown revision rejected;
- `clean_close` fuzz target in `pinfuzz` and the decoder corruption suite.

Not done: a structurally broken tree whose pages all have valid checksums, and `pinpower` kill cycles aimed at
`shutdown()` itself. The existing kill cycles do pass through it, because each verify step shuts down cleanly and
the next writer opens on the fast path. On the cloud VM they behaved the same before and after the change: both
builds passed some seeds and failed others with "strict reopen failed (incomplete WAL record)", a failure that
exists without this change and is tracked separately.

## 7. Results

Cloud VM, 4 vCPUs, provisional ([raw results](../../benchmarks/raw/clean-close-startup/README.md)). Clean open
went from 1.1, 9.7 and 103 ms at 10k, 100k and 1M rows to 0.22, 0.23 and 0.31 ms, so it no longer grows with the
file. Dirty open is unchanged within noise. Shutdown takes about 1 ms longer for the record write. The gate's
Startup row at 100k: 27.0 ms before, about 0.2 ms after, SQLite 0.08 ms. The keep rule (no growth with file size,
at least 10x at 100k, dirty unchanged) is met.
