# ADR 0014. Direction for WAL write amplification

**Accepted for rule L (owner approval, Phase 13.6C); implemented opt-in.** Rule K and logical
record replay are not approved. The implemented format is specified in
[WAL_V2.md](../WAL_V2.md), including where it deviates from the proposal below (explicit
anchor flags instead of a forced checkpoint). WAL revision 1 stays the default until
qualification and owner review.

Measured after integration (100k rows, Windows NVMe, provisional: C: about 99% full): the
`idxbench` 500-row, three-index insert transaction logs 0.62–0.70 MB in revision 1 and
0.35–0.46 MB in revision 2, but its time per row is unchanged within noise (24.9 µs both),
because WAL write and sync are only about 30% of that commit. See the Phase 13.6C report.

Full-page WAL frames are the largest per-commit storage cost for scattered writes: 3.2–4.1 MB per
512-key or 500-row indexed commit. An isolated prototype (`pinprofile walproto`) re-encoded every
frame of eleven real workloads at 100k and 1M rows and replayed each encoding back to the exact
logged image ([research](../research/HYBRID_WAL_ARCHITECTURE.md),
[raw](../../benchmarks/raw/wal-representations/)).

Decision proposed:

1. Adopt **WAL v2** ([format](../research/WAL_FORMAT_V2.md)): compact full images plus word-wise
   byte deltas, anchored in the log (the first frame of a page in each generation is a full or
   compact image). Page format, journal format and the two-flush commit are unchanged.
2. Reject compression on the commit path (28–68 µs per frame measured for deflate level 1) and
   final-state slot-operation diffs (up to 42% of frames do not replay to identical bytes).
3. Keep checkpoint-anchored deltas (largest reduction, −92% to −99% on scattered writes) as research: they require
   deferred write-back and a torn-safe checkpoint.
4. Pursue background checkpointing ([proposal](../research/BACKGROUND_CHECKPOINTING.md))
   separately.

Consequences: WAL bytes −8% to −93% depending on how often pages are revisited within a
generation; recovery becomes decode-dependent for delta frames and needs one in-memory image per
distinct page in the active generation; older builds reject v2 generations explicitly. The
indexed-insert gap to SQLite is mostly page count (386 vs 125 pages per 500-row commit), so this
decision alone does not meet the release gate; it should be approved together with the compact
index and row encoding work.
