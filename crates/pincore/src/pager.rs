// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A bounded in-memory pager for exercising the page codec.
//!
//! Freed pages return their slot to a LIFO free list. Each allocation of a slot
//! bumps its generation, so a reference to an earlier use of the slot is
//! rejected instead of reading or overwriting the new contents. The decision is
//! recorded in `docs/adr/0002-page-reclamation.md`.

use std::{borrow::Cow, cmp::Ordering};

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

/// Storage operations shared by the memory and file B+ tree backends.
pub trait TreePager {
    type Error: From<Error>;

    fn allocated_pages(&self) -> usize;
    fn free_pages(&self) -> usize;
    fn allocate(&mut self, payload: &[u8]) -> std::result::Result<PageRef, Self::Error>;
    fn read(&self, page: PageRef) -> std::result::Result<Cow<'_, [u8]>, Self::Error>;
    /// Processes a validated payload while it is borrowed from the backend.
    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> std::result::Result<T, Self::Error> {
        Ok(decode(self.read(page)?.as_ref())?)
    }

    fn write(&mut self, page: PageRef, payload: &[u8]) -> std::result::Result<(), Self::Error>;
    fn free(&mut self, page: PageRef) -> std::result::Result<(), Self::Error>;

    /// Runs one logical mutation. A backend may invalidate its handle if an
    /// error follows a partial update.
    fn apply_mutation<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> std::result::Result<T, Self::Error>,
    ) -> std::result::Result<T, Self::Error>
    where
        Self: Sized,
    {
        operation(self)
    }
}

/// One physical slot. Slot `i` is addressed by page identifier `i + 1`.
struct Slot {
    /// Generation of the most recent allocation of this slot.
    generation: PageGeneration,
    /// The encoded page, or `None` while the slot is free.
    image: Option<PageImage>,
}

/// Reserves a fixed number of page slots upfront. Freed slots are reused
/// most-recently-freed first, before any new slot is appended, so identifiers
/// never exceed the capacity given to [`MemoryPager::new`].
pub struct MemoryPager {
    slots: Vec<Slot>,
    /// Indices of free slots, last in first out.
    free_slots: Vec<usize>,
    max_pages: usize,
    live_pages: usize,
}

impl MemoryPager {
    pub fn new(max_pages: usize) -> Result<Self> {
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(max_pages)
            .map_err(|_| Error::LimitExceeded)?;
        let mut free_slots = Vec::new();
        free_slots
            .try_reserve_exact(max_pages)
            .map_err(|_| Error::LimitExceeded)?;
        Ok(Self {
            slots,
            free_slots,
            max_pages,
            live_pages: 0,
        })
    }

    /// Number of live pages: allocated and not yet freed.
    pub fn allocated_pages(&self) -> usize {
        self.live_pages
    }

    /// Number of unused or reusable slots, excluding retired slots.
    pub fn free_pages(&self) -> usize {
        self.max_pages - self.slots.len() + self.free_slots.len()
    }

    /// Allocates a page holding `payload`. A reused slot gets the next
    /// generation. Fails without changing the pager when no slots are available
    /// or the payload is too large.
    pub fn allocate(&mut self, payload: &[u8]) -> Result<PageRef> {
        if self.free_pages() == 0 {
            return Err(Error::LimitExceeded);
        }
        let reuse = self.free_slots.last().copied();
        let (index, generation) = match reuse {
            Some(index) => {
                let slot = self
                    .slots
                    .get(index)
                    .ok_or(Error::Corruption("free list entry out of range"))?;
                let generation = slot
                    .generation
                    .checked_next()
                    .ok_or(Error::Corruption("exhausted slot on free list"))?;
                (index, generation)
            }
            None => (self.slots.len(), PageGeneration::INITIAL),
        };
        let id = u64::try_from(index)
            .ok()
            .and_then(|index| index.checked_add(1))
            .and_then(PageId::new)
            .ok_or(Error::LimitExceeded)?;
        let image = encode_page(id, generation, payload)?;
        let slot = Slot {
            generation,
            image: Some(image),
        };
        if reuse.is_some() {
            let target = self
                .slots
                .get_mut(index)
                .ok_or(Error::Corruption("free list entry out of range"))?;
            *target = slot;
            self.free_slots.pop();
        } else {
            self.slots.push(slot);
        }
        self.live_pages += 1;
        Ok(PageRef { id, generation })
    }

    /// Frees a live page. A slot at the maximum generation is retired.
    ///
    /// An already freed page returns [`Error::PageNotFound`]. A reference
    /// from an earlier allocation returns [`Error::StalePage`].
    pub fn free(&mut self, page: PageRef) -> Result<()> {
        let index = self.checked_slot(page)?;
        self.decode_slot(index, page)?;
        self.slots[index].image = None;
        self.live_pages -= 1;
        if page.generation.checked_next().is_some() {
            self.free_slots.push(index);
        }
        Ok(())
    }

    pub fn read(&self, page: PageRef) -> Result<&[u8]> {
        let index = self.checked_slot(page)?;
        self.decode_slot(index, page)
    }

    pub fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<()> {
        let index = self.checked_slot(page)?;
        self.decode_slot(index, page)?;
        self.slots[index].image = Some(encode_page(page.id, page.generation, payload)?);
        Ok(())
    }

    fn decode_slot(&self, index: usize, page: PageRef) -> Result<&[u8]> {
        let image = self.slots[index]
            .image
            .as_ref()
            .ok_or(Error::PageNotFound(page.id))?;
        Ok(decode_page(image, page.id, page.generation)?.payload)
    }

    /// Resolves a reference to its slot. An exact generation match must name a
    /// live page. An older generation is stale, and a newer one cannot come from
    /// this pager, so it is reported as corruption.
    fn checked_slot(&self, page: PageRef) -> Result<usize> {
        let index = page
            .id
            .index()
            .filter(|&index| index < self.slots.len())
            .ok_or(Error::PageNotFound(page.id))?;
        let slot = self.slots.get(index).ok_or(Error::PageNotFound(page.id))?;
        match page.generation.cmp(&slot.generation) {
            Ordering::Equal if slot.image.is_some() => Ok(index),
            Ordering::Equal => Err(Error::PageNotFound(page.id)),
            Ordering::Less => Err(Error::StalePage(page.id)),
            Ordering::Greater => Err(Error::Corruption("reference from a future generation")),
        }
    }
}

impl TreePager for MemoryPager {
    type Error = Error;

    fn allocated_pages(&self) -> usize {
        self.allocated_pages()
    }

    fn free_pages(&self) -> usize {
        self.free_pages()
    }

    fn allocate(&mut self, payload: &[u8]) -> Result<PageRef> {
        self.allocate(payload)
    }

    fn read(&self, page: PageRef) -> Result<Cow<'_, [u8]>> {
        self.read(page).map(Cow::Borrowed)
    }

    fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<()> {
        self.write(page, payload)
    }

    fn free(&mut self, page: PageRef) -> Result<()> {
        self.free(page)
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
        assert_eq!(empty.free(page), Err(Error::PageNotFound(page.id())));
        assert_eq!(empty.allocate(b"full"), Err(Error::LimitExceeded));
        assert!(MemoryPager::new(usize::MAX).is_err());
    }

    #[test]
    fn freed_slots_are_reused_last_in_first_out_with_a_new_generation() {
        let mut pager = MemoryPager::new(3).unwrap();
        let a = pager.allocate(b"a").unwrap();
        let b = pager.allocate(b"b").unwrap();
        let c = pager.allocate(b"c").unwrap();
        pager.free(a).unwrap();
        pager.free(b).unwrap();
        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(pager.free_pages(), 2);

        let d = pager.allocate(b"d").unwrap();
        let e = pager.allocate(b"e").unwrap();
        assert_eq!(d.id(), b.id());
        assert_eq!(e.id(), a.id());
        assert_eq!(d.generation().get(), 2);
        assert_eq!(e.generation().get(), 2);
        assert_eq!(pager.read(d).unwrap(), b"d");
        assert_eq!(pager.read(e).unwrap(), b"e");
        assert_eq!(pager.read(c).unwrap(), b"c");
        assert_eq!(pager.allocated_pages(), 3);
        assert_eq!(pager.free_pages(), 0);
    }

    #[test]
    fn freed_pages_reject_access_and_double_free() {
        let mut pager = MemoryPager::new(2).unwrap();
        let page = pager.allocate(b"gone").unwrap();
        pager.free(page).unwrap();

        assert_eq!(pager.read(page), Err(Error::PageNotFound(page.id())));
        assert_eq!(
            pager.write(page, b"ghost"),
            Err(Error::PageNotFound(page.id()))
        );
        assert_eq!(pager.free(page), Err(Error::PageNotFound(page.id())));
        assert_eq!(pager.allocated_pages(), 0);
        assert_eq!(pager.free_pages(), 2);
    }

    #[test]
    fn stale_references_never_reach_reused_pages() {
        let mut pager = MemoryPager::new(1).unwrap();
        let old = pager.allocate(b"old").unwrap();
        pager.free(old).unwrap();
        let new = pager.allocate(b"new").unwrap();

        assert_eq!(old.id(), new.id());
        assert_eq!(pager.read(old), Err(Error::StalePage(old.id())));
        assert_eq!(
            pager.write(old, b"clobber"),
            Err(Error::StalePage(old.id()))
        );
        assert_eq!(pager.free(old), Err(Error::StalePage(old.id())));
        assert_eq!(pager.read(new).unwrap(), b"new");
        assert_eq!(pager.allocated_pages(), 1);
    }

    #[test]
    fn capacity_counts_live_pages_so_reuse_keeps_the_pager_bounded() {
        let mut pager = MemoryPager::new(2).unwrap();
        let first = pager.allocate(b"1").unwrap();
        pager.allocate(b"2").unwrap();
        assert_eq!(pager.allocate(b"3"), Err(Error::LimitExceeded));

        pager.free(first).unwrap();
        assert_eq!(pager.free_pages(), 1);
        let reused = pager.allocate(b"3").unwrap();
        assert_eq!(reused.id(), first.id());
        assert_eq!(pager.allocate(b"4"), Err(Error::LimitExceeded));
        assert_eq!(pager.allocated_pages(), 2);
    }

    #[test]
    fn failed_allocation_keeps_the_free_list_intact() {
        let mut pager = MemoryPager::new(1).unwrap();
        let page = pager.allocate(b"first").unwrap();
        pager.free(page).unwrap();

        let oversized = [0; MAX_PAYLOAD_SIZE + 1];
        assert_eq!(pager.allocate(&oversized), Err(Error::LimitExceeded));
        assert_eq!(pager.read(page), Err(Error::PageNotFound(page.id())));
        let reused = pager.allocate(b"second").unwrap();
        assert_eq!(reused.id(), page.id());
        assert_eq!(reused.generation().get(), 2);
    }

    #[test]
    fn exhausted_slot_is_retired_without_blocking_other_allocations() {
        let mut pager = MemoryPager::new(3).unwrap();
        let reusable = pager.allocate(b"reusable").unwrap();
        let last = pager.allocate(b"last").unwrap();
        let generation = PageGeneration::new(u64::MAX).unwrap();
        let last = PageRef::from_parts(last.id(), generation);
        pager.slots[1] = Slot {
            generation,
            image: Some(encode_page(last.id(), generation, b"last").unwrap()),
        };

        pager.free(reusable).unwrap();
        pager.free(last).unwrap();
        assert_eq!(pager.allocated_pages(), 0);
        assert_eq!(pager.free_pages(), 2);
        assert_eq!(pager.read(last), Err(Error::PageNotFound(last.id())));
        assert_eq!(pager.allocate(b"reused").unwrap().id(), reusable.id());
        assert_eq!(pager.allocate(b"fresh").unwrap().id().get(), 3);
        assert_eq!(pager.allocated_pages(), 2);
        assert_eq!(pager.free_pages(), 0);
        assert_eq!(pager.allocate(b"full"), Err(Error::LimitExceeded));
    }

    #[test]
    fn writes_and_frees_reject_a_corrupt_page() {
        let mut pager = MemoryPager::new(1).unwrap();
        let page = pager.allocate(b"original").unwrap();
        let image = pager.slots[0].image.as_mut().unwrap();
        image[0] ^= 1;

        assert!(matches!(
            pager.write(page, b"replacement"),
            Err(Error::Corruption(_))
        ));
        assert!(matches!(pager.free(page), Err(Error::Corruption(_))));
        assert!(matches!(pager.read(page), Err(Error::Corruption(_))));
        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(pager.free_pages(), 0);
    }
}
