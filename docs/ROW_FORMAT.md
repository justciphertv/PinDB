# Binary row format

A row begins with one format byte (1) and one table-local schema version byte. The descriptor supplies the number and types of stored columns for that schema version. A NULL bitmap follows, least significant bit first, rounded up to a byte. The fixed region has one slot per stored column in declaration order. Fixed values are little endian. A text or binary slot is a little-endian unsigned 16-bit cumulative end offset into the trailing variable payload. Null fields consume no variable bytes. Fixed slots reserve their width even when null.

The decoder validates size, format, version, bitmap, nullability, monotonically increasing offsets, and full payload consumption. It validates UTF-8 and booleans when the addressed field is decoded. Projection avoids reading unrelated field contents and leaves text or binary values borrowed. PinCore verifies page checksums before granting access.

The current row cap is 2,048 encoded bytes. The 1,024-byte key cap includes its namespace and escaped primary-key components. A row, key, or descriptor that exceeds its cap returns an error. Neither overflow pages nor chunked large objects are provided. `RowLayout::encode_into` permits caller-owned buffer reuse.

The account benchmark has 39 bytes per row before the encoded key, tree slot, and page overhead. This includes a 2-byte header, 1-byte bitmap, 20 fixed/directory bytes, and 16 bytes of text. Fixed slots avoid repeated tags or names. Alternative layouts require a measured improvement and a versioned format.
