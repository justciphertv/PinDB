# Relational architecture

The `pincore::relational` module layers typed tables and a transactional catalog over the existing shared `Database`. It uses the same snapshot registry, commit coordinator, B+ tree, page cache, WAL, and recovery journal as the raw key-value API. No new crate or runtime dependency is required.

```mermaid
flowchart TD
    API[Native Rust API] --> REL[Relational tables and constraints]
    REL --> CAT[Catalog records]
    REL --> ROW[Typed row and primary-key encoders]
    CAT --> TX[PinCore transaction manager]
    ROW --> TX
    TX --> TREE[Shared B+ tree and versioned cache]
    TX --> WAL[WAL and recovery journal]
```

A table occupies a contiguous bytewise key range. A single transaction can change multiple tables and catalog records under one durability boundary. Opened table handles hold a decoded descriptor for one transaction. A later transaction resolves its own snapshot's metadata.

A tree per table would introduce a persistent root directory and changes to multi-root staging, publication, checkpointing, and allocation. SQLite uses this organization, including roots recorded in its schema table. A shared tree reuses PinCore's established recovery protocol at the cost of a per-key prefix and a common tree. Secondary indexes can later use independent namespaces. [SQLite file format](https://www.sqlite.org/fileformat2.html) · [Storage decision](adr/0010-relational-catalog-and-storage.md)

See [native API](RELATIONAL_API.md), [binary rows](ROW_FORMAT.md), and [relational performance](RELATIONAL_PERFORMANCE.md).
