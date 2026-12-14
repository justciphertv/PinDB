# Schema versioning

Each initial table definition starts at schema version 1. Columns use their stable zero-based declared positions as identifiers. Adding a column creates a new version and appends one position. An added column must be nullable or have a non-null constant default. The descriptor records the number of columns at each version and constrains primary-key positions to the initial schema.

Old rows retain their original schema version. Current readers decode the stored prefix and project appended columns from descriptor defaults or NULL. Old snapshots retain the earlier descriptor, layout, and row versions. A write with a stale descriptor fails at commit. Rename changes the catalog record while preserving the row version. A table created with the same name after dropping the earlier one starts fresh in a separate namespace.

Column removal, type changes, column reordering, default changes, and version-history compaction would need a separately designed migration procedure. Phase 10 uses a 32-column cap and supports at most one version per added position.
