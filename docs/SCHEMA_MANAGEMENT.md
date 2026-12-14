# Schema management

A write transaction can create schemas, create or rename tables, add columns, drop tables, and modify rows in one commit. The table name mapping and descriptor share the same transaction. Duplicate names contend on the transactional name record. Catalog allocation contends on the database marker. Table names are scoped to a schema.

Readers resolve metadata using their own snapshot. A rename changes a name mapping and the descriptor while preserving the table ID and row layout. A drop detaches the mapping and descriptor and adds a deletion marker. Recreating a name allocates a new namespace, even during the transaction which drops the original.

Every write stages a validation dependency on the exact descriptor key. The commit coordinator checks committed changes since the writer's snapshot and earlier writes in the same accepted group. A successful DDL ahead of stale DML causes the DML to conflict. DML ahead of DDL can commit in that order. Different rows in an unchanged table remain independent. Group persistence and publication follow the existing Phase 9 protocol.

[Schema versions](SCHEMA_VERSIONING.md) · [Dropped-table cleanup](TABLE_STORAGE.md)
