// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Allocates and reclaims checksummed slots in an exclusively locked page file.
//!
//! The allocator works over either the file or a private set of pending page
//! images. Both paths use the same free-slot and generation checks.

use std::{
    borrow::Cow,
    cmp::Ordering,
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Weak, atomic::Ordering::Relaxed},
};

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    btree::Node,
    file_pages::{FilePageError, FilePageStore, MAX_FILE_PAGES},
    format::{
        HEADER_SIZE as PAGE_HEADER_SIZE, PAGE_SIZE, PageImage, decode_slot, encode_free_slot,
        encode_page, trusted_slot_state, write_page_with,
    },
    pager::{PageRef, TreePager},
    profile::{self, Counter, Phase},
    wal::{MAX_BATCH_PAGES, PageFrame},
    write_back::{CommittedNodes, STAGE_COUNTERS, STAGING_CACHE_PAGES, StagedView, StagingCache},
};

/// A bounded allocator whose free slots and generations survive reopening a
/// page file. Mutations update individual images in place.
pub struct FilePager {
    store: FilePageStore,
    allocator: SlotAllocator,
    /// Decoded committed nodes for staging. Every change to a committed page invalidates it.
    staging_cache: StagingCache,
    /// Whether [`Self::publish`] holds images in memory instead of writing them (ADR 0028).
    hold: bool,
}

struct SlotAllocator {
    free_slots: Vec<PageRef>,
    live_pages: usize,
    max_pages: usize,
}

impl FilePager {
    /// Counts completed page writes; unchanged between two calls means no page was written.
    pub(crate) fn write_checkpoint(&self) -> u64 {
        self.store.write_checkpoint()
    }

    pub fn create(path: impl AsRef<Path>, max_pages: usize) -> Result<Self, FilePageError> {
        let free_slots = reserve_free_list(max_pages, 0)?;
        let store = FilePageStore::create(path)?;
        Ok(Self {
            store,
            allocator: SlotAllocator {
                free_slots,
                live_pages: 0,
                max_pages,
            },
            staging_cache: StagingCache::new(STAGING_CACHE_PAGES),
            hold: false,
        })
    }

    /// Checks all slots and rebuilds the free list. Reopened reusable slots
    /// are consumed from highest to lowest identifier.
    pub fn open(path: impl AsRef<Path>, max_pages: usize) -> Result<Self, FilePageError> {
        Self::from_store(FilePageStore::open(path)?, max_pages)
    }

    pub(crate) fn from_store(
        store: FilePageStore,
        max_pages: usize,
    ) -> Result<Self, FilePageError> {
        let mut free_slots = reserve_free_list(max_pages, store.page_count())?;
        let live_pages = Self::scan_allocator(&store, &mut free_slots)?;
        Ok(Self {
            store,
            allocator: SlotAllocator {
                free_slots,
                live_pages,
                max_pages,
            },
            staging_cache: StagingCache::new(STAGING_CACHE_PAGES),
            hold: false,
        })
    }

    /// Rebuilds the pager from a clean-close record's allocator state instead of scanning every
    /// slot. The caller has checked that the record is bound to this file. `free` must be in
    /// ascending page order, the order [`Self::from_store`] produces, so both allocators hand out
    /// the same slots.
    pub(crate) fn from_clean_close(
        store: FilePageStore,
        max_pages: usize,
        free: &[PageRef],
        live_pages: usize,
    ) -> Result<Self, FilePageError> {
        let mut free_slots = reserve_free_list(max_pages, store.page_count())?;
        free_slots.extend_from_slice(free);
        Ok(Self {
            store,
            allocator: SlotAllocator {
                free_slots,
                live_pages,
                max_pages,
            },
            staging_cache: StagingCache::new(STAGING_CACHE_PAGES),
            hold: false,
        })
    }

    /// The free list in ascending page order and the live page count, for a clean-close record.
    pub(crate) fn allocator_state(&self) -> (Vec<PageRef>, usize) {
        let mut free = self.allocator.free_slots.clone();
        free.sort_unstable_by_key(|page| page.id().get());
        (free, self.allocator.live_pages)
    }

    /// CRC32C of one slot's whole image as stored.
    pub(crate) fn slot_crc(&self, id: PageId) -> Result<u32, FilePageError> {
        Ok(crate::format::crc32c(&self.store.read_image(id)?))
    }

    /// Reads every slot and checks the in-memory free list and live count against them.
    pub(crate) fn verify_allocator(&self) -> Result<(), FilePageError> {
        let mut scanned = Vec::new();
        let scanned_live = Self::scan_allocator(&self.store, &mut scanned)?;
        if (scanned, scanned_live) != self.allocator_state() {
            return Err(Error::Corruption("free list disagrees with page slots").into());
        }
        Ok(())
    }

    /// Appends every reusable free slot in ascending order and returns the live slot count.
    fn scan_allocator(
        store: &FilePageStore,
        free: &mut Vec<PageRef>,
    ) -> Result<usize, FilePageError> {
        let mut live = 0;
        for raw_id in 1..=store.page_count() {
            let id = PageId::new(raw_id).ok_or(Error::Corruption("zero page identifier"))?;
            let image = store.read_image(id)?;
            let slot = decode_slot(&image, id)?;
            if slot.payload.is_some() {
                live += 1;
            } else if slot.generation.checked_next().is_some() {
                free.push(PageRef::from_parts(id, slot.generation));
            }
        }
        Ok(live)
    }

    pub(crate) fn snapshot_file(&self) -> Result<crate::file_pages::SnapshotFile, FilePageError> {
        self.store.snapshot_file()
    }

    pub(crate) fn before_image<T>(
        &self,
        id: PageId,
        decode: impl FnOnce(PageGeneration, &[u8]) -> pindb_types::Result<T>,
    ) -> Result<Option<T>, FilePageError> {
        if id.get() > self.physical_slots() {
            return Ok(None);
        }
        let image = self.store.read_image(id)?;
        let slot = decode_slot(&image, id)?;
        Ok(slot
            .payload
            .map(|payload| decode(slot.generation, payload))
            .transpose()?)
    }

    pub(crate) fn physical_slots(&self) -> u64 {
        self.store.page_count()
    }

    pub fn allocated_pages(&self) -> usize {
        self.allocator.live_pages
    }

    /// Counts unused or reusable slots, excluding retired slots.
    pub fn free_pages(&self) -> usize {
        self.allocator.free_pages(&self.store)
    }

    pub fn allocate(&mut self, payload: &[u8]) -> Result<PageRef, FilePageError> {
        self.allocator.allocate(&mut self.store, payload)
    }

    pub fn read(&self, page: PageRef) -> Result<Vec<u8>, FilePageError> {
        SlotAllocator::read(&self.store, page)
    }

    pub fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<(), FilePageError> {
        self.staging_cache.invalidate([page.id()]);
        SlotAllocator::write(&mut self.store, page, payload)
    }

    pub fn free(&mut self, page: PageRef) -> Result<(), FilePageError> {
        self.staging_cache.invalidate([page.id()]);
        self.allocator.free(&mut self.store, page)
    }

    /// Staging-cache hits and misses since this pager was opened.
    pub fn staging_cache_stats(&self) -> (u64, u64) {
        self.staging_cache.stats()
    }

    /// Staging hits that came from the shared source (see [`Self::share_committed_nodes`]).
    pub fn staging_shared_hits(&self) -> u64 {
        self.staging_cache.shared_hits()
    }

    /// Lets staging take committed nodes that `source` holds instead of reading storage.
    pub(crate) fn share_committed_nodes(&self, source: Weak<dyn CommittedNodes>) {
        self.staging_cache.share_committed(source);
    }

    /// Creates a private write set with a limit on distinct page images.
    /// Dropping the stage discards its changes.
    pub fn stage(&mut self, max_frames: usize) -> Result<StagedPager<'_>, FilePageError> {
        self.ensure_open()?;
        if !(1..=MAX_BATCH_PAGES).contains(&max_frames) {
            return Err(Error::LimitExceeded.into());
        }

        Ok(StagedPager {
            cache: &self.staging_cache,
            nodes: BTreeMap::new(),
            store: StagedImages {
                base: &self.store,
                page_count: self.store.page_count(),
                images: Vec::new(),
                max_frames,
                failed: false,
            },
            allocator: self.allocator.for_stage(max_frames)?,
        })
    }

    pub(crate) fn ensure_open(&self) -> Result<(), FilePageError> {
        self.store.ensure_open()
    }

    pub(crate) fn require_reopen(&mut self) {
        self.staging_cache.clear();
        self.store.require_reopen();
    }

    /// Publishes changes prepared against this exclusively held pager.
    /// The coordinator must have synced both the WAL batch and its journal
    /// boundary. A checkpoint syncs these page images before recycling WAL.
    pub(crate) fn publish(&mut self, stage: PreparedStage) -> Result<(), FilePageError> {
        // Invalidate before writing: a failed write leaves no stale node behind.
        {
            let _scope = profile::scope(Phase::PubInvalidate);
            self.staging_cache
                .invalidate(stage.frames().map(|frame| frame.id));
        }
        let write_scope = profile::scope(Phase::PubTreeWrite);
        if self.hold {
            self.store.hold_images(stage.images.into_iter())?;
        } else {
            let images = stage.images.len() as u64;
            let writes = self
                .store
                .write_images(stage.images.iter().map(|(id, image)| (*id, image.as_ref())))?;
            profile::count(Counter::TreeImagesWritten, images);
            profile::count(Counter::TreeBytesWritten, images * PAGE_SIZE as u64);
            profile::count(Counter::TreeWrites, writes);
        }
        drop(write_scope);
        let _admit_scope = profile::scope(Phase::PubAdmit);

        // Keep the full-capacity allocation reserved by the file pager and
        // transfer the staged allocator's exact free-list order.
        self.allocator.free_slots.clear();
        self.allocator.free_slots.extend(stage.allocator.free_slots);
        self.allocator.live_pages = stage.allocator.live_pages;
        // Every image is now committed, so the nodes they were encoded from are too. With a
        // shared source, publication hands them to it instead (the database's read cache),
        // where readers may evict them: held here too, they could not be.
        if !self.staging_cache.shares_committed() {
            for (page, node) in stage.nodes.into_values() {
                self.staging_cache.admit(page, node);
            }
        }
        Ok(())
    }

    pub fn sync(&mut self) -> Result<(), FilePageError> {
        self.store.sync()
    }

    /// Makes [`Self::publish`] keep page images in memory, where reads see them, until
    /// [`Self::write_held`]. The one-flush commit holds a group's pages until the recovery
    /// journal names the group (ADR 0028).
    pub(crate) fn set_hold(&mut self, hold: bool) {
        self.hold = hold;
    }

    /// Pages published under [`Self::set_hold`] and not written yet.
    pub(crate) fn held_pages(&self) -> usize {
        self.store.held_images()
    }

    /// Writes the held pages to the file. The caller has recorded a journal boundary that
    /// covers them. A failure requires reopening.
    pub(crate) fn write_held(&mut self) -> Result<(), FilePageError> {
        if self.store.held_images() == 0 {
            return Ok(());
        }
        let _scope = profile::scope(Phase::PubTreeWrite);
        let images = self.store.held_images() as u64;
        let writes = self.store.write_held()?;
        profile::count(Counter::TreeImagesWritten, images);
        profile::count(Counter::TreeBytesWritten, images * PAGE_SIZE as u64);
        profile::count(Counter::TreeWrites, writes);
        Ok(())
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

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, Self::Error> {
        self.store.read_with(page, decode)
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

/// A bounded in-memory view of pending file page changes. Page references it
/// allocates are provisional until the set is committed by a storage writer.
pub struct StagedPager<'file> {
    store: StagedImages<'file>,
    allocator: SlotAllocator,
    cache: &'file StagingCache,
    /// The decoded node of each page whose staged image was written from one, admitted to the
    /// staging cache once the stage is published. Any other write or free of the page drops it.
    nodes: BTreeMap<u64, (PageRef, Arc<Node>)>,
}

impl StagedView for StagedPager<'_> {
    fn is_staged(&self, id: PageId) -> bool {
        self.store
            .images
            .binary_search_by_key(&id, |(staged, _)| *staged)
            .is_ok()
    }

    fn staging_cache(&self) -> Option<&StagingCache> {
        Some(self.cache)
    }

    fn record_node(&mut self, page: PageRef, node: Arc<Node>) {
        self.nodes.insert(page.id().get(), (page, node));
    }

    fn write_node(
        &mut self,
        page: PageRef,
        node: &Node,
        base_checked: bool,
    ) -> Result<(), FilePageError> {
        self.nodes.remove(&page.id().get());
        self.store
            .write_node(page, base_checked, node.encoded_len(), |out| {
                node.encode_into(out)
            })
    }
}

impl StagedPager<'_> {
    pub(crate) fn ensure_open(&self) -> Result<(), FilePageError> {
        self.store.ensure_open()
    }

    /// Forks allocator state and shares the page images until they are written.
    pub(crate) fn fork(&self) -> Result<Self, FilePageError> {
        self.ensure_open()?;
        let mut images = Vec::new();
        images
            .try_reserve_exact(self.store.images.len())
            .map_err(|_| Error::LimitExceeded)?;
        images.extend(self.store.images.iter().cloned());
        Ok(Self {
            store: StagedImages {
                images,
                ..self.store
            },
            allocator: self.allocator.for_stage(self.store.max_frames)?,
            cache: self.cache,
            nodes: self.nodes.clone(),
        })
    }
    /// Returns the final image for each changed slot in ascending page-ID
    /// order. An empty set has no WAL batch.
    pub fn frames(&self) -> Result<impl ExactSizeIterator<Item = PageFrame<'_>>, FilePageError> {
        self.store.ensure_open()?;
        Ok(page_frames(&self.store.images))
    }

    /// Exports only images changed relative to the stage this view forked.
    pub(crate) fn changed_frames_from<'stage>(
        &'stage self,
        previous: &'stage Self,
    ) -> impl Iterator<Item = PageFrame<'stage>> {
        self.store.images.iter().filter_map(move |(id, image)| {
            let prior = &previous.store.images;
            if let Ok(index) = prior.binary_search_by_key(id, |(id, _)| *id) {
                let original = &prior[index].1;
                // The usual case is the same allocation. A rewritten image
                // can still be identical, so compare its bytes if detached.
                if Arc::ptr_eq(image, original) || image.as_ref() == original.as_ref() {
                    return None;
                }
            }
            Some(PageFrame { id: *id, image })
        })
    }

    /// Transfers the final images and allocator state out of the staged view.
    /// The caller can then write the WAL and publish this exact set.
    pub(crate) fn prepare(self) -> Result<PreparedStage, FilePageError> {
        self.store.ensure_open()?;
        Ok(PreparedStage {
            images: self.store.images,
            allocator: self.allocator,
            nodes: self.nodes,
        })
    }
}

pub(crate) struct PreparedStage {
    images: Vec<(PageId, Arc<PageImage>)>,
    allocator: SlotAllocator,
    nodes: BTreeMap<u64, (PageRef, Arc<Node>)>,
}

impl PreparedStage {
    /// The nodes the stage's images were encoded from, with their references: what readers
    /// may share once the stage is published.
    pub(crate) fn published_nodes(&self) -> Vec<(PageRef, Arc<Node>)> {
        self.nodes
            .values()
            .map(|(page, node)| (*page, Arc::clone(node)))
            .collect()
    }

    pub(crate) fn frames(&self) -> impl ExactSizeIterator<Item = PageFrame<'_>> {
        page_frames(&self.images)
    }

    /// Live pages once this stage is published.
    pub(crate) fn allocated_pages(&self) -> usize {
        self.allocator.live_pages
    }
}

fn page_frames(
    images: &[(PageId, Arc<PageImage>)],
) -> impl ExactSizeIterator<Item = PageFrame<'_>> {
    images
        .iter()
        .map(|(id, image)| PageFrame { id: *id, image })
}

impl TreePager for StagedPager<'_> {
    type Error = FilePageError;

    fn allocated_pages(&self) -> usize {
        self.allocator.live_pages
    }

    fn free_pages(&self) -> usize {
        self.allocator.free_pages(&self.store)
    }

    fn allocate(&mut self, payload: &[u8]) -> Result<PageRef, Self::Error> {
        self.allocator.allocate(&mut self.store, payload)
    }

    fn read(&self, page: PageRef) -> Result<Cow<'_, [u8]>, Self::Error> {
        SlotAllocator::read(&self.store, page).map(Cow::Owned)
    }

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, Self::Error> {
        self.store.read_with(page, decode)
    }

    fn write(&mut self, page: PageRef, payload: &[u8]) -> Result<(), Self::Error> {
        self.nodes.remove(&page.id().get());
        self.store.write_node(page, false, payload.len(), |out| {
            out.copy_from_slice(payload)
        })
    }

    fn free(&mut self, page: PageRef) -> Result<(), Self::Error> {
        self.nodes.remove(&page.id().get());
        self.allocator.free(&mut self.store, page)
    }

    fn apply_mutation<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<T, Self::Error>,
    ) -> Result<T, Self::Error> {
        self.store.ensure_open()?;
        let result = operation(self);
        if result.is_err() {
            self.store.failed = true;
        }
        result
    }
}

trait SlotImages {
    fn page_count(&self) -> u64;
    fn ensure_open(&self) -> Result<(), FilePageError>;
    fn read_image(&self, id: PageId) -> Result<PageImage, FilePageError>;

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, FilePageError> {
        let image = self.read_image(page.id())?;
        Ok(decode(live_payload(&image, page)?)?)
    }
    fn write_image(&mut self, id: PageId, image: &PageImage) -> Result<(), FilePageError>;
}

impl SlotImages for FilePageStore {
    fn page_count(&self) -> u64 {
        self.page_count()
    }

    fn ensure_open(&self) -> Result<(), FilePageError> {
        self.ensure_open()
    }

    fn read_image(&self, id: PageId) -> Result<PageImage, FilePageError> {
        self.read_image(id)
    }

    fn write_image(&mut self, id: PageId, image: &PageImage) -> Result<(), FilePageError> {
        self.write_image(id, image)
    }
}

struct StagedImages<'file> {
    base: &'file FilePageStore,
    page_count: u64,
    images: Vec<(PageId, Arc<PageImage>)>,
    max_frames: usize,
    failed: bool,
}

impl SlotImages for StagedImages<'_> {
    fn page_count(&self) -> u64 {
        self.page_count
    }

    fn ensure_open(&self) -> Result<(), FilePageError> {
        if self.failed {
            return Err(FilePageError::StageFailed);
        }
        self.base.ensure_open()
    }

    fn read_image(&self, id: PageId) -> Result<PageImage, FilePageError> {
        self.ensure_open()?;
        match self.images.binary_search_by_key(&id, |(id, _)| *id) {
            Ok(index) => Ok(*self.images[index].1),
            Err(_) => self.base.read_image(id),
        }
    }

    fn read_with<T>(
        &self,
        page: PageRef,
        decode: impl FnOnce(&[u8]) -> pindb_types::Result<T>,
    ) -> Result<T, FilePageError> {
        self.ensure_open()?;
        match self.images.binary_search_by_key(&page.id(), |(id, _)| *id) {
            Ok(index) => {
                STAGE_COUNTERS.staged_reads.fetch_add(1, Relaxed);
                Ok(decode(live_payload(&self.images[index].1, page)?)?)
            }
            Err(_) => {
                STAGE_COUNTERS.base_reads.fetch_add(1, Relaxed);
                self.base.read_with(page, decode)
            }
        }
    }

    fn write_image(&mut self, id: PageId, image: &PageImage) -> Result<(), FilePageError> {
        self.ensure_open()?;
        match self.images.binary_search_by_key(&id, |(id, _)| *id) {
            Ok(index) => {
                let current = &mut self.images[index].1;
                if let Some(existing) = Arc::get_mut(current) {
                    *existing = *image;
                } else {
                    // The writer supplies a full image, so a shared image
                    // can be replaced without first copying its old bytes.
                    *current = Arc::new(*image);
                }
            }
            Err(index) => {
                if self.images.len() == self.max_frames {
                    return Err(Error::LimitExceeded.into());
                }
                self.images
                    .try_reserve(1)
                    .map_err(|_| Error::LimitExceeded)?;
                self.images.insert(index, (id, Arc::new(*image)));
            }
        }
        self.page_count = self.page_count.max(id.get());
        Ok(())
    }
}

impl StagedImages<'_> {
    /// Writes a live page from a payload filled in place, with the same checks and result as
    /// `SlotAllocator::write` with that payload.
    ///
    /// A staged image is checked from its header ([`trusted_slot_state`]); the old image is
    /// neither copied nor re-checksummed, and the new one is encoded into the staged buffer
    /// when no fork shares it. An unstaged page is checked against committed state, unless
    /// `base_checked` says the caller already read and validated exactly this reference from
    /// committed state during the stage. Committed state does not change while a stage is
    /// open, so that earlier check still holds.
    fn write_node(
        &mut self,
        page: PageRef,
        base_checked: bool,
        length: usize,
        fill: impl FnOnce(&mut [u8]),
    ) -> Result<(), FilePageError> {
        self.ensure_open()?;
        let id = page.id();
        match self.images.binary_search_by_key(&id, |(id, _)| *id) {
            Ok(index) => {
                let current = &mut self.images[index].1;
                let (generation, live) = trusted_slot_state(current, id)?;
                match page.generation().cmp(&generation) {
                    Ordering::Equal if live => {}
                    Ordering::Equal => return Err(Error::PageNotFound(id).into()),
                    Ordering::Less => return Err(Error::StalePage(id).into()),
                    Ordering::Greater => {
                        return Err(Error::Corruption("reference from a future generation").into());
                    }
                }
                if let Some(image) = Arc::get_mut(current) {
                    STAGE_COUNTERS.encoded_in_place.fetch_add(1, Relaxed);
                    write_page_with(image, id, page.generation(), length, fill)?;
                } else {
                    let mut image = Arc::new([0; PAGE_SIZE]);
                    let target = Arc::get_mut(&mut image).ok_or(Error::LimitExceeded)?;
                    write_page_with(target, id, page.generation(), length, fill)?;
                    *current = image;
                }
            }
            Err(index) => {
                if base_checked {
                    STAGE_COUNTERS.checks_skipped.fetch_add(1, Relaxed);
                } else {
                    STAGE_COUNTERS.check_reads.fetch_add(1, Relaxed);
                    live_payload(&self.base.read_image(id)?, page)?;
                }
                if self.images.len() == self.max_frames {
                    return Err(Error::LimitExceeded.into());
                }
                self.images
                    .try_reserve(1)
                    .map_err(|_| Error::LimitExceeded)?;
                let mut image = Arc::new([0; PAGE_SIZE]);
                let target = Arc::get_mut(&mut image).ok_or(Error::LimitExceeded)?;
                write_page_with(target, id, page.generation(), length, fill)?;
                self.images.insert(index, (id, image));
                self.page_count = self.page_count.max(id.get());
            }
        }
        Ok(())
    }
}

impl SlotAllocator {
    fn for_stage(&self, max_frames: usize) -> Result<Self, FilePageError> {
        // Each newly freed slot needs its own staged image, so the frame budget
        // also bounds the number of entries this free list can gain.
        let mut free_slots = Vec::new();
        let capacity = self
            .max_pages
            .min(self.free_slots.len().saturating_add(max_frames));
        free_slots
            .try_reserve_exact(capacity)
            .map_err(|_| Error::LimitExceeded)?;
        free_slots.extend_from_slice(&self.free_slots);
        Ok(Self {
            free_slots,
            ..*self
        })
    }

    /// Counts unused or reusable slots, excluding retired slots.
    fn free_pages(&self, store: &impl SlotImages) -> usize {
        // Creation and reopen bound physical slots to max_pages.
        self.max_pages - store.page_count() as usize + self.free_slots.len()
    }

    fn allocate(
        &mut self,
        store: &mut impl SlotImages,
        payload: &[u8],
    ) -> Result<PageRef, FilePageError> {
        store.ensure_open()?;
        if self.free_pages(store) == 0 {
            return Err(Error::LimitExceeded.into());
        }
        let reusable = self.free_slots.last().copied();
        let (id, generation) = if let Some(previous) = reusable {
            let image = store.read_image(previous.id())?;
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
            let id = PageId::new(store.page_count() + 1).ok_or(Error::LimitExceeded)?;
            (id, PageGeneration::INITIAL)
        };

        store.write_image(id, &encode_page(id, generation, payload)?)?;
        if reusable.is_some() {
            self.free_slots.pop();
        }
        self.live_pages += 1;
        Ok(PageRef::from_parts(id, generation))
    }

    fn read(store: &impl SlotImages, page: PageRef) -> Result<Vec<u8>, FilePageError> {
        store.read_with(page, |payload| Ok(payload.to_vec()))
    }

    fn write(
        store: &mut impl SlotImages,
        page: PageRef,
        payload: &[u8],
    ) -> Result<(), FilePageError> {
        live_payload(&store.read_image(page.id())?, page)?;
        store.write_image(
            page.id(),
            &encode_page(page.id(), page.generation(), payload)?,
        )
    }

    fn free(&mut self, store: &mut impl SlotImages, page: PageRef) -> Result<(), FilePageError> {
        live_payload(&store.read_image(page.id())?, page)?;
        // The count comes from the clean-close record when the open skipped the slot scan, so
        // it is checked before it changes.
        let live = self
            .live_pages
            .checked_sub(1)
            .ok_or(Error::Corruption("live page count below the pages freed"))?;
        store.write_image(page.id(), &encode_free_slot(page.id(), page.generation())?)?;
        if page.generation().checked_next().is_some() {
            self.free_slots.push(page);
        }
        self.live_pages = live;
        Ok(())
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

/// The node a live page image holds, with every check [`Node::decode`] runs, keeping the image
/// as the node's buffer. For an image read once and needed both as bytes and as a node.
pub(crate) fn live_node(image: &PageImage, page: PageRef) -> Result<Node, FilePageError> {
    let payload_len = live_payload(image, page)?.len();
    let mut buffer = crate::file_pages::page_buffer();
    buffer.copy_from_slice(image);
    Ok(Node::from_image(
        buffer,
        PAGE_HEADER_SIZE,
        payload_len,
        true,
    )?)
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
    fn read_with_checks_generation_in_file_and_private_stage() {
        let file = TempFile::new();
        let mut pager = FilePager::create(&file.path, 4).unwrap();
        let first = pager.allocate(b"initial").unwrap();
        pager.free(first).unwrap();
        let next = pager.allocate(b"reused").unwrap();
        assert_eq!(first.id(), next.id());
        assert!(matches!(
            pager.read_with(first, |_| Ok(())),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        assert_eq!(pager.read_with(next, |bytes| Ok(bytes.len())).unwrap(), 6);
        let mut stage = pager.stage(4).unwrap();
        stage.write(next, b"private").unwrap();
        assert_eq!(stage.read_with(next, |bytes| Ok(bytes.len())).unwrap(), 7);
        assert!(matches!(
            stage.read_with(first, |_| Ok(())),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        drop(stage);
        assert_eq!(pager.read(next).unwrap(), b"reused");
    }

    #[test]
    fn staged_rewrites_keep_every_reference_check() {
        let file = TempFile::new();
        let mut pager = FilePager::create(&file.path, 6).unwrap();
        let committed = pager.allocate(b"committed").unwrap();
        let dropped = pager.allocate(b"dropped").unwrap();
        pager.free(dropped).unwrap();
        let reused = pager.allocate(b"reused").unwrap();
        assert_eq!(reused.id(), dropped.id());

        let mut stage = pager.stage(6).unwrap();
        // Unstaged: a stale reference is caught by re-reading committed state.
        assert!(matches!(
            stage.write(dropped, b"x"),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        let mut stage = pager.stage(6).unwrap();
        // Staged: the stage's own header decides, for stale, freed and future references.
        stage.write(reused, b"first").unwrap();
        stage.write(reused, b"second, in place").unwrap();
        assert_eq!(&*stage.read(reused).unwrap(), b"second, in place");
        assert!(matches!(
            stage.write(dropped, b"x"),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        let mut stage = pager.stage(6).unwrap();
        stage.write(committed, b"once").unwrap();
        stage.free(committed).unwrap();
        assert!(matches!(
            stage.write(committed, b"after free"),
            Err(FilePageError::Storage(Error::PageNotFound(_)))
        ));
        let mut stage = pager.stage(6).unwrap();
        let fresh = stage.allocate(b"new").unwrap();
        let future = PageRef::from_parts(fresh.id(), fresh.generation().checked_next().unwrap());
        assert!(matches!(
            stage.write(future, b"x"),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
        // A fork's shared image is replaced, never edited under the parent.
        let mut stage = pager.stage(6).unwrap();
        stage.write(committed, b"parent").unwrap();
        let mut branch = stage.fork().unwrap();
        branch.write(committed, b"branch").unwrap();
        assert_eq!(&*stage.read(committed).unwrap(), b"parent");
        assert_eq!(&*branch.read(committed).unwrap(), b"branch");
        // Every staged image equals what the original encoder would have produced.
        for frame in branch.frames().unwrap() {
            let slot = decode_slot(frame.image, frame.id).unwrap();
            let expected = encode_page(frame.id, slot.generation, slot.payload.unwrap()).unwrap();
            assert_eq!(*frame.image, expected);
        }
        drop((stage, branch));
        assert_eq!(pager.read(committed).unwrap(), b"committed");
    }

    #[test]
    fn fork_shares_unchanged_images_and_isolates_writes() {
        let temp = TempFile::new();
        let mut pager = FilePager::create(&temp.path, 3).unwrap();
        let mut stage = pager.stage(3).unwrap();
        let first = stage.allocate(b"original").unwrap();
        let second = stage.allocate(b"untouched").unwrap();
        let mut branch = stage.fork().unwrap();

        // A fork holds the original allocations until it actually edits one.
        for (parent, child) in stage.frames().unwrap().zip(branch.frames().unwrap()) {
            assert!(std::ptr::eq(parent.image, child.image));
        }
        assert_eq!(branch.changed_frames_from(&stage).count(), 0);

        branch.write(first, b"changed").unwrap();
        {
            let mut parent = stage.frames().unwrap();
            let mut child = branch.frames().unwrap();
            assert!(!std::ptr::eq(
                parent.next().unwrap().image,
                child.next().unwrap().image
            ));
            assert!(std::ptr::eq(
                parent.next().unwrap().image,
                child.next().unwrap().image
            ));
        }
        assert_eq!(stage.read(first).unwrap().as_ref(), b"original");
        assert_eq!(branch.read(first).unwrap().as_ref(), b"changed");
        assert_eq!(branch.read(second).unwrap().as_ref(), b"untouched");
        assert_eq!(
            branch
                .changed_frames_from(&stage)
                .map(|frame| frame.id)
                .collect::<Vec<_>>(),
            [first.id()]
        );

        // Different allocations can still describe the same on-disk image.
        branch.write(first, b"original").unwrap();
        assert_eq!(branch.changed_frames_from(&stage).count(), 0);

        let third = branch.allocate(b"new").unwrap();
        branch.write(first, b"changed").unwrap();
        assert_eq!(
            branch
                .changed_frames_from(&stage)
                .map(|frame| frame.id)
                .collect::<Vec<_>>(),
            [first.id(), third.id()]
        );
        assert_eq!(stage.allocated_pages(), 2);
        assert_eq!(branch.allocated_pages(), 3);
    }

    #[test]
    fn staged_root_split_reads_its_updates_and_leaves_the_file_unchanged() {
        use crate::btree::{BTree, MAX_VALUE_SIZE};

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 8).unwrap();
        let value = [9; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(&mut pager, &[key], &value).unwrap();
        }
        pager.sync().unwrap();
        drop(pager);
        let before = fs::read(&temp.path).unwrap();

        let (_, mut pager) = BTree::open_file(&temp.path, 8).unwrap();
        let mut stage = pager.stage(3).unwrap();
        tree.insert(&mut stage, &[3], &value).unwrap();
        assert_eq!(tree.get(&stage, &[3]).unwrap().as_deref(), Some(&value[..]));
        assert_eq!(tree.validate(&stage).unwrap().height, 2);
        let frames: Vec<_> = stage.frames().unwrap().collect();
        assert_eq!(
            frames
                .iter()
                .map(|frame| frame.id.get())
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        drop(stage);

        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(tree.get(&pager, &[3]).unwrap(), None);
        drop(pager);
        assert_eq!(fs::read(&temp.path).unwrap(), before);
    }

    #[test]
    fn staged_tree_drain_exports_tombstones_accepted_by_the_wal() {
        use crate::{
            btree::{BTree, MAX_VALUE_SIZE},
            wal::{BatchMetadata, BatchRead, WalIdentity, decode_batch, encode_batch},
        };

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 6).unwrap();
        for key in 0..4 {
            tree.insert(&mut pager, &[key], &[9; MAX_VALUE_SIZE])
                .unwrap();
        }

        let mut stage = pager.stage(3).unwrap();
        assert_eq!(stage.frames().unwrap().len(), 0);
        for key in 0..4 {
            assert!(tree.delete(&mut stage, &[key]).unwrap().is_some());
        }
        assert_eq!(stage.allocated_pages(), 1);
        assert_eq!(tree.validate(&stage).unwrap().entries, 0);
        let identity = WalIdentity {
            database_id: [1; 16],
            epoch: 1,
        };
        let metadata = BatchMetadata {
            identity,
            transaction_id: 1,
            commit_sequence: 1,
            first_lsn: 1,
        };
        let frames: Vec<_> = stage.frames().unwrap().collect();
        let bytes = encode_batch(metadata, &frames).unwrap();
        let BatchRead::Complete(batch) = decode_batch(&bytes, identity).unwrap() else {
            panic!("missing staged batch");
        };
        let kinds: Vec<_> = batch
            .frames()
            .map(|frame| {
                (
                    frame.id.get(),
                    decode_slot(frame.image, frame.id)
                        .unwrap()
                        .payload
                        .is_some(),
                )
            })
            .collect();
        assert_eq!(kinds, [(1, true), (2, false), (3, false)]);
        drop(stage);
        assert_eq!(pager.allocated_pages(), 3);
        assert_eq!(tree.validate(&pager).unwrap().entries, 4);
    }

    #[test]
    fn stage_limit_invalidates_partial_tree_mutations() {
        use crate::btree::{BTree, MAX_VALUE_SIZE};

        let temp = TempFile::new();
        let (tree, mut pager) = BTree::create_file(&temp.path, 8).unwrap();
        let value = [9; MAX_VALUE_SIZE];
        for key in 0..2 {
            tree.insert(&mut pager, &[key], &value).unwrap();
        }

        let mut stage = pager.stage(1).unwrap();
        tree.insert(&mut stage, &[2], &value).unwrap();
        assert_eq!(stage.frames().unwrap().len(), 1);
        assert!(matches!(
            tree.insert(&mut stage, &[3], &value),
            Err(FilePageError::Storage(Error::LimitExceeded))
        ));
        assert!(matches!(stage.frames(), Err(FilePageError::StageFailed)));
        drop(stage);

        assert_eq!(pager.allocated_pages(), 1);
        assert_eq!(tree.get(&pager, &[2]).unwrap(), None);
        assert_eq!(tree.validate(&pager).unwrap().entries, 2);
    }

    #[test]
    fn stage_reuses_freed_slots_with_one_final_frame_per_id() {
        let temp = TempFile::new();
        let mut pager = FilePager::create(&temp.path, 1).unwrap();
        let old = pager.allocate(b"original").unwrap();
        let mut stage = pager.stage(1).unwrap();
        stage.free(old).unwrap();
        let new = stage.allocate(b"replacement").unwrap();
        assert_eq!(old.id(), new.id());
        assert_eq!(new.generation(), old.generation().checked_next().unwrap());
        assert!(matches!(
            stage.read(old),
            Err(FilePageError::Storage(Error::StalePage(_)))
        ));
        let [frame] = stage
            .frames()
            .unwrap()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(
            decode_slot(frame.image, new.id()).unwrap().payload,
            Some(b"replacement".as_slice())
        );
        drop(stage);
        assert_eq!(pager.read(old).unwrap(), b"original");
    }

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
