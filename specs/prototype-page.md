# Prototype page layout

A page image is exactly 8,192 bytes. Multi-byte integers are little-endian. Offsets are zero-based.

| Offset | Bytes | Field | Valid values |
| ---: | ---: | --- | --- |
| 0 | 4 | Magic | ASCII `PINP` |
| 4 | 2 | Layout revision | `1` |
| 6 | 1 | Kind | `1` for live data, `2` for a free slot |
| 7 | 1 | Reserved | Zero |
| 8 | 8 | Page identifier | Nonzero and equal to the expected page identifier |
| 16 | 8 | Allocation generation | Nonzero and equal to the expected generation |
| 24 | 4 | Payload length | 0 through 8,160 inclusive for live data. Zero for a free slot. |
| 28 | 4 | Checksum | CRC32C of bytes 0–27 followed by bytes 32–8191 |
| 32 | 8,160 | Payload area | Payload followed by zero padding |

CRC32C uses the reflected Castagnoli polynomial, an all-ones initial value, and an all-ones final XOR. The checksum detects accidental corruption. The decoder checks the magic and layout revision before interpreting revision-specific fields.

This is an internal prototype layout. Each slot starts at allocation generation one. The memory pager increments the generation whenever it reuses a freed slot and retires slots freed at the maximum generation. Page LSNs, database identity, and authentication will be specified as persistence and encryption are implemented. The stable file format requires a separate specification and compatibility fixtures.

## Prototype page files

A file is a dense sequence of these images. Page ID `n` begins at byte `(n - 1) * 8192`. Reads and overwrites use the caller's expected ID and generation. Writes may append the next ID or overwrite an existing validated page. A file with a partial tail fails to open. Aligned images are validated on access.

The store holds an exclusive OS file lock through its open handle and serializes seek and transfer through one synchronized cursor. The lock coordinates cooperating openers on a supported local filesystem. File replacement and direct mutation by other tools are outside this contract. Creation uses an exclusive create and fails if the path exists.

Page transfers retry short and interrupted I/O. A write or sync failure stops further access through that handle. Reopen checks the length and page access checks the image checksum, so an interrupted overwrite may be reported as corruption. Sync requests a flush of the file and its metadata. Recovering from torn writes, durable publication of new filenames, and atomic updates across pages require later storage protocols.

## File allocator

A free slot stores its last allocation generation and a zero-filled payload area. Its checksum covers the same bytes as a live page. Empty live pages keep kind 1. The file pager validates every slot on open and reserves space for the free list up to the configured capacity. Capacity must include all physical slots, including retired ones.

Freeing a live page writes its free-slot image. Reuse replaces that image with live data and increments the generation. A free slot at the maximum generation stays retired after reopen. Reuse takes the most recently freed slot first during a session. Reopening rebuilds the list from slot IDs so the highest reusable ID goes first. The pager updates its accounting after a complete write and returns a separate stale-reference error for older generations.

Dense files with only live images can be opened by the file pager. The low-level live-page decoder rejects free-slot images. Reopen validates the observable file contents. A crash can lose unsynced transitions, and a torn transition can make the file fail validation. The page file has no database identity and provides no multi-page recovery.

## Dedicated tree files

A prototype tree file reserves page ID 1 at generation 1 as the permanent root. The file contains one tree. On reopen, validation checks the tree structure, page generations, leaf links, root entry count, and reachability of every live allocation.

Tree mutations use the same implementation for both pagers. File-backed mutations write pages in place. If a tree mutation errors after a complete page write, the file handle rejects further operations and must be reopened. The store also stops after a transfer or sync failure. Reopen can detect structural inconsistencies and unlinked allocations. A structurally valid partial mutation can still survive an error or crash. Atomic updates across pages require WAL and recovery.
