# ADR 0002. Memory pager reclamation

Implemented for the in-memory prototype.

## Decision

The pager reserves a fixed number of slots. New slots receive consecutive one-based page IDs and start at allocation generation one. Freeing a page makes its slot available for reuse. Allocation draws from the free list in last-in, first-out order before creating a new slot. Reuse advances the slot's allocation generation before publishing its new page image. A slot freed at the maximum generation is retired for the rest of the pager's lifetime.

Page references remain scoped to their issuing pager. A reference to a prior generation returns `StalePage`. A matching reference to a free or retired slot returns `PageNotFound`. A reference from a future generation returns `Corruption`. Reads, writes and frees validate the current page image. Failed writes and allocations preserve the existing images and slot accounting.

`allocated_pages()` counts live slots. `free_pages()` counts reusable and unused slots. The B+ tree uses the available count to check capacity before a split.

## Ownership

The caller must remove all live links to a page before freeing it. B+ tree merges publish the updated parent and sibling links before freeing removed pages. The page encoding is unchanged. A future file allocator needs recovery rules for persisting allocation state and determining when a freed slot can be reused.
