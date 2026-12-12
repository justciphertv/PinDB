// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A bounded in-memory pager for exercising the page codec.

use pindb_types::{Error, PageGeneration, PageId, Result};

use crate::format::{PageImage, decode_page, encode_page};

/// A page address scoped to the pager that allocated it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRef {
    id: PageId,
    generation: PageGeneration,
}

impl PageRef {
    pub fn id(self) -> PageId {
        self.id
    }

    pub fn generation(self) -> PageGeneration {
        self.generation
    }

    /// Rebuilds a reference persisted inside another page of the same pager.
    /// Reads still verify the identity and generation against the page image.
    pub(crate) fn from_parts(id: PageId, generation: PageGeneration) -> Self {
        Self { id, generation }
    }
}

/// Reserves a fixed number of page images upfront. Pages are allocated in order
/// and remain allocated until the pager is dropped.
pub struct MemoryPager {
    pages: Vec<PageImage>,
    max_pages: usize,
}

impl MemoryPager {
    pub fn new(max_pages: usize) -> Result<Self> {
        let mut pages = Vec::new();
        pages
            .try_reserve_exact(max_pages)
            .map_err(|_| Error::LimitExceeded)?;
        Ok(Self { pages, max_pages })
    }

    /// Number of pages allocated so far.
    pub fn allocated_pages(&self) -> usize {
        self.pages.len()
    }

    /// Number of pages that can still be allocated.
    pub fn free_pages(&self) -> usize {
        self.max_pages - self.pages.len()
    }

    pub fn allocate(&mut self, payload: &[u8]) -> Result<PageRef> {
        if self.pages.len() >= self.max_pages {
            return Err(Error::LimitExceeded);
        }
        let id = u64::try_from(self.pages.len())
            .ok()
            .and_then(|index| index.checked_add(1))
            .and_then(PageId::new)
            .ok_or(Error::LimitExceeded)?;
        let generation = PageGeneration::INITIAL;
        self.pages.push(encode_page(id, generation, payload)?);
        Ok(PageRef { id, generation })
    }

    pub fn read(&self, page: PageRef) -> Result<&[u8]> {
        let image = &self.pages[self.existing_index(page.id)?];
        Ok(decode_page(image, page.id, page.generation)?.payload)
    }

    pub fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<()> {
        let index = self.existing_index(page.id)?;
        decode_page(&self.pages[index], page.id, page.generation)?;
        self.pages[index] = encode_page(page.id, page.generation, payload)?;
        Ok(())
    }

    fn existing_index(&self, id: PageId) -> Result<usize> {
        id.index()
            .filter(|&index| index < self.pages.len())
            .ok_or(Error::PageNotFound(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::MAX_PAYLOAD_SIZE;

    #[test]
    fn pager_allocates_reads_and_rewrites_pages_independently() {
        let mut pager = MemoryPager::new(2).unwrap();
        let first = pager.allocate(b"first").unwrap();
        let second = pager.allocate(b"second").unwrap();

        assert_eq!(pager.allocated_pages(), 2);
        assert_eq!(pager.free_pages(), 0);
        assert_eq!(first.id().get(), 1);
        assert_eq!(second.id().get(), 2);
        assert_eq!(pager.read(first).unwrap(), b"first");
        pager.write(first, b"updated").unwrap();
        assert_eq!(pager.read(first).unwrap(), b"updated");
        assert_eq!(pager.read(second).unwrap(), b"second");
    }

    #[test]
    fn failures_preserve_existing_pages_and_available_slots() {
        let mut pager = MemoryPager::new(1).unwrap();
        let oversized = [0; MAX_PAYLOAD_SIZE + 1];

        assert_eq!(pager.allocate(&oversized), Err(Error::LimitExceeded));
        let page = pager.allocate(b"kept").unwrap();
        assert_eq!(pager.allocate(b"full"), Err(Error::LimitExceeded));
        assert_eq!(pager.write(page, &oversized), Err(Error::LimitExceeded));
        assert_eq!(pager.read(page).unwrap(), b"kept");
    }

    #[test]
    fn rejects_missing_pages_and_impossible_reservations() {
        let mut empty = MemoryPager::new(0).unwrap();
        let mut other = MemoryPager::new(1).unwrap();
        let page = other.allocate(b"missing").unwrap();

        assert_eq!(empty.read(page), Err(Error::PageNotFound(page.id())));
        assert_eq!(
            empty.write(page, b"missing"),
            Err(Error::PageNotFound(page.id()))
        );
        assert_eq!(empty.allocate(b"full"), Err(Error::LimitExceeded));
        assert!(MemoryPager::new(usize::MAX).is_err());
    }
}
