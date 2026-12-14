# Table storage and reclamation

Catalog and row namespaces share PinCore's B+ tree. Each table's primary key is unique within its namespace. Composite keys occupy a contiguous range. Table scans stop at the exclusive upper fence. Rename carries no row copy, and append-compatible schema changes leave stored rows in place.

Dropping a table makes it immediately inaccessible in new snapshots. Rows survive until a caller invokes `dropped_tables` and runs bounded `purge_dropped` transactions. Each step deletes up to the requested number of row keys. An empty step removes the tombstone. Existing snapshots still resolve earlier catalog and page versions. Raw transaction history limits can apply backpressure to reclamation while readers pin old pages. Retired rows and IDs cannot appear under a recreated name.

Storage pages reclaimed by PinCore participate in its existing generation-safe page reuse. File shrinking and automatic background purging are future work.
