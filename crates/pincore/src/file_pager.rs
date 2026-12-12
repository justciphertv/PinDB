// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Allocates and reclaims checksummed slots in an exclusively locked page file.

use std::{borrow::Cow, cmp::Ordering, path::Path};

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    file_pages::{FilePageError, FilePageStore, MAX_FILE_PAGES},
    format::{PageImage, decode_slot, encode_free_slot, encode_page},
    pager::{PageRef, TreePager},
};

/// A bounded allocator whose free slots and generations survive reopening a
/// page file. Mutations update individual images in place.
pub struct FilePager {
    store: FilePageStore,
    free_slots: Vec<PageRef>,
    live_pages: usize,
    max_pages: usize,
}

impl FilePager {
    pub fn create(path: impl AsRef<Path>, max_pages: usize) -> Result<Self, FilePageError> {
        let free_slots = reserve_free_list(max_pages, 0)?;
        let store = FilePageStore::create(path)?;
        Ok(Self {
            store,
            free_slots,
            live_pages: 0,
            max_pages,
        })
    }

    /// Checks all slots and rebuilds the free list. Reopened reusable slots
    /// are consumed from highest to lowest identifier.
    pub fn open(path: impl AsRef<Path>, max_pages: usize) -> Result<Self, FilePageError> {
        let store = FilePageStore::open(path)?;
        let mut free_slots = reserve_free_list(max_pages, store.page_count())?;
        let mut live_pages = 0;
        for raw_id in 1..=store.page_count() {
            let id = PageId::new(raw_id).ok_or(Error::Corruption("zero page identifier"))?;
            let image = store.read_image(id)?;
            let slot = decode_slot(&image, id)?;
            if slot.payload.is_some() {
                live_pages += 1;
            } else if slot.generation.checked_next().is_some() {
                free_slots.push(PageRef::from_parts(id, slot.generation));
            }
        }
        Ok(Self {
            store,
            free_slots,
            live_pages,
            max_pages,
        })
    }

    pub fn allocated_pages(&self) -> usize {
        self.live_pages
    }

    /// Counts unused or reusable slots, excluding retired slots.
    pub fn free_pages(&self) -> usize {
        // Creation and reopen bound physical slots to max_pages.
        self.max_pages - self.store.page_count() as usize + self.free_slots.len()
    }

    pub fn allocate(&mut self, payload: &[u8]) -> Result<PageRef, FilePageError> {
        self.store.ensure_open()?;
        if self.free_pages() == 0 {
            return Err(Error::LimitExceeded.into());
        }
        let reusable = self.free_slots.last().copied();
        let (id, generation) = if let Some(previous) = reusable {
            let image = self.store.read_image(previous.id())?;
            let slot = decode_slot(&image, previous.id())?;
            if slot.payload.is_some() || slot.generation != previous.generation() {
                return Err(Error::Corruption("free list disagrees with slot").into());
            }
            let generation = slot
                .generation
                .checked_next()
                .ok_or(Error::Corruption("exhausted slot on free list"))?;
            (previous.id(), generation)
        } else {
            let id = PageId::new(self.store.page_count() + 1).ok_or(Error::LimitExceeded)?;
            (id, PageGeneration::INITIAL)
        };

        self.store
            .write_image(id, &encode_page(id, generation, payload)?)?;
        if reusable.is_some() {
            self.free_slots.pop();
        }
        self.live_pages += 1;
        Ok(PageRef::from_parts(id, generation))
    }

    pub fn read(&self, page: PageRef) -> Result<Vec<u8>, FilePageError> {
        let image = self.store.read_image(page.id())?;
        Ok(live_payload(&image, page)?.to_vec())
    }

    pub fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<(), FilePageError> {
        live_payload(&self.store.read_image(page.id())?, page)?;
        self.store.write_image(
            page.id(),
            &encode_page(page.id(), page.generation(), payload)?,
        )
    }

    pub fn free(&mut self, page: PageRef) -> Result<(), FilePageError> {
        live_payload(&self.store.read_image(page.id())?, page)?;
        self.store
            .write_image(page.id(), &encode_free_slot(page.id(), page.generation())?)?;
        if page.generation().checked_next().is_some() {
            self.free_slots.push(page);
        }
        self.live_pages -= 1;
        Ok(())
    }

    pub fn sync(&mut self) -> Result<(), FilePageError> {
        self.store.sync()
    }
}

impl TreePager for FilePager {
    type Error = FilePageError;

    fn allocated_pages(&self) -> usize {
        self.allocated_pages()
    }

    fn free_pages(&self) -> usize {
        self.free_pages()
    }

    fn allocate(&mut self, payload: &[u8]) -> Result<PageRef, Self::Error> {
        self.allocate(payload)
    }

    fn read(&self, page: PageRef) -> Result<Cow<'_, [u8]>, Self::Error> {
        self.read(page).map(Cow::Owned)
    }

    fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<(), Self::Error> {
        self.write(page, payload)
    }

    fn free(&mut self, page: PageRef) -> Result<(), Self::Error> {
        self.free(page)
    }

    fn apply_mutation<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<T, Self::Error>,
    ) -> Result<T, Self::Error> {
        self.store.ensure_open()?;
        let before = self.store.write_checkpoint();
        let result = operation(self);
        if result.is_err() && self.store.write_checkpoint() != before {
            self.store.require_reopen();
        }
        result
    }
}

fn reserve_free_list(max_pages: usize, physical_slots: u64) -> Result<Vec<PageRef>, Error> {
    let capacity = u64::try_from(max_pages).map_err(|_| Error::LimitExceeded)?;
    if capacity > MAX_FILE_PAGES || physical_slots > capacity {
        return Err(Error::LimitExceeded);
    }
    let mut free_slots = Vec::new();
    free_slots
        .try_reserve_exact(max_pages)
        .map_err(|_| Error::LimitExceeded)?;
    Ok(free_slots)
}

fn live_payload(image: &PageImage, page: PageRef) -> Result<&[u8], Error> {
    let slot = decode_slot(image, page.id())?;
    match page.generation().cmp(&slot.generation) {
        Ordering::Equal => slot.payload.ok_or(Error::PageNotFound(page.id())),
        Ordering::Less => Err(Error::StalePage(page.id())),
        Ordering::Greater => Err(Error::Corruption("reference from a future generation")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    use crate::{file_pages::tests::TempFile, format::MAX_PAYLOAD_SIZE};

    #[test]
    fn freed_slots_and_new_generations_survive_reopen() {
        let temp = TempFile::new();
        let mut pager = FilePager::create(&temp.path, 2).unwrap();
        let old = pager.allocate(b"original").unwrap();
        let empty = pager.allocate(b"").unwrap();
        assert_eq!(pager.free_pages(), 0);
        pager.free(old).unwrap();
        pager.sync().unwrap();
        drop(pager);

        let mut pager = FilePager::open(&temp.path, 2).unwrap();
        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(pager.free_pages(), 1);
        assert_eq!(pager.read(empty).unwrap(), b"");
        assert!(matches!(
            pager.read(old),
            Err(FilePageError::Storage(Error::PageNotFound(_)))
        ));
        assert!(matches!(
            pager.allocate(&[0; MAX_PAYLOAD_SIZE + 1]),
            Err(FilePageError::Storage(Error::LimitExceeded))
        ));
        let current = pager.allocate(b"reused").unwrap();
        assert_eq!(current.id(), old.id());
        assert_eq!(
            current.generation(),
            old.generation().checked_next().unwrap()
        );
        assert!(matches!(
            pager.write(old, b"stale"),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        assert!(matches!(
            pager.free(old),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        pager.write(current, b"updated").unwrap();
        pager.sync().unwrap();
        drop(pager);

        let pager = FilePager::open(&temp.path, 2).unwrap();
        assert!(matches!(
            pager.read(old),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        assert_eq!(pager.read(current).unwrap(), b"updated");
        assert_eq!(pager.read(empty).unwrap(), b"");
        assert_eq!(pager.free_pages(), 0);
    }

    #[test]
    fn reopening_rebuilds_free_slots_in_identifier_order() {
        let temp = TempFile::new();
        let mut pager = FilePager::create(&temp.path, 3).unwrap();
        let low = pager.allocate(b"low").unwrap();
        let middle = pager.allocate(b"middle").unwrap();
        let high = pager.allocate(b"high").unwrap();
        pager.free(high).unwrap();
        pager.free(low).unwrap();
        pager.sync().unwrap();
        drop(pager);

        let mut pager = FilePager::open(&temp.path, 3).unwrap();
        assert_eq!(pager.allocate(b"first reuse").unwrap().id(), high.id());
        assert_eq!(pager.allocate(b"second reuse").unwrap().id(), low.id());
        assert_eq!(pager.read(middle).unwrap(), b"middle");
        assert_eq!(pager.allocated_pages(), 3);
    }

    #[test]
    fn exhausted_slots_are_retired_across_reopen() {
        let temp = TempFile::new();
        let id = PageId::new(1).unwrap();
        let last = PageGeneration::new(u64::MAX).unwrap();
        let mut store = FilePageStore::create(&temp.path).unwrap();
        store.write(id, last, b"last").unwrap();
        drop(store);

        let last = PageRef::from_parts(id, last);
        let mut pager = FilePager::open(&temp.path, 2).unwrap();
        pager.free(last).unwrap();
        pager.sync().unwrap();
        drop(pager);

        let mut pager = FilePager::open(&temp.path, 2).unwrap();
        assert_eq!(pager.allocated_pages(), 0);
        assert_eq!(pager.free_pages(), 1);
        assert!(matches!(
            pager.read(last),
            Err(FilePageError::Storage(Error::PageNotFound(_)))
        ));
        assert_eq!(pager.allocate(b"new slot").unwrap().id().get(), 2);
        assert!(matches!(
            pager.allocate(b"full"),
            Err(FilePageError::Storage(Error::LimitExceeded))
        ));
    }

    #[test]
    fn reopen_rejects_bad_images_and_capacity_below_physical_slots() {
        let temp = TempFile::new();
        let mut pager = FilePager::create(&temp.path, 1).unwrap();
        let page = pager.allocate(b"original").unwrap();
        pager.free(page).unwrap();
        pager.sync().unwrap();
        drop(pager);
        assert!(matches!(
            FilePager::open(&temp.path, 0),
            Err(FilePageError::Storage(Error::LimitExceeded))
        ));

        let mut image = fs::read(&temp.path).unwrap();
        image[64] ^= 1;
        fs::write(&temp.path, image).unwrap();
        assert!(matches!(
            FilePager::open(&temp.path, 1),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
    }
}
