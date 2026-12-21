# B+ tree balancing (Phase 13.6D, stage B)

Policy for where full nodes split, when records move between siblings, and when siblings
merge. Page, node and record formats are unchanged: every policy below produces pages that
earlier builds read.

## Policy

| Situation | Action |
|---|---|
| Insert past a leaf's last key (right edge, or the end of a run) | `Append`: target 87.5–98% left-leaf fill, falling back to a balanced split when no cut fits. Interior append splits still target 87.5–90%. |
| Insert right after the batch's previous insert, after a run of ≥ 32 adjacent inserts | `After`: split just after the new key, whatever the fill. A table or index appended in key order inside the shared tree (other namespaces after it) then packs leaves like a right-edge append. |
| Insert that ends a short run of related keys | `RunEnd`: split after it if the left leaf stays ≥ 7/8 full. |
| Any other insert into a full leaf (random) | 1. **Redistribute**: move records to the right, else left, sibling under the same parent when the pair's use is ≤ 15/16 of two pages; rewrite the separator. 2. Otherwise **2→3 split**: re-spread the leaf and a full same-parent sibling over three pages (about two thirds full each), rewrite the old separator and insert one new one. 3. Otherwise a balanced two-way split. |
| Interior node full | `Append` if the separator lands at the node end, `After` for a run, else balanced. |
| Delete | Merge with a same-parent sibling whenever the two fit in one page (unchanged). An empty node, or a unary interior, must merge or borrow. |

The run detector is per staging batch (`NodeBuffer::note_insert`): the previous inserted key
and the count of consecutive adjacent inserts. It is only a placement hint; any answer leaves
the tree correct.

## Measurements

`pinprofile fill` commits batches of 500 keys through the real staging path, validates the
tree, and reports occupancy, structural changes (`btree::balance_stats`) and WAL bytes. Keys
are 12–24 bytes and values 8 bytes (60 bytes for the interleaved row namespace; 0–200 bytes
for `varlen`), the sizes key format 2 produces. Raw data and scripts:
`benchmarks/raw/btree-balancing/`. Windows 11, i9-9900K, NVMe C: (98–100% full; occupancy,
page counts and WAL bytes are deterministic, commit times are provisional and vary ±30%
between builds that write identical bytes, so WAL bytes are the write-cost measure).

Builds: **base** = the policy at `c78a260` (instrumented only); **shipped** = this policy;
**no 3-way** = shipped without the 2→3 split. The rejected hysteresis variants are below.

### 200,000 keys

| Workload | Leaf fill base → shipped | Leaf pages | WAL bytes / insert | Splits / 1k inserts | 2→3 / 1k | Redistributions / 1k |
|---|---|---|---|---:|---:|---:|
| Sequential | 0.900 → 0.900 | 629 → 629 | 68 → 68 | 3.15 | 0 | 0 |
| Random | 0.672 → **0.762** | 842 → 743 | 4,178 → 3,979 (−4.8%) | 2.38 | 1.34 | 5.01 |
| Clustered (runs of 16) | 0.640 → 0.630 | 884 → 898 | 550 → 559 (+1.7%) | 4.46 | 0.04 | 0.95 |
| Interleaved (3 namespaces) | 0.552 → **0.896** | 1,800 → 1,109 | 167 → 136 (−18%) | 5.56 | 0 | 0 |
| Variable-length values | 0.673 → **0.758** | 4,210 → 3,735 | 6,877 → 6,927 (+0.7%) | 11.88 | 6.87 | 25.64 |
| Churn (insert, delete half, repeat) | 0.684 → 0.729 | 195 → 183 | 5,651 → 5,381 (−4.8%) | 2.12 | 1.50 | 5.50 |

Without the 2→3 split, random fill is 0.749 and variable-length 0.746, with 59–60% more
two-way splits; the 2→3 split adds 1–1.5 points of fill and cuts two-way splits by 37% at no
WAL cost.

Non-root interior fill is 0.80 for sequential and 0.84 for interleaved loads. The earlier
"interior fill 0.40" figure averaged the root with two level-1 nodes; the root's fill only
reflects how many children the level below has, so `TreeStats::nonroot_interior_fill`
excludes it. Tree height is 3 in every case, as before.

### Rejected: merge hysteresis

Merging only below 3/8 full into a result of at most 3/4 page (and a milder variant: merge
whenever the result is at most 7/8 page) was meant to stop split/merge cycles. Under churn it
did the opposite of its purpose, so it is not shipped:

| Churn, 200k | Leaf fill | Leaf pages | WAL bytes / insert | Merges / 1k deletes | Splits / 1k inserts |
|---|---:|---:|---:|---:|---:|
| Merge when the pair fits (shipped) | 0.729 | 183 | 5,381 | 3.54 | 2.12 |
| Merge to ≤ 7/8 page | 0.577 | 231 | 5,587 | 2.61 | 1.92 |
| Merge below 3/8, to ≤ 3/4 page | 0.490 | 272 | 5,801 | 1.54 | 1.51 |

Fewer merges left sparse leaves, which cost more pages and more WAL bytes per insert than the
merges saved; no workload showed repeated split/merge cycles with the shipped policy.

## Targets

| Target | Result |
|---|---|
| ≥ 80% leaf fill for representative workloads | **Met** for sequential (90%) and interleaved (90%); **missed** for random (76%), variable-length (76%), churn (73%) and clustered (63%). |
| Interior fill without deeper trees | Non-root interiors 80–89% for sequential and interleaved loads; height unchanged. |
| No added write amplification | WAL bytes per insert fall 5–18% except clustered (+1.7%) and variable-length (+0.7%). |

Clustered runs of 16 adjacent keys at random positions are the main miss: each run is too
short to be treated as sequential and its inserts mostly land in the middle of leaves that
then split in half. Getting above 80% for random inserts would need wider (3→4) spreading or
deferred splits, which rewrite more pages per split; neither is implemented.

## Tests

- `btree::tests::redistribution_and_three_way_splits_keep_random_leaves_full_and_correct`:
  30,000 random inserts and replacements of 0–120-byte values, then deletes of two thirds,
  against a model, with full validation; random fill above 72%.
- `btree::tests::runs_inside_the_tree_pack_leaves_like_appends_at_the_right_edge` and the
  existing split, merge, borrow and model tests.
- `write_back::tests::buffered_batches_match_unbuffered_commits_and_the_model` (buffered
  staging, including the run detector, against unbuffered commits).
- The crash matrix and recovery tests run with the new policy unchanged.

## Linux follow-up

The historical measurements above use the previous 90% leaf ceiling. See [the 98% append experiment](../benchmarks/raw/linux-tree/README.md) for current results, including the variable-length regression.
