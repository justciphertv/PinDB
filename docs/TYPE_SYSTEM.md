# Native types

| Value | Row encoding | Primary key |
| --- | --- | --- |
| NULL | Null bitmap | Disallowed |
| BOOLEAN | One byte, 0 or 1 | Supported |
| INT8, INT16, INT32, INT64 | Little-endian two's complement | Supported |
| UINT64 | Little-endian unsigned integer | Supported |
| FLOAT32, FLOAT64 | Little-endian IEEE 754 bits | Disallowed |
| TEXT | Valid UTF-8 bytes | Binary UTF-8 byte order |
| BLOB | Arbitrary bytes | Binary byte order |

Catalog tags 1 through 10 identify BOOLEAN, INT8, INT16, INT32, INT64, UINT64, FLOAT32, FLOAT64, TEXT, and BLOB in that order. NULL is encoded independently of the type tag.

Inputs must match the declared type. `cast_integer` is an explicit checked conversion across integer types and reports overflow. The homogeneous `ValueRef::compare` operation orders floats by Rust's total ordering, including signed zero, infinities, and NaNs. Row storage preserves floating-point bits. Comparison of different types or NULL returns a type error. SQL comparison, three-valued logic, and collations are future work.

Exact arithmetic can currently use a signed integer in explicitly documented minor units. A future decimal type should define a signed coefficient, precision and scale in the descriptor, checked arithmetic and conversion, and explicit rounding. The catalog has no decimal tags until those semantics are specified. UUID, date, time, timestamp, and interval tags are also reserved for future specifications.
