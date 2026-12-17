# Shared decoded nodes during commit staging

Change: the B+ tree reads nodes through `NodeStore::node` as `Arc<Node>` and takes one for
modification with `NodeStore::own`. A node the batch already changed is moved out of the
`NodeBuffer` (no copy); a committed node (from the staging cache or a fresh decode) is copied
once before its first change, so cached committed nodes and older snapshots are never modified.

Host: Windows 11, i9-9900K, Intel SSDPEKNW010T8 NVMe (C:), 100,000-row fixture, 20 commits per
point. `pinprofile batch`, five rounds, alternating which build runs first. Baseline is acbbe53
plus the copy counters only (`pinprofile-copycount-base`); new is the shared-node build.

`arc-summary.csv` (medians; `paired_wins_new` = rounds in which the new build staged faster):

| Layout | Keys | Staging before | After | Δ | Node copies before → after |
|---|---:|---:|---:|---:|---|
| Sequential | 2,000 | 3.64 ms | 2.79 ms | −23.5% (5/5) | 5,959 → 3 |
| Clustered | 128 | 0.49 ms | 0.40 ms | −18.7% (4/5) | 379 → 16 |
| Clustered | 512 | 1.63 ms | 1.43 ms | −12.6% (4/5) | 1,517 → 47 |
| Mixed | 128 | 0.72 ms | 0.70 ms | −3.6% (2/5) | 383 → 65 |
| Mixed | 512 | 3.12 ms | 2.83 ms | −9.5% (5/5) | 1,527 → 229 |
| Scattered | 128 | 1.26 ms | 1.15 ms | −8.2% (3/5) | 384 → 121 |
| Scattered | 512 | 5.34 ms | 5.23 ms | −1.9% (4/5) | 1,530 → 412 |

WAL bytes per commit are identical in every layout. Commit latency (dominated by the two
flushes) does not change outside noise.

The copies that remain equal the number of committed pages the batch changes (`checks_skipped`
in the earlier profile): each is the one copy-on-first-write that keeps committed nodes
immutable. Scattered commits are therefore not copy-bound; their staging time is encoding and
checksumming about 580 changed pages. The ≤4 ms scattered-512 target is not met by this change.

The baseline scattered-512 median here (5.34 ms) is higher than the 4.48 ms recorded at acbbe53
on an earlier day; compare within a table only.

`arc-bad/` (not copied) held a first run whose script reset the layout variables after round 1;
it was discarded.
