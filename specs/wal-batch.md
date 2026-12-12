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

The caller supplies the expected identity, epoch, and initial position. The opener holds an exclusive file lock, verifies the header against those values, and scans one bounded batch at a time. The initial batch must start at the supplied position. Each later batch starts one LSN after the previous commit marker and uses the next commit sequence. An exhausted counter prevents further appends. An incomplete record, malformed record, or out-of-order batch causes open to fail and leaves the file intact.

Append returns success after writing the complete batch and syncing the file. A transfer or sync error returns `CommitUnknown` and stops further appends until reopen. A complete batch found after reopen may have reached disk before the error, so its presence does not prove a successful acknowledgment. The generation header and batches do not detect loss of a whole suffix at a valid batch boundary. Durable publication of newly created filenames and a trusted recovery boundary remain separate work.

## Staged page changes

A tree mutation can run against a private staged pager. Reads see staged changes first, and allocation and reclamation use the same generation rules as the file pager. The frame budget limits distinct page IDs. Changes to the same ID produce one final image, and a reclaimed slot produces a free-slot image unless reused in that stage. Export returns the images in ascending page-ID order. An empty stage produces no WAL batch.

Any failing tree mutation invalidates the entire stage and prevents export. Dropping a stage discards its images and allocation changes. Page references acquired from it are provisional. Staging leaves the base file untouched. The commit coordinator syncs the WAL before publishing these images to the base file.

## Prototype tree commit

A writer creates a new tree and WAL pair under exclusive locks. It syncs the initial empty tree and WAL generation header before accepting mutations. The two names are created independently. An error during creation can leave an initialized file behind, and file sync does not guarantee durable creation of the directory entries.

For each insert or delete, the writer stages the change and prepares one final image per affected slot. A no-op generates no log record. The writer appends and syncs the WAL batch, writes the images to the tree file, syncs the tree file, and then installs the staged allocator state and acknowledges success.

An ambiguous WAL append or sync failure leaves the tree file untouched and makes the writer unusable. A failure writing or syncing the tree after successful WAL sync reports `RecoveryRequired` with the logged commit metadata and makes the writer unusable. The retained log contains the images needed for recovery.

## Prototype recovery

A WAL-backed tree stores a binding page at ID 1, generation 1. Its payload uses the WAL generation header layout with magic `PNWT` in place of `PNWL`. The tree root is fixed at ID 2, generation 1. The page budget counts tree slots separately from the binding page. The caller must supply a unique database identity when creating each independent pair. Earlier prototype files without this binding are rejected by the WAL-backed opener.

Recovery holds both exclusive locks. It checks both headers against the expected identity, epoch and initial position. Before any replay writes, it validates the complete log, rejects frames targeting the binding page, checks the page budget and confirms that the frame sequence covers a dense final file extent. An incomplete WAL record or an uncovered partial page tail causes open to fail with the original bytes intact.

Recovery then replays batches after the latest checkpoint in order, or all batches if there is no checkpoint. It replaces torn images and completes torn appends using full images from those batches. It syncs the main file, rebuilds page allocation and validates the complete tree before serving it. An interruption during replay can be retried from the beginning. Recovery still validates the full original log, including all checkpoint records. A valid older WAL prefix with the same binding can be indistinguishable from complete history, so detecting that rollback requires a separately persisted recovery boundary. Page-LSN-based replay and WAL recycling remain pending.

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

The writer holds both locks and syncs the tree file before appending and syncing the checkpoint. A checkpoint before the first commit emits no record. Requesting a checkpoint again at the same position returns the existing checkpoint. A checkpoint transfer or sync failure makes the handle unusable and leaves the outcome uncertain. Recovery may use a complete checkpoint found after an ambiguous sync because the main-file sync preceded the checkpoint write.

Recovery checks that each checkpoint names the preceding committed position and the physical extent derived from the log. The last checkpoint defines where applying page images begins. The main file must contain at least its complete slots. Replaying the suffix depends on the synced checkpointed pages remaining intact. Validation still checks every slot in the recovered main file. WAL truncation and durable detection of a rolled-back file or log require a separate protocol.

## Standalone recovery-boundary journal

The journal is a separate, exclusively locked file with three 8,192-byte slots. Slot 1 holds a checksummed binding page at generation 1. Its payload uses the WAL generation header layout with magic `PNWR`. Slots 2 and 3 alternate as the boundary advances. Each checksummed record includes the same binding, the WAL byte offset immediately after a complete batch, the batch's commit marker LSN, and its commit sequence. Generation 1 records an empty boundary in slot 2. The other slot starts blank.

An advance writes the next generation to the inactive slot and syncs the journal before making it current. Reopen chooses the newest valid record. When both slots are valid, their generations must be consecutive and their positions must advance. A torn write confined to the inactive slot leaves the preceding valid copy available. Checksums detect accidental corruption. This protocol assumes a synced slot remains readable and does not detect rollback of the journal itself or repair damage to both slots.

`WalFile::append_with_boundary` returns the exact boundary after a successful WAL sync. `RecoveryJournal::advance` records that boundary. `WalFile::open_with_boundary` checks that the exact batch still exists in the expected WAL generation before returning the handle. This detects an older valid WAL prefix when the journal still records a later batch. The WAL is fully validated and left intact on failure.

The primitives are available independently. The tree commit and recovery paths still use the original two-file protocol. Integrating the journal, ensuring durable publication of its filename, and recycling WAL generations are pending.
