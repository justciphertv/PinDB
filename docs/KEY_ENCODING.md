# Primary-key encoding

Table row keys start with byte `0x20` and the big-endian table ID. Each primary-key field follows in declared key order. Signed integer encodings flip the sign bit and use big-endian byte order. Unsigned integers are big endian. Booleans use 0 or 1. For TEXT and BLOB, a zero byte becomes `00 ff` and `00 00` terminates the component. This preserves byte order, including empty strings, embedded zero bytes, and prefix order. Key types and widths come from the descriptor. NULL and floats are forbidden as primary-key components.

An unbounded table scan uses the table prefix as its lower bound and the following table prefix as an exclusive upper bound. Explicit bounds use complete typed keys and preserve inclusion or exclusion. Encoded keys are scoped to the database identity and table ID. A dropped and recreated table rejects prepared keys belonging to the original object.

Deterministic generated composite tuples are sorted by their logical ordering and compared with their encoded ordering in the relational test suite.
