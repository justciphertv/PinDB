# Prototype WAL batch layout

One batch contains the full-page after-images for a single transaction followed by a commit marker. The codec accepts 1 through 1,024 unique page IDs in ascending order. All integers are little-endian.

## Batch header

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 4 | Magic `PNWB` |
| 4 | 2 | Version, currently 1 |
| 6 | 2 | Reserved, zero |
| 8 | 16 | Database identity, at least one byte nonzero |
| 24 | 8 | WAL epoch, nonzero |
| 32 | 8 | Transaction ID, nonzero |
| 40 | 8 | Commit sequence, nonzero |
| 48 | 8 | First LSN, nonzero |
| 56 | 4 | Page frame count |
| 60 | 4 | CRC32C of bytes 0 through 59 |

## Frames and marker

Each frame stores a nonzero eight-byte page ID and one 8,192-byte page image. The page image carries the allocation generation, kind and checksum. Live pages and free slots both use the [prototype page layout](prototype-page.md). The frame ID must match the ID in its image.

A frame's LSN equals the first LSN plus its zero-based index. The marker uses the first LSN plus the frame count. The full range must fit in an unsigned 64-bit integer.

The marker contains four bytes of magic `PNWC` and a four-byte CRC32C over the entire header and all ordered frames. The header checksum and image checksums are also validated. The database identity and epoch must match values supplied by the caller. The decoder reports the consumed batch length so the caller can locate the next header.

## Incomplete input

A compatible prefix that ends before the full marker reports incomplete. Fully present headers and frames must validate even when later bytes are missing. Any available marker bytes must match the calculated marker prefix. An invalid field, checksum, or marker returns an error.

Incompleteness describes the byte stream. The recovery protocol must establish a trusted durable boundary before it can discard any suffix. A valid marker alone says nothing about sync or acknowledgment. Page-LSN-aware replay is pending.

## WAL generation file

A file starts with a 52-byte generation header followed by consecutive batches. All integers are little-endian.

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 4 | Magic `PNWL` |
| 4 | 2 | Version, currently 1 |
| 6 | 2 | Reserved, zero |
| 8 | 16 | Database identity |
| 24 | 8 | WAL epoch |
| 32 | 8 | Initial LSN |
| 40 | 8 | Initial commit sequence |
| 48 | 4 | CRC32C of bytes 0 through 47 |

The caller supplies the expected identity, epoch, and initial position. The opener holds an exclusive file lock, verifies the header against those values, and scans one bounded batch at a time. The initial batch must start at the supplied position. Each later batch starts one LSN after the previous commit marker and uses the next commit sequence. An exhausted counter prevents further appends. Ordinary open rejects an incomplete record, a malformed record, or an out-of-order batch and leaves the file intact.

Append returns success after writing the complete batch and syncing the file. A transfer or sync error returns `CommitUnknown` and stops further appends until reopen. A complete batch found after reopen may have reached disk before the error, so its presence does not prove a successful acknowledgment. The generation header and batches do not detect loss of a whole suffix at a valid batch boundary. The journal below supplies the recovery boundary for tree opens. Durable publication of newly created filenames remains pending.

## Staged page changes

A tree mutation can run against a private staged pager. Reads see staged changes first, and allocation and reclamation use the same generation rules as the file pager. The frame budget limits distinct page IDs. Changes to the same ID produce one final image, and a reclaimed slot produces a free-slot image unless reused in that stage. Export returns the images in ascending page-ID order. An empty stage produces no WAL batch.

Any failing tree mutation invalidates the entire stage and prevents export. Dropping a stage discards its images and allocation changes. Page references acquired from it are provisional. Staging leaves the base file untouched. The commit coordinator syncs the WAL before publishing these images to the base file.

## Prototype tree commit

A writer locks and creates the tree, recovery journal, primary WAL, and alternate WAL in that order. The journal and alternate WAL paths append `.boundary` and `.alternate` to the complete WAL path. All files are synced before the writer accepts mutations. The names are created independently. An error can leave initialized files behind, and file sync does not guarantee durable creation of the directory entries.

For an insert, delete, or ordered batch, the writer stages the changes and prepares one final image per affected slot. A stage with no page images generates no log record. The writer appends and syncs the WAL batch, records its boundary in the synced journal, then writes the tree pages so the current handle can serve reads. It installs the staged allocator state and acknowledges success after those steps. The committed WAL images remain available until a checkpoint syncs the tree. Reopen can recover acknowledged commits even if every tree-file write after the last checkpoint was lost.

`WalTree::write_batch` applies its operations in order against one private stage. Each result reports the previous value as seen by that operation, including earlier operations in the same batch. A staging error discards the entire batch. The 1,024-page frame limit applies to the distinct slots changed across the batch. A nonempty page image set commits under one transaction ID and one commit sequence using the same log format as a single-key write.

`WalTree::write_transaction` holds exclusive access while its callback reads and writes the private stage. Point lookups and ordered scans include the callback's earlier writes. Returning `Ok(Some(value))` requests commit using the same publication path and page budget as a batch. Returning `Ok(None)` or an error drops the stage without writing files. A failed tree mutation prevents commit even if the callback handles the error internally. Read-only transactions write no WAL record. This scope ends when the callback returns. Concurrent snapshot capture during writes and MVCC remain future work.

`WalWriteTransaction::with_savepoint` runs its callback on a copy of the current stage, including pending images, provisional extent, and allocator state. Returning `Ok(Some(value))` keeps the copy as the outer stage if its mutations succeeded. Returning `Ok(None)`, returning an error, or unwinding discards the copy. A handled failure inside the savepoint leaves the outer stage usable. The saved stage and its copy share the same frame limit for each version. A transaction can run multiple savepoints in sequence, with one active scope at a time. Savepoints perform no disk writes. The outer commit publishes only the final staged images.

An ambiguous WAL append or sync failure leaves the tree file untouched and makes the writer unusable. A journal update failure leaves the tree untouched, reports the synced commit metadata, and makes the writer unusable. A failure writing the tree after durable boundary publication reports `RecoveryRequired` with the logged commit metadata and makes the writer unusable. The retained log contains the images needed for recovery.

## Commit groups

`WalTree::write_group` stages up to 16 ordered transaction batches before writing any files. Each member reads the private state left by earlier members. A member with changed page images writes its own ordinary WAL record and consumes its own commit sequence. The group may log up to 1,024 page images in total, counting a repeated page once per record. A group without changed images performs no syncs. A staging or validation error discards all members before touching the files.

The writer appends the records together, syncs the WAL once, then syncs the independent journal to the exact end of the final record. Only after that point does it publish the final page images and acknowledge the group. The journal boundary protects every earlier record through the existing contiguous sequence checks. The existing rotation and checkpoint formats require no changes.

A failed or interrupted group may leave a complete prefix of transactions on disk without acknowledgment. Recovery can replay that prefix as it would for individually appended transactions. Repair can trim an incomplete final record only if the surviving complete prefix contains the journaled boundary. A group provides separate recovery records. To require that several mutations recover as one transaction, submit them in one `write_batch` call.

## Automatic commit queue

`WalCommitQueue::start` transfers exclusive use of the tree to one worker. Producers submit owned batches in admission order. The queue has a fixed pending capacity and rejects submissions when full. Each request is limited to 1,024 mutations and the tree's key and value size limits.

The worker blocks for the first request and drains up to 15 more already pending requests. It adds no delay to fill an idle group. A group rejected before WAL I/O is retried one request at a time in FIFO order. Once a group enters the append and publication path, the worker reports any error to every group member, closes admission, and rejects accepted requests it has yet to attempt. A vanished reply leaves an accepted request's outcome unknown. Dropping a receipt leaves the request running.

`WalCommitWorker::shutdown` closes admission on every producer, drains accepted work, joins the worker, and returns the tree. Dropping the worker owner also closes admission. The caller must reopen a tree that requires recovery before resuming writes.

## Read snapshots

`WalTree::read_snapshot(max_entries)` scans the committed tree under a shared borrow, which keeps mutations and rotation out of the capture. The full scan must succeed and fit within the entry limit. Each captured entry is subject to the tree's key and value size limits. The snapshot owns its entries and serves byte-ordered point and range reads without further file access. It can outlive the tree handle and does not pin pages or retain WAL generations. Capture copies the full data set into memory, so its cost scales with the number and size of the stored entries.

`WalReadSnapshot::revision` returns a copyable guard based on the original database binding and the committed sequence. `WalTree::write_transaction_at` compares it under exclusive access before starting a transaction, returning `SnapshotConflict` without running the callback when it differs. Any intervening WAL commit invalidates the guard, even for unrelated keys. A checkpoint, WAL rotation, or operation that emits no WAL batch preserves it. Recovery advances the revision for any additional complete commit it replays. The original binding must be unique to each independently writable database. Copies retaining the same binding share that identity.

## Prototype recovery

A WAL-backed tree stores a binding page at ID 1, generation 1. Its payload uses the WAL generation header layout with magic `PNWG` in place of `PNWL` for a tree that reserves both WAL files. The tree root is fixed at ID 2, generation 1. The page budget counts tree slots separately from the binding page. The caller must supply a unique database identity when creating each independent tree. The legacy `PNWJ` binding remains readable and writable with its original journal and single WAL. Rotation requires the new format. Files that predate the journal are rejected.

Recovery holds the exclusive locks in creation order. It checks the tree and journal against the original identity, epoch and initial position, then checks the selected WAL against the active generation. The same WAL scan verifies that the exact journaled batch still exists. Before any replay writes, it validates the complete log, rejects frames targeting the binding page, checks the page budget and confirms that the frame sequence covers a dense final file extent. Ordinary open refuses an incomplete WAL record. An uncovered partial page tail prevents both ordinary open and explicit tail repair.

If a complete batch appears beyond the journaled boundary, recovery syncs the WAL and advances the journal to cover it before replay. Recovery then applies batches after the latest checkpoint in order, or all batches if there is no checkpoint. It replaces torn images and completes torn appends using full images from those batches. It syncs the main file, rebuilds page allocation and validates the complete tree before serving it. An interruption during replay can be retried from the beginning. Recovery validates the full active log, including its checkpoint records. A valid older WAL prefix is rejected when it omits the commit recorded by the journal. Page-LSN-based replay remains pending.

## Checkpoint record

A checkpoint is a 64-byte record between batches. It covers the preceding committed position and does not consume an LSN or commit sequence.

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 4 | Magic `PNWK` |
| 4 | 2 | Version, currently 1 |
| 6 | 2 | Reserved, zero |
| 8 | 16 | Database identity |
| 24 | 8 | WAL epoch |
| 32 | 8 | Covered commit marker LSN |
| 40 | 8 | Covered commit sequence |
| 48 | 8 | Physical page count at the checkpoint, including the binding page |
| 56 | 4 | Reserved, zero |
| 60 | 4 | CRC32C of bytes 0 through 59 |

The writer holds the file locks and syncs the tree file before appending and syncing the checkpoint. A checkpoint before the first commit emits no record. Requesting a checkpoint again at the same position returns the existing checkpoint. A checkpoint transfer or sync failure makes the handle unusable and leaves the outcome uncertain. Recovery may use a complete checkpoint found after an ambiguous sync because the main-file sync preceded the checkpoint write.

Recovery checks that each checkpoint names the preceding committed position and the physical extent derived from the log. The last checkpoint defines where applying page images begins. The main file must contain at least its complete slots. Replaying the suffix depends on the synced checkpointed pages remaining intact. Validation still checks every slot in the recovered main file. Detection of a rollback that also affects the journal or checkpointed tree pages requires a separate protocol.

## Recovery-boundary journal

The journal is a separate, exclusively locked file with three 8,192-byte slots. Slot 1 holds a checksummed binding page at generation 1. Its payload uses the WAL generation header layout with magic `PNWR`. Slots 2 and 3 alternate as the boundary advances. Each checksummed record includes the same binding, the WAL byte offset immediately after a complete batch, the batch's commit marker LSN, and its commit sequence. Generation 1 records an empty boundary in slot 2. The other slot starts blank.

An advance writes the next generation to the inactive slot and syncs the journal before making it current. Reopen chooses the newest valid record. When both slots are valid, their journal generations must be consecutive. Commit boundaries must advance within one WAL generation. A generation switch must name the successor of the prior recorded commit. A torn write confined to the inactive slot leaves the preceding valid copy available. Checksums detect accidental corruption. This protocol assumes a synced slot remains readable and does not detect rollback of the journal itself or repair damage to both slots.

`WalFile::append_with_boundary` returns the exact boundary after a successful WAL sync. `RecoveryJournal::advance` records that boundary. `WalFile::open_with_boundary` checks that the exact batch still exists in the expected WAL generation before returning the handle. This detects an older valid WAL prefix when the journal still records a later batch. The WAL is fully validated and left intact on failure.

The tree uses these primitives for its normal commit and recovery paths. Durable publication of newly created filenames remains pending.

### Windows write-through journal

The opt-in `windows-direct-journal` build uses Windows unbuffered write-through I/O for the same fixed journal slots. Each request transfers one page using an aligned buffer. A failed or short write still poisons the handle. The WAL sync precedes the slot write, and the journal updates its selected state only after that write completes. Journal creation explicitly flushes the initialized file. Reopen still flushes a selected or previously observed boundary, which may have been written by a buffered handle. The feature changes the I/O policy and preserves the byte format. Physical persistence still depends on the volume and device honoring the requested guarantee. See the [Microsoft CreateFileW caching documentation](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew#caching-behavior).

## WAL tail repair

`WalTree::open` truncates a compatible incomplete final record ([ADR 0020](../adr/0020-open-repairs-torn-tail.md)); before that change only `WalTree::open_repairing_tail`, now the same call, did. `WalTree::open_strict` refuses such a record with `IncompleteTail` and changes no file. Repair uses the same exclusive locks, file bindings, checkpoint checks and tree-extent preflight as a strict open. The complete generation header and every complete record must validate. Available fixed header fields, full page IDs, and available commit-marker bytes are also checked on the incomplete record. Short payload bytes alone cannot establish the integrity of a missing page image.

The exact commit recorded by the journal must occur in the complete prefix. Recovery preserves the entire validated prefix, including complete batches newer than the journal and any complete checkpoints. A complete corrupt record, incompatible prefix, missing recorded boundary, or incompatible tree extent causes repair to fail before truncation.

The WAL is truncated at the last validated record boundary and synced before recovery advances the journal or writes tree pages. A truncate or sync error stops recovery. `WalTree::open_strict` never trims a torn record; in a salted generation it does cut bytes that carry no valid record header ([WAL space reuse](../research/WAL_SPACE_REUSE.md)). `WalTreeOpenTimings::cut_tail` reports any cut. This operation removes an incomplete append while retaining checkpointed history and complete commits. Generation rotation is independent of tail repair.

## WAL generation rotation

`WalTree::rotate_wal` takes a checkpoint with the writer held exclusively. An empty generation stays active. If it is a successor, the call also finishes any interrupted retirement of the previous WAL. The successor uses the same database identity, the next epoch, and the next LSN and commit sequence. Relative to the original epoch, even generations use the primary file and odd generations use the alternate file. Both names and locks already exist.

Rotation writes and syncs the successor header in the inactive file. It then syncs a journal record selecting the successor and recording the physical extent covered by the checkpoint. After the journal update succeeds, the writer switches handles and truncates and syncs the retired file. A crash before activation leaves the old WAL authoritative. A crash after activation selects the successor even if retirement did not finish. An uncertain journal update leaves both files intact. Reopen syncs the selected journal state before returning a writer, including when the selected WAL is empty.

The journal record for a rotated generation appends four little-endian u64 fields after the original payload. They store the active epoch, first LSN, first commit sequence, and checkpointed physical slot count, including the binding page. The original generation retains the old record layout. A generation switch resets the per-WAL boundary to empty while preserving LSN and commit sequence continuity. Recovery requires every checkpointed slot to remain present before replay can add slots in the active generation.

## Deterministic crash tests

The crash tests capture file images from synced operations and reconstruct interrupted writes at selected byte offsets. They cover WAL appends, recovery journal updates, tree page publication during splits and page reuse, and both directions of WAL rotation. Each recoverable image is opened twice and checked against an ordered reference map and the tree validator. The tests also verify that recovery rejects a missing acknowledged WAL prefix or a torn active WAL header without changing any files.

The tests model selected prefix writes and preserve earlier synced bytes. Filesystem reordering, loss of previously synced bytes, and creation of directory entries are outside this model.
