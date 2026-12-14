# ADR 0010 — Shared tree, catalog, and native formats

**Status** Accepted for Phase 10.

Store internal catalog records and table rows in disjoint ranges of PinCore's existing tree. Keep a database-bound version marker, transactional object allocator, name mappings, and immutable typed descriptors. Store rows with a null bitmap and schema-resolved slots. Use terminator-escaped byte fields and big-endian sign-adjusted numbers for primary keys.

A tree per table would improve physical ownership and may improve locality. It would require multi-root publication and recovery. Ordinary relational system tables would create a circular bootstrap dependency. Dynamic value tags and text serialization would duplicate schema metadata and complicate projection. Adopt namespaced storage and binary types until benchmarks or new features establish a concrete need for another format. [SQLite's per-table roots](https://www.sqlite.org/fileformat2.html)
