# Catalog architecture

The catalog uses typed internal records in the shared B+ tree. A database opens through the relational API only when its catalog marker has a recognized version and matches the database identity in PinCore's file binding. The reserved `public` schema must have identifier 1.

| Tag | Key suffix | Value |
| --- | --- | --- |
| 0x00 | None | `PNRC`, little-endian u16 format version 1, 16-byte database identity, little-endian u64 next object ID |
| 0x01 | Schema name | Little-endian u64 schema ID |
| 0x02 | Big-endian u64 schema ID, then table name | Little-endian u64 table ID |
| 0x03 | Big-endian u64 table ID | Versioned table descriptor |
| 0x04 | Big-endian u64 retired table ID | Empty tombstone |
| 0x05 | Big-endian u64 schema ID, then index name | Little-endian u64 table ID, then index ID |
| 0x06 | Big-endian u64 retired index ID | Empty tombstone |
| 0x20 | Big-endian u64 table ID, then encoded primary key | Versioned row |
| 0x21 | Big-endian u64 index ID, then index components and key suffix | Index entry ([INDEX_KEY_ENCODING.md](INDEX_KEY_ENCODING.md)) |

Creation uses exclusive PinCore file creation followed by one durable transaction containing the marker and default schema. If setup stops before that transaction becomes durable, the surviving PinCore files have no relational marker. Relational open rejects them. Retain the files for diagnosis or explicitly create a new database at fresh paths. A commit with an uncertain outcome requires reopening before deciding whether creation succeeded.

A single transactional allocator advances as an object is created. Concurrent object allocation can conflict even when names differ. Committed IDs survive reopen and are never recycled. A definition observed only in a transaction that later rolls back has provisional identity. PinCore will still open a relational database as raw key-value storage. Applications must keep ownership at the relational API and avoid editing reserved keys through the raw API.

The table record starts with format byte 1, table ID, schema ID, length-prefixed name, column and key counts, key positions, and the schema-version column-count history. Each column carries a length-prefixed name, type tag, nullability byte, and default tag with optional length-prefixed value. Names are 1–63 ASCII bytes beginning with a lowercase letter or underscore. Subsequent bytes may include digits. The `pin_` prefix is reserved. Constraint metadata for primary keys and nullability lives in the descriptor. A descriptor with secondary indexes, CHECK constraints or foreign keys is written in format 2, which appends tagged sections ([INDEX_CATALOG.md](INDEX_CATALOG.md), [CONSTRAINTS.md](CONSTRAINTS.md)); format 1 is still written for tables without them.
