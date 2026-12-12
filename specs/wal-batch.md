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

Incompleteness describes the byte stream. The recovery protocol must establish a trusted durable boundary before it can discard any suffix. A valid marker alone says nothing about sync or acknowledgment. Generation headers, ordering across batches, WAL file I/O, page-LSN-aware replay and checkpointing are separate from this prototype codec.
