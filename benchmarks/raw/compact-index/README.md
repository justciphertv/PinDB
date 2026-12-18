# Compact index prototype (`pinprofile compactidx`), Phase 13.6D

Isolated prototype, no format change integrated. The `idxbench` table and its three indexes are
stored as raw entries in one shared B+ tree, built with the real `pincore` B+ tree over a
counting memory pager; only the entry bytes differ between candidates. See
[docs/research/COMPACT_INDEX_FORMAT.md](../../../docs/research/COMPACT_INDEX_FORMAT.md).

Run: `PINBENCH_WORK_DIR=<dir> PINPROFILE_ROWS=100000 PINPROFILE_GROUPS=<g> pinprofile compactidx`.
Page counts are deterministic.

| File | Workload |
|---|---|
| `compactidx-100k-g6250.csv` | `idxbench` insert phase (6,250 groups, `score = id`) |
| `compactidx-100k-g1000.csv` | `walproto sql_indexed` insert phase (1,000 groups, `score = id`) |
| `compactidx-100k-scattered-inserts.csv` | First run, inserts with scattered scores (mirrors neither benchmark; kept because it was reported) |

Validation against the engine: C0 changes 93 and 405 pages per 500-row transaction against the
engine's measured 75–86 and 386 WAL frames.

| Candidate | Bytes/row | Pages/txn (6,250 groups) | Pages/txn (1,000 groups) |
|---|---:|---:|---:|
| C0 current | 201 | 93 | 405 |
| C1 schema-aware | 169 | 75 | 303 |
| C2 + compact integers | 132 | 53 | 179 |
| C3 + unterminated unique text | 130 | 52 | 182 |
| SQLite 3.55.0 (engine) | ≈110 | 35.6 | 125 (3.40.1) |
