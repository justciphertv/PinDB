# Prototype page layout

A page image is exactly 8,192 bytes. Multi-byte integers are little-endian. Offsets are zero-based.

| Offset | Bytes | Field | Valid values |
| ---: | ---: | --- | --- |
| 0 | 4 | Magic | ASCII `PINP` |
| 4 | 2 | Layout revision | `1` |
| 6 | 1 | Kind | `1` for opaque data |
| 7 | 1 | Reserved | Zero |
| 8 | 8 | Page identifier | Nonzero and equal to the expected page identifier |
| 16 | 8 | Allocation generation | Nonzero and equal to the expected generation |
| 24 | 4 | Payload length | 0 through 8,160 inclusive |
| 28 | 4 | Checksum | CRC32C of bytes 0–27 followed by bytes 32–8191 |
| 32 | 8,160 | Payload area | Payload followed by zero padding |

CRC32C uses the reflected Castagnoli polynomial, an all-ones initial value, and an all-ones final XOR. The checksum detects accidental corruption. The decoder checks the magic and layout revision before interpreting revision-specific fields.

This is an internal prototype layout. Each slot starts at allocation generation one. The memory pager increments the generation whenever it reuses a freed slot and retires slots freed at the maximum generation. Page LSNs, database identity, file offsets, and authentication will be specified as persistence and encryption are implemented. The stable file format requires a separate specification and compatibility fixtures.
