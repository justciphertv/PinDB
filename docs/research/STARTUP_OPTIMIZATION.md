# Startup optimization: keep the integrity checks

> Revised by [ADR 0019](../adr/0019-clean-close-record.md): after a clean shutdown the open now skips both passes when a
> [clean-close record](CLEAN_CLOSE_RECORD.md) matches the files. After any other close both still run.

P1 performance bottleneck at `39d9b59e447488be8a33ae32f2c92f34afd14cbe`. No engine code changed. This run used `pinprofile startup` on the C: Intel NVMe, nominal 16 MiB pool, three trials per size/state, and 20 deliberately uncheckpointed update batches for each dirty trial. The harness sequentially reads the file before opening it, so these are warm-OS observations on a nearly full drive. The fixture is not the three-index fixture used in the matched SQL comparison; the 1M startup tree occupies roughly 94 MB. It cannot establish a trend against earlier timings from different fixtures or revisions.

| Rows | State | End-to-end open | Slot scan | Tree validation | WAL inspect | WAL replay |
|---:|---|---:|---:|---:|---:|---:|
| 10k | clean | 2.54 ms | 0.52 ms | 1.21 ms | 0.02 ms | 0.07 ms |
| 10k | dirty | 23.34 ms | 0.52 ms | 1.29 ms | 3.82 ms | 12.25 ms |
| 1M | clean | 200.72 ms | 62.03 ms | 135.55 ms | 0.02 ms | 0.10 ms |
| 1M | dirty | 387.89 ms | 65.22 ms | 139.37 ms | 5.97 ms | 124.48 ms |

Values are per-column medians, not a decomposition of one sample. At 1M the two integrity passes account for almost all clean open. Warm sequential reading of the same clean tree took 16.79 ms, a diagnostic lower bound on transfer alone, not a measured optimization. The 1M open/close cycle measured 229.45 ms mean over 30 cycles. Both clean-open sizes miss the existing 2 ms / 30 ms phase targets. No 10M run or SQLite startup comparison here. [Raw results](../../benchmarks/raw/codex-engine-39d9b59/startup.stdout).

`WalTree::open_inner` (`crates/pincore/src/wal_tree.rs:439–591`) verifies the journal and WAL before using the file pager. `FilePager::from_store` (`crates/pincore/src/file_pager.rs:68–92`) visits every physical slot, validates slot identity/state/checksum and reconstructs the allocator. `BTree::validate` (`crates/pincore/src/btree.rs:546–589,1224–1269`) separately follows reachable page references, validating node records, ordering/ranges and links. Full-slot validation is not a substitute for reachability checks, and checking reachable nodes cannot certify free or unreachable slots. `wt-page2` already changes the scan and page-store seams; no competing implementation here.

Next, test bounded sequential reads for the allocator pass without changing slot validation, read error ordering, traversal, recovery, free-slot reconstruction or file format. Retain only if paired clean and dirty opens improve against corruption/range/link/generation tests and a memory bound. A bounded reuse of recently validated immutable images could avoid some reads; it needs proof that reuse covers exactly the already-checked image at the same open epoch and does not allow a corrupted slot to escape validation. Persistent metadata, incremental validation, and lazy validation are architecture research only; none was enabled.
