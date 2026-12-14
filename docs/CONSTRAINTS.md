# Relational constraints

| Constraint | Enforcement |
| --- | --- |
| Primary-key shape and type | Full, typed, ordered key components |
| Primary-key uniqueness | One physical key per logical row; duplicate inserts fail locally and concurrent same-key writes conflict |
| NOT NULL | Validation before staging, checked in row framing |
| Type and column count | Exact declared types; excess fields rejected |
| Defaults | Constant defaults fill omitted trailing columns; nullable omitted columns without defaults become NULL |
| Size | PinCore limits apply to the encoded key, row, and catalog record |
| DDL versus DML | Commit-time validation of the descriptor dependency |

Upsert replaces the full row or inserts it if absent. Update requires the old row. A primary-key move stages old-key deletion and new-key insertion atomically and rejects an occupied destination. Batch insertion and same-key batch update validate the complete batch before staging changes. Duplicate input keys fail even for batch update.

Snapshot isolation still permits write skew for application invariants across disjoint write sets. Predicate validation, general UNIQUE, CHECK, foreign keys, generated columns, and cascading actions remain future work.
