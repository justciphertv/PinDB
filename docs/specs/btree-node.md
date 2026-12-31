# Slotted page and B+ tree node layout

This layout is an internal prototype carried inside the payload of a [prototype page](prototype-page.md). Multi-byte integers are little-endian. Offsets are zero-based and relative to the structure being described. Nothing here is a stable file format.

## Slotted area

A slotted area holds an ordered list of variable-length records in a fixed number of bytes, from 8 to 65,535. The slot directory grows up from the header and the record heap grows down from the end of the area.

| Offset | Bytes | Field | Valid values |
| ---: | ---: | --- | --- |
| 0 | 2 | Slot count `n` | `8 + 4n` must not exceed the heap start |
| 2 | 2 | Heap start | From the directory end through the area size |
| 4 | 4 | Reserved | Zero |
| 8 | `4n` | Slot directory | One entry per record, in logical order |

Each slot entry is a 2-byte record offset followed by a 2-byte record length. A record lies at or after the heap start and ends at or before the area end. Records do not overlap. A zero-length record may share its offset with another record. Records can be stored in the heap in any order. Logical order comes from the directory.

Every byte outside the header, the directory and the live records is zero. Deleting or shrinking a record zeroes the freed bytes, which remain as fragments inside the heap until compaction. The decoder rejects a directory that runs past the heap start, a heap start outside the area, out-of-bounds or overlapping records, nonzero reserved bytes and nonzero free space. A read snapshot loads pages with a lighter decoder that keeps the header, directory and record-bounds checks and leaves overlap, free space and key order to the full decoder, which every write path, the validator and `check_pages_on_read` use ([ADR 0026](../adr/0026-lighter-page-checks-on-read.md)).

- Free space is the area size minus the header, the directory and the live record bytes, which equals the contiguous gap plus the fragments.
- An insert needs the record length plus 4 bytes of free space. When the contiguous gap between the directory and the heap is too small, the area compacts first.
- Compaction rewrites the records against the end of the area in directory order and zeroes the rest.
- An update that does not grow a record rewrites it in place. A larger record is relocated, and the old bytes count as free space for the size check.
- A record that cannot fit returns `PageFull` and leaves the area unchanged. A slot index outside the directory returns `SlotOutOfRange`.

## B+ tree node

Each tree node fills one page payload of exactly 8,160 bytes. The payload is a 24-byte node header followed by an 8,136-byte slotted area.

| Offset | Bytes | Field | Valid values |
| ---: | ---: | --- | --- |
| 0 | 1 | Kind | `1` for a leaf, `2` for an interior node |
| 1 | 1 | Reserved | Zero |
| 2 | 2 | Level | `0` for leaves and nonzero for interior nodes |
| 4 | 4 | Root entry count | Nonzero on a counted interior root. Zero on other nodes and on legacy interior roots. |
| 8 | 8 | Link page identifier | See below |
| 16 | 8 | Link allocation generation | See below |
| 24 | 8,136 | Slotted area | Node records in strictly ascending key order |

A link is a page reference. Identifier and generation are either both nonzero or both zero, meaning no link. In a leaf, the link is the right sibling, and the rightmost leaf has no link. In an interior node, the link is the leftmost child and must be present.

Records compare keys as unsigned bytes in lexicographic order. Every record starts with a 2-byte key length of at most 1,024, followed by the key.

- A leaf record continues with the value, which takes the rest of the record and is at most 2,048 bytes.
- An interior record continues with a 16-byte child reference, an 8-byte identifier and an 8-byte generation, both nonzero. An interior node has at least one record.

In an interior node with leftmost child `c0` and records `(k1, c1)` through `(kn, cn)`, `c0` holds keys below `k1` and `ci` holds keys greater than or equal to `ki` and below `k(i+1)`, or below the parent's upper bound for `cn`. A child's level is exactly one less than its parent's, so every leaf is at the same depth.

## Tree operations

- The maximum key and value sizes ensure that two maximum leaf records, or three maximum interior records with their slots, fit in one node. An overflowing node can therefore always split into two halves that fit. Compile-time assertions check this bound.
- An append to the rightmost leaf prefers the densest feasible split that fills the left leaf to between 87.5% and 98% of its record capacity (interior nodes stop at 90%, to leave room for new separators). An insert that ends a run of related keys splits right after it, or right before it, when the left leaf stays at least 87.5% full, and a sequential insert inside a node splits right after it whatever the fill. Other splits choose the point that minimizes the larger half. A leaf split copies the first key of the right half into the parent and links the left leaf to the new right leaf. An interior split moves the middle record up. The record's child becomes the new right node's leftmost child.
- The root page never moves. When the root splits, its two halves move to new pages and the root becomes an interior node one level higher.
- Before splitting, an insert checks that the pager can supply one page per tree level plus one. Otherwise it returns `LimitExceeded` without changing the tree.
- Deletion from a non-root leaf tries a merge only when the leaf is then under half full (its free space exceeds half the node capacity), as SQLite rebalances only underfull pages. A fuller leaf is written as it is, so leaves can stay between half full and full after deletes. Deletion tries the right sibling and then the left sibling under the same parent. A merge retains the left page, removes the parent separator, and frees the right page after updating links. Leaf merges adopt the right page's sibling link. Interior merges insert the parent separator and the right node's leftmost child between the two record lists.
- Merges cascade up the tree. A non-root parent with one child must merge or borrow a child from an adjacent interior sibling. Borrowing rotates a separator through the grandparent and requires room for the replacement separator. If neither repair fits, the lower merge is deferred. The root uses its existing page for the remaining child's contents when it shrinks. Deleting the last record releases any remaining empty branches.
- Range scans descend to the lower bound, then follow sibling links. Each scan visits at most as many leaves as the pager has allocated, and it reports corruption when sibling keys are out of order.
- The interior root tracks the number of live entries as a little-endian unsigned 32-bit integer. Inserts and deletes update the count, and replacements leave it unchanged. A successful mutation reconstructs a legacy root's count by validating the tree first. A new entry beyond the counter's maximum returns `LimitExceeded`. Deletion checks this count to detect the final entry and validates the full tree before freeing its remaining branches.
- The validator decodes every reachable page. It checks key order, separator bounds, levels, single reachability, the sibling chain and the stored count when present. It reports the height, page counts and entry count.
